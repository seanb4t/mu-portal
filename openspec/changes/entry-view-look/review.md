---
verdict: changes-requested
phase: plan
reviewed_at: 2026-11-30T17:30:00+00:00
head: 5f96a4d85c541c2ec9d4050b31bfd4deb5c256c1
round: 1
next_id: 15
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| a followup for 'enter' on a help row to show the full text/description/help | goal | Enter runs the selected entry; The page of an entry shows its full help; The labels and the hint of the page; The page leaves to the list; Help and commands on the page; The view keeps its size while the filter changes |
| in the commands window we need to style the columns a bit differently (this can be the same in help) | goal | The parts of a row have their styles; The entry view parts have a style; The built-in styles of the row parts |
| the help sections should have --- separators as well as the section names | goal | A heading is a rule across the list; Help opens the entry view in the help layout; The view has a selection |
| Enter in the help opens the page of the selected entry in the same view. The page shows the name and the argument of the entry, its group, every key, and the full description, wrapped. Esc leaves the page and shows the list again, with its filter and its selection. The help still runs no entry. | what-changes | Enter runs the selected entry; The page of an entry shows its full help; The page leaves to the list |
| The name of an entry, the text of its argument and its description each get a part of the theme. The parts are `modal-name`, `modal-argument` and `modal-description`. They apply in both layouts and on the page. A layer sets them in `[theme]`, as it sets each other part. | what-changes | The parts of a row have their styles; The entry view parts have a style; The page of an entry shows its full help |
| The built-in styles of the new parts, with no background color: `modal-name` fg #abb2bf bold, `modal-argument` fg #5c6370, `modal-description` fg #7f848e | what-changes | The built-in styles of the row parts; The entry view parts have a style |
| In the help, the heading of a group becomes a rule across the view with the name of the group in it: `── Editor ───…`. The name keeps the style of `modal-heading`, and the line is in the style of `modal-frame`. An empty row separates two groups. | what-changes | A heading is a rule across the list; Help opens the entry view in the help layout; The view has a selection |
| The values of the argument step show in the style of `modal-name`. | what-changes | The parts of a row have their styles |
| The styles of `modal-match` and `modal-selected` still add to the style of the cell under them. So a match in a name stays blue and bold. | what-changes | The built-in styles of the row parts |
| Enter opens the page only in the help layout. In the list of commands, Enter still runs the entry. | what-changes | Enter runs the selected entry |
| The page has no filter row and no detail area. Its last row is a hint with the keys of `modal-close` and ` · back`. | what-changes | The page of an entry shows its full help; The labels and the hint of the page |
| On the page, the move entries and typed text do nothing. `modal-close` leaves the page. `help` closes the view. `commands` switches to the list of commands with the filter of the list. | what-changes | The page leaves to the list; Help and commands on the page |
| The page keeps the size of the view. On a screen too small for the page, the rows that do not fit do not show. | what-changes | The view keeps its size while the filter changes |
| The empty rows between groups make the help, and so the size of the view, taller by eight rows. | what-changes | The view keeps its size while the filter changes; A heading is a rule across the list |
| With a filter, the help is one flat list with no rule and no empty row, as today. | what-changes | A heading is a rule across the list |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The scenario presses Down in the palette, which selects send-lines, and then asks that no cell of send-lines is reverse. D4 keeps modal-selected (reverse) on the selected row, so the THEN cannot hold. | specs/entry-view/spec.md > Scenario: The columns of the palette have their styles — "the user presses Ctrl+Shift+P and Down" | Drop `and Down` from the WHEN, so `send` stays selected and `send-lines` is the unselected second row, as the existing selection scenario of client-theme reads it. |  |  | unmet-requirement |
| R-2 | plan-approach,plan-edges | blocker | in-change | pap-2: The map gives the page requirements to D5, but D5 styles only the labels. No decision gives the name, argument, keys and description on the page their row styles, or the hint keys `modal-key`; the keys column holds plain strings.; ped-6: The spec says the parts of the page keep their row styles. D5 names only the style of the labels. No task says that the name, the argument, the keys and the description on the page take styles.name, styles.argument, styles.key and styles.description, and no test checks a color on the page. | specs/entry-view/spec.md > Requirement: The page of an entry shows its full help — "The parts SHALL have the styles that they have in a row." | pap-2: Add one sentence to D5: the name takes `styles.name`, the argument `styles.argument`, the keys `styles.key`, the description `styles.description`, and the keys of the hint `styles.key`.; ped-6: In D5 and task 4.2, say that the spans of the page use styles.name, styles.argument, styles.key and styles.description. In `the_page_of_an_entry_with_keys`, assert that the cells of `quit` on the first row have xterm(0xab,0xb2,0xbf) and BOLD, `ctrl+c` has xterm(0xe5,0xc0,0x7b), and the description has xterm(0x7f,0x84,0x8e). |  | severity? should-fix 0.70 | unmet-requirement |
| R-3 | plan-edges | blocker | in-change | After Ctrl+Shift+P and Down, `send-lines` is the selected row, and draw_modal puts modal-selected (reverse by default) on each of its cells. The THEN 'none of them has the attribute reverse' cannot hold, so the test of task 3.2 cannot pass unless the selection breaks. | specs/entry-view/spec.md > Scenario: The columns of the palette have their styles — "the cells of `send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`" | Drop `and Down` from the WHEN, so the selection stays on `send` and `send-lines` is unselected. Or keep Down and assert the unselected row of `send`. Then `the_columns_of_the_palette_have_their_styles` in crates/mu-tui/tests/app.rs asserts xterm(0xab,0xb2,0xbf), BOLD and no REVERSED on the unselected row. |  | severity? should-fix 0.64 | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | I5 has no test at a list narrower than the rule's prefix. A screen of 9 to 18 columns draws a list 1 to 10 cells wide, below `── Layouts ` (11 cells). A `width - used` count of the `─` cells underflows and panics there. The two widths of task 3.1 are unnamed, and the existing draw property starts at 20 columns. full_size and texts() also call line with no width, and D3 does not say which width they pass. | design.md > D3: `line` takes the width, and builds the rule of a heading — "A heading becomes `── ` and the name, then a space and `─` up to `width`, measured with `unicode-width`." | In task 3.1, name the two widths: 120 columns, where the rule fills the list, and 12 columns (help_on(&mut app, 12, 24), a list 4 cells wide). At 12 columns, assert no panic and that no heading line is wider than the list. In D3, say that the count of `─` is width.saturating_sub(prefix), and name the width that full_size and texts() pass. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | At 60 columns, the list is 52 cells wide. The detail `no key · put a line into the plan: its number, then a sentence` (62 characters) wraps into two rows, so the whole text fits in the detail area. The description of layout-insert is not longer than the detail area at that width. On the page it also takes two rows, so the test passes even if the page cuts the description at two rows, as the detail does. | specs/entry-view/spec.md > Scenario: A description longer than the detail area — "the client runs on a screen of 60 columns and 40 rows, and the view is open in the help layout" | Use a width where the detail cuts the description, such as 30 columns (a list 22 cells wide, four wrapped rows). In `a_description_longer_than_the_detail_area` in crates/mu-tui/tests/app.rs, first assert that detail_of does not hold `sentence` before Enter. Then assert that the page holds each word. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | I1 covers a paste and every move. The planned test keys_do_nothing_on_the_page follows the scenario only: Down, Enter, Backspace and `x`. A paste reaches the view through on_paste, and the wheel through modal_keymap.wheel. These are separate routes, and no planned test sends either one, or PageDown, End or Home, on the page. | design.md > Invariants — "I1: On the page, no key and no paste runs an entry or changes the filter, the selection or the list." | In `keys_do_nothing_on_the_page` in crates/mu-tui/tests/update.rs, also send paste(&mut model, "x"), a mouse ScrollDown, PageDown, End and Home on the page. Assert that the title is `connect`, and that after Esc the filter is `conn` and the selected text starts with `connect `. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The labels have different widths: `group` is 5 cells and `keys` is 4. That difference is the edge of the 'one column' rule. No planned test checks that the values start in one column, or that the labels have the modal-filter color. The only check is the snapshot `the_look_of_the_page`, and it is text that the owner accepts. | specs/entry-view/spec.md > Requirement: The labels and the hint of the page — "The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column." | In `the_page_of_an_entry_with_keys` in crates/mu-tui/tests/app.rs, assert that the column of `Client` in the `group` row equals the column of `ctrl+c` in the `keys` row. Also assert that the cells of `group` and `keys` have xterm(0x5c, 0x63, 0x70). |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | The built-in modal-argument color is #5c6370, the same as modal-filter. So `the_columns_of_the_help_have_their_styles` passes even if the argument takes styles.filter. The only planned test that sets a part through a layer sets modal-description. | specs/client-theme/spec.md > Requirement: The built-in styles of the row parts — "`modal-argument`: `fg = "#5c6370"`" | Add a test in crates/mu-tui/tests/app.rs that gives modal-argument a color that no other entry view part has (for example green, through the theme of the model), opens the help, and asserts that the cells of `[world]` in the row of `connect` have that color. |  |  | false-test |
| R-9 | plan-fit | should-fix | in-change | D5 builds the keys-or-`no key` text of the page again, though detail() already holds that rule. The two can drift apart. | design.md > D5: The page draws as lines from `EntryView::page` — "`keys` and the keys or `no key`, an empty row, then the description" | Pull the keys-or-`no key` lookup of detail() into one helper on EntryView. Call it from detail() and from page(). |  |  | drift |
| R-10 | plan-fit | should-fix | in-change | D3 draws a heading rule of `─` to the width of the list. draw_detail in view.rs already draws a plain `─` rule, and the design names no shared rule builder. | design.md > D3: `line` takes the width, and builds the rule of a heading — "then a space and `─` up to `width`, measured with `unicode-width`" | Add one rule helper that takes a width, a style and an optional label. Call it from the heading line and from draw_detail, or name in D3 why the two stay apart. |  | severity? suggestion 0.62 | drift |
| R-11 | plan-edges | suggestion | in-change | A layer can unbind a modal key with "none". With esc unbound, modal-close has no key, so the hint is a bare ` · back`, and the page has no key that leaves to the list. The spec does not say what the hint shows then, and `Not covered` does not list it. | specs/entry-view/spec.md > Requirement: The labels and the hint of the page — "The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, then ` · back`." | List this case in `Not covered` of design.md, or say in D5 that the hint shows `no key · back` as the detail does. Then add a test in crates/mu-tui/tests/app.rs that unbinds esc in the modal keymap. |  | severity? should-fix 0.73 |  |
| R-12 | plan-edges | suggestion | in-change | I5 is a size bound over an unbounded width, and two fixed widths sample it. The repository already uses proptest for the bounds of the modal. | design.md > Invariants — "I5: The rule of a heading is exactly the width of the list." | Add a proptest in crates/mu-tui/tests/app.rs, on the model of `the_frame_stays_inside_the_margin`. For width in 0..=300, each Row::Heading line of EntryView::line(row, styles, width) must not panic, and its width must equal max(width, prefix). |  |  |  |
| R-13 | plan-edges | suggestion | in-change | With a filter that matches nothing, the help selects no row. Enter then has no entry to open a page for. No scenario covers this input, and `Not covered` does not list it. | design.md > D1: The page is a state of `EntryView`, as the argument step is — "In the help layout, `run()` returns a new `Run::Page(id)` for the selected entry" | Add `enter_on_no_match_in_the_help` to crates/mu-tui/tests/update.rs: open the help, type `zzzz`, press Enter. Assert no effects, the title `Help`, and the row `no match`. |  | severity? should-fix 0.64 |  |
| R-14 | plan-fit | suggestion | in-change | D5 sets the page label column as the longer label plus the gap. entry_view.rs already has pad and GAP for columns, and the design does not name them. | design.md > D5: The page draws as lines from `EntryView::page` — "their values start at the width of the longer label plus the gap" | Name pad and GAP in D5 as the way to align the labels. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5f96a4d85c541c2ec9d4050b31bfd4deb5c256c1 | df0cc9173411df29b581fea3eca4d605f5c60b0286958f6c2512bcc7250a66b2 | d244647687ff | changes-requested | 14 | 0 | 0 | 0 |  |

