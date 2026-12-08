# Design

## Context

See proposal.md for the motivation. The client learns the size of the screen only at a draw: `view` in `crates/mu-tui/src/view.rs` stores the size of each frame in `Model::screen`. No message of the update carries a resize. `view` already changes the model at a resize: it closes a completion menu that has no room. Keys, pastes and mouse events reach the model through `on_key`, `on_paste` and `on_mouse` in `crates/mu-tui/src/update.rs`. `on_key` first handles the late answers of the startup probe, and then hands the key to `on_input_key`. Arrange mode and a drag end through `take_edits` and `say_ended` in `crates/mu-tui/src/config.rs`.

## Goals / Non-Goals

**Goals:**

- One test of the size decides whether the client draws its layout and whether input acts.
- The change of state at the edge of the minimum happens once, at the first frame below it.

**Non-Goals:**

- No removal of the per-feature size guards, for example `Modal::has_room`. A later change can remove the guards that are dead.
- No new message for a resize.

## Decisions

### D1: The minimum is two constants of `mu-tui`

`MIN_COLUMNS = 40` and `MIN_ROWS = 8` sit in `crates/mu-tui/src/model.rs`, with a method `Model::too_small()` that compares `Model::screen` with them. `Model::screen` becomes an `Option`, `None` before the first `view`, so it tells the time before the first frame. Before it, `too_small()` is false, so keys before the first frame act as they do today. After it, a screen of 0 columns or 0 rows is too small, like any other small screen.

Alternative: a configuration key. Refused, because the proposal fixes the size.

### D2: `view` does the change of state at the first small frame

The model shrinks once, at the start of the first `view` under the minimum. The size of the last frame tells the first small frame from the next ones. The shrink does these steps:

- It closes the modal.
- It ends arrange mode and a drag through `take_edits(true)`, and keeps what ended in `Model::ended_small`. The first frame that is big enough again says `the screen was too small` through `say_ended`, because a line said on the small screen can clear before the user sees it.
- It ends a selection under way, so a release after the screen grows back copies nothing.
- It clears `Model::waiting`, the steps of a key sequence. A quit that waits for a second press stays armed, so a second Ctrl+C still quits.

Then `view` draws the notice on row 1, cut at the right edge, and returns. While `Model::quit_arm` is set and lines wait to be sent, row 1 shows the short warning `<count> unsent; quit again drops them` instead, so the user sees it before the second press. The full warning is 54 columns or more, and its end, which says what a second quit drops, would be cut. `view` sets no cursor position. Task 1.1 reads the ratatui documentation of `Frame::set_cursor_position` and makes sure that a frame with no position hides the cursor.

This follows the close of a completion menu with no room in `view`. Alternative: act on the resize event in the update. The update gets the resize event of the terminal today and drops it. Refused, because the size of the frame is the only size that the client draws with, and the existing close of a menu with no room acts on it too.

### D3: One gate in each input path

`on_input_key` starts with the gate: while `too_small()`, a key that `Model::keymap` maps to the entry `quit` runs through `run_key_entry`. Each other key cancels a quit that waits for a second press and returns no effect. On a larger screen a key does not cancel a quit that `/quit` armed, because the user can submit other text there. Below the minimum nothing can be submitted, so the key cancels that quit too. The gate is after the handling of the late answers of the probe, so a cut reply of the probe still parses. `on_paste` and `on_mouse` return no effect while `too_small()`.

Alternative: the gate in the loop of `run.rs`. Refused, because the loop does not know the keymap, and tests of the update cannot reach a gate there.

### D4: Lines from the worlds take no gate

`Msg::Client` and the replies of calls go through the update as today. Panes keep their lines, and the next big frame shows them.

### D5: A scenario under the minimum moves to the smallest screen that keeps its outcome

A scenario whose screen is under 40 columns or under 8 rows and whose outcome is no longer true moves to 40 columns, or to 8 rows, with the same outcome. Where a wider screen does not reach the outcome by itself, the scenario adds the input that reaches it: a longer notice, a longer world id, or a nested block. If no screen at or over the minimum reaches the outcome, the scenario keeps its name and states what the client does below the minimum, because OpenSpec does not let a change drop a scenario from a requirement.

