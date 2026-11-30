# Design

## Context

See proposal.md for the reasons. The entry view lives in `crates/mu-tui/src/entry_view.rs`. It holds the rows of the list, the filter, the selection and an optional argument step (`ArgStep`). `EntryView::line` turns a row into a ratatui `Line` with no knowledge of the width. `draw_modal` in `crates/mu-tui/src/view.rs` draws the frame, the filter row, the list, the detail area and the selection. Unmatched characters of a row are raw spans, so they take the `modal` style of the paragraph. The theme parts are the `Part` enum of `crates/mu-config/src/theme.rs`, with a built-in style for each.

## Goals / Non-Goals

**Goals:**
- The page is one more state of the view, beside the argument step, so the same keys, size and close behavior apply.
- Each new style is a theme part, so a layer can change it and `mu config show` lists it.

**Non-Goals:**
- No scroll of the page, and no page in the palette layout.
- No change to the ranking, the filter or the argument step.

## Decisions

### D1: The page is a state of `EntryView`, as the argument step is
`EntryView` gets `page: Option<EntryId>`. In the help layout, `run()` returns a new `Run::Page(id)` for the selected entry, and `modal_run` in `crates/mu-tui/src/update.rs` calls `open_page(id)`. `leave_step()` becomes `leave()`: it leaves the page or the step, and returns whether it left one. `title()` gives the name of the entry on the page. With no entry selected, as with `no match`, `run()` returns `Run::Nothing`. `type_text`, `erase` and `move_selection` return early on the page, so typed text, a paste, Backspace, the moves and the wheel change nothing. `set_layout` clears the page, so `commands` switches to the palette with the filter of the list. `help` closes the view through the existing path for the help layout.

Alternative: a separate modal kind for the page. Rejected: it needs its own size, keys and close path. The spec wants the list back with its filter and selection.

### D2: An empty row is a `Row::Gap`
`help_rows()` pushes `Row::Gap` before each heading but the first. `Row::selectable` stays true only for `Entry` and `Value`, so the moves skip the gap as they skip a heading. `full_size` counts the rows, so the size of the view grows by the gaps with no other change. `Modal::fit` shows a heading with the first entry of its group. That rule still holds, because the row above that entry is still the heading.

### D3: `line` takes the width, and builds the rule of a heading
`EntryView::line(row, styles, width)` gets the width of the list. A heading becomes `── ` and the name and a space, then `─` up to `width`, measured with `unicode-width`. The count of `─` is `width.saturating_sub(prefix)`, so a list narrower than the prefix gets the prefix alone, cut at the padding as any row. `texts()` and `full_size` pass 0, so they read the prefix. The view module passes `list.width`. One helper `rule(width, label, styles)` builds the heading rule and the plain rule of `draw_detail`, which passes no label. The rule stays a pure function, so a unit test can check it with no terminal.

Alternative: draw the rule in `draw_modal`. Rejected: the draw then reads the row kinds, and the test of the look needs a full frame.

### D4: Each part of a row has a base style, and the match adds to it
`Styles` gets `name`, `argument`, `description` and `frame`. `marked(text, start, matched, base, matched_style)` gives each span `base`, and a matched span `base.patch(matched_style)`. The name and the values take `styles.name`, the argument `styles.argument`, the description `styles.description`, also in `detail()`. The selected row still gets `modal-selected` on top, in `draw_modal`. `Part` in `crates/mu-config/src/theme.rs` gets `ModalName`, `ModalArgument` and `ModalDescription`. Their names are `modal-name`, `modal-argument` and `modal-description`, with the built-in values of the spec.