## Judge

judge: 28 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The cited paths, test names, doc headings, keymap defaults, group headings and built-in theme values hold at head.
- plan-approach: D1 holds against update.rs: `open_view` closes the view on `help` in the help layout and calls `set_layout` on `commands`, so a `set_layout` that clears the page gives the spec's behaviour.
- plan-approach: The scenario `A description longer than the detail area` uses `layout-insert` at 60 columns. Its detail line is about 63 characters and fits the two detail rows of a 52-column list, so the input is not longer than the detail area. The THEN still holds.
- plan-edges: I1: On the page, no key and no paste changes the filter, the selection or the list \| enforced at EntryView::type_text, erase and move_selection (crates/mu-tui/src/entry_view.rs, D1) \| boundary test keys_do_nothing_on_the_page (Down, Enter, Backspace and x only; see ped-4)
- plan-edges: I2: Only an Entry or a Value row is selected \| enforced at Row::selectable (crates/mu-tui/src/entry_view.rs:62) \| boundary test: the existing proptest the_selection_stays_on_an_entry_in_view (crates/mu-tui/tests/update.rs:2874) already walks every move over the help and asserts Row::Entry, so it covers Row::Gap once help_rows pushes it
- plan-edges: I3: The frame keeps its size across the page \| enforced at Modal::new, which reads full_size once (crates/mu-tui/src/modal.rs:55) \| boundary test the_page_does_not_shrink_the_view (task 4.2)
- plan-edges: I4: Each part has a name and a built-in style \| enforced at Part::ALL and Part::name (crates/mu-config/src/theme.rs:66, 93) \| boundary test the_built_in_values, whose wanted.len() == Part::ALL.len() fails if ALL misses a new part (task 2.1)
- plan-edges: I5: The rule of a heading is the width of the list \| enforced at EntryView::line (D3) \| boundary test unnamed two widths, none below the prefix (see ped-2 and ped-8)
- plan-edges: I6: The values of the page labels start in one column \| enforced at EntryView::page (D5) \| boundary test none (see ped-5)
- plan-edges: I7: With a filter, the help has no rule and no gap \| enforced at EntryView::build (crates/mu-tui/src/entry_view.rs:445) \| boundary test a_filter_has_no_rule. That test must read only the list rows, because the rule of the detail area and the frame hold `──` too
- plan-edges: I8: The size of the view grows by the gap rows only \| enforced at full_size (crates/mu-tui/src/entry_view.rs:219) \| boundary test: the snapshots of task 3.3
- plan-edges: Task 3.1 says that slash_help_opens_the_help_layout still passes, but that test asserts `row == "Worlds"` (crates/mu-tui/tests/update.rs:2920). Task 3.2 says the same of a_heading_and_a_key, which finds the row that starts with `Editor` (crates/mu-tui/tests/app.rs:4566). Both read the old form of a heading, so both fail after the change and must be rewritten.
- plan-edges: a_filter_in_the_help (crates/mu-tui/tests/update.rs:3103) and ctrl_shift_p_opens_the_palette (update.rs:3000) assert `!rows.iter().any(\|row\| row == "Worlds")`. With the rule, no row can equal `Worlds`, so these checks pass whatever the view shows. The planned a_filter_has_no_rule covers the same property for the help with a filter. Point the two old assertions at Row::Heading, or at `──`, so they can still fail.
- plan-edges: No enforcement point is a runnable script: each one is Rust code that only the test suite exercises. So no edge input was probed.
- plan-fit: The proposal names no next change. D1 to D6 follow the argument step, draw_detail, the Part enum and the existing tests, as the Reuse section says.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the user presses Ctrl+Shift+P and Down"] |  |  |  |  |  | The scenario presses Down in the palette, which selects send-lines, and then asks that no cell of send-lines is reverse. D4 keeps modal-selected (reverse) on the selected row, so the THEN cannot hold. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The page of an entry shows its full help"],"The parts SHALL have the styles that they have in a row."] |  |  |  |  | severity? should-fix 0.70 | pap-2: The map gives the page requirements to D5, but D5 styles only the labels. No decision gives the name, argument, keys and description on the page their row styles, or the hint keys `modal-key`; the keys column holds plain strings.; ped-6: The spec says the parts of the page keep their row styles. D5 names only the style of the labels. No task says that the name, the argument, the keys and the description on the page take styles.name, styles.argument, styles.key and styles.description, and no test checks a color on the page. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the cells of `send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`"] |  |  |  |  | severity? should-fix 0.64 | After Ctrl+Shift+P and Down, `send-lines` is the selected row, and draw_modal puts modal-selected (reverse by default) on each of its cells. The THEN 'none of them has the attribute reverse' cannot hold, so the test of task 3.2 cannot pass unless the selection breaks. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"A heading becomes `\\u2500\\u2500 ` and the name, then a space and `\\u2500` up to `width`, measured with `unicode-width`."] |  |  |  |  |  | I5 has no test at a list narrower than the rule's prefix. A screen of 9 to 18 columns draws a list 1 to 10 cells wide, below `── Layouts ` (11 cells). A `width - used` count of the `─` cells underflows and panics there. The two widths of task 3.1 are unnamed, and the existing draw property starts at 20 columns. full_size and texts() also call line with no width, and D3 does not say which width they pass. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: A description longer than the detail area"],"the client runs on a screen of 60 columns and 40 rows, and the view is open in the help layout"] |  |  |  |  |  | At 60 columns, the list is 52 cells wide. The detail `no key · put a line into the plan: its number, then a sentence` (62 characters) wraps into two rows, so the whole text fits in the detail area. The description of layout-insert is not longer than the detail area at that width. On the page it also takes two rows, so the test passes even if the page cuts the description at two rows, as the detail does. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: On the page, no key and no paste runs an entry or changes the filter, the selection or the list."] |  |  |  |  |  | I1 covers a paste and every move. The planned test keys_do_nothing_on_the_page follows the scenario only: Down, Enter, Backspace and `x`. A paste reaches the view through on_paste, and the wheel through modal_keymap.wheel. These are separate routes, and no planned test sends either one, or PageDown, End or Home, on the page. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column."] |  |  |  |  |  | The labels have different widths: `group` is 5 cells and `keys` is 4. That difference is the edge of the 'one column' rule. No planned test checks that the values start in one column, or that the labels have the modal-filter color. The only check is the snapshot `the_look_of_the_page`, and it is text that the owner accepts. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-theme/spec.md","Requirement: The built-in styles of the row parts"],"`modal-argument`: `fg = \\"#5c6370\\"`"] |  |  |  |  |  | The built-in modal-argument color is #5c6370, the same as modal-filter. So `the_columns_of_the_help_have_their_styles` passes even if the argument takes styles.filter. The only planned test that sets a part through a layer sets modal-description. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"`keys` and the keys or `no key`, an empty row, then the description"] |  |  |  |  |  | D5 builds the keys-or-`no key` text of the page again, though detail() already holds that rule. The two can drift apart. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"then a space and `\\u2500` up to `width`, measured with `unicode-width`"] |  |  |  |  | severity? suggestion 0.62 | D3 draws a heading rule of `─` to the width of the list. draw_detail in view.rs already draws a plain `─` rule, and the design names no shared rule builder. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, then ` \\u00b7 back`."] |  |  |  |  | severity? should-fix 0.73 | A layer can unbind a modal key with "none". With esc unbound, modal-close has no key, so the hint is a bare ` · back`, and the page has no key that leaves to the list. The spec does not say what the hint shows then, and `Not covered` does not list it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: The rule of a heading is exactly the width of the list."] |  |  |  |  |  | I5 is a size bound over an unbounded width, and two fixed widths sample it. The repository already uses proptest for the bounds of the modal. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The page is a state of `EntryView`, as the argument step is"],"In the help layout, `run()` returns a new `Run::Page(id)` for the selected entry"] |  |  |  |  | severity? should-fix 0.64 | With a filter that matches nothing, the help selects no row. Enter then has no entry to open a page for. No scenario covers this input, and `Not covered` does not list it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"their values start at the width of the longer label plus the gap"] |  |  |  |  |  | D5 sets the page label column as the longer label plus the gap. entry_view.rs already has pad and GAP for columns, and the design does not name them. |
