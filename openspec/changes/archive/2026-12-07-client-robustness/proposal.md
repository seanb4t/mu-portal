# Proposal

## Why

Three Phase 1 bugs can leave the terminal client in a state that the owner cannot see or leave during an evening of play. A task that panics leaves the client drawing on a terminal that the panic hook already restored, and a call that panics leaves its queue stuck. A warning of one world hides an error of another. A completion menu that a resize hides still takes keys. The GitHub issue #351 tracks this change. It closes #161, #227 and #254.

## What Changes

- If a task of the client panics, the client stops at once. It exits with status 1, and stderr names the call, or says that a task panicked. The panic hook of the client already restores the terminal, so the client begins no new frame and acts on no other key, event or reply. It also leaves the alternate screen only once. The server keeps each session, and a new `mu client` replays the journal.
- The alert bar keeps one notice for each world and one for no world. A newer warning or error replaces only the notice of its own world. With a world in focus, the alert bar shows the newer of the notice of that world and the notice of no world. A dismiss removes the notice that shows. An older notice that it hid then shows, so a second dismiss removes that one.
- If the frame and one row of the completion menu do not fit above the editor, the menu opens below the editor. If they fit in neither place, `complete-menu` does nothing, as it does today with no room above.
- A completion menu that a resize leaves with no room above or below the editor closes. Its keys go to the editor and the panes again.
- A key bound to `"none"` in `[keys.completion]` does nothing while the menu is open, as `"none"` does in the other tables of keys. A test covers a paste while the menu is open.

## Choices the owner will notice

- A panic in any call ends `mu client`, with the line `mu client: the <call> call panicked` on stderr after the message of the panic. `<call>` is `send`, `list`, `connect`, `disconnect`, `config`, `layout` or `timer`.
- A panic in any other task of the client also ends it, with the line `mu client: a task of the client panicked`. This includes a panic that the telemetry code catches.
- An error of one world stays in its alert bar until a dismiss on that world. Warnings of other worlds do not remove it. A warning still goes after 10 seconds.
- If a newer notice of no world hides an error of the world, the first Esc removes the newer notice, and the error shows again. A second Esc removes the error.
- The completion menu can now show under the editor. Its frame then starts on the row below the editor, or below the rule under the editor.
- A resize can close the completion menu. The text of the editor does not change.
- A key bound to `"none"` in `[keys.completion]` now does nothing. Before, it closed the menu and went to the panes.
- Untested: a real panic of a task in the built binary. A test gives the reply path a call that panics on purpose, and checks that the loop ends with the error.
- Untested: the order of the mark and the leave inside the panic hook. A test of it needs a real terminal.

## Where this differs from the convention of the field

- If a menu does not fit above the cursor, many terminal programs flip it below the cursor. This client puts the menu below the whole editor, not below the cursor row, so the menu never covers text of the editor.
- Terminals such as Ghostty, kitty and WezTerm offer two verbs: one that removes a binding and passes the key on, and one that swallows the key. In this client, `"none"` is only the second, in every table of keys.

## What is not in this change

- A recovery after a panic of a call. The client does not turn raw mode and the alternate screen on again.
- The statusline notice keeps one place for all worlds. An info notice goes after 5 seconds, so a replaced one loses little.
- The second item of #161, Alt+R on a world that a good list did not hold. It no longer happens: since `world-reload`, a good list hides each world that it does not hold, and moves the focus away from it.
- The third item of #161, the blank screen for up to 30 seconds before the first frame. It no longer happens: the first list of the worlds now runs after the first frame, and the wait before the screen opens is the wait of `connect_wait`.
- A completion menu with no frame, and a menu beside the editor.
- A minimum screen size for the client. Issue #353 tracks it. It also covers the help and the palette, which draw nothing on a screen under 6 rows or 9 columns but stay open.
- A verb such as `"unbind"` that removes a binding and passes the key on. It waits until a user asks for it.
- A recovery after a panic that the panic hook did not see, such as a panic on the thread of the event loop itself.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: a task of the client that panics ends the client with an error.
- `client-notices`: the alert bar keeps one notice for each world and one for no world.
- `client-overlay`: if the completion menu does not fit above the editor, it opens below. If a resize leaves it no room, it closes. A key of the menu bound to `"none"` does nothing.
- `client-config`: a key bound to `"none"` in `[keys.completion]` does nothing while the menu is open.

## Impact

- `crates/mu-tui/src/run.rs` and `crates/mu-tui/src/screen.rs`: `spawn_reply`, its callers, the panic hook, the leave, and the end of the event loop.
- `crates/mu-tui/src/model.rs`: the place of the alert bar and the dismiss.
- `crates/mu-tui/src/update.rs`: `complete-menu`, and the check of the menu after a resize.
- `crates/mu-tui/src/modal.rs` and `crates/mu-tui/src/view.rs`: the area of the completion menu.
- `crates/mu-tui/src/keymap.rs`: a key bound to `"none"` in the completion table.
- The guide of the client, the page `contributing/tui-style.md`, the page `decisions/client-notices.md`, and the help text of `complete-menu`.
- No change to the API or the server. The meaning of `"none"` in `[keys.completion]` changes.
