# Proposal

## Why

The GitHub issue #422 tracks this change, and the change closes it. The owner found the problem in the Phase 1 acceptance night (#340). Today one Ctrl+C quits the client at once, unless texts still wait for the server. A Ctrl+C by mistake, for example a copy habit from another program, ends the client in the middle of a scene.

## What Changes

- A key of the entry `quit` quits the client only on its second press within 2 seconds. The first press arms the quit and shows a hint in the alert bar, for example `press ctrl+c again to quit`. The hint goes after 2 seconds, and then the next press arms the quit again.
- Any other key between the two presses cancels the quit and removes the hint. This is the rule of the warning about texts not sent, which now holds for every quit by a key. It also holds in arrange mode.
- If texts wait for the server, the first press also shows their count, as now: `3 lines not sent yet; press ctrl+c again to quit and drop them`.
- Ctrl+D becomes a second default key of `quit`, in the panes, in a modal, in the completion menu and in arrange mode. Two presses of Ctrl+D quit, whatever the editor holds.
- The screen that is too small uses the same two presses. Its row shows the hint while the quit is armed.
- `/quit` stays immediate. If no text waits, it quits at once. If texts wait, it keeps its own arm, as now.
- The four default key tables of the client guide get the row of Ctrl+D.

## Not in this change

- No configuration field for the time between the two presses. The time is fixed at 2 seconds.
- No new behavior for a quit while the client catches up the journal (#416). That change reuses the state of the two presses.
- No change to `mu server`, which still stops on one Ctrl+C.
- No change to the description of the entry `quit`. It still says that a second quit drops the lines not sent yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: "Ctrl+C quits the client only" needs two presses of a key of `quit` within 2 seconds, with the hint, and Ctrl+D quits too. The scenarios of "The client restores the terminal" and "The client turns on the kitty keyboard protocol" press Ctrl+C two times.
- `client-commands`: "Quit by command" no longer does what Ctrl+C does. If no text waits, `/quit` quits at once.
- `client-notices`: a new requirement says that the hint of a quit is no notice, and that Esc on it ends only the quit.
- `client-layout`: the row of a screen under the minimum shows the hint of an armed quit, and its scenarios press twice.
- `client-overlay`: the default keys of the modal context and of the completion context bind Ctrl+D to `quit`, and the scenarios press twice.
- `layout-editing`: the default keys of arrange mode bind Ctrl+D to `quit`, and the scenario presses twice.
- `key-sequences`: after a Ctrl+C ends a sequence, two more presses quit. Ctrl+D ends a sequence wait as Ctrl+C does.
- `entry-view`: the detail area of `quit` shows its two keys.
- `client-config`: the tables of the part "Default keys" of the client guide hold the rows of Ctrl+C and Ctrl+D.

## Choices the owner will notice

- The time is 2000 milliseconds of the clock of the client. A second press at 1999 milliseconds quits. A press at 2000 milliseconds or later arms the quit again.
- Any key of `quit` can be the second press: Ctrl+C then Ctrl+D quits. The hint names the key or the key sequence of the first press, such as `ctrl+c` or `leader q`.
- The hint shows in the alert bar as a warning, but it is no notice. It covers the alert bar only while the quit is armed, so at most 2 seconds. It replaces no notice: an error under it shows again when the hint goes. It adds no line to the notices output, because it is about one moment.
- Esc on the hint ends the quit and removes only the hint.
- A key sequence bound to `quit` needs two presses of the whole sequence. Its leader key does not cancel the quit.
- On a screen under the minimum, the row shows `press ctrl+c again to quit`. If texts wait, it shows `1 unsent; ctrl+c again quits`. Both fit in 30 columns.
- The entry `quit` that the list of commands or the help runs, with Enter on its row, acts as `/quit`: a deliberate choice that needs no second press.
- A wheel step that a layer binds to `quit` needs two steps, as a key does.
- Ctrl+D replaces the default of the editor, which deletes the character after the cursor. In arrange mode, Ctrl+D no longer picks the fourth block as `d` does.
- The key `quit` in arrange mode and in a modal arms the quit as in the panes. The first press closes a modal, so the hint shows, as the warning does today.
- Untested: the real time between two presses in a terminal. The tests set the clock of the client.

## Where this differs from the convention of the field

- In a shell, one Ctrl+D on an empty line quits. Here Ctrl+D always needs two presses.
- Most MUD clients, such as TinyFugue, quit on a command and take Ctrl+C as an interrupt of the program. Here two presses of a key quit, as in Claude Code.

## Impact

- `crates/mu-tui`: the state of the quit, the key dispatch, the default keymaps and the row of a small screen.
- `crates/mu-cli/tests/client.rs`: the tests on the built binary press the key twice.
- `docs/src/content/docs/guides/client.md`: the tables of default keys, and the passages on the small screen, the time of a warning, the list of commands, the keys of the view and the end of a sequence wait.
- `docs/src/content/docs/guides/first-run.md`: the row of Ctrl+C in its key table says that a quit needs two presses.
