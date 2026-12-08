---
verdict: approve
phase: implementation
reviewed_at: 2026-12-08T19:47:32+00:00
head: 8f6ee704e167d0ac6547128e28ea9d628b952d39
round: 8
next_id: 19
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
| 1 | plan | pass | ea17e7160e31f87a582d086498978f77df47edb4 | 5b5fe40e0d185f4b923c2d56ce02cb73b1692b52ef503716cdc6ff7b51798015 | cdcb1330456e | changes-requested | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | facae034331589356367c151fbf6be09d0eabf8953fe17324384ea42cbe8a79f | afa6d5bad66d | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 0f902cd6bfdb8ebc4f5ad9182f5cf116f8f13d21 | 906de11ff828e3fc6a6f5226736140ae8c4b23cbafcc3142c309a78394ba1d1e | 7dc51e07b4a5 | changes-requested | 5 | 0 | 0 | 11 |  |
| 4 | implementation | pass | 9ce5e425f6a7543be9cd4384782040a25ddf6a95 | 6965d281bcf4d84e281cd2aec7aa1bd6d97e126961e18d400edf61515ab4d43b | 5af81e6feb91 | approve | 0 | 0 | 0 | 5 |  |
| 5 | implementation | pass | 54b8d91e2f79f8d6ef25ff07ce0c22425481cfa3 | cdce5138217b235ce183541de16f514c7bc381da1f3b0370e2d7e61d328f015b | 60ba937b3c3f | changes-requested | 2 | 0 | 0 | 0 |  |
| 6 | implementation | retry | 7eca795a230476c2b3f947d859a3657624f2debf | cdce5138217b235ce183541de16f514c7bc381da1f3b0370e2d7e61d328f015b | 60ba937b3c3f | approve | 0 | 0 | 0 | 2 |  |
| 7 | implementation | pass | 1d719009ef853ecf6154913d5464b42f253cef3f | 4b98bca7e9c64db7bf35c6114dd068696c9b56e6063d6ed2f7c9f18515c28a9c | cf2ebdbb9f1e | approve | 0 | 0 | 0 | 0 |  |
| 8 | implementation | pass | 8f6ee704e167d0ac6547128e28ea9d628b952d39 | 98993d610f54c0fe082e6033fd46e92d038701cdc15946e7e3873a42d8619da2 | c49a9b363509 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Quit by command | MET | crates/mu-tui/src/update.rs:658 — "return match model.keymap.get(&key) {"; crates/mu-tui/src/update.rs:661 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:1243 — "model.quit_arm = Some(QuitArm::Command);"; crates/mu-tui/src/update.rs:1462 — "if model.waiting_lines() == 0 \|\| model.quit_arm.is_some() {"; crates/mu-tui/tests/app.rs:6931 — "assert_eq!(press(&mut app, ctrl('c')), []);"; crates/mu-cli/tests/client.rs:894 — "assert_eq!(session.client.list_worlds().await.unwrap().len(), 2);"; crates/mu-cli/tests/client.rs:919 — ".any(\|row\| support::is_warning(row) && row.contains("1 line not sent yet"))"; crates/mu-cli/tests/client.rs:962 — "\|rows\| last_hint_holds(rows, "unknown command"),"; crates/mu-tui/tests/app.rs:1669 — "assert!(help_has(&app, "connect"));" |  | 8 |
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/model.rs:685 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/src/view.rs:172 — "let text = if model.quit_arm.is_some() && waiting > 0 {"; crates/mu-tui/src/view.rs:131 — "draw_too_small(model, frame);"; crates/mu-tui/tests/app.rs:6787 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-tui/tests/app.rs:6819 — "rows[0].starts_with("1 unsent; quit again drops"),"; crates/mu-tui/tests/app.rs:6903 — "assert_eq!(rows_sized(&mut app, 30, 24)[0], "need 40x8, have 30x24");"; crates/mu-cli/tests/client.rs:4444 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)" |  | 8 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:661 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:614 — "if model.too_small() {"; crates/mu-tui/src/config.rs:191 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6866 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:6931 — "assert_eq!(press(&mut app, ctrl('c')), []);"; crates/mu-tui/tests/update.rs:3898 — "proptest::prop_assert_eq!(update(&mut model, input), []);"; crates/mu-cli/tests/client.rs:4457 — ".success()" |  | 8 |
| A resize below the minimum closes a modal | MET | crates/mu-tui/src/config.rs:182 — "self.modal = None;"; crates/mu-tui/src/view.rs:128 — "if !was_small {"; crates/mu-tui/tests/app.rs:6836 — "(app.modal().is_none(), app.input().as_str()),"; crates/mu-tui/tests/app.rs:6849 — "assert_eq!(newest.map(String::as_str), Some("ping"), "{rows:#?}");" |  | 8 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/view.rs:151 — "let anchor = anchor_in(model_input(&solved, &model.input_id()), &solved, area);"; crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/modal.rs:284 — "let height = wanted.min(above - screen.y);"; crates/mu-tui/tests/app.rs:5732 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5746 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6379 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5752 — "let world = format!("alpha/{}", "x".repeat(44));"; crates/mu-tui/tests/app.rs:5758 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 8 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/update.rs:814 — "if !menu.has_room(model.screen_rect()) {"; crates/mu-tui/src/modal.rs:288 — "(screen.bottom() - below >= LEAST_HEIGHT).then(\|\| {"; crates/mu-tui/tests/app.rs:6240 — "sized(&mut app, 80, 3);"; crates/mu-tui/tests/app.rs:6244 — "(app.modal().is_none(), app.input().as_str()),"; crates/mu-tui/tests/app.rs:6347 — "sized(&mut app, 2, 24);"; crates/mu-tui/tests/app.rs:6273 — "("─", editor.bottom() + 1, "/disc".to_owned())" |  | 8 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:105 — "let (right_cut, right_width) = profile.cut(&right, width, true);"; crates/mu-tui/src/statusline.rs:113 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-tui/src/view.rs:740 — "let (text, notices) = crate::statusline::cells(model, row.width);"; crates/mu-tui/tests/app.rs:3040 — "assert_eq!(row, format!("alpha/{} connected", "x".repeat(24)));"; crates/mu-cli/tests/client.rs:2014 — "row.starts_with("alpha/aria \| connected")" |  | 8 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:433 — "Some(("; crates/mu-tui/src/completion.rs:435 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/view.rs:722 — "let (after_name, hint) = crate::completion::hint(&text, cursor)?;"; crates/mu-tui/src/editor.rs:100 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/tests/app.rs:5560 — ""/focus <world>  give the focus to a world","; crates/mu-tui/tests/app.rs:5556 — "let ghost = cells[7..].iter().all(\|cell\| cell.fg == ghost_fg());"; crates/mu-tui/tests/app.rs:5598 — "let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();"; crates/mu-tui/tests/app.rs:5602 — "assert_eq!(row, "/connect [world]  connect a world, the w");"; crates/mu-tui/tests/app.rs:5591 — "assert_eq!(editor_row(&mut app), "/focus b");"; crates/mu-tui/tests/app.rs:5610 — "assert_eq!(app.input(), "/quit");" |  | 8 |
| The editor wraps a long line | MET | crates/mu-tui/src/wrap.rs:78 — "pub fn wrap(text: &str, width: u16, profile: &Profile, rows: &mut Vec<Row>) {"; crates/mu-tui/tests/editor.rs:94 — "let rows = bottom(&mut app, 40, 24, 2);"; crates/mu-tui/tests/editor.rs:117 — "bottom(&mut app, 40, 24, 2)," |  | 8 |
| The editor grows with its text | MET | crates/mu-config/src/layout/solve.rs:209 — ".min(total / 2)"; crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/view.rs:176 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/editor.rs:187 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor.rs:195 — "assert_eq!(screen(&mut app, 80, 1), ["need 40x8, have 80x1"]);"; crates/mu-tui/tests/editor.rs:207 — "assert_eq!(rows[1..6], [RULE, "", "", RULE, "12"], "{rows:#?}");" |  | 8 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/view.rs:711 — "frame.set_cursor_position(cursor);"; crates/mu-cli/tests/client.rs:688 — "cursor_with_rows(&client, 21, 2, \|rows\| {"; crates/mu-cli/tests/client.rs:699 — "cursor_with_rows(&client, 21, 39, \|rows\| {" |  | 8 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/view.rs:127 — "if model.too_small() {"; crates/mu-tui/src/config.rs:183 — "self.ended_small = self.take_edits(true);"; crates/mu-tui/src/config.rs:198 — "self.say_ended("the screen was too small", ended);"; crates/mu-tui/src/config.rs:135 — "self.end_edits("the configuration changed", false);"; crates/mu-tui/tests/app.rs:6968 — "assert_eq!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6977 — ".any(\|notice\| notice.contains("the screen was too small")),"; crates/mu-tui/tests/app.rs:3729 — "assert!(rows.contains("the drag ended"), "{rows}");"; crates/mu-tui/tests/arrange.rs:446 — "assert_eq!(app.layout().lines(), other);"; crates/mu-tui/tests/arrange.rs:491 — "assert!(ended[0].contains("did not take the change"), "{ended:?}");"; crates/mu-tui/tests/arrange.rs:512 — "assert_eq!(app.layout().lines(), lines);" |  | 8 |
| A resize with no room is refused | MET | crates/mu-config/src/layout/change.rs:399 — "let Some((low, high)) = percent_range(total, self.dir_of(index)?) else {"; crates/mu-config/src/layout/change.rs:403 — ""the split has no room for another size","; crates/mu-tui/src/update.rs:1095 — "Err(error) => Some(error.to_string()),"; crates/mu-tui/tests/arrange.rs:776 — "assert_eq!(app.layout().lines(), NESTED);"; crates/mu-tui/tests/arrange.rs:778 — "assert!(shown[23].contains("no room"), "{shown:#?}");"; crates/mu-tui/tests/arrange.rs:804 — "assert_eq!(effects, []);"; crates/mu-tui/tests/arrange.rs:810 — "assert!(words.join(" ").contains("has no room"), "{shown}");" |  | 8 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/view.rs:176 — ""need {}x{}, have {}x{}","; crates/mu-tui/src/model.rs:685 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/tests/app.rs:812 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:827 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);"; crates/mu-tui/tests/app.rs:783 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:743 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "35");" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Quit | crates/mu-cli/tests/client.rs: quit_by_command | covered | pass | 8 |
| Quit twice while a text waits | crates/mu-cli/tests/client.rs: quit_twice_while_a_text_waits | covered | pass | 8 |
| Another command cancels the quit | crates/mu-cli/tests/client.rs: another_command_cancels_the_quit | covered | pass | 8 |
| A command with no world in focus | crates/mu-tui/tests/app.rs: a_command_with_no_world_in_focus | covered | pass | 8 |
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 8 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 8 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 8 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 8 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 8 |
| The line is sent while a quit waits | crates/mu-tui/tests/app.rs: the_line_is_sent_while_a_quit_waits | covered | pass | 8 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 8 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing; crates/mu-tui/tests/update.rs: no_input_acts_below_the_minimum | covered | pass | 8 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 8 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen | covered | pass | 8 |
| Another key cancels a quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit | covered | pass | 8 |
| Another key cancels a /quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit_command | covered | pass | 8 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 8 |
| The help closes | crates/mu-tui/tests/app.rs: the_help_closes | covered | pass | 8 |
| Output arrives on a small screen | crates/mu-tui/tests/app.rs: output_arrives_on_a_small_screen | covered | pass | 8 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 8 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen, a_short_menu_shows_the_rows_in_view, the_menu_shows_at_most_8_rows | covered | pass | 8 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 8 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 8 |
| No room on a screen of 2 columns | crates/mu-tui/tests/app.rs: no_menu_on_a_screen_of_2_columns | covered | pass | 8 |
| An editor at the top of the screen | crates/mu-tui/tests/app.rs: the_menu_below_an_editor_at_the_top | covered | pass | 8 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 8 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 8 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 8 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 8 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 8 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 8 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 8 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 8 |
| A line wider than the editor | crates/mu-tui/tests/editor.rs: line_wider_than_the_editor | covered | pass | 8 |
| A word wider than the editor | crates/mu-tui/tests/editor.rs: word_wider_than_the_editor | covered | pass | 8 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 8 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 8 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | covered | pass | 8 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 8 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 8 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 8 |
| A terminal of 8 rows | crates/mu-tui/tests/editor.rs: terminal_of_8_rows | covered | pass | 8 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 8 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 8 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 8 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 8 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 8 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 8 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 8 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 8 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 8 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 8 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | covered | pass | 8 |
| A larger block in a small split | crates/mu-tui/tests/arrange.rs: a_larger_block_in_a_small_split_keeps_its_size | covered | pass | 8 |
| A border that cannot move | crates/mu-tui/tests/arrange.rs: a_border_that_cannot_move_says_why | covered | pass | 8 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 8 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 8 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 8 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 8 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 8 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_twice_while_a_text_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=another_command_cancels_the_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_at_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_column_too_narrow)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=only_the_notice_shows_below_the_minimum)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_screen_one_column_too_narrow_hides_the_cursor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_row_too_short)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_of_one_cell)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_warning_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_line_is_sent_while_a_quit_waits)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_grows_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_input_acts_below_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_does_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_works_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_a_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_a_quit_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_sequence_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_closes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=output_arrives_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_sits_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_short_menu_shows_the_rows_in_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_at_most_8_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_narrow_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_without_room_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_on_a_screen_of_2_columns)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_below_an_editor_at_the_top)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_segments)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_a_required_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_optional_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_entry_with_no_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_argument_hides_the_hint)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_stops_at_the_edge)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hint_is_not_part_of_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=line_wider_than_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=word_wider_than_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=three_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=more_rows_than_the_limit)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=short_terminal)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_17_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_3_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_1_row)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_8_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=back_to_one_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_after_typing)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_on_a_wrapped_row_after_a_wide_grapheme)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_at_a_full_row)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_configuration_ends_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_new_configuration_ends_a_drag_and_says_so)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_configuration_with_the_same_revision_keeps_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_failed_save_ends_arrange_mode_with_its_own_reason)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_focus_move_ends_arrange_mode_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_small_screen_ends_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_larger_block_in_a_small_split_keeps_its_size)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_border_that_cannot_move_says_why)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_does_nothing_below_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_do_nothing_below_the_minimum)'`

