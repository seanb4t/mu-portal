---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-11-30T15:34:35+00:00
head: 1ae2376b7d3249f42f00ff1aa90e70a3d5e85dd2
round: 3
next_id: 21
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
| R-16 | verify | blocker | in-change | Task 7.2 is not done in apply.json. Its step is the suite review and the workspace checks, not this review or the archive, so the exception does not cover it. | tasks.md > 7. Review and checks — "- [ ] 7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run mise run check, and tick task 7.2. |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | the requirement 'The built-in styles of the entry view parts' is PARTIAL: The code sets every built-in value and draws the parts as the scenarios say, and the tests of 'A heading and a key' and 'A theme that changes the selection' hold. The only test of 'The selected row' checks the send-lines row weakly (ver-1), so that scenario is not proven. | review > requirement — "The built-in styles of the entry view parts" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'The view marks the match' is PARTIAL: The code holds both scenarios, and 'The matched characters' is asserted. The only test of 'No match' runs in the help layout, where Enter never runs, so its 'after Enter the modal still shows' cannot fail (ver-1). Run it in the palette to reach MET. | review > requirement — "The view marks the match" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The scenario says no cell of the send-lines row is reversed. The test only checks that not every cell of the row under send is reversed, and never checks that this row is send-lines. A selection that bleeds into some cells of the next row still passes. | crates/mu-tui/tests/app.rs:4553 — "let (first, second) = (reversed(area.y + 2), reversed(area.y + 3));" | Assert that no cell of row area.y + 3 inside the padding has Modifier::REVERSED, and that the text of that row starts with `send-lines `. |  |  | false-test |
| R-18 | verify | should-fix | in-change | The only test of the scenario 'No match' opens the help layout, where modal-run returns Run::Nothing before it reads the selection. So the check that the modal still shows after Enter cannot fail: a palette that ran something on the row `no match` would still pass. | crates/mu-tui/tests/update.rs:3128 — "open_help(&mut model);" | Open the palette in `no_match` (open_palette), or add a palette case beside the help one, so Enter on `no match` runs through the selection path of `EntryView::run`. |  |  | false-test |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-6 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-7 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-8 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-9 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-10 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-13 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-14 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-15 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e918697cac5d19778ccdf24c1ff5f7c2a9563f6d | 24a4bc2e0126b914671ddac8ffb080aeb5ef87b558815d4b1beba7b003e76bf0 | 7bb85ea767ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e2fe14a113e6898c2795a49655857016f3f7879a | af838c8d91c2961e4b64354adea2051be36f3d24ca764d21c533409723f7ef2c | b25071b80f06 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 1ae2376b7d3249f42f00ff1aa90e70a3d5e85dd2 | 54cd0746be43f6f4d7b87020f642cd723c00126ea7b8203da3d91c41f939d21a | 1854dd5eb041 | changes-requested | 5 | 0 | 0 | 7 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each front end runs an entry the same way | MET | crates/mu-tui/src/update.rs:1047 — "model.modal = None;"; crates/mu-tui/src/update.rs:1048 — "run_entry(model, entry, arg)"; crates/mu-tui/src/update.rs:948 — "if entry.edits {"; crates/mu-cli/tests/client.rs:877 — "for input in [&b"\\x0e"[..], b"/focus-next\\r"] {"; crates/mu-cli/tests/client.rs:4014 — "client.send(b"focus-next\\r");"; crates/mu-tui/tests/app.rs:1652 — "bad_command(&mut app, "/undo", "not a command"),"; crates/mu-tui/tests/update.rs:3166 — "run_in_palette(&mut model, "undo", "undo");" |  | 3 |
| Each entry has one group | MET | crates/mu-tui/src/registry.rs:104 — "pub group: Group,"; crates/mu-tui/src/registry.rs:71 — "pub const ALL: [Self; 9] = ["; crates/mu-tui/src/entry_view.rs:580 — ".filter(\|id\| id.entry().group == group)"; crates/mu-tui/tests/app.rs:1710 — "mu_tui::ENTRIES.iter().any(\|entry\| entry.group == group),"; crates/mu-tui/tests/update.rs:2940 — "let model = help_at(120, 200);" |  | 3 |
| The keys table binds a key to an entry | MET | crates/mu-tui/src/keymap.rs:258 — "pub fn with_bindings(context: KeyContext, bindings: &[(KeyName, Binding)]) -> Self {"; crates/mu-tui/src/keymap.rs:262 — "Binding::None => EntryId::of("ignore"),"; crates/mu-tui/src/config.rs:75 — "let keymap = Keymap::with_bindings(context, &bindings);"; crates/mu-cli/tests/client.rs:1321 — "async fn a_new_binding() {"; crates/mu-cli/tests/client.rs:1379 — "client.rows()[0].contains("[alpha/aria]"),"; crates/mu-cli/tests/client.rs:1397 — "assert_eq!(event.text, "hi!");" |  | 3 |
| The table keys.modal binds the keys of a modal | MET | crates/mu-config/src/entries.rs:155 — "both("commands"),"; crates/mu-tui/src/config.rs:78 — "KeyContext::Modal => self.modal_keymap = keymap,"; crates/mu-tui/src/update.rs:597 — "model.modal_keymap.get(&key)"; crates/mu-tui/src/update.rs:1021 — "Action::ModalRun => return modal_run(model),"; crates/mu-cli/tests/client.rs:3918 — "detail_shows(&client, "· open or close the help").await;"; crates/mu-cli/tests/client.rs:4007 — "assert!(!rows.iter().any(\|row\| row.contains("╭")), "{rows:#?}");"; crates/mu-cli/tests/config_store.rs:374 — "line("\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml").is_some()"; crates/mu-config/tests/keys.rs:199 — "fn the_palette_on_a_key_of_a_layer() {" |  | 3 |
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:372 — "if !entry.contexts.has(context) {"; crates/mu-config/src/layer.rs:378 — ""{value} does not run in a modal: keys.modal binds the modal entries, help, commands and quit""; crates/mu-config/src/layer.rs:195 — "reason: format!("{key} is no key context: the only table in keys is modal"),"; crates/mu-server/src/store.rs:372 — "let bindings = check_keys(context, table).map_err(\|error\| notice_of(error, context))?;"; crates/mu-cli/tests/config_store.rs:399 — "&["clients/global.toml", "alt+x", "modal-run"],"; crates/mu-config/tests/keys.rs:182 — "reason.starts_with("modal-run runs only in a modal")," |  | 3 |
| The keys table holds the panes context | MET | crates/mu-config/src/entries.rs:6 — "/// The panes, with no modal open. The table `[keys]` binds its keys."; crates/mu-tui/src/registry.rs:587 — "\|_\| Action::Palette,"; crates/mu-tui/src/entry_view.rs:163 — "(None, Layout::Palette) => "Commands","; crates/mu-cli/tests/client.rs:3986 — "rows.iter().any(\|row\| row.contains("╭Commands"))" |  | 3 |
| The content of a modal gives its size | MET | crates/mu-tui/src/modal.rs:98 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/src/modal.rs:101 — "x: screen.x + (screen.width - width) / 2,"; crates/mu-tui/src/entry_view.rs:219 — "(width, rows.len() + 1 + DETAIL_ROWS)"; crates/mu-tui/tests/app.rs:4280 — "(buffer[(2, 1)].symbol(), buffer[(37, 10)].symbol()),"; crates/mu-tui/tests/app.rs:4269 — "left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,"; crates/mu-tui/tests/app.rs:4296 — "corner.is_some_and(\|(x, y)\| x < 50 - 2 && y < 14 - 1)," |  | 3 |
| A modal scrolls its lines | MET | crates/mu-tui/src/modal.rs:134 — "} else if selected >= self.offset + rows {"; crates/mu-tui/src/modal.rs:125 — "inner.saturating_sub(1 + self.detail_rows(screen)).max(1)"; crates/mu-tui/src/view.rs:184 — "Line::styled(format!("{}-{last}/{count}", open.offset + 1), border).right_aligned(),"; crates/mu-tui/tests/update.rs:2726 — "offset(&model) > 0"; crates/mu-tui/tests/update.rs:2758 — "walked == "draft"" |  | 3 |
| A modal has its own key context | MET | crates/mu-tui/src/update.rs:597 — "model.modal_keymap.get(&key)"; crates/mu-tui/src/update.rs:614 — "&& (key.modifiers - Modifiers::SHIFT).is_empty()"; crates/mu-tui/src/update.rs:582 — "open.view.type_text(&line);"; crates/mu-tui/tests/update.rs:2517 — "(true, vec![], "> xyzpasted", "draft")"; crates/mu-cli/tests/client.rs:3877 — "assert_eq!(event.text, "draft");"; crates/mu-tui/tests/update.rs:2529 — "(true, Some("alpha/aria"))" |  | 3 |
| The default keys of the modal context | MET | crates/mu-tui/src/keymap.rs:242 — "(KeyCode::Enter, "modal-run"),"; crates/mu-tui/src/keymap.rs:248 — "keymap.bind(Self::palette_chord(), EntryId::of("commands"));"; crates/mu-tui/src/update.rs:1105 — "model.modal = None;"; crates/mu-tui/src/update.rs:953 — "if !entry.runs_in(KeyContext::Panes) {"; crates/mu-cli/tests/client.rs:3886 — "assert!(status.success(), "{status:?}");"; crates/mu-tui/tests/app.rs:1344 — "app.modal().is_none() && support::is_warning(&alert) && alert.contains("not sent yet"),"; crates/mu-tui/tests/update.rs:2537 — "input == "/modal-run" && effects.is_empty() && notice.contains("/modal-run")," |  | 3 |
| The modal closes before the alert bar | MET | crates/mu-tui/src/update.rs:1002 — ".is_some_and(\|open\| open.view.leave_step())"; crates/mu-tui/src/update.rs:1004 — "model.modal = None;"; crates/mu-tui/tests/update.rs:2556 — "assert_eq!((first, model.shows_an_alert()), ((true, true), false));" |  | 3 |
| A modal takes the mouse while it is open | MET | crates/mu-tui/src/update.rs:645 — "_ => return Vec::new(),"; crates/mu-tui/src/keymap.rs:250 — "keymap.bind_wheel(Wheel::Down, EntryId::of("modal-down"));"; crates/mu-tui/tests/update.rs:2687 — "assert_eq!((effects, open, model.input_id()), (vec![], true, first));"; crates/mu-tui/tests/app.rs:4411 — "before == after && !after.modifier.contains(Modifier::BOLD),"; crates/mu-tui/tests/update.rs:2695 — "selected(&model).starts_with("send-lines ")," |  | 3 |
| The entry view parts have a style | MET | crates/mu-config/src/theme.rs:112 — "Self::ModalHeading => "modal-heading","; crates/mu-config/src/theme.rs:115 — "Self::ModalSelected => "modal-selected","; crates/mu-tui/src/view.rs:165 — "let selected = crate::theme::patch(model.theme.style(Part::ModalSelected), truecolor);"; crates/mu-cli/tests/config_store.rs:1426 — ""theme.modal-selected.reverse = true # default","; crates/mu-cli/tests/config_store.rs:1427 — ""theme.modal-key.fg = \\"#e5c07b\\" # default"," |  | 3 |
| The built-in styles of the entry view parts | PARTIAL | crates/mu-config/src/theme.rs:433 — "(Part::ModalHeading, style("#c678dd", true, false)),"; crates/mu-config/src/theme.rs:439 — "reverse: Some(true),"; crates/mu-tui/src/view.rs:234 — ".set_style(row.intersection(list), selected);"; crates/mu-tui/src/entry_view.rs:418 — "spans.push(Span::styled(keys.clone(), styles.key));"; crates/mu-config/tests/theme.rs:142 — "assert_eq!(wanted.len(), Part::ALL.len());"; crates/mu-tui/tests/app.rs:4555 — "assert!(first && !second && row.starts_with("send "), "{row}");"; crates/mu-cli/tests/client.rs:4045 — ".is_some_and(\|cell\| cell.underline() && !cell.inverse())" | The code sets every built-in value and draws the parts as the scenarios say, and the tests of 'A heading and a key' and 'A theme that changes the selection' hold. The only test of 'The selected row' checks the send-lines row weakly (ver-1), so that scenario is not proven. | 3 |
| Help opens the entry view in the help layout | MET | crates/mu-tui/src/update.rs:1288 — "let view = EntryView::new(layout, &model.keymap, &model.modal_keymap);"; crates/mu-tui/src/entry_view.rs:576 — "for group in Group::ALL {"; crates/mu-tui/tests/update.rs:2928 — "title == "Help""; crates/mu-tui/tests/update.rs:2952 — ""Editor", "History", "Scroll", "Focus", "Worlds", "Panes", "Layouts", "Modal", "Client"" |  | 3 |
| Palette opens the entry view in the palette layout | MET | crates/mu-tui/src/entry_view.rs:432 — ".filter(\|id\| !(palette && is_modal(*id)))"; crates/mu-tui/tests/update.rs:2998 — "title(&model) == "Commands""; crates/mu-tui/tests/update.rs:3016 — "!palette.iter().any(\|row\| row.starts_with("modal-"))" |  | 3 |
| Help and palette close or switch the view | MET | crates/mu-tui/src/update.rs:1281 — "Some(open) if open.view.in_step() && layout == Layout::Palette => model.modal = None,"; crates/mu-tui/src/update.rs:1284 — "open.view.set_layout(layout);"; crates/mu-tui/tests/update.rs:3031 — "("Commands".to_owned(), "> lay".to_owned())"; crates/mu-tui/tests/update.rs:3223 — "("Help".to_owned(), "> conn".to_owned())"; crates/mu-tui/tests/update.rs:2989 — "assert!(model.modal().is_none() && model.arranges());" |  | 3 |
| A row shows the entry, its keys and its description | MET | crates/mu-tui/src/entry_view.rs:415 — "spans.push(Span::raw(pad(&name, self.columns.name + GAP)));"; crates/mu-tui/src/entry_view.rs:419 — "spans.push(Span::raw(pad(keys, self.columns.key + GAP)));"; crates/mu-tui/tests/app.rs:4527 — "assert!(send.is_some() && send == connect, "{send:?} {connect:?}");" |  | 3 |
| A row of the palette has no keys | MET | crates/mu-tui/src/entry_view.rs:376 — "self.row_line(row, styles, self.layout == Layout::Help)"; crates/mu-tui/tests/app.rs:4593 — "assert!(!send.contains("enter"), "{send}");" |  | 3 |
| The detail area shows the selected entry | MET | crates/mu-tui/src/entry_view.rs:395 — "let keys = if keys.is_empty() { "no key" } else { keys };"; crates/mu-tui/src/view.rs:249 — "let rule = Line::styled("─".repeat(usize::from(area.width)), styles.1);"; crates/mu-tui/tests/app.rs:4606 — "&& detail.starts_with("ctrl+c · leave the client")"; crates/mu-tui/tests/app.rs:4618 — "detail_of(&app, &buffer).starts_with("no key · set the layout of this device")," |  | 3 |
| The detail area follows the step and the size | MET | crates/mu-tui/src/entry_view.rs:385 — "Some(step) => Some(step.entry),"; crates/mu-tui/src/modal.rs:113 — "if inner >= 1 + DETAIL_ROWS + 2 {"; crates/mu-tui/tests/app.rs:4632 — "app.modal().unwrap().title() == "connect" && detail.starts_with("no key · connect a world"),"; crates/mu-tui/tests/app.rs:4646 — "assert!(!rule && area.height == 7, "{area:?}");" |  | 3 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/entry_view.rs:124 — "let keymap = if is_modal(id) { modal } else { panes };"; crates/mu-tui/src/keymap.rs:194 — "pub fn keys_of(&self, entry: EntryId) -> Vec<Chord> {"; crates/mu-tui/tests/update.rs:2970 — "send.contains("enter, ctrl+m") && next.contains("ctrl+n") && !next.contains("ctrl+n,"),"; crates/mu-cli/tests/client.rs:3949 — ".is_some_and(\|row\| row.contains("ctrl+n") && row.contains("alt+n"))"; crates/mu-cli/tests/client.rs:3967 — "assert!(!row.contains("ctrl+n"), "{row}");" |  | 3 |
| The filter takes the typed text | MET | crates/mu-tui/src/update.rs:614 — "&& (key.modifiers - Modifiers::SHIFT).is_empty()"; crates/mu-tui/src/view.rs:239 — "frame.set_cursor_position((column, filter_row.y));"; crates/mu-tui/tests/update.rs:3053 — "("> foc", "draft", vec![])"; crates/mu-tui/tests/app.rs:4657 — "assert_eq!((cursor.x, cursor.y), (area.x + 2 + 5, area.y + 1));"; crates/mu-cli/tests/client.rs:3976 — "help_closed(&client).await;" |  | 3 |
| Backspace and a paste edit the filter | MET | crates/mu-tui/src/update.rs:575 — "let line: String = clean"; crates/mu-tui/src/entry_view.rs:269 — "let Some((at, _)) = text.grapheme_indices(true).next_back() else {"; crates/mu-tui/tests/update.rs:3074 — "filter.contains("type to filter") && selected(&model).starts_with("send-lines "),"; crates/mu-tui/tests/update.rs:3093 — "assert_eq!(filter_row(&mut model), "> layout");" |  | 3 |
| The filter ranks the entries that match | MET | crates/mu-tui/src/entry_view.rs:544 — "let fuzzy = Pattern::parse(filter, CaseMatching::Smart, Normalization::Smart);"; crates/mu-tui/src/entry_view.rs:525 — "found.sort_by_key(\|(_, score, _)\| std::cmp::Reverse(*score));"; crates/mu-tui/tests/update.rs:3103 — "first_entry(&model).starts_with("disconnect") && !rows.iter().any(\|row\| row == "Worlds"),"; crates/mu-tui/tests/update.rs:3119 — "upper == ["no match"] && first_entry(&model).starts_with("undo ")," |  | 3 |
| The view marks the match | PARTIAL | crates/mu-tui/src/entry_view.rs:448 — "vec![Row::NoMatch]"; crates/mu-tui/src/entry_view.rs:422 — "spans.extend(marked(entry.description, start, matched, styles.matched));"; crates/mu-tui/tests/app.rs:4539 — "cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD)"; crates/mu-tui/tests/update.rs:3128 — "open_help(&mut model);" | The code holds both scenarios, and 'The matched characters' is asserted. The only test of 'No match' runs in the help layout, where Enter never runs, so its 'after Enter the modal still shows' cannot fail (ver-1). Run it in the palette to reach MET. | 3 |
| The view has a selection | MET | crates/mu-tui/src/entry_view.rs:459 — "self.selected = self.rows.iter().position(Row::selectable);"; crates/mu-tui/src/modal.rs:125 — "inner.saturating_sub(1 + self.detail_rows(screen)).max(1)"; crates/mu-tui/src/view.rs:234 — ".set_style(row.intersection(list), selected);"; crates/mu-tui/tests/update.rs:2818 — "selected(&model).starts_with(last) && shown,"; crates/mu-tui/tests/app.rs:4555 — "assert!(first && !second && row.starts_with("send "), "{row}");"; crates/mu-tui/tests/update.rs:2907 — "prop_assert!((open.offset()..open.offset() + shown).contains(&at));" |  | 3 |
| The move entries move the selection | MET | crates/mu-tui/src/entry_view.rs:314 — "ModalMove::Pages(count) => by(count, page_step(rows)),"; crates/mu-tui/src/entry_view.rs:321 — "now.saturating_add(delta.unsigned_abs()).min(end)"; crates/mu-tui/tests/update.rs:2776 — "first.starts_with("send ") && second.starts_with("send-lines ") && model.input() == "kept","; crates/mu-tui/tests/update.rs:2802 — "selected(&model).starts_with(&format!("{first_history} ")),"; crates/mu-tui/tests/update.rs:2855 — "offset(&model) == 0 && selected(&model) == first && first.starts_with("send "),"; crates/mu-tui/tests/update.rs:2708 — "selected(&model).starts_with("send-lines ")," |  | 3 |
| Enter runs the selected entry | MET | crates/mu-tui/src/entry_view.rs:347 — "if self.layout == Layout::Help {"; crates/mu-tui/src/entry_view.rs:351 — "Some(Row::Entry { id, .. }) if id.entry().arg.is_some() => Run::Step(*id),"; crates/mu-tui/src/update.rs:1047 — "model.modal = None;"; crates/mu-tui/src/update.rs:1048 — "run_entry(model, entry, arg)"; crates/mu-tui/tests/update.rs:3148 — "(true, vec![], "hi")"; crates/mu-tui/tests/update.rs:3158 — "(true, vec![], Some("beta/bryn"))"; crates/mu-tui/tests/update.rs:3184 — "assert_eq!(effects, [Effect::Quit]);" |  | 3 |
| The argument step asks for the argument | MET | crates/mu-tui/src/entry_view.rs:161 — "(Some(step), _) => step.entry.entry().name,"; crates/mu-tui/src/update.rs:1039 — ".map_or_else(Vec::new, \|arg\| candidates(model, arg.kind));"; crates/mu-tui/src/entry_view.rs:232 — "self.step.take().is_some()"; crates/mu-tui/tests/update.rs:3195 — "vec!["alpha/aria".to_owned(), "beta/bryn".to_owned()]"; crates/mu-tui/tests/update.rs:3209 — "&& filter_row(&mut model) == "> conn""; crates/mu-tui/tests/update.rs:3250 — "values.is_empty() && model.modal().is_none() && saved," |  | 3 |
| Enter in the argument step runs the entry | MET | crates/mu-tui/src/entry_view.rs:340 — "let arg = value.or_else(\|\| (!step.input.is_empty()).then(\|\| step.input.clone()));"; crates/mu-tui/src/entry_view.rs:343 — "None if required => Run::Nothing,"; crates/mu-tui/src/entry_view.rs:491 — "self.selected = self.rows.iter().position(Row::selectable);"; crates/mu-tui/tests/update.rs:3235 — "(true, vec![], Some("beta/bryn"))"; crates/mu-tui/tests/update.rs:3279 — "("pane-hide".to_owned(), vec![], before)"; crates/mu-tui/tests/update.rs:3294 — "&& alert.contains("zzz")"; crates/mu-tui/tests/update.rs:3264 — "vec![Effect::Disconnect {" |  | 3 |
| A move selects a value in the argument step | MET | crates/mu-tui/src/entry_view.rs:303 — "*selected = Some(places[if forward { 0 } else { end }]);"; crates/mu-tui/tests/update.rs:3310 — "(true, Some("alpha/aria"))"; crates/mu-tui/tests/update.rs:3322 — "(true, Some("beta/bryn"))" |  | 3 |
| The view keeps its size while the filter changes | MET | crates/mu-tui/src/modal.rs:55 — "let (width, height) = view.full_size();"; crates/mu-tui/src/entry_view.rs:219 — "(width, rows.len() + 1 + DETAIL_ROWS)"; crates/mu-tui/src/modal.rs:98 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/tests/app.rs:4469 — "assert_eq!(before, after);"; crates/mu-tui/tests/app.rs:4439 — "prop_assert_eq!(area, full.area(screen));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 3 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | covered | pass | 3 |
| The palette and a key give the same focus | crates/mu-cli/tests/client.rs: the_palette_and_a_key_give_the_same_focus | covered | pass | 3 |
| Each group holds an entry | crates/mu-tui/tests/app.rs: each_group_holds_an_entry; crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 3 |
| A new binding | crates/mu-cli/tests/client.rs: a_new_binding | covered | pass | 3 |
| The default keys stay | crates/mu-cli/tests/client.rs: the_default_keys_stay | covered | pass | 3 |
| A removed binding | crates/mu-cli/tests/client.rs: a_removed_binding | covered | pass | 3 |
| A binding replaces a default | crates/mu-cli/tests/client.rs: a_binding_replaces_a_default | covered | pass | 3 |
| None on a key with a modifier | crates/mu-cli/tests/client.rs: none_on_a_key_with_a_modifier | covered | pass | 3 |
| A rebound key closes the modal | crates/mu-cli/tests/client.rs: a_rebound_key_closes_the_modal | covered | pass | 3 |
| A removed modal key | crates/mu-cli/tests/client.rs: a_removed_modal_key | covered | pass | 3 |
| The source of a modal key | crates/mu-cli/tests/config_store.rs: the_source_of_a_modal_key | covered | pass | 3 |
| A modal key that runs the entry run | crates/mu-cli/tests/client.rs: a_modal_key_that_runs_the_entry_run | covered | pass | 3 |
| An entry of the panes in the modal table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_modal_table | covered | pass | 3 |
| A modal entry in the keys table | crates/mu-cli/tests/config_store.rs: a_modal_entry_in_the_keys_table | covered | pass | 3 |
| An unknown key context | crates/mu-cli/tests/config_store.rs: an_unknown_key_context | covered | pass | 3 |
| The palette on a key of a layer | crates/mu-cli/tests/client.rs: the_palette_on_a_key_of_a_layer | covered | pass | 3 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 3 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 3 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 3 |
| Page down in the help | crates/mu-tui/tests/update.rs: page_down_in_the_help | covered | pass | 3 |
| Down moves one line | crates/mu-tui/tests/update.rs: down_moves_one_line | covered | pass | 3 |
| Typed text does not reach the editor | crates/mu-tui/tests/update.rs: typed_text_does_not_reach_the_editor; crates/mu-cli/tests/client.rs: typed_text_does_not_reach_the_editor | covered | pass | 3 |
| An entry of the panes does nothing | crates/mu-tui/tests/update.rs: an_entry_of_the_panes_does_nothing | covered | pass | 3 |
| Ctrl+C still quits | crates/mu-cli/tests/client.rs: ctrl_c_still_quits | covered | pass | 3 |
| Ctrl+C with a text that waits closes the modal | crates/mu-tui/tests/app.rs: ctrl_c_with_a_text_that_waits_closes_the_modal | covered | pass | 3 |
| A modal entry is no command | crates/mu-tui/tests/update.rs: a_modal_entry_is_no_command | covered | pass | 3 |
| Esc closes the modal and keeps the alert bar | crates/mu-tui/tests/update.rs: esc_closes_the_modal_and_keeps_the_alert_bar | covered | pass | 3 |
| A click under the modal | crates/mu-tui/tests/update.rs: a_click_under_the_modal | covered | pass | 3 |
| A move over a rule | crates/mu-tui/tests/app.rs: a_move_over_a_rule | covered | pass | 3 |
| The wheel scrolls the modal | crates/mu-tui/tests/update.rs: the_wheel_scrolls_the_modal | covered | pass | 3 |
| The parts show with their source | crates/mu-cli/tests/config_store.rs: the_parts_show_with_their_source | covered | pass | 3 |
| The selected row | crates/mu-tui/tests/app.rs: the_selected_row | partial | pass | 3 |
| A heading and a key | crates/mu-tui/tests/app.rs: a_heading_and_a_key | covered | pass | 3 |
| A theme that changes the selection | crates/mu-cli/tests/client.rs: a_theme_that_changes_the_selection | covered | pass | 3 |
| /help opens the help layout | crates/mu-tui/tests/update.rs: slash_help_opens_the_help_layout | covered | pass | 3 |
| The groups are in order | crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 3 |
| Ctrl+Shift+P opens the palette | crates/mu-tui/tests/update.rs: ctrl_shift_p_opens_the_palette | covered | pass | 3 |
| The palette lists no modal entry | crates/mu-tui/tests/update.rs: the_palette_lists_no_modal_entry | covered | pass | 3 |
| F1 closes the help | crates/mu-tui/tests/update.rs: f1_closes_the_help | covered | pass | 3 |
| Switch from the help to the palette | crates/mu-tui/tests/update.rs: switch_from_the_help_to_the_palette | covered | pass | 3 |
| Ctrl+Shift+P closes the palette | crates/mu-tui/tests/update.rs: ctrl_shift_p_closes_the_palette | covered | pass | 3 |
| F1 in the argument step | crates/mu-tui/tests/update.rs: f1_in_the_argument_step | covered | pass | 3 |
| No help in arrange mode | crates/mu-tui/tests/update.rs: no_help_in_arrange_mode | covered | pass | 3 |
| The columns line up | crates/mu-tui/tests/app.rs: the_columns_line_up | covered | pass | 3 |
| The palette has no keys column | crates/mu-tui/tests/app.rs: the_palette_has_no_keys_column | covered | pass | 3 |
| The detail of the selected entry | crates/mu-tui/tests/app.rs: the_detail_of_the_selected_entry | covered | pass | 3 |
| An entry with no key | crates/mu-tui/tests/app.rs: an_entry_with_no_key | covered | pass | 3 |
| The detail in the argument step | crates/mu-tui/tests/app.rs: the_detail_in_the_argument_step | covered | pass | 3 |
| No detail in a small box | crates/mu-tui/tests/app.rs: no_detail_in_a_small_box | covered | pass | 3 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry | covered | pass | 3 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 3 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 3 |
| Typed text goes to the filter | crates/mu-tui/tests/update.rs: typed_text_goes_to_the_filter; crates/mu-cli/tests/client.rs: typed_text_does_not_reach_the_editor | covered | pass | 3 |
| A bound letter does not filter | crates/mu-cli/tests/client.rs: a_bound_letter_does_not_filter | covered | pass | 3 |
| Backspace removes a character | crates/mu-tui/tests/update.rs: backspace_removes_a_character | covered | pass | 3 |
| Backspace on an empty filter | crates/mu-tui/tests/update.rs: backspace_on_an_empty_filter | covered | pass | 3 |
| A paste with a carriage return | crates/mu-tui/tests/update.rs: a_paste_with_a_carriage_return | covered | pass | 3 |
| A paste goes to the filter | crates/mu-tui/tests/update.rs: a_paste_goes_to_the_filter | covered | pass | 3 |
| A filter in the help | crates/mu-tui/tests/update.rs: a_filter_in_the_help | covered | pass | 3 |
| Case does not matter | crates/mu-tui/tests/update.rs: case_does_not_matter | covered | pass | 3 |
| The matched characters | crates/mu-tui/tests/app.rs: the_matched_characters | covered | pass | 3 |
| No match | crates/mu-tui/tests/update.rs: no_match | partial | pass | 3 |
| End selects the last entry | crates/mu-tui/tests/update.rs: end_selects_the_last_entry | covered | pass | 3 |
| Down moves the selection | crates/mu-tui/tests/update.rs: down_moves_the_selection, down_moves_one_line | covered | pass | 3 |
| Down skips a heading | crates/mu-tui/tests/update.rs: down_skips_a_heading | covered | pass | 3 |
| Up at the first entry | crates/mu-tui/tests/update.rs: up_at_the_first_entry | covered | pass | 3 |
| The wheel moves the selection | crates/mu-tui/tests/update.rs: the_wheel_moves_the_selection | covered | pass | 3 |
| Enter in the help runs nothing | crates/mu-tui/tests/update.rs: enter_in_the_help_runs_nothing | covered | pass | 3 |
| Run an entry from the palette | crates/mu-tui/tests/update.rs: run_an_entry_from_the_palette | covered | pass | 3 |
| Run an editing entry | crates/mu-tui/tests/update.rs: run_an_editing_entry | covered | pass | 3 |
| Help from the palette | crates/mu-tui/tests/update.rs: help_from_the_palette | covered | pass | 3 |
| Quit from the palette | crates/mu-tui/tests/update.rs: quit_from_the_palette | covered | pass | 3 |
| The title of the step | crates/mu-tui/tests/update.rs: the_title_of_the_step | covered | pass | 3 |
| Esc returns to the list | crates/mu-tui/tests/update.rs: esc_returns_to_the_list | covered | pass | 3 |
| Pick a world | crates/mu-tui/tests/update.rs: pick_a_world | covered | pass | 3 |
| Text for a text argument | crates/mu-tui/tests/update.rs: text_for_a_text_argument | covered | pass | 3 |
| An optional argument left empty | crates/mu-tui/tests/update.rs: an_optional_argument_left_empty | covered | pass | 3 |
| A required argument left empty | crates/mu-tui/tests/update.rs: a_required_argument_left_empty | covered | pass | 3 |
| Text that matches no value | crates/mu-tui/tests/update.rs: text_that_matches_no_value | covered | pass | 3 |
| Down selects the first value | crates/mu-tui/tests/update.rs: down_selects_the_first_value | covered | pass | 3 |
| Up selects the last value | crates/mu-tui/tests/update.rs: up_selects_the_last_value | covered | pass | 3 |
| A filter does not shrink the view | crates/mu-tui/tests/app.rs: a_filter_does_not_shrink_the_view | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo deny check licenses`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked`
- exit 0: `cargo nextest run -p mu-config --test keys --locked`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/the_look_of_/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_group_holds_an_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked && mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --test app --locked`
- exit 0: `gh issue view 221 --json milestone,projectItems`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `rg -n 'nucleo-matcher' openspec/changes/entry-view/design.md`
- exit 0: `rg -n 'set_cursor_position' openspec/changes/entry-view/design.md`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_and_a_key_give_the_same_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_group_holds_an_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_groups_are_in_order)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_keys_stay)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_binding)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_binding_replaces_a_default)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_on_a_key_with_a_modifier)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rebound_key_closes_the_modal)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_modal_key)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_modal_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_modal_key_that_runs_the_entry_run)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_in_the_keys_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_context)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_on_a_key_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_modal_in_the_center)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_too_small_for_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_size_follows_a_resize)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=page_down_in_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_moves_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_entry_of_the_panes_does_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_still_quits)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_with_a_text_that_waits_closes_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_modal_entry_is_no_command)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_closes_the_modal_and_keeps_the_alert_bar)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_under_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_move_over_a_rule)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_wheel_scrolls_the_modal)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_parts_show_with_their_source)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_selected_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_heading_and_a_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_theme_that_changes_the_selection)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=slash_help_opens_the_help_layout)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=ctrl_shift_p_opens_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_palette_lists_no_modal_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=f1_closes_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=switch_from_the_help_to_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=ctrl_shift_p_closes_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=f1_in_the_argument_step)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_help_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_columns_line_up)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_palette_has_no_keys_column)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_detail_of_the_selected_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_entry_with_no_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_detail_in_the_argument_step)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_detail_in_a_small_box)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=typed_text_goes_to_the_filter)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bound_letter_does_not_filter)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=backspace_removes_a_character)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=backspace_on_an_empty_filter)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_paste_with_a_carriage_return)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_paste_goes_to_the_filter)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_filter_in_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=case_does_not_matter)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_matched_characters)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_match)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=end_selects_the_last_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_moves_the_selection)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_skips_a_heading)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=up_at_the_first_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_wheel_moves_the_selection)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=enter_in_the_help_runs_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=run_an_entry_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=run_an_editing_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=help_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=quit_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_title_of_the_step)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_returns_to_the_list)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=pick_a_world)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=text_for_a_text_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_optional_argument_left_empty)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_required_argument_left_empty)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=text_that_matches_no_value)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_selects_the_first_value)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=up_selects_the_last_value)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_filter_does_not_shrink_the_view)'`

## Dropped

None.

## Lens notes

- verify: The requirement 'Each front end runs an entry the same way' says the palette layout can run every entry, while clarify.md Q4 and D7 leave the modal entries out of the palette. The code follows Q4 (is_modal filter in EntryView::build). The wording of the spec reads wider than the ask; no scenario of this batch depends on it.
- verify: No single test asserts the entry rows under each heading of the drawn help view; the coupling rests on help_rows plus the registry test, the heading test, the snapshot the_look_of_the_help_modal (send under Editor) and slash_help_opens_the_help_layout (connect after Worlds).
- verify: Prior row R-3 (modal-run and modal-erase missing from the registry) is gone at head: both sit under Group::Modal after modal-bottom in crates/mu-tui/src/registry.rs, so it is not raised again.
- verify: Task 7.2 (suite-review) is open. The operation guidance runs it only after this implementation review passes, so this batch raises no open-task finding for it and leaves completeness to batch 1.
- verify: The four requirements of this batch rest mostly on code that predates the change (check_keys, key_tables, Keymap::with_bindings). The change adds commands, modal-run and modal-erase to entries.rs and changes the refusal text of keys.modal. The tests exercise both through the built binary.
- verify: The requirement 'The content of a modal gives its size' says the lines of the entry view are its filter row and the rows of its full help layout. EntryView::full_size (crates/mu-tui/src/entry_view.rs:219) also adds DETAIL_ROWS, as 'The view keeps its size while the filter changes' and design.md D9 ask. No scenario of the overlay requirement sees the 3 rows, because each one clamps to the margin. The overlay sentence could name the detail area so the two specs state one size.
- verify: Task 7.2 (suite-review) is open in apply.json. It belongs to no requirement of this batch, so batch 3 leaves the open-task finding to batch 1, as for rows that belong to no requirement. Task 7.1 is this review and stays open.
- verify: I1 is enforced in crates/mu-tui/src/update.rs, and its test no_input_reaches_a_pane_while_a_modal_is_open exists. Its generator has keys and pastes but no mouse events; the mouse half of I1 is pinned by a_click_under_the_modal, a_move_over_a_rule and the_wheel_scrolls_the_modal.
- verify: Task 7.2 (suite-review, mise run check) is open in apply.json. Task 7.1 is this review and stays open. The open-task finding for 7.2 is left to the batch that checks completeness, so it is not raised twice.
- verify: The app.rs color checks build the expected index with anstyle_lossy::rgb_to_xterm, which production theme::color also uses. The input is the spec literal, not a production value, and the_built_in_values in crates/mu-config/tests/theme.rs pins the exact RGB values, so this is not counted as a tautology.
- verify: The rule that modal-match and modal-selected add to the style of the cell under them holds in code: both go through theme::patch, which leaves unset fields alone, and view.rs applies modal-selected with Buffer::set_style. No scenario of this requirement pins the add itself.
- verify: Open tasks: 7.1 is this review and stays open while it runs. 7.2 (/sb:suite-review) is ordered by the apply operationGuidance to run after the implementation review passes, so it is not raised as open-task here.
- verify: unlisted-edge: a filter wider than the filter row. draw_modal sets the cursor only when the end column is inside the row (crates/mu-tui/src/view.rs:238), and the Paragraph shows the start of the filter, so the cursor and the end of a long filter do not show. 'The cursor of the terminal SHALL show at the end of the filter' does not hold there; Not covered names only wide characters.
- verify: D4 says 'Each time the view builds its rows, it reads the keymaps', but EntryView::new reads them once (crates/mu-tui/src/entry_view.rs:121) and build does not. The outcome D4 states, a new layer shows on the next open, still holds, so no finding.
- verify: D5 names EntryView::type_char; the code has EntryView::type_text, which also takes the paste. Same behaviour, name only.
- verify: The scenario 'The columns line up' checks the palette; the help layout keys column is pinned only by the snapshot the_look_of_the_help_modal, which shows the keys and descriptions in their own columns and rows cut at the right padding.
- verify: Task 7.2 (suite-review) is open in apply.json, but its operation guidance sequences it after this implementation review passes; completeness is left to batch 1, and this batch raises no open-task finding for it.
- verify: Prior rows R-9 (help from the palette cannot tell close-then-run from switch) and R-10 (Esc returns to the list selects the first match) are deferred and closed; the tests at head are as those rows describe, with no new evidence, so they are not raised again.
- verify: After End then Home in the help layout, fit leaves the offset at 1, so the heading Editor scrolls out of view while send is selected. This matches D6 (fewest lines) and the requirement (selected row in view), so it is no finding.
- verify: The view size is fixed in Modal::new from EntryView::full_size, which reads help_rows() alone; open_view switches the layout and open_step opens the step on the same Modal, so the frame keeps its size across layout and step changes too, though only the filter change has a test (R-7, deferred).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: A modal entry acts on the view"],"the user types `modal-down`, presses Enter, and then presses Backspace ten times"] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  | severity? should-fix 0.72 | pap-1: The scenario 'A modal entry acts on the view' expects send-lines selected after ten Backspaces, but each change of the filter puts the selection on the first entry, send.; ped-1: The THEN of 'A modal entry acts on the view' cannot hold: the ten Backspaces empty the filter, and a filter change puts the selection back on `send`, not `send-lines`. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: End selects the last entry"],"the last entry of the list is selected and shows in the view"] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  | severity? should-fix 0.72 | D9 puts the filter row inside the frame, but D1 and D6 keep rows_in_view, the clamp and the range of modal.rs, which count every inner row as a list row. The list then has one row less than the scroll thinks, so End leaves the last entry under the frame. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Scenario: Each group holds an entry"],"`modal-run` under `Modal` and `quit` under `Client`"] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No decision adds modal-run and modal-erase to the registry. D8 and task 3.1 add only palette there, yet the scenario needs modal-run under Modal, Keymap::modal calls EntryId::of on it, and a test pins the registry to the entry table in order. |
| R-4 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/entry-view/spec.md","Requirement: Enter runs the selected entry"],"A modal entry SHALL act on the view, and the view SHALL stay open."] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | pap-4: In the palette with modal-run selected, Enter runs modal-run on the view, and that runs the selected row, modal-run, again. Nothing in D7 stops the loop, and no scenario or Not covered item names it.; ped-2: Enter on the row of `modal-run` in the palette has no rule: acting on the view means running the selected row, which is `modal-run` again, so D7 recurses without end. No scenario or Not covered line names it. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: Enter in the argument step runs the entry"],"Text in the input SHALL select the first value that matches it."] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No test types text in the step of a listed argument that matches no value. Then no value is selected and Enter must run with the text. Every planned step test either matches a value, has no list, or leaves the input empty. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: The selection is always on a row of an entry or of a value, and that row is in view. In the argument step with an empty input, it can also be on no row."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | I2 is false at its edges: with `no match`, with step text that matches no value, with a text argument, and on a frame with room for the filter row and no list row, nothing selectable is in view. Its property test fails a correct build there, or skips those inputs. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: The frame of the view keeps its size while the filter, the layout or the step changes."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | I3 names the layout and the step, but its tests change only the filter. A switch to the help and an open argument step, whose value list is short, are the edges that would shrink a frame sized from its rows. `the_frame_stays_inside_the_margin` builds a Modal from lines and cannot type a filter. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. Registry, groups and keys"],"Make sure that it passes and fails with the group of `quit` moved to Modal."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The mutation in task 3.1 moves `quit` out of Client, which still holds three entries, so the test fails on the named-entry check and never proves that an empty group fails. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: Help from the palette"],"a modal with the title `Help` shows"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | 'Help from the palette' passes without the close that the requirement asks for: `help` with the palette open switches the layout and gives the title `Help` too. The test cannot tell 'close, then run' from 'switch'. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: Esc returns to the list"],"the row of `connect` is selected"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | 'Esc returns to the list' selects `connect`, the first match of `conn`, so a step close that rebuilds the rows and resets the selection still passes. D1 rebuilds the rows on each change of the step. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/entry-view/spec.md","Requirement: Backspace and a paste edit the filter"],"A paste SHALL add its first line to the end of the filter."] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | The paste test uses one form of line break. A terminal pastes `\\r` or `\\r\\n`, a paste can start with a line break, and it can hold a tab or a control character. Only `clean_paste` handles these, and no task names it for the filter. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: Backspace and a paste edit the filter"],"With an empty filter, `modal-erase` SHALL do nothing."] | resolved | resolved in round 3 from fixed e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No test presses Backspace on an empty filter. That is the edge of the rule, and a no-op erase that counts as a filter change would also move the selection back to the first row. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The view state and its input"],"`ctrl_c_still_quits` and `ctrl_c_with_a_text_that_waits_closes_the_modal` still pass. Verify with `cargo nextest run -p mu-tui --test update --locked`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.74 | Task 4.4 checks ctrl_c_still_quits and ctrl_c_with_a_text_that_waits_closes_the_modal with --test update, but they are in mu-cli/tests/client.rs and mu-tui/tests/app.rs, so its verify step runs neither. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","6. The built binary and the docs"],"Change `a_removed_modal_key` and `typed_text_does_not_reach_the_editor` in the same file to the new scenarios."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.67 | Task 6.1 says to change a_removed_modal_key and typed_text_does_not_reach_the_editor in the same file as config_store.rs, but both are in mu-cli/tests/client.rs. Its verify runs only --test client, so the_parts_show_with_their_source in config_store.rs does not run. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"A layer that binds a plain letter in `[keys.modal]` loses that letter in the filter. The guide says so."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.72 | The mitigation of the shared-keys risk is that the guide says so, but no task tells the guide to say that a letter bound in [keys.modal] cannot be typed in the filter. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Review and checks"],"- [ ] 7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | dc8d9fbb75d7e4ccc7e385838accfa2526392b00 | 3 |  |  | Task 7.2 is not done in apply.json. Its step is the suite review and the workspace checks, not this review or the archive, so the exception does not cover it. |
| R-17 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",4553] | fixed | 88eb21cead7c2ecb667ee8e820aabccd05f22471 | 3 |  |  | The scenario says no cell of the send-lines row is reversed. The test only checks that not every cell of the row under send is reversed, and never checks that this row is send-lines. A selection that bleeds into some cells of the next row still passes. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",3128] | fixed | 88eb21cead7c2ecb667ee8e820aabccd05f22471 | 3 |  |  | The only test of the scenario 'No match' opens the help layout, where modal-run returns Run::Nothing before it reads the selection. So the check that the modal still shows after Enter cannot fail: a palette that ran something on the row `no match` would still pass. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The built-in styles of the entry view parts"] | fixed | 88eb21cead7c2ecb667ee8e820aabccd05f22471 | 3 |  |  | the requirement 'The built-in styles of the entry view parts' is PARTIAL: The code sets every built-in value and draws the parts as the scenarios say, and the tests of 'A heading and a key' and 'A theme that changes the selection' hold. The only test of 'The selected row' checks the send-lines row weakly (ver-1), so that scenario is not proven. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The view marks the match"] | fixed | 88eb21cead7c2ecb667ee8e820aabccd05f22471 | 3 |  |  | the requirement 'The view marks the match' is PARTIAL: The code holds both scenarios, and 'The matched characters' is asserted. The only test of 'No match' runs in the help layout, where Enter never runs, so its 'after Enter the modal still shows' cannot fail (ver-1). Run it in the palette to reach MET. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 496eced9cbf76440a6b7cd648d1e45212dda9248 |
| Cargo.toml | 5463ee2d3294a00cbbdb268659728df89fd0be3d |
| crates/mu-cli/tests/client.rs | cb9ac8c5e3220ca7a670b5fa56afd7dc0eba2882 |
| crates/mu-cli/tests/config_store.rs | 88a80b0b69d06deb938169e4f8f1b06947c4ddce |
| crates/mu-cli/tests/workspace_boundary.rs | ad611a88d1d15d094ca1693782c772e116550f82 |
| crates/mu-config/src/entries.rs | 93bd380533c05e743c14c8c20c67b86889a9e9f0 |
| crates/mu-config/src/layer.rs | 381c7ab1b47aa0c59edd0ddefe43cbc3bb6ac94d |
| crates/mu-config/src/theme.rs | 11c9cf9e0ad70c23f5167da91404e9cee085eb98 |
| crates/mu-config/tests/keys.rs | a6e15e11f7350d3efb0ecb3d7faea7acbb462e17 |
| crates/mu-config/tests/theme.rs | 9c64f8067f4d050a4aa7b6240fbbb87f75b43f1b |
| crates/mu-tui/Cargo.toml | 2b05a3802c7086a85599425fa0b041ee2bb3bb46 |
| crates/mu-tui/src/entry_view.rs | 0c3b2ff33501a602a07a4e71b53111169124ab8b |
| crates/mu-tui/src/keymap.rs | 8b69ab2aa27d0aa454591e4dd69f8dd8fad22996 |
| crates/mu-tui/src/lib.rs | 6b623ac780a650f473e8c4ea1cfdc5f4a2064e1a |
| crates/mu-tui/src/modal.rs | 15683523210f76fdd3d5559bf8694e491c464a45 |
| crates/mu-tui/src/registry.rs | 10e9270402e3471704a60729d758986a5da80a66 |
| crates/mu-tui/src/update.rs | ef8fe8c49dd3892c84dc23b1ac3c3069e3a1c1b3 |
| crates/mu-tui/src/view.rs | 1fa4cbc66a5f3f261db0f71f7eb81066393a0e5b |
| crates/mu-tui/tests/app.rs | 6de262c9d8708415f0e76886e0c5ad5aa2305f13 |
| crates/mu-tui/tests/keymap.rs | 540a0db262ec2fc8f0b577dc44bab82de2d1e181 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 885720314bc20e1eb1697a0f24b2b062ffe9afeb |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | c8d02fc8db5bb8bdc106a32e75e6bc09f14dadf9 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | 6440094918a06247683034c3c2af78f5b05be318 |
| crates/mu-tui/tests/update.proptest-regressions | fd50a8126cb1010fffdd49845783fc05ec211ca0 |
| crates/mu-tui/tests/update.rs | 98866e2740e938cc74f70449391d9e9c62e9b465 |
| deny.toml | c62ebb00a8041fa4ace15bc6a35e5f2de7860ad3 |
| docs/src/content/docs/contributing/tui-style.md | 5128c694621b4bbb44d47f5d3f68fea5465059cb |
| docs/src/content/docs/guides/client.md | a7731b2cda0bc55cc1761ebd891d9228f5fb91a0 |
| openspec/changes/entry-view/.openspec.yaml | a5bd3a98eab2d6e5fdf5a5e24b4355dafce0c4c6 |
| openspec/changes/entry-view/clarify.md | 138719c534a5f55ae91374ef372d5690c74bb7ae |
| openspec/changes/entry-view/design.md | e0f74d571e1e5428fd1a8df96867bcce93bd604e |
| openspec/changes/entry-view/proposal.md | ccbea6d891e647d39ae53b07193013aeac7a6c29 |
| openspec/changes/entry-view/specs/client-commands/spec.md | b357b3c9138add00b813d8f3780e5829620172ed |
| openspec/changes/entry-view/specs/client-config/spec.md | 49afc2c9b7965e863d4be1175679aa626a285fcb |
| openspec/changes/entry-view/specs/client-overlay/spec.md | b5eea452d4a724dc1265923828b89eb1e24bf745 |
| openspec/changes/entry-view/specs/client-theme/spec.md | 3de7b9cd051b0ade1cdc969860660326a2302781 |
| openspec/changes/entry-view/specs/entry-view/spec.md | c73d3e49daefa4953a8eedf9b030b2691a4e3f35 |
| openspec/changes/entry-view/tasks.md | sha256:978be775aaf5014db0ec7126473be9aae19c99bbc69d879559e1572f06f19cc3 |
| openspec/review.json | absent |

## Plan review (2026-11-30)

Verdict approve at head e2fe14a113e6898c2795a49655857016f3f7879a.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
