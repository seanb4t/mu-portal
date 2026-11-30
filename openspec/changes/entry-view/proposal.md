# Proposal

## Why

The help modal lists about 40 entries as flat lines in the order of the registry. They have no groups and show no keys, and the player cannot filter the list or run an entry from it. GitHub issue #221 tracks this change. The best TUI clients set the bar: the `?` panel of lazygit, the command palette of Helix and VS Code, and the key hints of Zellij and which-key. The modal of `client-overlay` is in place, so this change fills it with an entry view: one view that shows the help and the palette.

## What Changes

- The entry view, a modal that lists the entries of the registry. It has two layouts of the same list:
  - The help layout: the entries under the heading of their group, each with its argument, its keys and its description. F1, `/help` and the entry `help` open it.
  - The palette layout: one flat list, in the order of the registry. A new entry, `commands`, opens it, and Ctrl+Shift+P runs `commands` by default.
- A filter row at the top of the view. A typed character goes to the filter. With text in the filter, each layout shows a flat list of the entries that match, ranked by the match. The matched characters have their own style.
- A selection. Up and Down move it by one row, PageUp and PageDown by a page, and Home and End to the first and the last row. The mouse wheel moves it by one row.
- In the palette layout, Enter runs the selected entry. The help layout is for reference and navigation, so Enter there does nothing. An entry that takes an argument first shows an argument step in the same view: an input row, and the values that the argument can take now, filtered by the same matcher. Enter in that step runs the entry with the selected value, or with the typed text.
- A group for each entry, held in the registry: Editor, History, Scroll, Focus, Worlds, Panes, Layouts, Modal and Client.
- The keys of each entry come from the keymaps that the client uses now, the layers of the player included. An entry can have more than one key.
- New modal entries: `modal-run` (Enter) and `modal-erase` (Backspace). `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom` move the selection of the view.
- **BREAKING** The help modal of `client-overlay` goes away: the entry view replaces it, and its requirement moves to `entry-view`. No release holds the help modal, so nothing migrates.
- The requirement of `[keys]` in `client-config` names the panes context and the table `[keys.modal]`. This closes the spec gap of #236.
- New parts of the theme for the view: `modal-heading`, `modal-key`, `modal-match`, `modal-selected` and `modal-filter`.
- A new dependency: `nucleo-matcher`, the matcher of Helix. Its license, MPL-2.0, goes into the license list of `deny.toml`.

## Choices the owner will notice

- Keys that open the view: F1 runs `help` and Ctrl+Shift+P runs `commands`, in the panes and in a modal. `help` with the help layout open closes the view, and `commands` with the palette layout open closes it. `help` with the palette open switches to the help layout, and `commands` with the help open switches to the palette. A switch keeps the filter.
- A terminal without the kitty keyboard protocol sends Ctrl+Shift+P as Ctrl+P, so the key runs `focus-prev`. Ctrl+Shift+Z already has the same limit. The guide says so.
- Default keys of the modal context, added: Enter runs `modal-run`, Backspace runs `modal-erase`, and Ctrl+Shift+P runs `commands`. Up, Down, PageUp, PageDown, Home and End move the selection, not the scroll.
- Typed characters: each printable character with no modifier, or with only Shift, goes to the filter. A paste adds its first line to the filter. A carriage return ends a line too, and a tab or a control character does not reach the filter. A key that `[keys.modal]` binds runs its entry and does not go to the filter. So a player who binds `q` cannot type `q` in the filter.
- Backspace removes the last character of the filter. With an empty filter it does nothing. The filter has no cursor to move.
- Matching: the matcher reads the name of the entry and its description. Case does not matter unless the filter holds an uppercase letter, as in Helix. The rows come in four tiers: a name that holds the filter, with the prefixes first, then a fuzzy match of a name, then a description that holds the filter, then a fuzzy match of a description. Inside a tier, rows with the same score keep the order of the registry.
- The help lists every entry, the modal entries included, so a player can read the keys of the view. Enter in the help layout does nothing, and Ctrl+Shift+P switches to the palette with the same filter. The palette leaves out the modal entries, because they are the keys of the view. Enter in the palette runs the selected entry: the view closes, then the entry runs as a key runs it. An editing entry, such as `undo`, acts on the editor. An entry that opens a modal, such as `help`, replaces the view.
- When the palette opens with an empty filter, `send` is selected, because it is the first entry. So Ctrl+Shift+P and then Enter sends the text of the editor, as Enter with no view does. F1 and then Enter does nothing.
- The argument step: its title is the name of the entry. Its list holds the values of the argument now: the worlds, the block ids or the layout names. A text argument has no list. With an empty input, no value is selected until Down or another move key selects one. Typed text selects the first value that matches. Enter runs the entry with the selected value. With no value selected, Enter runs it with the typed text. Enter with an empty input runs an entry whose argument is optional with no argument, and does nothing for one whose argument is required. Esc leaves the step and returns to the list with its filter and its selection. With no value selected, Down and Home select the first value, and Up and End the last. In the step, F1 drops the step and switches to the help, and Ctrl+Shift+P closes the view.
- Esc in the list closes the view.
- Size: when the view opens, it takes the size of the full help layout, inside the margin of the modal. It keeps that size while the filter changes. A resize computes it again.
- A row of the palette layout has no keys column: the name and the argument, then the description. The detail area at the bottom of the view shows the keys of the selected entry, or `no key`, and its full description, wrapped to two rows, under a rule. Both layouts have it.
- A row of the help layout: the name and the argument, then the keys, then the description. The keys line up in one column, and the descriptions in a second one. A row wider than the view is cut at the right padding. No row wraps.
- Keys show in the names of the configuration, such as `ctrl+n` and `alt+enter`, joined by `, `. An entry with no key shows none.
- The filter row shows `> ` and the filter. With an empty filter it shows `type to filter` in the style of `modal-filter`. The cursor of the terminal shows at the end of the filter. Nothing blinks but the cursor.
- With no match, the list shows the one row `no match`, and Enter does nothing.
- Built-in styles: `modal-heading` is `fg = "#c678dd"` with `bold = true`. `modal-key` is `fg = "#e5c07b"`. `modal-match` is `fg = "#61afef"` with `bold = true`. `modal-selected` is `reverse = true`. `modal-filter` is `fg = "#5c6370"`. No part has a background color.
- A layer that binds Ctrl+Shift+P to `"none"` in `[keys]` leaves no default key for the palette. `/commands` still opens it.
- Not tested by a test: how the ranking feels on long filters. The tests pin the order of a few filters, and the matcher owns the score.