## Dropped

None.

## Lens notes

- verify: The clause this change adds to 'Quit by command' (below the minimum another key cancels a quit that /quit armed) is produced by the gate at crates/mu-tui/src/update.rs:657-664, which sets quit_arm to None for any key not bound to quit, and is asserted by crates/mu-tui/tests/app.rs another_key_cancels_a_quit_command: Ctrl+C after x returns no Quit effect, which would fail if the Command arm survived.
- verify: All 11 tasks are done in apply.json, and all 7 verification runs exited 0.
- verify: Every task of apply.json is done; no open-task finding.
- verify: Invariants I1, I2 and I3 hold: view.rs draws only the notice and calls Model::shrink at the first small frame, update.rs gates on_input_key, on_paste and on_mouse, and the named tests exist (only_the_notice_shows_below_the_minimum, the_help_closes, a_small_screen_ends_arrange_mode, no_input_acts_below_the_minimum over both edges).
- verify: Every modal opener found (open_menu, open_view, the menu refresh) runs on a key path that the gate stops, so no reply can open a modal on a small screen.
- verify: All seven verification runs passed (0 failed).
- verify: a_short_menu_shows_the_rows_in_view asserts `1-{rows}/{count}` with count read from the menu, not the literal 8 of the scenario; the_menu_shows_at_most_8_rows pins that count to 8 for `/la`, so together they assert `1-<rows>/8`. Neither test is changed by this diff.
- verify: The two scenarios of 'The completion menu needs room above the editor' now hold through the gate of on_input_key, which drops Ctrl+Space below 40x8, before the room check of open_menu runs. design.md Not covered states that the room check has no case at or over 40x8, so this is the intended path.
- verify: the_menu_on_a_narrow_screen can fail for its scenario's reason: with a short world id the menu is narrower than 40 columns and area.right() would not be 40.
- verify: R-17 and R-18 stay closed: a_narrow_statusline now compares the whole row with a literal of exactly 40 columns, so a row that skips the cut of the left side (50 columns) fails it.
- verify: a_narrow_statusline calls statusline::row at width 40 and draws no frame; draw_statusline in view.rs calls the same statusline::cells with the width of the pane, and the statusline of the layout STATUS spans the full width.
- verify: the_default_segments (unchanged by this diff) writes an empty clients/global.toml where the GIVEN says no clients directory; an empty layer gives the same defaults, so the THEN still holds.
- verify: The only change to this requirement is the move of 'The hint stops at the edge' from 30 to 40 columns (D5). The test draws its first frame at 40x24, which is at the minimum, so the gate does not apply and the editor is drawn.
- verify: The hint code (completion::hint, view::ghost_text, Editor::draw_ghost) is not in the diff; its behaviour is proven by the full-row literal assertions of the six tests, which the run of cargo nextest run -p mu-tui --test app --locked passed.
- verify: The AND step of 'A line wider than the editor' (the server records one player event) comes unchanged from the base spec. Its test asserts the client's one Effect::Send with the 59 characters, not a record on the server. This change does not alter that part.
- verify: R-14 and R-16 stay closed: a_small_screen_ends_arrange_mode now picks the notices with c, presses >, asserts the layout changed, and after 30x24 then 80x24 asserts the lines of sidebar_lines are back, so a shrink through take_edits(false) would fail it.
- verify: R-1 and R-2 stay closed: both refusal tests draw the NESTED layout of D6 at 40 columns, and each asserts the layout is unchanged plus the text no room or has no room, which comes from resize_within in crates/mu-config/src/layout/change.rs.
- verify: The drag case of the small screen (a_small_screen_ends_a_drag, crates/mu-tui/tests/app.rs) also asserts no save after release and the line small, so the drag ended at the first 80x24 frame.
- verify: The test of 'A pane of one row' can fail for its reason: without the gate, PageUp on the 1-row pane scrolled back one row (the old scenario), so row 19 at 80x24 would show 29, not 30.
- verify: The four scenarios of the requirement that this change does not modify keep their tests at 80x24, and the run 'cargo nextest run -p mu-tui --test app --locked' passed with exit 0.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A larger block in a small split"],"**THEN** the line of `log` still holds `50%`, and the last row contains `no room`"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  | severity? should-fix 0.66 | At 40 columns the solver raises the split of notices and log to its least width, 21 columns, so percent_range has a range and `>` sets log to 52% instead of refusing with `no room`. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A border that cannot move"],"**THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | At 40 columns the drag of the divider between notices and log resizes within a split of 21 columns, so resize_border clamps to a good percent and the release saves; nothing is refused. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The minimum is two constants of `mu-tui`"],"Before the first frame, `Model::screen` is `(0, 0)`. `too_small()` is false then, so keys before the first frame act as they do today."] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | Not covered promises that a 0x0 screen after the first frame takes only quit, but D1 makes too_small() false at (0, 0), so the gate opens there and no task enforces or tests the promise. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A new configuration ends an edit of the layout"],"when the focus moves to another world, and when the screen goes under 40 columns or under 8 rows"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | The requirement ends a drag when the screen goes under the minimum, and D2 does it through take_edits(true), but no task tests the drag case: task 2.1 tests only arrange mode. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A screen one column too narrow"],"row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | The THEN of 'A screen one column too narrow' says the terminal cursor is hidden, but task 1.1 plans its test in app.rs on TestBackend, which exposes no cursor visibility, so that part goes unasserted. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A pane of one row"],"the user presses PageUp, and then the terminal becomes 80 columns and 24 rows"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | 'A pane of one row' resizes the terminal after a dropped key, but task 4.1 plans it as a pty test, and PtyClient can only start at a size; the dropped PageUp draws no frame to wait on, so the test cannot order the key before the resize. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/input-editor/spec.md","Scenario: A terminal of 3 rows"],"and then the terminal becomes 80 columns and 24 rows"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  |  | 'A terminal of 3 rows' types at 80x3 and then resizes, but task 4.2 plans it as a pty test with no resize helper and no frame to wait on after the dropped keys, so the order of the keys and the resize is not controlled. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: `view` does the change of state at the first small frame"],"Refused, because the loop in `crates/mu-tui/src/run.rs` reads no resize event"] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  | scope? deviates-design 0.83; severity? should-fix 0.63 | D2 refuses a resize message in the update because the loop reads no resize event, but the loop reads every terminal event and hands it to the update, which drops it. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: a property test in `crates/mu-tui/tests/update.rs` over arbitrary keys, pastes and mouse events on a screen of 30x24."] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  | severity? should-fix 0.80 | I3 holds over every screen under 40x8, but its planned property test fixes the screen at 30x24, so the edges 39 columns and 7 rows of the gate are never drawn for input. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-layout/spec.md","Requirement: Below the minimum only quit acts"],"a key that runs the entry `quit` SHALL run it as on a larger screen."] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  | severity? should-fix 0.82 | Below the minimum, a quit with lines waiting arms and writes its warning to a screen that draws only the notice, so a second Ctrl+C drops the lines with no visible warning; no scenario or Not covered entry names it. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/client-layout/spec.md","Requirement: Below the minimum only quit acts"],"A key sequence that waits for its next key SHALL end with no entry run."] | resolved | resolved in round 3 from fixed 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27 | 1 |  | severity? should-fix 0.64 | A player keymap can bind quit to a key sequence; D3 passes only a single key that keymap maps to quit, and the spec ends every sequence, so such a player cannot quit below the minimum. Not covered does not list it. |
| R-12 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Integration"],"- [ ] 5.1 Run every check of the workspace. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  | severity? should-fix 0.65 | ver-1.1: Task 5.1 is not done: apply.json lists it with done false, and its step is a run of the workspace checks, not this review or the archive.; ver-5.1, ver-6.2: Task 5.1 is not done in tasks.md, and its only step is the workspace check, not this review or the archive.; ver-7.1: Task 5.1 is not ticked in tasks.md. Its step is a run of the workspace checks, not this review or the archive. |
| R-13 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",6835] | resolved | resolved in round 4 from fixed d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | The test of 'Output arrives on a small screen' checks that some row of the whole screen equals ping, but the THEN names the last row of the pane of alpha/aria; a pane that shows ping above blank rows or scrolled up still passes. |
| R-14 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",6896] | resolved | resolved in round 4 from fixed d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | The test of 'A small screen ends arrange mode' never picks a block and never changes the layout: Alt+- falls back to the plain '-' of arrange-hide, which does nothing with no pick. So the check that the layout holds its lines from before arrange mode cannot fail; a shrink through take_edits(false) would pass it too. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A resize below the minimum closes a modal"] | resolved | resolved in round 4 from fixed d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | the requirement 'A resize below the minimum closes a modal' is PARTIAL: The code holds both scenarios, and 'The help closes' is tested, but the only test of 'Output arrives on a small screen' asserts ping on any row of the screen, not on the last row of the pane of alpha/aria (ver-2). |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A new configuration ends an edit of the layout"] | resolved | resolved in round 4 from fixed d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | the requirement 'A new configuration ends an edit of the layout' is PARTIAL: Six scenarios hold and their tests assert the THEN. 'A small screen ends arrange mode' holds in the code (view.rs shrink, take_edits(true)), but its only test picks no block and changes no layout, so its check that the layout from before arrange mode is back cannot fail (ver-1). |
| R-17 | 5 | 6 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3038] | resolved | resolved in round 6 from fixed fc5d9c286d64bd99c7d8adb87aa9b6741bb512b5 | 5 |  |  | The test of 'A narrow terminal' calls statusline::row(&app, 40) and draws no 40-column frame, so the row has no width bound. It checks only a prefix and a suffix. If row() skipped the cut of the left side and returned the 40-character id, a space and `connected` (50 columns), the test would still pass. A 40-column terminal would then clip `connected`. This test is the only one of the branch that cuts the left side next to a right side. |
| R-18 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The statusline shows two lists of segments"] | resolved | resolved in round 6 from fixed fc5d9c286d64bd99c7d8adb87aa9b6741bb512b5 | 5 |  |  | the requirement 'The statusline shows two lists of segments' is PARTIAL: The code at head gives both scenarios: it shows the right side in full and cuts the left side at 40 columns to `alpha/` and 24 x, a space and `connected`. 'The default segments' is tested. The only test of 'A narrow terminal' cannot fail if the left side is not cut, because it bounds no width (ver-1). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 516a333ef498e42b633d1940c07d264d9573bd26 |
| crates/mu-tui/src/config.rs | 135153d210a18226f6f29adcf0a3799bb7ec77ff |
| crates/mu-tui/src/lib.rs | 826ac0158be9910e940fca57b45c96662d792257 |
| crates/mu-tui/src/model.rs | da6fe3209794d7b065b0304d00db30951464db4b |
| crates/mu-tui/src/update.rs | 68f0e62c2c63a524fe6b65fbbda27f06b41ae32e |
| crates/mu-tui/src/view.rs | 80f2adae8b35c4396ea4249aaa933d3a376026e9 |
| crates/mu-tui/tests/app.rs | ffe2f345f2299a44a8011b50beb803add4916139 |
| crates/mu-tui/tests/arrange.rs | dd45a2e1cbbd7ef8960d71c0ec11d1b1c0956e36 |
| crates/mu-tui/tests/editor.rs | 6e98058e6e9746216d5f99626658ba0c5168a3b7 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | 8bff824dce616d63da9cc2458ec314ede1f0272e |
| crates/mu-tui/tests/update.rs | ec1bf0c4dbd6c037980587383b76953d056028ad |
| docs/src/content/docs/guides/client.md | 320488b09d9d42ac3eee6c1897400235cee12c28 |
| docs/src/content/docs/guides/layouts.md | a49f28513c84f0a9f11c60a2ca9fd6979e4990b7 |
| openspec/changes/client-min-screen/.openspec.yaml | 2a599663a5278a4c738e431dd76f1cdc4131e9a2 |
| openspec/changes/client-min-screen/clarify.md | 10f19ee256f70379d2bb11418984f6d7090ea832 |
| openspec/changes/client-min-screen/design.md | 40b7dc92bb951d8b0eb34c7c1a9b7ce81bcf12bd |
| openspec/changes/client-min-screen/proposal.md | b1fa69fe38f619ebe18e2cb423951a75168dd317 |
| openspec/changes/client-min-screen/specs/client-commands/spec.md | 589f78ffcf0238373c73e2ed6a5d15b9c40fe17f |
| openspec/changes/client-min-screen/specs/client-layout/spec.md | 40ee4d166d8000c469166c6c926170a5175cdc86 |
| openspec/changes/client-min-screen/specs/client-overlay/spec.md | 182ef5e3b6d85c4ea66d11b29a556cb409db02e2 |
| openspec/changes/client-min-screen/specs/client-statusline/spec.md | 2736aaaed7bd6837b1d5dac1d81510cc8114971d |
| openspec/changes/client-min-screen/specs/command-completion/spec.md | cdcc3678a5329ea8b8e2e24fe939cce7fd9e65b7 |
| openspec/changes/client-min-screen/specs/input-editor/spec.md | a978d14bbe011b324010c091286c2325e2ec9352 |
| openspec/changes/client-min-screen/specs/layout-editing/spec.md | 467168f70783ae1d7c68b270ac3ac1dfc10431cb |
| openspec/changes/client-min-screen/specs/terminal-client/spec.md | 7731f3f6462d8b9f772b860740fe4de20af59df3 |
| openspec/changes/client-min-screen/tasks.md | sha256:7c6b1290adbe59e446edefc1b87acd5a59064681267b4a677acb795cf004c6f8 |
| openspec/review.json | absent |

## Plan review (2026-12-08)

Verdict approve at head 5cbd69ac22f7f2709ca75b22de7fa8fa07946f27.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
