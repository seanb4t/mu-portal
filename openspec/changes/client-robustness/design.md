# Design

## Context

See proposal.md for the three bugs. The facts below shape the approach.

- `spawn_reply` in `crates/mu-tui/src/run.rs` runs each call of the client on a tokio task and sends its `Msg` to the event loop. If the task panics, it sends nothing.
- `screen::open` in `crates/mu-tui/src/screen.rs` sets a panic hook through termina. The hook of termina 0.4.0 (`set_panic_hook` in `src/terminal/unix.rs`) is global to the process. On any panic, on any thread, it leaves the alternate screen and turns raw mode off, then runs the hook before it. So a panic in a call task returns the terminal, but the event loop keeps drawing.
- The alert bar is one `Option<Shown>` in `Model::alert` (`crates/mu-tui/src/model.rs`). `place_notice` replaces it for each warning and error, whatever the owner.
- The completion menu takes an anchor `(column, row)` from `anchor_in` in `crates/mu-tui/src/view.rs`. `menu_area` in `crates/mu-tui/src/modal.rs` puts the frame above that row. `open_menu` in `crates/mu-tui/src/update.rs` refuses a box under 3 columns or under 3 rows. `view` updates the anchor on each frame, and `draw_menu` draws nothing in a box under 3 rows, but the menu stays open.
- The client learns the size of the screen only in `view`, which sets `Model::screen`.

## Goals / Non-Goals

**Goals:**

- A panic in a task of the client never leaves the client running on a returned terminal.
- One alert notice for each world, and one for no world.
- A completion menu is open only while it has a box of its frame and one row.

**Non-Goals:**

- A recovery of the screen after a panic (clarify.md Q3).
- A change of the statusline notice.

## Decisions

### D1: A panic of a task ends the event loop

`spawn_reply` takes the kind of its call. The kind is a new enum `Call`, with the variants `Send`, `List`, `Connect`, `Disconnect`, `Config`, `Layout` and `Timer`. Its `Display` gives the word of the spec. Three parts carry the requirement.

- The kind of the task: `spawn_reply` runs the call inside the scope of a tokio task-local `CALL` that holds its `Call`.
- The mark of the hook: the hook closure of `screen::open` calls `Restore::note_panic`. That function reads `CALL` with `try_with` and stores the kind in `Restore`. A panic hook runs on the thread of the panic, inside the poll of the task, so the task-local is set there. A panic outside a call task finds no `CALL` and stores nothing.
- The wake of the loop: `spawn_reply` also spawns a second task that awaits the `JoinHandle`. If the join error is a panic, that task sends the `Call` on a channel of panics.

Two public functions of `crates/mu-tui/src/run.rs` hold the rules, so that the tests reach them without a terminal or a client:

- `next_reply(replies, panics)` awaits the two channels in a `biased` `select!`, with the channel of panics first. It gives the next `Msg`, or the error `the <call> call panicked`. The event loop awaits it as one branch of its own `select!`.
- `draw_frame(terminal, model, restore)` gives the error `the <call> call panicked` if `Restore` holds a kind, and draws nothing. Else it draws the frame of `model`. The event loop draws only through it. It takes any ratatui backend, so a test gives it a `TestBackend`.

So no frame comes after the hook, and a panic ends the loop even when it waits for a key. `run` then leaves the screen as on any error, and `mu-cli` prints `mu client: the <call> call panicked` through `fail`. The leave after the hook writes the leave sequences a second time. Each of them only turns a mode off, so a second write changes nothing.

Alternative: `catch_unwind` around the future, and a failed reply in place of the panic. Rejected, because the hook has already returned the terminal before the unwind ends. Alternative: the channel of panics alone. Rejected, because the join ends after the hook, and the loop can draw a frame between the two. Alternative: turn raw mode and the alternate screen on again and redraw. The owner chose the exit (clarify.md Q3).

### D2: One alert notice for each owner

`Model::alert` becomes `alerts: HashMap<Owner, Shown>`, keyed by `Owner::World(id)` or `Owner::Client`. `place_notice` inserts a warning or an error under its owner, so it replaces only the notice of that owner. `alert()` takes the notice of the world in focus and the notice of no world. It keeps each one that still shows by its time, and gives the newer by `since`. When the two have the same `since`, the notice of the world wins. `dismiss_alert` removes only the key of the notice that `alert()` gives (clarify.md Q4). An older notice that it hid then shows. `needs_tick` reads each value of the map. The statusline notice keeps its one place.

Alternative: one slot where a warning never replaces an error. Rejected by the owner (clarify.md Q1). With one slot, an error of one world still hides an older error of another.

### D3: The menu box above or below the editor

The anchor of the menu becomes a struct of three values. The first is the column. The second is the row under the frame of a menu above the editor. The third is the first row under the editor and its rule, for a menu below the editor. `anchor_in` finds a rule under the editor the same way as the rule above it. `menu_area` returns `Option<Rect>`:

- If the rows above hold the frame and one row, the box goes above, as today. If it does not fit whole, it starts at the first row of the screen.
- Else, if the rows below hold the frame and one row, the box goes below the editor. It stops at the last row of the screen.
- Else there is no box.
- The screen has under 3 columns: there is no box. This keeps the check of 3 columns of `open_menu` today.