## Where this differs from the convention

- VS Code opens its palette with Ctrl+Shift+P and with F1. Here F1 opens the help layout of the same view, and only Ctrl+Shift+P opens the palette layout.
- lazygit closes its keybindings panel with `q`. This view binds no plain letter, because a typed letter goes to the filter.
- Helix lists the recent commands of its palette first. This view keeps the order of the registry until the filter holds text. A recent list is not in the change.
- Helix and VS Code show the keys of a command to the right of its name, aligned right. This view puts the keys in a column of their own, left aligned, so a cut row still shows them.

## Not in the change

- Completion in the editor (#229). It reuses the matcher and the argument values of this change.
- Key sequences and the leader key (#230). The keys of an entry are a list of chords, so a sequence can show later with no change to the view.
- The entries of Lua scripts (#228).
- A list of recent entries in the palette.
- A click on a row, and a click outside the view. Every mouse event but the wheel still does nothing in a modal.
- A cursor that moves inside the filter, and editing keys such as Ctrl+U or Ctrl+W in the filter.
- A row that wraps a long description.
- The keys of arrange mode. Arrange mode reads them from its own code, so the view does not list them.
- The small findings of #236. Only its spec gap is in this change.

## Capabilities

### New Capabilities

- `entry-view`: the help and palette view. It covers the two layouts, the groups and the keys of an entry. It also covers the filter, the selection, the argument step and how the view runs an entry.

### Modified Capabilities

- `client-overlay`: the modal context takes typed characters and a paste into the input of the view. The default keys add Enter, Backspace and Ctrl+Shift+P, and the move keys move the selection. The requirement "Help opens the help modal" moves to `entry-view`.
- `client-config`: the `[keys]` requirement names the panes context and the table `[keys.modal]`. `[keys.modal]` can also bind `commands`.
- `client-commands`: each entry has a group. The view is a front end that runs an entry, an editing entry included.
- `client-theme`: the five new parts and their built-in styles.

## Impact

- `crates/mu-tui`: the registry gets the group of each entry and the entry `commands`. The modal gets the view state: the layout, the filter, the rows, the selection and the argument step. The view draws the filter row, the headings and the columns. `update` routes typed characters and a paste to an open view, and runs the selected entry.
- `crates/mu-config`: the entry names get `commands`, `modal-run` and `modal-erase`. The theme gets the five parts.
- `crates/mu-server` and `crates/mu-cli`: no new field. `commands` binds in `[keys]` and in `[keys.modal]` through the checks that exist.
- `Cargo.toml` and `deny.toml`: `nucleo-matcher` in `[workspace.dependencies]`, and MPL-2.0 in the license list.
- `docs/src/content/docs/guides/client.md`: the help and palette view, the new default keys in the tables of each context, the new parts, and the limit of Ctrl+Shift+P.
- `docs/src/content/docs/contributing/tui-style.md`: the part "Overlays" describes the entry view.