Alternative: remove the requirements of such scenarios. Refused, because each requirement still holds at or over the minimum.

### D6: The refusal of a resize with no room stays

The refusal needs a split under 21 columns or under 5 rows. A layout whose least size is wider than the screen still gets such a split at 40 columns: the solver gives its parts less than their least size. The layout `output`, `x right of main`, `y below x`, `z1 right of y` and `z2 right of z1` needs 43 columns, and at 40 columns the split of `y`, `z1` and `z2` gets 19. The scenarios of the refusal move to that layout at 40 columns, and `Layout::resize_within` keeps its error.

Alternative: remove the refusal and keep the percent from 10 to 90. Refused by the owner after the suite review found the layout above, because a resize there would save a percent that changes nothing on screen.

## Requirement map

| Requirement | Decision |
|---|---|
| The client needs a screen of 40 columns and 8 rows | D1, D2 |
| Below the minimum only quit acts | D1, D3 |
| A resize below the minimum closes a modal | D2, D4 |
| A new configuration ends an edit of the layout | D2 |
| Keys and the mouse scroll the pane | D3, D5 |
| The editor wraps a long line | D5 |
| The editor grows with its text | D3, D5 |
| The terminal cursor is at the insertion point | D5 |
| The statusline shows two lists of segments | D5 |
| The completion menu sits on the editor | D5 |
| A whole name shows its argument and description | D5 |
| A resize with no room is refused | D6 |
| Quit by command | D3 |
| The completion menu needs room above the editor | D5 |

## Reuse

- The shrink at the first small frame follows the close of a menu with no room in `view`, `crates/mu-tui/src/view.rs`.
- The end of arrange mode and of a drag uses `take_edits` and `say_ended`, `crates/mu-tui/src/config.rs`.
- The gate of keys uses `Model::keymap` and `run_key_entry`, `crates/mu-tui/src/update.rs`.
- `MIN_COLUMNS`, `MIN_ROWS` and `too_small()` sit in `crates/mu-tui/src/model.rs`.
- Tests of the view and the update follow `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs`. The test of the exit status follows `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: Below the minimum, the screen holds only the notice on row 1. Enforced: `crates/mu-tui/src/view.rs`. Test: a test in `crates/mu-tui/tests/app.rs` that draws 39x24, 80x7 and 1x1 and checks every other cell is blank.
- I2: Below the minimum, no modal is open and arrange mode is off after the first frame. Enforced: `crates/mu-tui/src/view.rs`. Test: the scenarios "The help closes" and "A small screen ends arrange mode".
- I3: Below the minimum, no input except a key of `quit` returns an effect or changes the editor. Enforced: `crates/mu-tui/src/update.rs`. Test: a property test in `crates/mu-tui/tests/update.rs` over arbitrary keys, pastes and mouse events, on screen sizes from both edges: 1 to 39 columns with 1 to 200 rows, and 40 to 200 columns with 1 to 7 rows. A second property checks that on a screen at or over 40 by 8 a typed letter reaches the editor.

## Risks / Trade-offs

- [A key between a resize and the next frame acts on the size of the last frame.] → The loop draws after each batch of events. So the window is one batch. The spec decides on the frame, and tests drive a frame after each resize.
- [A paste below the minimum is lost.] → The owner chose it in clarify.md. The guide says so.
- [A per-feature guard becomes dead code at 40 by 8.] → The proposal leaves the guards. Their old tests move or keep a size that the gate now decides.

## Not covered

- A terminal that reports a size of 0 columns or 0 rows after the first frame draws nothing, because no cell exists. The gate still holds there, and task 1.1 tests it, but no notice can show.
- A quit bound only to a key sequence cannot run below the minimum, because the gate ends every key sequence. The built-in Ctrl+C always quits there.
- The room check of the completion menu found no case at or over 40 by 8: the menu needs 3 columns, and the editor takes at most half of the rows. Its scenarios type at 80 by 24 and then shrink the screen.
- Measurement on a real phone. The row count of 8 is an estimate.

## Migration Plan

None.

## Open Questions

None.