### D5: The page draws as lines from `EntryView::page`
`EntryView::page(styles) -> (Vec<Line>, Line)` gives the rows of the page and its hint. The rows: the name and the argument, `group` and the heading of the group, `keys` and the keys or `no key`, an empty row, then the description. The name takes `styles.name`, the argument `styles.argument`, the keys `styles.key` and the description `styles.description`, as in a row. The labels take `styles.filter`, and `pad` brings each label to the width of the longer label plus `GAP`. One helper `keys_text(id)` gives the keys of an entry or `no key`, for `detail()`, `page()` and the hint. The hint is `keys_text` of `modal-close`, then ` · back`. With Esc unbound in a layer, the hint shows `no key · back`. `draw_modal` draws the rows in the inner area with `Paragraph` and `Wrap { trim: true }`, as `draw_detail` draws the description. It draws the hint in the last inner row. It sets no cursor on the page, because there is no filter row.

### D6: The docs follow the look
The guide `docs/src/content/docs/guides/client.md` gets the page, the rule of a heading and the three theme parts. The page `docs/src/content/docs/contributing/tui-style.md` gets the rule and the column styles in its part on overlays.

## Risks / Trade-offs

- [A narrow view shows less of the name of a group] → The name comes first in the rule. A row wider than the view is cut as any row.
- [The eight gap rows make the help and the view taller] → The size stays inside the margin of the modal, as today. The list scrolls.
- [A name in `#abb2bf` bold under `modal-selected` reverse can look heavy] → The selection is a theme part, and a layer can change it.

## Requirement map

| Requirement | Decision |
|---|---|
| Help opens the entry view in the help layout | D3 |
| The view has a selection | D2 |
| Enter runs the selected entry | D1 |
| The view keeps its size while the filter changes | D1, D2 |
| A heading is a rule across the list | D2, D3 |
| The parts of a row have their styles | D4 |
| The page of an entry shows its full help | D1, D5 |
| The labels and the hint of the page | D5 |
| The page leaves to the list | D1 |
| Help and commands on the page | D1 |
| The entry view parts have a style | D4 |
| The built-in styles of the row parts | D4 |

## Reuse

- The page follows the argument step in `crates/mu-tui/src/entry_view.rs`: a state of the view that `modal-close` leaves, with the list kept.
- The wrapped description of the page follows `draw_detail` in `crates/mu-tui/src/view.rs`.
- The new parts follow the five entry view parts in `crates/mu-config/src/theme.rs`.
- The tests follow `crates/mu-tui/tests/app.rs` (buffer tests of the look), `crates/mu-tui/tests/update.rs` (the state of the view), `crates/mu-config/tests/theme.rs` (built-in values), `crates/mu-cli/tests/client.rs` and `crates/mu-cli/tests/config_store.rs` (through the binary).
- The docs: `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/contributing/tui-style.md`.

## Invariants

- I1: On the page, no key and no paste runs an entry or changes the filter, the selection or the list. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: `keys_do_nothing_on_the_page` in `crates/mu-tui/tests/update.rs`.
- I2: Only a row of an entry or a value can be selected. A heading, a gap and `no match` cannot. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: a walk of every move over the help in `crates/mu-tui/tests/update.rs`, which asserts the selected row is an entry each time.
- I3: The frame of the view keeps its size while the page opens and closes. Enforced: `crates/mu-tui/src/modal.rs`. Test: `the_page_does_not_shrink_the_view` in `crates/mu-tui/tests/app.rs`.
- I4: Each part of the theme has a name and a built-in style. Enforced: `crates/mu-config/src/theme.rs`. Test: `the_built_in_values` in `crates/mu-config/tests/theme.rs`.
- I5: The rule of a heading is exactly the width of the list, or its prefix when the list is narrower. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: the property test `the_rule_fills_the_list` in `crates/mu-tui/tests/app.rs`, for each width from 0 to 300, with no panic.

## Not covered

- A page taller than the box: the rows that do not fit do not show, because the page has no scroll. Only a very small screen hits it.
- A list of keys wider than the page: it wraps with the rest of the row, with no column for the second line.
- A mouse click on a row or on the page: the view has no click target today.
