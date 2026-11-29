---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-11-29T20:46:54+00:00
head: b2c3163682bd97173df1ae2ff46dc09eec067ce3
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
| R-14 | verify | should-fix | in-change | slash_help_opens_the_modal checks that help adds no reply by looking for the connect line in the rows of main after Esc. connect is followed by 25 entries in ENTRIES, and main on the 80 by 24 screen of block_rows shows fewer than 22 rows. If help still wrote one reply per entry, the connect line would scroll out of view and the test would still pass. No other test checks the clause that help adds no reply. | crates/mu-tui/tests/update.rs:2703 — "&& !rows.iter().any(\|row\| row.contains("connect [world]: "))," | Assert that the rows of main are the same before /help and after Esc, or check for the line of the last entry (quit), which stays in view if help replies. |  |  | false-test |
| R-15 | verify | should-fix | in-change | down_moves_one_line types an empty text and sends nothing first, so its check that the editor keeps its text cannot fail on a walk of the history: with no history and an empty editor, history-next leaves the input empty. The scenario names an editor that keeps its text and a history that is not walked. | crates/mu-tui/tests/update.rs:2638 — "type_text(&mut model, "");" | In down_moves_one_line, send a text and type a second text before F1, as the property test does, and assert that the editor still holds the second text after Down and Esc. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5615b6b9bd7f8a3edbefd47467f77afb1b7c2aca | aab810d062a9647790e8b4f1773807374416fa81c4b07ba9cdb8544585b05b4d | 9b60861b078f | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 273e0e7dee34f00fd58878b439d47da2cd89d716 | f364297fecbb15828f454f278f1a66d6f4d28942e1f86859725e03bed21900b9 | eb882b3da4fe | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | b2c3163682bd97173df1ae2ff46dc09eec067ce3 | a4a9a07df132b9df3ceb17ed5b98f2083578ba09593941d418a04aeb6298969b | eb882b3da4fe | approve-with-notes | 2 | 0 | 0 | 13 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One registry names each entry | MET | crates/mu-tui/src/update.rs:1191 — "for entry in crate::registry::ENTRIES {"; crates/mu-tui/src/update.rs:1208 — "model.modal = Some(Modal::new(ModalKind::Help, "Help".to_owned(), lines));"; crates/mu-tui/src/update.rs:577 — "Some(entry) => run_entry(model, entry, None),"; crates/mu-tui/src/update.rs:912 — "if !entry.runs_in(KeyContext::Panes) {"; crates/mu-tui/tests/app.rs:1689 — "assert_eq!(run_command(&mut app, "/help"), []);"; crates/mu-tui/tests/app.rs:1691 — "(help_has(&app, "connect"), help_has(&app, "focus-next")),"; crates/mu-tui/tests/update.rs:1216 — "mu_tui::candidates(&model, mu_tui::ArgKind::Block),"; crates/mu-tui/tests/keymap.rs:141 — "assert_eq!(table, registry);" |  | 3 |
| Quit by command | MET | crates/mu-tui/src/update.rs:866 — "let quit = EntryId::of("quit");"; crates/mu-tui/src/update.rs:880 — "model.quit_arm = Some(QuitArm::Command);"; crates/mu-tui/src/update.rs:1001 — "if waiting == 0 \|\| model.quit_arm.is_some() {"; crates/mu-cli/tests/client.rs:891 — "assert!(status.success(), "{status:?}");"; crates/mu-cli/tests/client.rs:892 — "assert_eq!(session.client.list_worlds().await.unwrap().len(), 2);"; crates/mu-cli/tests/client.rs:951 — "last_hint_holds(rows, waiting)"; crates/mu-tui/tests/app.rs:1657 — "assert_eq!(run_command(&mut app, "/help"), []);"; crates/mu-tui/tests/app.rs:1658 — "assert!(help_has(&app, "connect"));" |  | 3 |
| The table keys.modal binds the keys of a modal | MET | crates/mu-config/src/layer.rs:158 — "KeyValue::Table(table) if key == MODAL_TABLE => table.clone_into(&mut tables.modal),"; crates/mu-server/src/store.rs:631 — "modal_bindings: keys.modal.into_iter().collect(),"; crates/mu-tui/src/keymap.rs:212 — "Binding::None => EntryId::of("ignore"),"; crates/mu-tui/src/config.rs:78 — "KeyContext::Modal => self.modal_keymap = keymap,"; crates/mu-cli/src/config_verb.rs:189 — "source(&context.path(&binding.key))"; crates/mu-cli/tests/client.rs:3886 — "with_layer(&["alpha/aria"], "[keys.modal]\\n\\"f2\\" = \\"modal-close\\"\\n").await;"; crates/mu-cli/tests/client.rs:3903 — "rows.iter().any(\|row\| row.contains("20-39/"))"; crates/mu-cli/tests/config_store.rs:374 — "line("\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml").is_some()" |  | 3 |
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:339 — "if !entry.contexts.has(context) {"; crates/mu-config/src/layer.rs:162 — "reason: format!("{key} is no key context: the only table in keys is modal"),"; crates/mu-server/src/store.rs:372 — "let bindings = check_keys(context, table).map_err(\|error\| notice_of(error, context))?;"; crates/mu-cli/tests/config_store.rs:390 — "&["clients/global.toml", "ctrl+n", "focus-next"],"; crates/mu-cli/tests/config_store.rs:402 — "&["clients/global.toml", "alt+x", "modal-close"],"; crates/mu-cli/tests/config_store.rs:409 — "stderr_has(&show_dir(&dir).await, &["clients/global.toml", "arrange"]);"; crates/mu-config/tests/keys.rs:173 — "reason.starts_with("focus-next does not run in a modal")," |  | 3 |
| A reply shows only in the notices output | MET | crates/mu-tui/src/update.rs:647 — "model.reply(&format!("layouts: {}", names.join(", ")));"; crates/mu-tui/src/model.rs:1177 — "self.add_line(&owner, Kind::Info, text);"; crates/mu-tui/src/update.rs:1208 — "model.modal = Some(Modal::new(ModalKind::Help, "Help".to_owned(), lines));"; crates/mu-tui/tests/update.rs:2249 — "assert!(shows(&mut model, support::INFO, "layouts: default"));"; crates/mu-tui/tests/update.rs:2254 — "statusline.starts_with("alpha/aria") && !statusline.contains("layouts:"),"; crates/mu-tui/tests/update.rs:1366 — "[Effect::ListLayouts { next: false }]" |  | 3 |
| A modal draws over the panes and moves none | MET | crates/mu-tui/src/view.rs:136 — "draw_modal(model, frame);"; crates/mu-tui/src/view.rs:188 — "frame.render_widget(Clear, area);"; crates/mu-tui/tests/app.rs:4219 — "before_rects == after_rects && moved.is_empty() && !area.is_empty(),"; crates/mu-cli/tests/client.rs:3849 — "rows.iter().any(\|row\| row.contains("You say, \\"later\\""))" |  | 3 |
| The content of a modal gives its size | MET | crates/mu-tui/src/modal.rs:94 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/src/modal.rs:97 — "x: screen.x + (screen.width - width) / 2,"; crates/mu-tui/tests/app.rs:4243 — "(buffer[(2, 1)].symbol(), buffer[(37, 10)].symbol()),"; crates/mu-tui/tests/app.rs:4232 — "left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,"; crates/mu-tui/tests/app.rs:4259 — "corner.is_some_and(\|(x, y)\| x < 50 - 2 && y < 14 - 1)," |  | 3 |
| A modal has a frame and a title | MET | crates/mu-tui/src/view.rs:166 — ".border_type(BorderType::Rounded)"; crates/mu-tui/src/view.rs:168 — ".title(Line::styled(open.title.clone(), title));"; crates/mu-tui/tests/app.rs:4298 — "buffer[(area.x, area.y)].symbol() == "╭""; crates/mu-tui/tests/app.rs:4301 — "&& title.modifier.contains(Modifier::BOLD)" |  | 3 |
| A modal scrolls its lines | MET | crates/mu-tui/src/modal.rs:137 — "ModalMove::Pages(count) => moved(self.offset, by(count, page_step(rows))),"; crates/mu-tui/src/view.rs:172 — "Line::styled(format!("{}-{last}/{count}", open.offset + 1), border).right_aligned(),"; crates/mu-tui/tests/update.rs:2630 — "offset(&model) == 19 && first == twentieth && bottom.contains("20-"),"; crates/mu-tui/tests/update.rs:2640 — "assert_eq!((offset(&model), model.input().as_str()), (1, ""));" |  | 3 |
| A scroll stays inside the lines of a modal | MET | crates/mu-tui/src/modal.rs:117 — "self.offset = self.offset.min(self.last_offset(rows));"; crates/mu-tui/src/view.rs:160 — "open.clamp(rows);"; crates/mu-tui/tests/update.rs:2659 — "offset(&model) == count - rows"; crates/mu-tui/tests/update.rs:2684 — "assert!(offset(&model) == 0 && !bottom.contains('/'), "{bottom}");"; crates/mu-tui/tests/app.rs:4277 — "app.modal().unwrap().offset() == 0 && empty == 0 && first == line," |  | 3 |
| A modal has its own key context | MET | crates/mu-tui/src/update.rs:576 — "return match model.modal_keymap.get(&key) {"; crates/mu-tui/src/update.rs:563 — "if model.modal.is_none() {"; crates/mu-tui/tests/update.rs:2442 — "(true, vec![], "draft")"; crates/mu-tui/tests/update.rs:2576 — "prop_assert_eq!(&(model.input(), model.focused().map(str::to_owned)), &before);"; crates/mu-cli/tests/client.rs:3871 — "assert_eq!(event.text, "draft");" |  | 3 |
| The default keys of the modal context | MET | crates/mu-tui/src/keymap.rs:187 — "(KeyCode::Escape, "modal-close"),"; crates/mu-tui/src/keymap.rs:198 — "keymap.bind(Chord::ctrl('c'), EntryId::of("quit"));"; crates/mu-tui/src/update.rs:912 — "if !entry.runs_in(KeyContext::Panes) {"; crates/mu-cli/tests/client.rs:3880 — "assert!(status.success(), "{status:?}");"; crates/mu-tui/tests/update.rs:2462 — "input == "/modal-close" && effects.is_empty() && notice.contains("/modal-close"),"; crates/mu-tui/tests/keymap.rs:319 — "assert!(same_pairs(&tables[1], &modal), "{:?}", tables[1]);" |  | 3 |
| The modal closes before the alert bar | MET | crates/mu-tui/src/update.rs:955 — "Action::ModalClose => model.modal = None,"; crates/mu-tui/tests/update.rs:2481 — "assert_eq!((first, model.shows_an_alert()), ((true, true), false));" |  | 3 |
| A modal takes the mouse while it is open | MET | crates/mu-tui/src/update.rs:600 — "if model.modal.is_some() {"; crates/mu-tui/src/update.rs:606 — "return match model.modal_keymap.wheel(step) {"; crates/mu-tui/tests/update.rs:2610 — "assert_eq!((effects, open, model.input_id()), (vec![], true, first));"; crates/mu-tui/tests/update.rs:2617 — "assert_eq!(offset(&model), 1);"; crates/mu-tui/tests/app.rs:4373 — "before == after && !after.modifier.contains(Modifier::BOLD)," |  | 3 |
| Help opens the help modal | MET | crates/mu-tui/src/update.rs:1208 — "model.modal = Some(Modal::new(ModalKind::Help, "Help".to_owned(), lines));"; crates/mu-tui/src/update.rs:1187 — "model.modal = None;"; crates/mu-tui/tests/update.rs:2703 — "&& !rows.iter().any(\|row\| row.contains("connect [world]: ")),"; crates/mu-tui/tests/update.rs:2713 — "assert!(model.modal().is_none());"; crates/mu-tui/tests/update.rs:2722 — "assert!(model.modal().is_none() && model.arranges());" |  | 3 |
| Each part of the chrome has a style | MET | crates/mu-config/src/theme.rs:56 — "pub const ALL: [Self; 17] = ["; crates/mu-config/src/theme.rs:96 — "Self::ModalBackdrop => "modal-backdrop","; crates/mu-tui/src/view.rs:157 — "frame.buffer_mut().set_style(screen, backdrop);"; crates/mu-tui/src/view.rs:188 — "frame.render_widget(Clear, area);"; crates/mu-cli/tests/client.rs:3359 — "wait_cells(&client, "[alpha/aria]", \|look\| {"; crates/mu-cli/tests/client.rs:3382 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:3403 — "wait_cells(&client, "[main]", \|look\| look.fg == ACCENT && look.bold).await;"; crates/mu-cli/tests/client.rs:3450 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" |  | 3 |
| The built-in styles of the modal parts | MET | crates/mu-config/src/theme.rs:410 — "(Part::Modal, style("#9da5b4", false, false)),"; crates/mu-config/src/theme.rs:412 — "(Part::ModalTitle, style("#61afef", true, false)),"; crates/mu-tui/src/theme.rs:74 — "pub fn patch(theme: &Style, truecolor: bool) -> style::Style {"; crates/mu-tui/src/view.rs:148 — "crate::theme::patch(model.theme.style(Part::ModalBackdrop), model.caps.truecolor);"; crates/mu-config/tests/theme.rs:123 — "(Part::ModalBackdrop, Style::default()),"; crates/mu-tui/tests/app.rs:4325 — ".all(\|cell\| cell.fg == Color::Red && !cell.modifier.contains(Modifier::DIM)),"; crates/mu-tui/tests/app.rs:4351 — "assert_eq!((plain, dim), (0, 0));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the entries | crates/mu-tui/tests/app.rs: help_lists_the_entries | covered | pass | 3 |
| An entry takes the id of a block | crates/mu-tui/tests/update.rs: a_block_argument_lists_the_ids_of_the_plan | covered | pass | 3 |
| Quit | crates/mu-cli/tests/client.rs: quit_by_command | covered | pass | 3 |
| Quit twice while a text waits | crates/mu-cli/tests/client.rs: quit_twice_while_a_text_waits | covered | pass | 3 |
| Another command cancels the quit | crates/mu-cli/tests/client.rs: another_command_cancels_the_quit | covered | pass | 3 |
| A command with no world in focus | crates/mu-tui/tests/app.rs: a_command_with_no_world_in_focus | covered | pass | 3 |
| A rebound key closes the modal | crates/mu-cli/tests/client.rs: a_rebound_key_closes_the_modal | covered | pass | 3 |
| A removed modal key | crates/mu-cli/tests/client.rs: a_removed_modal_key | covered | pass | 3 |
| The source of a modal key | crates/mu-cli/tests/config_store.rs: the_source_of_a_modal_key | covered | pass | 3 |
| An entry of the panes in the modal table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_modal_table | covered | pass | 3 |
| A modal entry in the keys table | crates/mu-cli/tests/config_store.rs: a_modal_entry_in_the_keys_table | covered | pass | 3 |
| An unknown key context | crates/mu-cli/tests/config_store.rs: an_unknown_key_context | covered | pass | 3 |
| The list of the layouts | crates/mu-tui/tests/update.rs: the_list_of_the_layouts | covered | pass | 3 |
| The panes keep their place | crates/mu-tui/tests/app.rs: the_panes_keep_their_place; crates/mu-cli/tests/client.rs: the_panes_keep_their_place | covered | pass | 3 |
| Events still show under the modal | crates/mu-cli/tests/client.rs: events_still_show_under_the_modal | covered | pass | 3 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 3 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 3 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 3 |
| The frame of the help | crates/mu-tui/tests/app.rs: the_frame_of_the_help | covered | pass | 3 |
| Page down in the help | crates/mu-tui/tests/update.rs: page_down_in_the_help | covered | pass | 3 |
| Down moves one line | crates/mu-tui/tests/update.rs: down_moves_one_line; crates/mu-tui/tests/update.rs: no_input_reaches_a_pane_while_a_modal_is_open | covered | pass | 3 |
| The scroll stops at the end | crates/mu-tui/tests/update.rs: the_scroll_stops_at_the_end | covered | pass | 3 |
| Up at the first line | crates/mu-tui/tests/update.rs: up_at_the_first_line | covered | pass | 3 |
| A modal that fits does not scroll | crates/mu-tui/tests/update.rs: a_modal_that_fits_does_not_scroll | covered | pass | 3 |
| A resize after the end | crates/mu-tui/tests/app.rs: a_resize_after_the_end | covered | pass | 3 |
| Typed text does not reach the editor | crates/mu-tui/tests/update.rs: typed_text_does_not_reach_the_editor; crates/mu-cli/tests/client.rs: typed_text_does_not_reach_the_editor | covered | pass | 3 |
| An entry of the panes does nothing | crates/mu-tui/tests/update.rs: an_entry_of_the_panes_does_nothing | covered | pass | 3 |
| Ctrl+C still quits | crates/mu-cli/tests/client.rs: ctrl_c_still_quits | covered | pass | 3 |
| A modal entry is no command | crates/mu-tui/tests/update.rs: a_modal_entry_is_no_command | covered | pass | 3 |
| Esc closes the modal and keeps the alert bar | crates/mu-tui/tests/update.rs: esc_closes_the_modal_and_keeps_the_alert_bar | covered | pass | 3 |
| A click under the modal | crates/mu-tui/tests/update.rs: a_click_under_the_modal | covered | pass | 3 |
| A move over a rule | crates/mu-tui/tests/app.rs: a_move_over_a_rule | covered | pass | 3 |
| The wheel scrolls the modal | crates/mu-tui/tests/update.rs: the_wheel_scrolls_the_modal | covered | pass | 3 |
| /help opens the modal | crates/mu-tui/tests/update.rs: slash_help_opens_the_modal | covered | pass | 3 |
| F1 closes the help | crates/mu-tui/tests/update.rs: f1_closes_the_help | covered | pass | 3 |
| No help in arrange mode | crates/mu-tui/tests/update.rs: no_help_in_arrange_mode | covered | pass | 3 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 3 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 3 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 3 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 3 |
| The built-in backdrop changes no cell | crates/mu-tui/tests/app.rs: the_built_in_backdrop_changes_no_cell | covered | pass | 3 |
| A backdrop that dims | crates/mu-tui/tests/app.rs: a_backdrop_that_dims | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 231 --json milestone,projectItems`
- exit 0: `rg -n 'ratatui' openspec/changes/client-overlay/design.md`
- exit 0: `rg -n 'keys.modal' openspec/changes/client-overlay/design.md`
- exit 0: `cargo nextest run -p mu-config --test keys --locked`
- exit 0: `cargo nextest run -p mu-proto -p mu-server -p mu-cli --test config_store --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/the_look_of_.*help_modal/)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked && mise run docs:check`
- exit 0: `mise run docs:check`
- exit 0: `rg -n '^verdict:' openspec/changes/client-overlay/review.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rebound_key_closes_the_modal)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_modal_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=another_command_cancels_the_quit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_still_quits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=events_still_show_under_the_modal)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_twice_while_a_text_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_panes_keep_their_place)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_in_the_keys_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_context)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_modal_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_backdrop_that_dims)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_modal_in_the_center)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_move_over_a_rule)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_after_the_end)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_too_small_for_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=help_lists_the_entries)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_built_in_backdrop_changes_no_cell)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_frame_of_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_panes_keep_their_place)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_size_follows_a_resize)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_block_argument_lists_the_ids_of_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_under_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_modal_entry_is_no_command)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_modal_that_fits_does_not_scroll)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_entry_of_the_panes_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=down_moves_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_closes_the_modal_and_keeps_the_alert_bar)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=f1_closes_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_help_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_input_reaches_a_pane_while_a_modal_is_open)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=page_down_in_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=slash_help_opens_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_list_of_the_layouts)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_scroll_stops_at_the_end)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_wheel_scrolls_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=up_at_the_first_line)'`

