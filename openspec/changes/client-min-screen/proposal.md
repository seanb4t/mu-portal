# Proposal

## Why

`mu client` draws on any screen, down to 1 row or 1 column. Each feature then needs its own rule for a screen with no room, and some features draw nothing while they still take keys. For example, on a screen under 6 rows or 9 columns the help and the palette draw nothing but stay open and take every key. A minimum screen size replaces these cases with one rule. GitHub issue #353 tracks the change. It is a follow-up of the change `client-robustness` (#351).

## What Changes

- `mu client` gets a minimum screen size of 40 columns and 8 rows. A phone held upright shows about 49 columns. A phone held sideways with the keyboard open shows about 6 to 9 rows, so 8 rows keeps most of those screens.
- Below the minimum, the client keeps running. It draws only a notice of the size that it needs, and hides the terminal cursor.
- When the screen goes below the minimum, any open modal closes, and arrange mode and a drag of a border end with no save. The client shows a line that says what ended the edit.
- Below the minimum, every key, paste and mouse event does nothing, except a single key that runs the entry `quit`. Another key still cancels a quit that waits for its second press, also a quit that `/quit` armed. A key sequence that waits for its next key ends.
- Below the minimum, while a quit waits for its second press and lines wait to be sent, the first row shows a short warning, `<count> unsent; quit again drops them`, in place of the size notice. So the user sees that a second quit drops the lines not sent yet.
- Below the minimum, the editor keeps its text, and world output keeps arriving. When the screen is big enough again, the client draws as before, with no modal open.
- Some scenarios use a screen under 40 by 8, and their outcome is no longer true. Each moves to a screen at or over the minimum that reaches the same outcome. If no such screen reaches it, the scenario keeps its name and states what the client does below the minimum.

Not in this change:

- No configuration key for the minimum. The size is fixed.
- No removal of the per-feature size guards in the code. Some stay reachable at 40 by 8 with a player layout. A later change can remove a guard that is dead.
- No change to the smallest size of a pane, 2 rows and 10 columns.

Choices that the owner will notice in use:

- The limit: 40 columns and 8 rows. A screen of 40 by 8 draws normally.
- The notice: one line that names the size that the client needs. On a screen too small for the line, it is cut.
- Refusals below the minimum: every key except the keys of `quit`, every paste, every mouse event. A paste is lost, not kept for later.
- Arrange mode ends below the minimum. It does not pause.
- Untested: no hand test on a phone. The row count of a phone held sideways is an estimate, not a measurement.

Differences from the convention of the field: TinyFugue and most terminal programs draw what fits on any screen and have no minimum. Some full-screen programs, such as `htop` and `tmux`, refuse to draw below a size and show a short message, as this change does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-layout`: three new requirements. The client needs a screen of 40 by 8, only quit acts below it, and a resize below it closes a modal.
- `layout-editing`: if the screen goes below the minimum, arrange mode and a drag end, and the line that says so shows when the screen is big enough again. The scenarios of "A resize with no room is refused" move to 40 columns, with a layout that needs more than 40 columns.
- `terminal-client`: the scenarios "A pane of one row" and "A pane of no rows" state what the client does below the minimum.
- `input-editor`: the scenarios of 1 and 3 rows state what the client does below the minimum, and a scenario of 8 rows comes in. The scenarios of 20 columns move to 40 columns.
- `client-statusline`: the scenario "A narrow terminal" moves from 12 columns to 40 columns.
- `client-overlay`: the scenario "A narrow screen" moves from 10 columns to 40 columns, with a long world id. The two scenarios of the completion menu with no room type at 80 by 24 before the screen gets small, because no key acts below the minimum.
- `command-completion`: the scenario "The hint stops at the edge" moves from 30 columns to 40 columns.
- `client-commands`: on a screen under the minimum, another key cancels a quit that `/quit` armed.

## Impact

- `crates/mu-tui`: the view draws only the notice below the minimum, and the update drops every input except `quit` there. If a resize goes below the minimum, the modal, arrange mode and a key sequence end.
- Tests in `crates/mu-tui/tests` that use a screen under 40 by 8 move to the new sizes.
- The client guide in `docs/src/content/docs/guides/` names the minimum.
- No change to the server, the API or the configuration.
