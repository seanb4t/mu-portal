# Proposal

## Why

The client cannot show a view over its panes. `/help` writes about 40 reply lines into the notices output. The text of the game scrolls out of view, and the help stays in the scrollback of the world. GitHub issue #231 tracks this change. Three later changes need a box over the screen that takes the keys and closes again: the help and palette view (#221), the completion menu (#229) and the hint of a key sequence (#230). This change builds that box once, with `/help` as its first user.

## What Changes

- A modal: one box that the client draws over the solved layout. It is client chrome, not a pane. The layout does not change, and each pane keeps its cells under the modal.
- One modal at a time. It has a title, a frame and lines of content. The client places it in the center of the screen, and its content gives its size within limits of the screen. If its lines do not fit, it scrolls.
- A key context for the modal. While a modal is open, each key goes to the modal context and not to the keymap of the panes. The context binds keys to entries from the table `[keys.modal]` of a client layer. A key that the context does not bind does nothing, so typed text, a paste and the entries of the panes do not act.
- Seven new entries that act on an open modal: `modal-close`, `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom`. A binding in `[keys.modal]` can also name `help` or `quit`.
- The mouse wheel scrolls the modal. Every other mouse event does nothing while a modal is open.
- `/help` and the entry `help` open the help modal. It lists the same line for each entry as now. The lines no longer go to the notices output. When the help modal is open, `help` closes it.
- A new default key: F1 runs `help`, in both contexts.
- Four new parts of the theme: `modal`, `modal-frame`, `modal-title` and `modal-backdrop`.

## Choices the owner will notice

- Default keys of the modal context: Esc runs `modal-close`. Up and Down run `modal-up` and `modal-down`, one line each. PageUp and PageDown run `modal-page-up` and `modal-page-down`, a page each. Home and End run `modal-top` and `modal-bottom`. F1 runs `help`, and Ctrl+C runs `quit`.
- Every key of the modal context comes from `[keys.modal]`, with the key names of `[keys]`. A player can rebind each one, or remove it with `"none"`. A layer that removes Esc and every other binding of `modal-close` leaves no key that closes the modal. The client allows that, as `[keys]` allows a player to remove Ctrl+C.
- A modal entry in `[keys]`, or an entry other than a modal entry, `help` and `quit` in `[keys.modal]`, makes its layer bad. A modal entry does not run as a command.
- Esc with a modal open and an alert bar showing closes the modal only. A second Esc removes the alert bar, as now.
- Typed text and a paste are dropped while a modal is open. The editor keeps the text it had before the modal opened.
- A mouse move or click while a modal is open does nothing. It does not close the modal, does not reach a pane and does not light a rule.
- The wheel moves the modal by one line for each step.
- Size: the width of the modal is its longest line, plus its frame and one column of padding on each side. Its height is its lines plus its frame. It leaves at least 2 columns on each side and 1 row above and below it. On a smaller screen it takes the largest size inside that margin.
- Scroll: when the lines do not fit, the bottom of the frame shows the rows in view as `<first>-<last>/<count>`. The modal opens at its first line. A page is the rows in view less one, and at least one line, the same as for a pane.
- Frame: a rounded border, from the box-drawing characters, as in lazygit.
- Built-in styles: `modal` is `fg = "#9da5b4"`, `modal-frame` is `fg = "#61afef"`, and `modal-title` is `fg = "#61afef"` with `bold = true`. `modal-backdrop` has no attribute, so the panes under the modal look as they do now. A player who wants the panes to dim sets `dim = true` on it. No part has a background color.
- Events of the worlds still arrive while a modal is open. The panes under it still update, and the unseen marks still show on the tabs.
- Arrange mode keeps all of its keys. Help does not open while arrange mode is on.
- Not tested by a test: how a real terminal draws the box-drawing characters of the frame. The tests read the text, the style and the place of each cell.

## Where this differs from the convention

- lazygit, Helix and Zellij draw a popup over the panes, and the panes keep their place. This change does the same. Their popups take every key, and so does this one.
- Helix binds the keys of each mode in its own table, such as `[keys.normal]`, and Zellij does the same for each mode. This change gives the modal the table `[keys.modal]`. The bindings of the panes stay in `[keys]` itself, and do not move to a table of their own.
- VS Code and some TUI programs dim or darken the screen behind a modal. lazygit, Helix and Zellij do not. The built-in theme does not dim. The part `modal-backdrop` lets a player choose to dim.
- lazygit closes its help with `q` as well as Esc. This change binds no plain letter in the modal, because the next change (#221) types a filter into the same modal.

## Not in the change

- Floating windows. A modal is not a pane, so the layout model does not change. Floating windows stay after Phase 1.
- The groups, keys, filter and palette of the help, and running an entry from it. The change `entry-view` (#221) builds them on this modal.
- A modal next to a pane, such as a menu above the editor. Issue #231 names it, but no user needs it yet. The completion change (#229) adds it, so this change ships no anchor that no test reaches.
- More than one modal at once, and a modal that opens another one.
- Click outside the modal to close it.
- A modal that holds the input of a text, such as an argument row. The change `entry-view` (#221) adds it.
- Keys of arrange mode in the configuration, and wheel bindings in the configuration. Arrange mode reads its keys from its own code, and the wheel is bound only by default. A later change moves each of them to a key context.

## Capabilities

### New Capabilities

- `client-overlay`: the modal. It covers how the client draws the modal over the layout, with its size, place, frame and scroll. It also covers the key context of the modal, its default keys, the mouse while a modal is open, and the help modal.

### Modified Capabilities

- `client-config`: the table `[keys.modal]`, its merge, and the bindings that make a layer bad.
- `client-notices`: the lines of `/help` are no longer replies.
- `client-commands`: the scenarios of `/help` look for the help modal, not for info lines.
- `client-theme`: the four new parts and their built-in styles.

## Impact

- `crates/mu-tui`: the model holds the open modal and the keymap of the modal context. `on_input_key`, the paste path and `on_mouse` give events to the modal first. `view` draws the modal last. `help` opens the modal. The registry gets the seven modal entries, and the keymap binds F1.
- `crates/mu-config`: the layer reads `[keys.modal]`, and the entry names get the seven modal entries. The theme gets the four parts.
- `crates/mu-proto`: `GetClientConfigResponse` gets the field `modal_bindings`, the bindings of the modal context.
- `crates/mu-server` and `crates/mu-cli`: the config store checks and merges `[keys.modal]`, and `mu config show` prints each modal key with its source.
- `docs/src/content/docs/guides/client.md`: a table of every default key of each context, the table `[keys.modal]`, the new parts and F1. A test compares that table with the default keymaps, so the guide and the keys stay in step.
- `docs/src/content/docs/contributing/tui-style.md`: the part "Overlays" describes the modal.
- No change to the layout model. No new dependency: ratatui already has `Clear` and `Block`.