## Dropped

None.

## Lens notes

- verify: Task 8.2 (/sb:suite-review on the branch) is open in apply.json. operationGuidance orders it after the implementation review passes, so it cannot be done while this review runs; no open-task finding is raised for it. The run of mise run check in verification-runs.txt exited 0.
- verify: help_lists_the_entries and a_command_with_no_world_in_focus read the lines of the open help modal through help_has, not the drawn cells. At 80 by 24 the lines connect and focus-next sit below the first page, so 'shows' is read as 'holds among its lines'. The drawn look is held by the insta snapshots of another batch.
- verify: The THEN 'the server records no player event' of Help lists the entries rests on run_command returning no effect: an Effect is the one path from the model to the server, so no Send leaves the client.
- verify: The Quit by command scenarios other than A command with no world in focus are unchanged by the diff; their tests in crates/mu-cli/tests/client.rs are outside the changed hunks and pass in the run of cargo nextest run -p mu-cli --test client --locked.
- verify: Entry::contexts in crates/mu-tui/src/registry.rs falls back to Contexts::Panes for a name missing from ENTRY_NAMES; the_entry_table_matches_the_registry in crates/mu-tui/tests/keymap.rs keeps both lists equal, so the fallback is not reached.
- verify: Task 8.1 (this review) and task 8.2 (suite review after it) are open; both fall under the exception for review and archive steps, and batch 2 grades only its two requirements.
- verify: The merge of [keys.modal] key by key rests on figment's recursive table merge in crates/mu-core/src/world/merge.rs; the_source_of_a_modal_key proves it through the server with a key from each of two layers.
- verify: The client checks modal_bindings again with check_keys(KeyContext::Modal, ...) in crates/mu-tui/src/config.rs, so a bad reply keeps the old modal keymap and gives a notice.
- verify: Task 8.2 (suite-review, then mise run check) is still open in apply.json. It is a step after this review, and the change-wide completeness check is left to batch 1 so that it is not raised twice.
- verify: The requirement has no scenario for its help clause. The code meets it: help sets model.modal and no longer calls model.reply (crates/mu-tui/src/update.rs:1208). Its only test is weak, see ver-1.
- verify: Task 8.2 (/sb:suite-review) is open in apply.json. By operationGuidance it runs after this review passes, and its verify command `mise run check` exited 0 in verification-runs.txt. Batch 4 leaves the completeness finding, if any, to the change-wide batch.
- verify: I3 and I4 name crates/mu-tui/src/view.rs and crates/mu-tui/src/update.rs as the enforcing paths. The margin clamp (Modal::area) and the offset clamp (Modal::clamp, Modal::scroll) live in crates/mu-tui/src/modal.rs, and view.rs and update.rs call them. The Enforced lines can name modal.rs too.
- verify: The comment at crates/mu-tui/tests/update.rs:2578 says Up after the close gives the last send, but the test presses Esc and asserts the editor holds `kept`. The comment does not match the code.
- verify: The requirement A modal has a frame and a title also puts the frame in modal-frame and the lines in modal. No test asserts those two colors; the scenario The frame of the help does not name them, so the grade rests on the scenario.
- verify: The I1 property test checks the editor text, the focus, the open modal and the effects after each input, not the history position itself. A walk of the history would change the editor text, so the check still catches it.
- verify: Verification runs: cargo nextest run -p mu-config --test theme, -p mu-tui --test app and -p mu-cli --test client all exited 0, so the cited tests passed.
- verify: the_frame_of_the_help asserts the fg and bold of the title cell and no background in the box, but no test asserts the fg of the frame glyphs (modal-frame) or of a line cell (modal) on the drawn buffer. view.rs sets them with border_style(border) and Paragraph style(lines); no scenario of batch 5 names those cells, so this is no finding.
- verify: In the_built_in_backdrop_changes_no_cell, the help modal covers most rows at 80 by 24, so only columns 0 and 1 of the red line may be outside the box. The assertion still checks each such cell for the red fg and no dim, and the margin keeps those two columns outside the box.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"While a modal is open, `scroll-up` and `scroll-down` SHALL move it by one line."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | pap-1: D3 lets the scroll-up and scroll-down actions move the modal offset, but at head those entries build ScrollRows of 3 rows, so the built modal moves 3 lines where the requirement asks for one.; ped-4: The requirement moves the modal by one line on scroll-up and scroll-down, but those entries build ScrollRows(-3) and ScrollRows(3). D3 does not say how the step maps onto a modal. The wheel test only asserts a later line, so it passes when the step is 3. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal takes the mouse while it is open"],"Every other mouse event SHALL do nothing."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | D2 puts the modal check of on_mouse after arrange mode, but on_mouse writes model.hover before that check, and the view lights the rule under the hover. A mouse move over a rule outside the modal still changes cells. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The style page and the client guide describe the modal, the new parts, the key F1 and the entry `dismiss`."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The What Changes item on the docs has no requirement in any delta spec. Only tasks 2.2, 2.3 and 5.2 carry it. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"PageUp, PageDown, the arrow keys bound to `scroll-up` and `scroll-down`, Alt+Home and Alt+End scroll it."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The proposal says the arrow keys bound to scroll-up and scroll-down scroll the modal. At head plain Up and Down run history-prev and history-next, and scroll-up and scroll-down have no default key, only the wheel. With the D2 gate the arrows do nothing in the modal. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A scroll never shows a row past the last line of a modal. Enforced: `crates/mu-tui/src/update.rs`."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | I4 is enforced only in update.rs, but the rows in view come from model.screen of the last frame. After Alt+End at 80x24 and a resize to 200x80, the offset stays past the new maximum: the modal hides its first lines, shows blank rows after the last line and shows no range. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"A scroll SHALL NOT go past the first or the last line."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | No planned test scrolls up at the first line. scroll_stops_at_the_end tests the last line only. A modal offset that is unsigned and moved by `offset - n` panics in a debug build on PageUp, scroll-up or the wheel at line 1, and no test would catch it. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Scenario: A modal that fits shows no range"],"**THEN** the bottom row of the frame holds no `/`"] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | No planned test scrolls a modal that fits. When the line count is less than the rows in view, the clamp `count - rows` underflows unless it saturates. a_modal_that_fits_shows_no_range presses F1 only, so it never reaches the clamp. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",574] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | on_mouse writes model.hover before the arrange gate, and D2 puts the modal gate after arrange mode. While a modal is open, a mouse move still sets hover, and that lights the active rule. A rule cell in the margin outside the modal then changes style, against "every other mouse event SHALL do nothing". No planned test sends a move event. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"a property test in `crates/mu-tui/tests/update.rs` that opens the help modal, feeds random keys and pastes, and checks the editor text and the effects."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The I1 property test feeds random keys. Esc and F1 close the modal, and once it is closed the keys reach the editor, so the property fails. The likely fix is to generate only unbound keys, and that skips the edge that matters: bound entries outside the gate, such as Up (history-prev, which edits the editor) and Enter (send). |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A `[keys]` binding to `alert-dismiss` makes its layer bad, as any unknown entry does."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The BREAKING rename has no scenario for the removal. No scenario or test shows that a layer that binds `alert-dismiss` is now bad. Task 2.3 proves only that the string is gone from the source. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The model holds `Option<Modal>`"],"the decision of 2026-11-29 keeps the modal out of the layout"] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  | severity? should-fix 0.77 | D1 rejects a modal as a layout block by citing the decision of 2026-11-29. No decision page, clarify.md answer or other artifact records that decision. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"A screen narrower than 5 columns or lower than 3 rows. The margin leaves no room for a frame"] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | Screens of 3 to 5 rows, and a scroll before the first frame (model.screen starts at (0, 0)), give 0 or 1 rows in view. The planned page step of rows less one is then 0 or underflows, while a pane keeps at least one row. The Not covered limit is also off by one: a frame needs a 2x2 box, so a 5-column or 3-row screen gives a box that is too small, and that size is not listed. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: Scroll entries act on the modal first"],"A page is the rows in view less one, the same as for a pane."] | resolved | resolved in round 3 from fixed 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  | severity? should-fix 0.84 | D3 repeats the page-step rule of PaneState::scroll_pages for the modal; two copies of one formula can drift. |
| R-14 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2703] | fixed | a7ed590eee2a2f09408d6a018e7bc9eac82b0ab2 | 3 |  |  | slash_help_opens_the_modal checks that help adds no reply by looking for the connect line in the rows of main after Esc. connect is followed by 25 entries in ENTRIES, and main on the 80 by 24 screen of block_rows shows fewer than 22 rows. If help still wrote one reply per entry, the connect line would scroll out of view and the test would still pass. No other test checks the clause that help adds no reply. |
| R-15 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2638] | fixed | a7ed590eee2a2f09408d6a018e7bc9eac82b0ab2 | 3 |  |  | down_moves_one_line types an empty text and sends nothing first, so its check that the editor keeps its text cannot fail on a walk of the history: with no history and an empty editor, history-next leaves the input empty. The scenario names an editor that keeps its text and a history that is not walked. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | 6dca1bf409d19a1f2e88fbbf68c29c4ecb6c1994 |
| crates/mu-cli/tests/client.rs | 46c1078bd5c9f838894b3d805e70e84bc8390b1a |
| crates/mu-cli/tests/config_store.rs | c002242bedd4b6c4f491a375bd68901af8e917d7 |
| crates/mu-config/src/entries.rs | 32cfa7512c8c88bac287a7a81d2ec1c67422d920 |
| crates/mu-config/src/layer.rs | ffd7b6c2b3ee9881e71fa7e15e04b92fd08b88a4 |
| crates/mu-config/src/lib.rs | 4d0b11d27b687b5222187e69d95517b96c364484 |
| crates/mu-config/src/theme.rs | 45bfbf2de5d77f94a18f701d9419109989c1c33e |
| crates/mu-config/tests/keys.rs | 942633dfa056c848f2555c95b9acfbcf59247d28 |
| crates/mu-config/tests/layer.rs | 9bf5e856bf50e2a3ca1e57bf3f30d19f497f1e92 |
| crates/mu-config/tests/theme.rs | 02512805660a28f1e7dbc0fc4a1f486b23a9c583 |
| crates/mu-proto/proto/mu/v1/portal.proto | 44dedd2ef734c80e3f4da8818e60b9857b68443e |
| crates/mu-server/src/service.rs | ffb54002b22b067839821a69a86c32b608febd49 |
| crates/mu-server/src/store.rs | a5494185968349444612d7d2be06160e7ea76a36 |
| crates/mu-tui/src/config.rs | 15c81085bbc38c5d63429bf4cbf69e6ff8871be0 |
| crates/mu-tui/src/keymap.rs | b1964a4901c41950e4380afe1e4b1e55d690ab83 |
| crates/mu-tui/src/lib.rs | 0700a84021ec1f00cdebd6ea090bc60d58ae4d23 |
| crates/mu-tui/src/modal.rs | 674874b1b2a9036a70dfb250d8ab65d6136c48e0 |
| crates/mu-tui/src/model.rs | 858f2448c49c9f038a78bac44a2dfff576727e54 |
| crates/mu-tui/src/pane.rs | fba9da8e5f13243b7062a2f4d0c188aae399a7d6 |
| crates/mu-tui/src/registry.rs | c7fb488daaf6ec0ee71b623f10a73cd6b840d608 |
| crates/mu-tui/src/theme.rs | c0da41662a74ea37c4c32c930244dc23612e7cae |
| crates/mu-tui/src/update.rs | 989eb495dac56cea8a39216bf4789565ed8cff12 |
| crates/mu-tui/src/view.rs | 87c5dccfc05588c3f7d8297e2f38c3a588d4f252 |
| crates/mu-tui/tests/app.rs | 3f7cb1455eb78e44a8f6071b3d9291fae2bdf97c |
| crates/mu-tui/tests/keymap.rs | 45e6ef1f0545b0fc8162c997ecec50bd5e3c482b |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 341df249c4c67a187589c807ba838f6d9367933e |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 43acede7f6cd460deb0a77830b028e134ecd5a6a |
| crates/mu-tui/tests/update.rs | d427f85d4bc3b042646b77a858b03c833d82a38e |
| docs/src/content/docs/contributing/tui-style.md | fb2d6b5fa32700e7ca72c44c3e3bd3ba78fec8f2 |
| docs/src/content/docs/guides/client.md | 53c3a5d7396d24776479f4b0ee79a70c7fa329d5 |
| mise.toml | 30f7bafb538b793945ea76892a19aab682c8192a |
| openspec/changes/client-overlay/.openspec.yaml | abe4520d0f1b9054997f8ef86b8ea13c97c86451 |
| openspec/changes/client-overlay/clarify.md | f1a5d285df9baf6e92cd6512897188956365d94f |
| openspec/changes/client-overlay/design.md | 637c614c3d2d3dd566a8ae1edfd725695fa16a48 |
| openspec/changes/client-overlay/proposal.md | 350298aee3357777ef3d7be211252c4d69f0f399 |
| openspec/changes/client-overlay/specs/client-commands/spec.md | 92a2e3157e208986e9a96343f6a1c55c3b3d8031 |
| openspec/changes/client-overlay/specs/client-config/spec.md | bbb18b2e277b14a9985348e78210b326e2c6a86b |
| openspec/changes/client-overlay/specs/client-notices/spec.md | f5e797339f288e30461a564622eb567d7b4088d6 |
| openspec/changes/client-overlay/specs/client-overlay/spec.md | 495dbda4e4bf333ba19bd9eab17f3db765f3b450 |
| openspec/changes/client-overlay/specs/client-theme/spec.md | 7fae1078c69925a4578fe62c173639c856a91a9b |
| openspec/changes/client-overlay/tasks.md | sha256:191b603dc61bd91d6bec8dc5c8c89793be261c105816b3ab6dcb291693842405 |
| openspec/review.json | absent |

## Plan review (2026-11-29)

Verdict approve at head 273e0e7dee34f00fd58878b439d47da2cd89d716.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