If `menu_area` gives no box, `open_menu` does nothing. This takes the place of the check of 3 columns and 3 rows. `Modal::area` and `rows_in_view` take the box of `menu_area`.

### D4: A frame with no box closes the menu

In `view`, after the new anchor, the client asks `menu_area` for the box. With no box, `view` closes the completion modal before it draws. `view` already writes the size, the anchor and the fit of the modal to the model, so the close sits beside those writes. The editor keeps its text and cursor. The next key goes to the editor or the panes as with no menu.

Alternative: close the menu on the resize event in `update`. The resize event carries the size, and `update` can solve the layout. Rejected, because `view` is the one place that writes the size and the anchor of the menu, and the close belongs beside those writes. A close in `update` needs a second solve of the layout for each resize.

## Risks / Trade-offs

- [A panic in a task of the client now ends the client] → The server keeps each session, and a new `mu client` replays the journal. The stderr line names the call, so the bug can be found.
- [The hook writes before the loop ends, so the frame of the client stays on the main screen] → The hook already does this today. The loop now ends at once in place of drawing on the returned terminal.
- [A menu below the editor covers the rows under it, such as the statusline] → The box takes only the rows that fit. Esc closes it.

## Requirement map

| Requirement | Decision |
|---|---|
| A call that panics ends the client | D1 |
| The alert bar keeps one notice for each world | D2 |
| A warning or an error shows in the alert bar | D2 |
| The alert bar goes after its time or a dismiss | D2 |
| The completion menu goes below the editor | D3 |
| A resize closes a completion menu with no room | D4 |
| The completion menu sits on the editor | D3 |
| The completion menu needs room above the editor | D3 |

## Reuse

- The call kinds and the channel of panics follow `spawn_reply` and the reply channel in `crates/mu-tui/src/run.rs`.
- The end of the loop with an error follows `screen::finish` in `crates/mu-tui/src/screen.rs` and `fail` in `crates/mu-cli/src/client.rs`.
- The map of alerts follows `Model::sends`, a map keyed by world, in `crates/mu-tui/src/model.rs`.
- The rule under the editor follows the rule above it in `anchor_in` in `crates/mu-tui/src/view.rs`.
- The mark of the hook follows the flags of `Restore` in `crates/mu-tui/src/screen.rs`, which the hook already reads.
- The box of the menu stays in `menu_area` in `crates/mu-tui/src/modal.rs`.
- The tests follow `crates/mu-tui/tests/send.rs` for the calls and `crates/mu-tui/tests/app.rs` for the alert bar and the menu.

## Invariants

- I1: After the panic hook ran for a call task, the client draws no frame and ends with an error that names the call. Enforced: `crates/mu-tui/src/run.rs` and `crates/mu-tui/src/screen.rs`. Test: `a_send_whose_task_panics`, `a_list_whose_task_panics`, `no_frame_after_the_panic_hook` and `a_panic_wins_over_a_reply`.
- I2: A warning or an error never replaces the alert notice of another owner. Enforced: `crates/mu-tui/src/model.rs`. Test: `a_warning_of_another_world_keeps_an_error`.
- I5: The alert bar picks the newer notice only from the notices that still show by their time. Enforced: `crates/mu-tui/src/model.rs`. Test: `an_older_error_shows_again`.
- I6: Of two notices at the same time, the notice of the world shows. Enforced: `crates/mu-tui/src/model.rs`. Test: `two_notices_at_the_same_time`.
- I7: A dismiss removes only the notice that shows. Enforced: `crates/mu-tui/src/model.rs`. Test: `esc_shows_the_older_notice`.
- I3: An open completion menu always has a box of its frame and one row on the screen. Enforced: `crates/mu-tui/src/modal.rs` and `crates/mu-tui/src/view.rs`. Test: `a_resize_to_a_short_screen`, `a_resize_to_a_narrow_screen`, `no_menu_on_a_screen_of_2_columns`, `the_menu_below_an_editor_at_the_top` and the proptest `the_menu_never_covers_the_editor`.
- I4: A close of the menu by a resize never changes the text of the editor. Enforced: `crates/mu-tui/src/view.rs`. Test: `a_resize_to_a_short_screen`.

## Not covered

- A panic on the thread of the event loop itself. The hook returns the terminal and the panic ends the process, as today.
- A panic in a task that is not a call of the client, such as the telemetry pipeline. The hook finds no `CALL`, so the client goes on as today. The spec leaves this case out.
- A second failure of the leave after the hook. Then `screen::finish` adds the error of the restore to the line, so the last line on stderr is longer than the spec line.
- A frame that started before the panic hook ran on another thread. The guard of `draw_frame` reads `Restore` before the draw, so that frame can finish on the main screen.
- An image or a clipboard write of the step before the next frame. These writes are not frames, and they can still reach the returned terminal.
- A test of a real panic in the built binary. The client has no seam that makes a call panic, so the tests give the call path a task that panics.
- An editor that fills each row of the screen, so the menu fits neither above nor below. `complete-menu` then does nothing, as the spec says.
