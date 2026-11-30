---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-11-30T18:12:21+00:00
head: 043000de513d8b2f5ed614fd539c212bb43fce64
round: 3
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
| R-15 | verify | should-fix | in-change | The scenario asks that the last cell inside the padding holds a rule cell. The test checks row.ends_with on a row that support::row_of trims at the end, so a rule that stops short of the padding still passes. The 120 by 200 draw does not check the last cell. | crates/mu-tui/tests/app.rs:4596 — "row.ends_with('─')" | In a_heading_is_a_rule_with_the_name_of_its_group, assert that buffer[(area.right() - 3, y)].symbol() is the rule cell, the last cell inside the padding. |  |  | false-test |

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

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The entry view parts have a style | MET | crates/mu-config/src/theme.rs:126 — "Self::ModalName => "modal-name","; crates/mu-config/src/theme.rs:456 — "(Part::ModalName, style("#abb2bf", true, false)),"; crates/mu-tui/src/view.rs:147 — "description: model.part(Part::ModalDescription),"; crates/mu-tui/src/entry_view.rs:517 — "styles.description,"; crates/mu-cli/tests/config_store.rs:1428 — ""theme.modal-name.fg = \\"#abb2bf\\" # default","; crates/mu-cli/tests/client.rs:4085 — "wait_cells(&client, "send the text", \|look\| {"; crates/mu-cli/tests/client.rs:4086 — "look.fg == vt100::Color::Idx(2)" |  | 3 |
| The built-in styles of the row parts | MET | crates/mu-config/src/theme.rs:457 — "(Part::ModalArgument, style("#5c6370", false, false)),"; crates/mu-config/src/theme.rs:458 — "(Part::ModalDescription, style("#7f848e", false, false)),"; crates/mu-tui/src/entry_view.rs:505 — "spans.push(Span::styled(arg_text(*id), styles.argument));"; crates/mu-tui/src/entry_view.rs:783 — "Span::styled(text, if on { base.patch(style) } else { base })"; crates/mu-config/tests/theme.rs:141 — "(Part::ModalName, style(rgb(0xab, 0xb2, 0xbf), true, false)),"; crates/mu-tui/tests/app.rs:4733 — "all_in(&argument, Color::Green, false) && all_in(&hint, xterm(0x5c, 0x63, 0x70), false),"; crates/mu-tui/tests/app.rs:4710 — "assert!(all_in(&cells, xterm(0x61, 0xaf, 0xef), true), "{row}");" |  | 3 |
| Help opens the entry view in the help layout | MET | crates/mu-tui/src/entry_view.rs:494 — "Row::Heading(group) => rule(width, Some(group.heading()), styles),"; crates/mu-tui/src/entry_view.rs:696 — "rows.push(Row::Gap);"; crates/mu-tui/tests/update.rs:2940 — "let worlds = rows.iter().position(\|row\| row == "── Worlds ");"; crates/mu-tui/tests/update.rs:2972 — ""Editor", "History", "Scroll", "Focus", "Worlds", "Panes", "Layouts", "Modal", "Client"" |  | 3 |
| The view has a selection | MET | crates/mu-tui/src/entry_view.rs:65 — "matches!(self, Self::Entry { .. } \| Self::Value { .. })"; crates/mu-tui/src/entry_view.rs:556 — "self.selected = self.rows.iter().position(Row::selectable);"; crates/mu-tui/tests/update.rs:2823 — "assert!(matches!(row, Some(Row::Entry { .. })), "{key:?}: {row:?}");"; crates/mu-tui/tests/update.rs:2802 — "selected(&model).starts_with(&format!("{first_history} "))," |  | 3 |
| Enter runs the selected entry | MET | crates/mu-tui/src/entry_view.rs:400 — "Some(Row::Entry { id, .. }) if self.layout == Layout::Help => Run::Page(*id),"; crates/mu-tui/src/update.rs:1046 — "open.view.open_page(entry);"; crates/mu-tui/tests/update.rs:3169 — "("send", vec![], "hi")"; crates/mu-tui/tests/update.rs:3285 — "assert_eq!(effects, [Effect::Quit]);" |  | 3 |
| The view keeps its size while the filter changes | MET | crates/mu-tui/src/modal.rs:55 — "let (width, height) = view.full_size();"; crates/mu-tui/src/view.rs:182 — "let area = open.area(screen);"; crates/mu-tui/tests/app.rs:4866 — "assert_eq!(modal_area(&app, &buffer), before);"; crates/mu-tui/tests/app.rs:4469 — "assert_eq!(before, after);" |  | 3 |
| A heading is a rule across the list | MET | crates/mu-tui/src/entry_view.rs:749 — "format!(" {}", "─".repeat(width.saturating_sub(start))),"; crates/mu-tui/src/view.rs:234 — ".map(\|row\| open.view.line(row, &styles, usize::from(list.width)))"; crates/mu-tui/tests/app.rs:4632 — "prop_assert_eq!(view.line(row, &styles, width).width(), width.max(start));"; crates/mu-tui/tests/app.rs:4601 — "&& lines.iter().all(\|cell\| cell.fg == xterm(0x61, 0xaf, 0xef))"; crates/mu-tui/tests/app.rs:4617 — "assert!(!rows.iter().any(\|row\| row.contains("── ")), "{rows:?}");" |  | 3 |
| The parts of a row have their styles | MET | crates/mu-tui/src/entry_view.rs:505 — "spans.push(Span::styled(arg_text(*id), styles.argument));"; crates/mu-tui/src/entry_view.rs:498 — "Line::from(marked(text, 0, matched, styles.name, styles.matched))"; crates/mu-tui/src/entry_view.rs:448 — "Span::styled(id.entry().description, styles.description),"; crates/mu-tui/tests/app.rs:4655 — "all_in(&name, xterm(0xab, 0xb2, 0xbf), true)"; crates/mu-tui/tests/app.rs:4701 — "assert!(all_in(&cells, xterm(0xab, 0xb2, 0xbf), true), "{row}");"; crates/mu-tui/tests/app.rs:4690 — "assert!(all_in(&cells, xterm(0x7f, 0x84, 0x8e), false), "{cells:?}");" |  | 3 |
| The page of an entry shows its full help | MET | crates/mu-tui/src/entry_view.rs:475 — "Line::styled(entry.description, styles.description),"; crates/mu-tui/src/view.rs:283 — ".wrap(ratatui::widgets::Wrap { trim: true }),"; crates/mu-tui/tests/app.rs:4792 — "rows[0].starts_with("connect [world]")"; crates/mu-tui/tests/app.rs:4830 — "assert!(words_of(&rows).contains(description), "{rows:#?}");"; crates/mu-tui/tests/app.rs:4812 — "&& all_in(&keys, xterm(0xe5, 0xc0, 0x7b), false)" |  | 3 |
| The labels and the hint of the page | MET | crates/mu-tui/src/entry_view.rs:463 — "let label = \|text: &str\| Span::styled(format!("{text}{}", pad(text, width)), styles.filter);"; crates/mu-tui/src/entry_view.rs:477 — "let close = EntryId::named("modal-close").map_or("no key", \|close\| self.keys_text(close));"; crates/mu-tui/tests/app.rs:4844 — "group_row.find("Client") == keys_row.find("ctrl+c")"; crates/mu-tui/tests/app.rs:4856 — "assert!(last.contains("esc · back"), "{last}");"; crates/mu-cli/tests/client.rs:4072 — ".any(\|row\| row.contains("ctrl+q") && row.contains("· back"))" |  | 3 |
| The page leaves to the list | MET | crates/mu-tui/src/entry_view.rs:270 — "self.page.take().is_some() \|\| self.step.take().is_some()"; crates/mu-tui/src/entry_view.rs:327 — "if self.page.is_some() {"; crates/mu-tui/src/update.rs:1000 — "if !model.modal.as_mut().is_some_and(\|open\| open.view.leave()) {"; crates/mu-tui/tests/update.rs:3222 — "effects.extend(paste(&mut model, "x"));"; crates/mu-tui/tests/update.rs:3230 — "&& selected(&model).starts_with("connect "),"; crates/mu-tui/tests/update.rs:3204 — "(vec![], "Help".to_owned(), vec!["no match".to_owned()])" |  | 3 |
| Help and commands on the page | MET | crates/mu-tui/src/update.rs:1287 — "Some(open) if !open.view.in_step() && open.view.layout() == layout => model.modal = None,"; crates/mu-tui/src/entry_view.rs:262 — "self.page = None;"; crates/mu-tui/tests/update.rs:3240 — "assert!(model.modal().is_none());"; crates/mu-tui/tests/update.rs:3249 — "("Commands".to_owned(), "> conn".to_owned())" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The parts show with their source | crates/mu-cli/tests/config_store.rs: the_parts_show_with_their_source | covered | pass | 3 |
| A layer sets a new part | crates/mu-cli/tests/client.rs: a_layer_sets_a_new_part | covered | pass | 3 |
| A layer sets the argument part | crates/mu-tui/tests/app.rs: a_layer_sets_the_argument_part | covered | pass | 3 |
| A match on a name | crates/mu-tui/tests/app.rs: a_match_on_a_name | covered | pass | 3 |
| /help opens the help layout | crates/mu-tui/tests/update.rs: slash_help_opens_the_help_layout | covered | pass | 3 |
| The groups are in order | crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 3 |
| End selects the last entry | crates/mu-tui/tests/update.rs: end_selects_the_last_entry | covered | pass | 3 |
| Down skips the empty row and the heading | crates/mu-tui/tests/update.rs: down_skips_the_empty_row_and_the_heading | covered | pass | 3 |
| Enter in the help runs nothing | crates/mu-tui/tests/update.rs: enter_in_the_help_runs_nothing | covered | pass | 3 |
| Run an entry from the palette | crates/mu-tui/tests/update.rs: run_an_entry_from_the_palette | covered | pass | 3 |
| Run an editing entry | crates/mu-tui/tests/update.rs: run_an_editing_entry | covered | pass | 3 |
| Help from the palette | crates/mu-tui/tests/update.rs: help_from_the_palette | covered | pass | 3 |
| Quit from the palette | crates/mu-tui/tests/update.rs: quit_from_the_palette | covered | pass | 3 |
| A filter does not shrink the view | crates/mu-tui/tests/app.rs: a_filter_does_not_shrink_the_view | covered | pass | 3 |
| The page does not shrink the view | crates/mu-tui/tests/app.rs: the_page_does_not_shrink_the_view | covered | pass | 3 |
| A heading is a rule with the name of its group | crates/mu-tui/tests/app.rs: a_heading_is_a_rule_with_the_name_of_its_group, the_rule_fills_the_list, the_look_of_the_help_modal | covered | pass | 3 |
| A filter has no rule | crates/mu-tui/tests/app.rs: a_filter_has_no_rule | covered | pass | 3 |
| The columns of the help have their styles | crates/mu-tui/tests/app.rs: the_columns_of_the_help_have_their_styles | covered | pass | 3 |
| The columns of the palette have their styles | crates/mu-tui/tests/app.rs: the_columns_of_the_palette_have_their_styles | covered | pass | 3 |
| The description of the detail has its style | crates/mu-tui/tests/app.rs: the_description_of_the_detail_has_its_style | covered | pass | 3 |
| A value has the style of a name | crates/mu-tui/tests/app.rs: a_value_has_the_style_of_a_name | covered | pass | 3 |
| The page of an entry with keys | crates/mu-tui/tests/app.rs: the_page_of_an_entry_with_keys | covered | pass | 3 |
| The page of an entry with an argument and no key | crates/mu-tui/tests/app.rs: the_page_of_an_entry_with_an_argument_and_no_key | covered | pass | 3 |
| The parts of the page have their styles | crates/mu-tui/tests/app.rs: the_parts_of_the_page_have_their_styles | covered | pass | 3 |
| A description longer than the detail area | crates/mu-tui/tests/app.rs: a_description_longer_than_the_detail_area | covered | pass | 3 |
| The labels of the page | crates/mu-tui/tests/app.rs: the_labels_of_the_page | covered | pass | 3 |
| The hint of the page | crates/mu-tui/tests/app.rs: the_hint_of_the_page | covered | pass | 3 |
| A layer changes the key of the hint | crates/mu-cli/tests/client.rs: a_layer_changes_the_key_of_the_hint | covered | pass | 3 |
| Esc returns to the help | crates/mu-tui/tests/update.rs: esc_returns_to_the_help | covered | pass | 3 |
| Enter on no match | crates/mu-tui/tests/update.rs: enter_on_no_match | covered | pass | 3 |
| Keys do nothing on the page | crates/mu-tui/tests/update.rs: keys_do_nothing_on_the_page | covered | pass | 3 |
| F1 on the page closes the view | crates/mu-tui/tests/update.rs: f1_on_the_page_closes_the_view | covered | pass | 3 |
| Ctrl+Shift+P on the page | crates/mu-tui/tests/update.rs: ctrl_shift_p_on_the_page | covered | pass | 3 |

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

- verify: Task 6.1 (line 36 of tasks.md) is this review, so it stays open and gets no open-task finding.
- verify: Task 6.2 (line 37 of tasks.md) runs /sb:suite-review and mise run check. The operation guidance of apply.json orders it after the implementation review passes, so it cannot be done before this review. It gets no open-task finding here, but it must be done before the archive.
- verify: The scenario A layer sets the argument part is tested through Model::apply_config with a theme table, not through a clients/global.toml file. The path from a layer file to the theme is the one that a_layer_sets_a_new_part covers through the binary.
- verify: All 9 verification runs exited 0. The covering runs for this batch are cargo nextest run -p mu-config --test theme, -p mu-cli --test config_store (the_parts_show_with_their_source), -p mu-cli --test client, and -p mu-tui --test app.
- verify: Task 6.1 is this review, so it stays open. Task 6.2 (suite-review and mise run check) is also open. The apply guidance says that it runs after the implementation review passes, so this batch raises no open-task finding for it. Batch 1 grades the change-wide checks.
- verify: the_labels_of_the_page compares group_row.find("Client") with keys_row.find("ctrl+c"). If both values were missing, both sides would be None and the column check would pass. the_page_of_an_entry_with_keys asserts that both values are present, so the scenario still holds.
- verify: the_page_does_not_shrink_the_view and a_filter_does_not_shrink_the_view read the frame from Modal::area. draw_modal draws the block at that same area (view.rs:182), so the check stands for the drawn frame.
- verify: The value of group on the page is a raw span in the modal style. No row part has a group value, and D5 gives it no style, so it gets no finding.
- verify: All nine verification runs passed (0 failed), including the update, app and client test files that hold every test cited here.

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
| R-15 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",4596] | fixed | dbd67e1699bef252c64a710e32640d6fcb5c8d58 | 3 |  |  | The scenario asks that the last cell inside the padding holds a rule cell. The test checks row.ends_with on a row that support::row_of trims at the end, so a rule that stops short of the padding still passes. The 120 by 200 draw does not check the last cell. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 69fc7fa427ee0e6d85be92283180f2d5843e1237 |
| crates/mu-cli/tests/config_store.rs | 372081e64d4f87b6b412b675404c2a1c5834288e |
| crates/mu-config/src/theme.rs | ac9dd4a59f61727740cf28fbfe4abc744639860d |
| crates/mu-config/tests/theme.rs | 00fd3abdfb79597c79b8df2174d7c3143aecf4c6 |
| crates/mu-tui/src/entry_view.rs | d88bf7f32d17edbd5c965cc9a2eb1f37b6f3530b |
| crates/mu-tui/src/update.rs | 4e98731345c2228c816113e2b756663cfabd9a39 |
| crates/mu-tui/src/view.rs | 9846811d58a69eba82e7d16628d7972e3af47429 |
| crates/mu-tui/tests/app.rs | 915f8318c67f5aeaf61077bf10fef95b193c4ea7 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | d7c3ab06d68a083653dfad511bd0f033912f5b9c |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 553bb3a67e41e9de208b55a1e041444a84386edd |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_page.snap | ea5eed444dd02912817e34b9ada2cdec6d191c6b |
| crates/mu-tui/tests/update.rs | 9259aa264cb64f1f578ce2488e1b27626bae8085 |
| docs/src/content/docs/contributing/tui-style.md | 9c2944babbf1daab1d83f2f3bf1476597c2423d4 |
| docs/src/content/docs/guides/client.md | 33a404c64dfc827e0f151a69b75e39b1dc6c180a |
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
