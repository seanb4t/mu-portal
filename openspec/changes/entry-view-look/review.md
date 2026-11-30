---
verdict: approve
phase: plan
reviewed_at: 2026-11-30T17:33:20+00:00
head: f3df1ff6763846b4bf3b66da931e557048638ecb
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5f96a4d85c541c2ec9d4050b31bfd4deb5c256c1 | df0cc9173411df29b581fea3eca4d605f5c60b0286958f6c2512bcc7250a66b2 | d244647687ff | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | f3df1ff6763846b4bf3b66da931e557048638ecb | 668c9cd9a5bb8c8ae0412b1d5093d5b2c3a5a9dcfe92cc82c2cd951793ae8058 | f0b89f28f538 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the user presses Ctrl+Shift+P and Down"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The scenario presses Down in the palette, which selects send-lines, and then asks that no cell of send-lines is reverse. D4 keeps modal-selected (reverse) on the selected row, so the THEN cannot hold. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The page of an entry shows its full help"],"The parts SHALL have the styles that they have in a row."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.70 | pap-2: The map gives the page requirements to D5, but D5 styles only the labels. No decision gives the name, argument, keys and description on the page their row styles, or the hint keys `modal-key`; the keys column holds plain strings.; ped-6: The spec says the parts of the page keep their row styles. D5 names only the style of the labels. No task says that the name, the argument, the keys and the description on the page take styles.name, styles.argument, styles.key and styles.description, and no test checks a color on the page. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the cells of `send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.64 | After Ctrl+Shift+P and Down, `send-lines` is the selected row, and draw_modal puts modal-selected (reverse by default) on each of its cells. The THEN 'none of them has the attribute reverse' cannot hold, so the test of task 3.2 cannot pass unless the selection breaks. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"A heading becomes `\\u2500\\u2500 ` and the name, then a space and `\\u2500` up to `width`, measured with `unicode-width`."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I5 has no test at a list narrower than the rule's prefix. A screen of 9 to 18 columns draws a list 1 to 10 cells wide, below `── Layouts ` (11 cells). A `width - used` count of the `─` cells underflows and panics there. The two widths of task 3.1 are unnamed, and the existing draw property starts at 20 columns. full_size and texts() also call line with no width, and D3 does not say which width they pass. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: A description longer than the detail area"],"the client runs on a screen of 60 columns and 40 rows, and the view is open in the help layout"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | At 60 columns, the list is 52 cells wide. The detail `no key · put a line into the plan: its number, then a sentence` (62 characters) wraps into two rows, so the whole text fits in the detail area. The description of layout-insert is not longer than the detail area at that width. On the page it also takes two rows, so the test passes even if the page cuts the description at two rows, as the detail does. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: On the page, no key and no paste runs an entry or changes the filter, the selection or the list."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I1 covers a paste and every move. The planned test keys_do_nothing_on_the_page follows the scenario only: Down, Enter, Backspace and `x`. A paste reaches the view through on_paste, and the wheel through modal_keymap.wheel. These are separate routes, and no planned test sends either one, or PageDown, End or Home, on the page. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The labels have different widths: `group` is 5 cells and `keys` is 4. That difference is the edge of the 'one column' rule. No planned test checks that the values start in one column, or that the labels have the modal-filter color. The only check is the snapshot `the_look_of_the_page`, and it is text that the owner accepts. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-theme/spec.md","Requirement: The built-in styles of the row parts"],"`modal-argument`: `fg = \\"#5c6370\\"`"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The built-in modal-argument color is #5c6370, the same as modal-filter. So `the_columns_of_the_help_have_their_styles` passes even if the argument takes styles.filter. The only planned test that sets a part through a layer sets modal-description. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"`keys` and the keys or `no key`, an empty row, then the description"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | D5 builds the keys-or-`no key` text of the page again, though detail() already holds that rule. The two can drift apart. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"then a space and `\\u2500` up to `width`, measured with `unicode-width`"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? suggestion 0.62 | D3 draws a heading rule of `─` to the width of the list. draw_detail in view.rs already draws a plain `─` rule, and the design names no shared rule builder. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, then ` \\u00b7 back`."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.73 | A layer can unbind a modal key with "none". With esc unbound, modal-close has no key, so the hint is a bare ` · back`, and the page has no key that leaves to the list. The spec does not say what the hint shows then, and `Not covered` does not list it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: The rule of a heading is exactly the width of the list."] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I5 is a size bound over an unbounded width, and two fixed widths sample it. The repository already uses proptest for the bounds of the modal. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The page is a state of `EntryView`, as the argument step is"],"In the help layout, `run()` returns a new `Run::Page(id)` for the selected entry"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.64 | With a filter that matches nothing, the help selects no row. Enter then has no entry to open a page for. No scenario covers this input, and `Not covered` does not list it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"their values start at the width of the longer label plus the gap"] | fixed | c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | D5 sets the page label column as the longer label plus the gap. entry_view.rs already has pad and GAP for columns, and the design does not name them. |
