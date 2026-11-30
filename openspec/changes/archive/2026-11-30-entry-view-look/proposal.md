# Proposal

Tracked by #243.

## Why

The entry view shows each row as plain text. The name, the argument and the description have one style, so the eye cannot find the name of an entry in a long list. In the help, a group starts with only a bare heading row, and the groups run together. The detail area holds two rows, so it cuts a long description. The help gives no way to read all of it.

## What Changes

- Enter in the help opens the page of the selected entry in the same view. The page shows the name and the argument of the entry, its group, every key, and the full description, wrapped. Esc leaves the page and shows the list again, with its filter and its selection. The help still runs no entry.
- The name of an entry, the text of its argument and its description each get a part of the theme. The parts are `modal-name`, `modal-argument` and `modal-description`. They apply in both layouts and on the page. A layer sets them in `[theme]`, as it sets each other part.
- The built-in styles of the new parts, with no background color:
  - `modal-name`: `fg = "#abb2bf"`, `bold = true`
  - `modal-argument`: `fg = "#5c6370"`
  - `modal-description`: `fg = "#7f848e"`
- In the help, the heading of a group becomes a rule across the view with the name of the group in it: `── Editor ───…`. The name keeps the style of `modal-heading`, and the line is in the style of `modal-frame`. An empty row separates two groups.
- The values of the argument step show in the style of `modal-name`.
- The styles of `modal-match` and `modal-selected` still add to the style of the cell under them. So a match in a name stays blue and bold.

The choices that the owner will notice in use:

- Enter opens the page only in the help layout. In the list of commands, Enter still runs the entry.
- The page has no filter row and no detail area. Its last row is a hint with the keys of `modal-close` and ` · back`.
- On the page, the move entries and typed text do nothing. `modal-close` leaves the page. `help` closes the view. `commands` switches to the list of commands with the filter of the list.
- The page keeps the size of the view. On a screen too small for the page, the rows that do not fit do not show.
- The empty rows between groups make the help, and so the size of the view, taller by eight rows.
- With a filter, the help is one flat list with no rule and no empty row, as today.

## Not in this change

- A page in the list of commands, or a key that opens the page from there.
- A scroll of the page.
- A mouse click on a row.
- The follow-up items of #239, such as the hint of an empty argument step.

## Capabilities

### New Capabilities

### Modified Capabilities

- `entry-view`: the help heading becomes a rule, and an empty row separates the groups. The rows and the detail area use the new parts. Enter in the help opens the page of the entry.
- `client-theme`: three more parts of the entry view, `modal-name`, `modal-argument` and `modal-description`, with their built-in styles.

## Impact

- `crates/mu-tui/src/entry_view.rs`: a row for the gap between groups, the page of an entry, and the styles of the name, the argument and the description.
- `crates/mu-tui/src/view.rs`: the draw of the group rule across the width of the view, and the draw of the page.
- `crates/mu-tui/src/update.rs`: `modal-run` in the help opens the page, and `modal-close` leaves it.
- `crates/mu-config/src/theme.rs`: three more parts and their built-in values.
- Docs: the guide `guides/client.md` and the page `contributing/tui-style.md`.
- Tests: buffer tests of the look, and the client tests through the binary.
