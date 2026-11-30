---
verdict: approve
phase: implementation
reviewed_at: 2026-11-30T18:27:12+00:00
head: 3bf93ad5d2f8a4734e9d849aab21d9bdc39db410
round: 4
next_id: 16
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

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
| 3 | implementation | pass | 043000de513d8b2f5ed614fd539c212bb43fce64 | ca07f6ccec0a1cc78fe07b838b6d51d8cccb32ec2f286db6d715b4bcf638f64b | f0b89f28f538 | approve-with-notes | 1 | 0 | 0 | 14 |  |
| 4 | implementation | pass | 3bf93ad5d2f8a4734e9d849aab21d9bdc39db410 | 0f1ae2fca94b717f6d6b057df26174586fa0dec180d1bb5a5d4244927b606217 | f0b89f28f538 | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The entry view parts have a style | MET | crates/mu-config/src/theme.rs:126 — "Self::ModalName => "modal-name","; crates/mu-tui/src/view.rs:147 — "description: model.part(Part::ModalDescription),"; crates/mu-tui/src/entry_view.rs:518 — "styles.description,"; crates/mu-cli/tests/config_store.rs:1428 — ""theme.modal-name.fg = \\"#abb2bf\\" # default","; crates/mu-cli/tests/client.rs:4086 — "look.fg == vt100::Color::Idx(2)" |  | 4 |
| The built-in styles of the row parts | MET | crates/mu-config/src/theme.rs:456 — "(Part::ModalName, style("#abb2bf", true, false)),"; crates/mu-config/src/theme.rs:457 — "(Part::ModalArgument, style("#5c6370", false, false)),"; crates/mu-tui/src/entry_view.rs:785 — "Span::styled(text, if on { base.patch(style) } else { base })"; crates/mu-config/tests/theme.rs:141 — "(Part::ModalName, style(rgb(0xab, 0xb2, 0xbf), true, false)),"; crates/mu-tui/tests/app.rs:4733 — "all_in(&argument, Color::Green, false) && all_in(&hint, xterm(0x5c, 0x63, 0x70), false),"; crates/mu-tui/tests/app.rs:4710 — "assert!(all_in(&cells, xterm(0x61, 0xaf, 0xef), true), "{row}");" |  | 4 |
| Help opens the entry view in the help layout | MET | crates/mu-tui/src/entry_view.rs:742 — "pub fn rule(width: usize, label: Option<&str>, styles: &Styles) -> Line<'static> {"; crates/mu-tui/src/entry_view.rs:495 — "Row::Heading(group) => rule(width, Some(group.heading()), styles),"; crates/mu-tui/tests/update.rs:2940 — "let worlds = rows.iter().position(\|row\| row == "── Worlds ");"; crates/mu-tui/tests/update.rs:2959 — "fn the_groups_are_in_order() {" |  | 4 |
| The view has a selection | MET | crates/mu-tui/src/entry_view.rs:65 — "matches!(self, Self::Entry { .. } \| Self::Value { .. })"; crates/mu-tui/src/entry_view.rs:697 — "rows.push(Row::Gap);"; crates/mu-tui/tests/update.rs:2802 — "selected(&model).starts_with(&format!("{first_history} ")),"; crates/mu-tui/tests/update.rs:2823 — "assert!(matches!(row, Some(Row::Entry { .. })), "{key:?}: {row:?}");" |  | 4 |
| Enter runs the selected entry | MET | crates/mu-tui/src/entry_view.rs:401 — "Some(Row::Entry { id, .. }) if self.layout == Layout::Help => Run::Page(*id),"; crates/mu-tui/src/update.rs:1046 — "open.view.open_page(entry);"; crates/mu-tui/tests/update.rs:3169 — "("send", vec![], "hi")"; crates/mu-tui/tests/update.rs:3258 — "(model.modal().is_none(), effects, model.focused())," |  | 4 |
| The view keeps its size while the filter changes | MET | crates/mu-tui/src/modal.rs:55 — "let (width, height) = view.full_size();"; crates/mu-tui/src/view.rs:210 — "frame.render_widget(block, area);"; crates/mu-tui/tests/app.rs:4866 — "assert_eq!(modal_area(&app, &buffer), before);"; crates/mu-tui/tests/app.rs:4469 — "assert_eq!(before, after);" |  | 4 |
| A heading is a rule across the list | MET | crates/mu-tui/src/entry_view.rs:751 — "format!(" {}", "─".repeat(width.saturating_sub(start))),"; crates/mu-tui/src/view.rs:236 — ".map(\|row\| open.view.line(row, &styles, usize::from(list.width)))"; crates/mu-tui/tests/app.rs:4596 — "buffer[(area.right() - 3, y)].symbol() == "─""; crates/mu-tui/tests/app.rs:4617 — "assert!(!rows.iter().any(\|row\| row.contains("── ")), "{rows:?}");"; crates/mu-tui/tests/app.rs:4632 — "prop_assert_eq!(view.line(row, &styles, width).width(), width.max(start));" |  | 4 |
| The parts of a row have their styles | MET | crates/mu-tui/src/entry_view.rs:504 — "let mut spans = marked(entry.name, 0, matched, styles.name, styles.matched);"; crates/mu-tui/src/entry_view.rs:506 — "spans.push(Span::styled(arg_text(*id), styles.argument));"; crates/mu-tui/src/entry_view.rs:449 — "Span::styled(id.entry().description, styles.description),"; crates/mu-tui/tests/app.rs:4655 — "all_in(&name, xterm(0xab, 0xb2, 0xbf), true)"; crates/mu-tui/tests/app.rs:4701 — "assert!(all_in(&cells, xterm(0xab, 0xb2, 0xbf), true), "{row}");" |  | 4 |
| The page of an entry shows its full help | MET | crates/mu-tui/src/entry_view.rs:470 — "Line::from(vec![label("group"), Span::raw(entry.group.heading())]),"; crates/mu-tui/src/entry_view.rs:476 — "Line::styled(entry.description, styles.description),"; crates/mu-tui/src/view.rs:212 — "draw_page(frame, (text, hint), lines, padded);"; crates/mu-tui/tests/app.rs:4781 — "&& words_of(&rows).contains(description_of("quit")),"; crates/mu-tui/tests/app.rs:4830 — "assert!(words_of(&rows).contains(description), "{rows:#?}");" |  | 4 |
| The labels and the hint of the page | MET | crates/mu-tui/src/entry_view.rs:464 — "let label = \|text: &str\| Span::styled(format!("{text}{}", pad(text, width)), styles.filter);"; crates/mu-tui/src/entry_view.rs:478 — "let close = self.keys_text(EntryId::of("modal-close"));"; crates/mu-tui/tests/app.rs:4844 — "group_row.find("Client") == keys_row.find("ctrl+c")"; crates/mu-tui/tests/app.rs:4856 — "assert!(last.contains("esc · back"), "{last}");"; crates/mu-cli/tests/client.rs:4072 — ".any(\|row\| row.contains("ctrl+q") && row.contains("· back"))" |  | 4 |
| The page leaves to the list | MET | crates/mu-tui/src/entry_view.rs:271 — "self.page.take().is_some() \|\| self.step.take().is_some()"; crates/mu-tui/src/entry_view.rs:294 — "if text.is_empty() \|\| self.page.is_some() {"; crates/mu-tui/src/entry_view.rs:329 — "if self.page.is_some() {"; crates/mu-tui/tests/update.rs:3188 — "title(&model) == "Help""; crates/mu-tui/tests/update.rs:3229 — "&& filter_row(&mut model) == "> conn"" |  | 4 |
| Help and commands on the page | MET | crates/mu-tui/src/update.rs:1287 — "Some(open) if !open.view.in_step() && open.view.layout() == layout => model.modal = None,"; crates/mu-tui/src/entry_view.rs:263 — "self.page = None;"; crates/mu-tui/tests/update.rs:3240 — "assert!(model.modal().is_none());"; crates/mu-tui/tests/update.rs:3249 — "("Commands".to_owned(), "> conn".to_owned())" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The parts show with their source | crates/mu-cli/tests/config_store.rs: the_parts_show_with_their_source | covered | pass | 4 |
| A layer sets a new part | crates/mu-cli/tests/client.rs: a_layer_sets_a_new_part | covered | pass | 4 |
| A layer sets the argument part | crates/mu-tui/tests/app.rs: a_layer_sets_the_argument_part | covered | pass | 4 |
| A match on a name | crates/mu-tui/tests/app.rs: a_match_on_a_name | covered | pass | 4 |
| /help opens the help layout | crates/mu-tui/tests/update.rs: slash_help_opens_the_help_layout | covered | pass | 4 |
| The groups are in order | crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 4 |
| End selects the last entry | crates/mu-tui/tests/update.rs: end_selects_the_last_entry | covered | pass | 4 |
| Down skips the empty row and the heading | crates/mu-tui/tests/update.rs: down_skips_the_empty_row_and_the_heading | covered | pass | 4 |
| Enter in the help runs nothing | crates/mu-tui/tests/update.rs: enter_in_the_help_runs_nothing | covered | pass | 4 |
| Run an entry from the palette | crates/mu-tui/tests/update.rs: run_an_entry_from_the_palette | covered | pass | 4 |
| Run an editing entry | crates/mu-tui/tests/update.rs: run_an_editing_entry | covered | pass | 4 |
| Help from the palette | crates/mu-tui/tests/update.rs: help_from_the_palette | covered | pass | 4 |
| Quit from the palette | crates/mu-tui/tests/update.rs: quit_from_the_palette | covered | pass | 4 |
| A filter does not shrink the view | crates/mu-tui/tests/app.rs: a_filter_does_not_shrink_the_view | covered | pass | 4 |
| The page does not shrink the view | crates/mu-tui/tests/app.rs: the_page_does_not_shrink_the_view | covered | pass | 4 |
| A heading is a rule with the name of its group | crates/mu-tui/tests/app.rs: a_heading_is_a_rule_with_the_name_of_its_group | covered | pass | 4 |
| A filter has no rule | crates/mu-tui/tests/app.rs: a_filter_has_no_rule | covered | pass | 4 |
| The columns of the help have their styles | crates/mu-tui/tests/app.rs: the_columns_of_the_help_have_their_styles | covered | pass | 4 |
| The columns of the palette have their styles | crates/mu-tui/tests/app.rs: the_columns_of_the_palette_have_their_styles | covered | pass | 4 |
| The description of the detail has its style | crates/mu-tui/tests/app.rs: the_description_of_the_detail_has_its_style | covered | pass | 4 |
| A value has the style of a name | crates/mu-tui/tests/app.rs: a_value_has_the_style_of_a_name | covered | pass | 4 |
| The page of an entry with keys | crates/mu-tui/tests/app.rs: the_page_of_an_entry_with_keys | covered | pass | 4 |
| The page of an entry with an argument and no key | crates/mu-tui/tests/app.rs: the_page_of_an_entry_with_an_argument_and_no_key | covered | pass | 4 |
| The parts of the page have their styles | crates/mu-tui/tests/app.rs: the_parts_of_the_page_have_their_styles | covered | pass | 4 |
| A description longer than the detail area | crates/mu-tui/tests/app.rs: a_description_longer_than_the_detail_area | covered | pass | 4 |
| The labels of the page | crates/mu-tui/tests/app.rs: the_labels_of_the_page | covered | pass | 4 |
| The hint of the page | crates/mu-tui/tests/app.rs: the_hint_of_the_page | covered | pass | 4 |
| A layer changes the key of the hint | crates/mu-cli/tests/client.rs: a_layer_changes_the_key_of_the_hint | covered | pass | 4 |
| Esc returns to the help | crates/mu-tui/tests/update.rs: esc_returns_to_the_help | covered | pass | 4 |
| Enter on no match | crates/mu-tui/tests/update.rs: enter_on_no_match | covered | pass | 4 |
| Keys do nothing on the page | crates/mu-tui/tests/update.rs: keys_do_nothing_on_the_page | covered | pass | 4 |
| F1 on the page closes the view | crates/mu-tui/tests/update.rs: f1_on_the_page_closes_the_view | covered | pass | 4 |
| Ctrl+Shift+P on the page | crates/mu-tui/tests/update.rs: ctrl_shift_p_on_the_page | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 243 --json milestone,projectItems`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_parts_show_with_their_source)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/the_look_of_/)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_changes_the_key_of_the_hint)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_sets_a_new_part)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_parts_show_with_their_source)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_description_longer_than_the_detail_area)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_filter_does_not_shrink_the_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_filter_has_no_rule)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_heading_is_a_rule_with_the_name_of_its_group)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_rule_fills_the_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_look_of_the_help_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_sets_the_argument_part)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_match_on_a_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_value_has_the_style_of_a_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_columns_of_the_help_have_their_styles)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_columns_of_the_palette_have_their_styles)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_description_of_the_detail_has_its_style)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_the_page)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_labels_of_the_page)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_page_does_not_shrink_the_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_page_of_an_entry_with_an_argument_and_no_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_page_of_an_entry_with_keys)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_parts_of_the_page_have_their_styles)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=ctrl_shift_p_on_the_page)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_skips_the_empty_row_and_the_heading)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=end_selects_the_last_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=enter_in_the_help_runs_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=enter_on_no_match)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_returns_to_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=f1_on_the_page_closes_the_view)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=help_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=keys_do_nothing_on_the_page)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=quit_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=run_an_editing_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=run_an_entry_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=slash_help_opens_the_help_layout)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_groups_are_in_order)'`

## Dropped

None.

## Lens notes

- verify: No task is open: apply.json lists 14 of 14 tasks done.
- verify: a_layer_sets_the_argument_part sets the part through apply_config with a theme map, not through clients/global.toml. The step from a layer file to the theme is covered by a_layer_sets_a_new_part through the binary, so the row stays covered.
- verify: The 'add to' clause for modal-selected rests on draw_modal calling set_style on the selected row (crates/mu-tui/src/view.rs:256), which patches the cell style. a_layer_sets_a_new_part and a_match_on_a_name check selected rows whose colors stay with reverse added.
- verify: R-15 (fixed) is closed at head: a_heading_is_a_rule_with_the_name_of_its_group now asserts the cell at area.right() - 3, the last cell inside the padding, holds a rule cell (crates/mu-tui/tests/app.rs:4596).
- verify: the_page_does_not_shrink_the_view and a_filter_does_not_shrink_the_view read the frame from Modal::area, the same function draw_modal draws the block at, not from the drawn border cells. This holds because draw_modal renders the block at open.area(screen) on the page too.
- verify: the_rule_fills_the_list is a proptest that samples widths from 0 to 300; it does not run every width, as the Test line of I5 reads. The rule is a closed form (width.saturating_sub(start)), so a sample covers it.
- verify: a_layer_changes_the_key_of_the_hint matches any row with ctrl+q and the back text, not the last row; the_hint_of_the_page asserts the place of the hint on the last inner row.
- verify: In esc_returns_to_the_help, connect may be the first match of conn, so a leave() that rebuilt the list would still select connect. keys_do_nothing_on_the_page catches a moved selection through End.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the user presses Ctrl+Shift+P and Down"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The scenario presses Down in the palette, which selects send-lines, and then asks that no cell of send-lines is reverse. D4 keeps modal-selected (reverse) on the selected row, so the THEN cannot hold. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The page of an entry shows its full help"],"The parts SHALL have the styles that they have in a row."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.70 | pap-2: The map gives the page requirements to D5, but D5 styles only the labels. No decision gives the name, argument, keys and description on the page their row styles, or the hint keys `modal-key`; the keys column holds plain strings.; ped-6: The spec says the parts of the page keep their row styles. D5 names only the style of the labels. No task says that the name, the argument, the keys and the description on the page take styles.name, styles.argument, styles.key and styles.description, and no test checks a color on the page. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The columns of the palette have their styles"],"the cells of `send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.64 | After Ctrl+Shift+P and Down, `send-lines` is the selected row, and draw_modal puts modal-selected (reverse by default) on each of its cells. The THEN 'none of them has the attribute reverse' cannot hold, so the test of task 3.2 cannot pass unless the selection breaks. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"A heading becomes `\\u2500\\u2500 ` and the name, then a space and `\\u2500` up to `width`, measured with `unicode-width`."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I5 has no test at a list narrower than the rule's prefix. A screen of 9 to 18 columns draws a list 1 to 10 cells wide, below `── Layouts ` (11 cells). A `width - used` count of the `─` cells underflows and panics there. The two widths of task 3.1 are unnamed, and the existing draw property starts at 20 columns. full_size and texts() also call line with no width, and D3 does not say which width they pass. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: A description longer than the detail area"],"the client runs on a screen of 60 columns and 40 rows, and the view is open in the help layout"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | At 60 columns, the list is 52 cells wide. The detail `no key · put a line into the plan: its number, then a sentence` (62 characters) wraps into two rows, so the whole text fits in the detail area. The description of layout-insert is not longer than the detail area at that width. On the page it also takes two rows, so the test passes even if the page cuts the description at two rows, as the detail does. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: On the page, no key and no paste runs an entry or changes the filter, the selection or the list."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I1 covers a paste and every move. The planned test keys_do_nothing_on_the_page follows the scenario only: Down, Enter, Backspace and `x`. A paste reaches the view through on_paste, and the wheel through modal_keymap.wheel. These are separate routes, and no planned test sends either one, or PageDown, End or Home, on the page. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The labels have different widths: `group` is 5 cells and `keys` is 4. That difference is the edge of the 'one column' rule. No planned test checks that the values start in one column, or that the labels have the modal-filter color. The only check is the snapshot `the_look_of_the_page`, and it is text that the owner accepts. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-theme/spec.md","Requirement: The built-in styles of the row parts"],"`modal-argument`: `fg = \\"#5c6370\\"`"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | The built-in modal-argument color is #5c6370, the same as modal-filter. So `the_columns_of_the_help_have_their_styles` passes even if the argument takes styles.filter. The only planned test that sets a part through a layer sets modal-description. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"`keys` and the keys or `no key`, an empty row, then the description"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | D5 builds the keys-or-`no key` text of the page again, though detail() already holds that rule. The two can drift apart. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: `line` takes the width, and builds the rule of a heading"],"then a space and `\\u2500` up to `width`, measured with `unicode-width`"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? suggestion 0.62 | D3 draws a heading rule of `─` to the width of the list. draw_detail in view.rs already draws a plain `─` rule, and the design names no shared rule builder. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/entry-view/spec.md","Requirement: The labels and the hint of the page"],"The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, then ` \\u00b7 back`."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.73 | A layer can unbind a modal key with "none". With esc unbound, modal-close has no key, so the hint is a bare ` · back`, and the page has no key that leaves to the list. The spec does not say what the hint shows then, and `Not covered` does not list it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: The rule of a heading is exactly the width of the list."] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | I5 is a size bound over an unbounded width, and two fixed widths sample it. The repository already uses proptest for the bounds of the modal. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The page is a state of `EntryView`, as the argument step is"],"In the help layout, `run()` returns a new `Run::Page(id)` for the selected entry"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  | severity? should-fix 0.64 | With a filter that matches nothing, the help selects no row. Enter then has no entry to open a page for. No scenario covers this input, and `Not covered` does not list it. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: The page draws as lines from `EntryView::page`"],"their values start at the width of the longer label plus the gap"] | resolved | resolved in round 3 from fixed c01a759b12399a18b1208b2eea60781ba8208ab5 | 1 |  |  | D5 sets the page label column as the longer label plus the gap. entry_view.rs already has pad and GAP for columns, and the design does not name them. |
| R-15 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",4596] | resolved | resolved in round 4 from fixed dbd67e1699bef252c64a710e32640d6fcb5c8d58 | 3 |  |  | The scenario asks that the last cell inside the padding holds a rule cell. The test checks row.ends_with on a row that support::row_of trims at the end, so a rule that stops short of the padding still passes. The 120 by 200 draw does not check the last cell. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 69fc7fa427ee0e6d85be92283180f2d5843e1237 |
| crates/mu-cli/tests/config_store.rs | 372081e64d4f87b6b412b675404c2a1c5834288e |
| crates/mu-config/src/theme.rs | d0ff0ba344fd95af294a1c76b53d0b14cfcc3a8a |
| crates/mu-config/tests/theme.rs | 00fd3abdfb79597c79b8df2174d7c3143aecf4c6 |
| crates/mu-tui/src/entry_view.rs | cb535daeca25a1bc000de79b846fd32f79775cea |
| crates/mu-tui/src/registry.rs | 1feb52a643f9e18b8e76618f55ea39f46de2adf2 |
| crates/mu-tui/src/update.rs | 4e98731345c2228c816113e2b756663cfabd9a39 |
| crates/mu-tui/src/view.rs | c43a7d5b5fdce970e08db6b9a195b9ad159290ca |
| crates/mu-tui/tests/app.rs | 699f3624f9a9047d80b7fbbd6281cba00c62b1d9 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | d7c3ab06d68a083653dfad511bd0f033912f5b9c |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 553bb3a67e41e9de208b55a1e041444a84386edd |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_page.snap | ea5eed444dd02912817e34b9ada2cdec6d191c6b |
| crates/mu-tui/tests/update.rs | 9259aa264cb64f1f578ce2488e1b27626bae8085 |
| docs/src/content/docs/contributing/tui-style.md | 2d0d839c7b2f753b6f01cb0a61cab5dfba174b05 |
| docs/src/content/docs/guides/client.md | a9f2bf4c7e9275a3b2248b70ee7bb66521a80ead |
| openspec/changes/entry-view-look/.openspec.yaml | 137a379c23d66a203c66a25a9154abf224b7faba |
| openspec/changes/entry-view-look/clarify.md | 0f92489010598d439c504d86a943165a7ccfce0d |
| openspec/changes/entry-view-look/design.md | d47b8e9732f313f485e1540febd512fb6838ded1 |
| openspec/changes/entry-view-look/proposal.md | 3744d499ad5dbf3fc4c80e8b5126c3cad8f05899 |
| openspec/changes/entry-view-look/specs/client-theme/spec.md | 509fb9ffe60e28b4bbdca91e55f174320dc65f45 |
| openspec/changes/entry-view-look/specs/entry-view/spec.md | 52a8880ea6d0ba520c1d21ac8adfb596e0fbd70f |
| openspec/changes/entry-view-look/tasks.md | sha256:6535fd6fffbf278aa40bf499c301d4f5dfda1664d97cb85ce68c1a8d17c2e99c |
| openspec/review.json | absent |

## Plan review (2026-11-30)

Verdict approve at head f3df1ff6763846b4bf3b66da931e557048638ecb.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
