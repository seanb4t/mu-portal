---
verdict: approve
phase: implementation
reviewed_at: 2026-12-08T19:22:58+00:00
head: 1d719009ef853ecf6154913d5464b42f253cef3f
round: 7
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/src/view.rs:167 — "let text = if model.quit_arm.is_some() && model.waiting_lines() > 0 {"; crates/mu-tui/src/view.rs:179 — "frame.render_widget(Paragraph::new(text), row);"; crates/mu-tui/tests/app.rs:6754 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:6787 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-cli/tests/client.rs:4444 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)"; crates/mu-tui/tests/app.rs:6903 — "assert_eq!(rows_sized(&mut app, 30, 24)[0], "need 40x8, have 30x24");" |  | 7 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:658 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:660 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:614 — "if model.too_small() {"; crates/mu-tui/src/config.rs:192 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6866 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:6931 — "assert_eq!(press(&mut app, ctrl('c')), []);"; crates/mu-tui/tests/app.rs:6890 — "assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));"; crates/mu-cli/tests/client.rs:4457 — ".success()"; crates/mu-tui/tests/update.rs:3898 — "proptest::prop_assert_eq!(update(&mut model, input), []);" |  | 7 |
| A resize below the minimum closes a modal | MET | crates/mu-tui/src/view.rs:128 — "model.shrink();"; crates/mu-tui/src/config.rs:182 — "self.modal = None;"; crates/mu-tui/tests/app.rs:6835 — "assert_eq!("; crates/mu-tui/tests/app.rs:6837 — "(true, "draft")"; crates/mu-tui/tests/app.rs:6849 — "assert_eq!(newest.map(String::as_str), Some("ping"), "{rows:#?}");" |  | 7 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:284 — "let height = wanted.min(above - screen.y);"; crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/tests/app.rs:5732 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5746 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6379 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5752 — "let world = format!("alpha/{}", "x".repeat(44));"; crates/mu-tui/tests/app.rs:5758 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 7 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/update.rs:656 — "if model.too_small() {"; crates/mu-tui/src/modal.rs:288 — "(screen.bottom() - below >= LEAST_HEIGHT).then(\|\| {"; crates/mu-tui/src/view.rs:155 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/tests/app.rs:6240 — "sized(&mut app, 80, 3);"; crates/mu-tui/tests/app.rs:6245 — "(true, "/disc")"; crates/mu-tui/tests/app.rs:6347 — "sized(&mut app, 2, 24);"; crates/mu-tui/tests/app.rs:6273 — "("─", editor.bottom() + 1, "/disc".to_owned())" |  | 7 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:105 — "let (right_cut, right_width) = profile.cut(&right, width, true);"; crates/mu-tui/src/statusline.rs:113 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-tui/src/view.rs:735 — "let (text, notices) = crate::statusline::cells(model, row.width);"; crates/mu-tui/tests/app.rs:3040 — "assert_eq!(row, format!("alpha/{} connected", "x".repeat(24)));"; crates/mu-cli/tests/client.rs:2014 — "row.starts_with("alpha/aria \| connected")" |  | 7 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:434 — "1 + word.name.len(),"; crates/mu-tui/src/completion.rs:435 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/editor.rs:100 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/src/view.rs:697 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/tests/app.rs:5598 — "let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();"; crates/mu-tui/tests/app.rs:5602 — "assert_eq!(row, "/connect [world]  connect a world, the w");"; crates/mu-tui/tests/app.rs:5556 — "let ghost = cells[7..].iter().all(\|cell\| cell.fg == ghost_fg());" |  | 7 |
| The editor wraps a long line | MET | crates/mu-tui/src/editor.rs:117 — "textarea.set_wrap_mode(WrapMode::WordOrGlyph);"; crates/mu-tui/tests/editor.rs:98 — ""aaaaa bbbbb ccccc ddddd eeeee fffff","; crates/mu-tui/tests/editor.rs:117 — "bottom(&mut app, 40, 24, 2)," |  | 7 |
| The editor grows with its text | MET | crates/mu-config/src/layout/solve.rs:209 — ".min(total / 2)"; crates/mu-tui/src/update.rs:656 — "if model.too_small() {"; crates/mu-tui/src/view.rs:171 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/editor.rs:187 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor.rs:195 — "assert_eq!(screen(&mut app, 80, 1), ["need 40x8, have 80x1"]);"; crates/mu-tui/tests/editor.rs:207 — "assert_eq!(rows[1..6], [RULE, "", "", RULE, "12"], "{rows:#?}");" |  | 7 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/editor.rs:86 — "let column = u16::try_from(cursor.col)"; crates/mu-tui/src/view.rs:706 — "frame.set_cursor_position(cursor);"; crates/mu-cli/tests/client.rs:688 — "cursor_with_rows(&client, 21, 2, \|rows\| {"; crates/mu-cli/tests/client.rs:699 — "cursor_with_rows(&client, 21, 39, \|rows\| {"; crates/mu-cli/tests/client.rs:647 — "cursor_at(&client, 21, 5).await;" |  | 7 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/view.rs:126 — "if model.too_small() {"; crates/mu-tui/src/view.rs:128 — "model.shrink();"; crates/mu-tui/src/config.rs:183 — "let ended = self.take_edits(true);"; crates/mu-tui/src/config.rs:184 — "self.say_ended("the screen is too small", ended);"; crates/mu-tui/src/config.rs:135 — "self.end_edits("the configuration changed", false);"; crates/mu-tui/tests/app.rs:6964 — "assert_ne!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6968 — "assert_eq!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:3729 — "assert!(rows.contains("the drag ended"), "{rows}");"; crates/mu-tui/tests/arrange.rs:491 — "assert!(ended[0].contains("did not take the change"), "{ended:?}");" |  | 7 |
| A resize with no room is refused | MET | crates/mu-config/src/layout/change.rs:399 — "let Some((low, high)) = percent_range(total, self.dir_of(index)?) else {"; crates/mu-config/src/layout/change.rs:403 — ""the split has no room for another size","; crates/mu-tui/tests/arrange.rs:776 — "assert_eq!(app.layout().lines(), NESTED);"; crates/mu-tui/tests/arrange.rs:778 — "assert!(shown[23].contains("no room"), "{shown:#?}");"; crates/mu-tui/tests/arrange.rs:804 — "assert_eq!(effects, []);"; crates/mu-tui/tests/arrange.rs:810 — "assert!(words.join(" ").contains("has no room"), "{shown}");" |  | 7 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/pane.rs:782 — "pub(crate) const fn page_step(rows: usize) -> usize {"; crates/mu-tui/src/update.rs:656 — "if model.too_small() {"; crates/mu-tui/src/view.rs:126 — "if model.too_small() {"; crates/mu-tui/src/view.rs:172 — "MIN_COLUMNS, MIN_ROWS, area.width, area.height"; crates/mu-tui/tests/app.rs:743 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "35");"; crates/mu-tui/tests/app.rs:783 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:812 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:827 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);" |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 7 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 7 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 7 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 7 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 7 |
| The line is sent while a quit waits | crates/mu-tui/tests/app.rs: the_line_is_sent_while_a_quit_waits | covered | pass | 7 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 7 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing | covered | pass | 7 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 7 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen | covered | pass | 7 |
| Another key cancels a quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit | covered | pass | 7 |
| Another key cancels a /quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit_command | covered | pass | 7 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 7 |
| The help closes | crates/mu-tui/tests/app.rs: the_help_closes | covered | pass | 7 |
| Output arrives on a small screen | crates/mu-tui/tests/app.rs: output_arrives_on_a_small_screen | covered | pass | 7 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 7 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen; a_short_menu_shows_the_rows_in_view | covered | pass | 7 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 7 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 7 |
| No room on a screen of 2 columns | crates/mu-tui/tests/app.rs: no_menu_on_a_screen_of_2_columns | covered | pass | 7 |
| An editor at the top of the screen | crates/mu-tui/tests/app.rs: the_menu_below_an_editor_at_the_top | covered | pass | 7 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 7 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 7 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 7 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 7 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 7 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 7 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 7 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 7 |
| A line wider than the editor | crates/mu-tui/tests/editor.rs: line_wider_than_the_editor | covered | pass | 7 |
| A word wider than the editor | crates/mu-tui/tests/editor.rs: word_wider_than_the_editor | covered | pass | 7 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 7 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 7 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | covered | pass | 7 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 7 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 7 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 7 |
| A terminal of 8 rows | crates/mu-tui/tests/editor.rs: terminal_of_8_rows | covered | pass | 7 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 7 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 7 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 7 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 7 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 7 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 7 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 7 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 7 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 7 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 7 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | covered | pass | 7 |
| A larger block in a small split | crates/mu-tui/tests/arrange.rs: a_larger_block_in_a_small_split_keeps_its_size | covered | pass | 7 |
| A border that cannot move | crates/mu-tui/tests/arrange.rs: a_border_that_cannot_move_says_why | covered | pass | 7 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 7 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 7 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 7 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 7 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 7 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 7 |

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

- verify: Every task of apply.json is done, and all seven verification runs exited 0.
- verify: I1, I2 and I3 of design.md hold at their Enforced paths (view.rs draw_too_small and shrink call, update.rs gates), and their tests exist: only_the_notice_shows_below_the_minimum, the_help_closes and a_small_screen_ends_arrange_mode, and the proptests no_input_acts_below_the_minimum and a_letter_acts_at_or_over_the_minimum.
- verify: The scenarios 'No room above the editor' and 'No room on a screen of 2 columns' now reach their THEN through the gate of on_input_key (update.rs 656), not through the room check of complete-menu: at 80x3 and 2x24 Ctrl+Space is dropped before the menu code runs. design.md Not covered states this choice, so it is no finding.
- verify: a_short_menu_shows_the_rows_in_view takes the total of `1-<rows>/8` from menu_rows, the code under test; the_menu_shows_at_most_8_rows pins that total to 8 for `/la`, so the pair asserts the `/8` of 'A short screen'.
- verify: 80x8 is not too small: Model::too_small compares with `rows < MIN_ROWS`, so 'A short screen' draws the layout and the menu as before.
- verify: a_narrow_statusline calls statusline::row at width 40 and draws no frame. The view draws the statusline through the same statusline::cells with the width of its row, which is the full screen width in the layout STATUS, so the exact equality bounds the row at 40 columns.
- verify: Only 'The hint stops at the edge' changed in this change (30 to 40 columns); the test at app.rs:5598 draws a 40x24 TestBackend, which is at the minimum, so the gate of D1 does not hide the editor.
- verify: No open task: apply.json lists all 11 tasks as done, and the verification runs record 0 failures.
- verify: The scenarios of this batch at or over 40x8 rest on code that predates the change (the editor limit in crates/mu-config/src/layout/solve.rs, Editor::cursor in crates/mu-tui/src/editor.rs); the change moved their tests to 40 columns and added the 8-row test.
- verify: The scenarios of 3 rows and 1 row rest on the gate of on_input_key in crates/mu-tui/src/update.rs and the notice of draw_too_small in crates/mu-tui/src/view.rs.
- verify: The drag case of the requirement 'A new configuration ends an edit of the layout' under the minimum has no scenario. Its test a_small_screen_ends_a_drag (crates/mu-tui/tests/app.rs:6979) asserts no save and the layout put back, but not the line that names what ended the drag. The code says it through say_ended in Model::shrink.
- verify: In a_larger_block_in_a_small_split_keeps_its_size, the helper arrange() draws at 80 columns, and the test draws at 40 again before the keys, so the resize is judged on a 40-column frame as D6 needs.
- verify: page_up_does_nothing_below_the_minimum draws its first frame at 80x3, so the pane has no geometry when PageUp comes and scroll_pages returns early; the THEN is asserted, but the test would pass with the gate of on_input_key removed. page_keys_do_nothing_below_the_minimum has 5 lines in an 18-row pane, so it too cannot tell the gate from a scroll with nothing to scroll. The gate itself is the subject of the batch of 'Below the minimum only quit acts'.
- verify: 'A pane of no rows' says the client is still running; the test checks this at the model as no Effect::Quit from PageUp and PageDown, and no panic.
- verify: The four unchanged scenarios (Back and forward, A new line while scrolled back, Enter returns to the bottom, The mouse wheel) run at 80x24, where too_small() is false; their tests pass in the run of cargo nextest run -p mu-tui --test app --locked.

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
| crates/mu-tui/src/config.rs | c41114aa45e8239de36f60bf2d17d6ee7c5716ba |
| crates/mu-tui/src/lib.rs | 826ac0158be9910e940fca57b45c96662d792257 |
| crates/mu-tui/src/model.rs | 069ae3608b93a37ee27af554926d90bd3d7db434 |
| crates/mu-tui/src/update.rs | 21427b63ec357cf92c6e687c40d4b849fa31a5b4 |
| crates/mu-tui/src/view.rs | 4e66c00da6ba477532c4922992e962096dd56d67 |
| crates/mu-tui/tests/app.rs | 9c3778a5f4765c21abf0d3becc77814e869c2d24 |
| crates/mu-tui/tests/arrange.rs | 6c499b5db0f975c0d291fe1f7b3e444bbe9e24c0 |
| crates/mu-tui/tests/editor.rs | 6e98058e6e9746216d5f99626658ba0c5168a3b7 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | 8bff824dce616d63da9cc2458ec314ede1f0272e |
| crates/mu-tui/tests/update.rs | ec1bf0c4dbd6c037980587383b76953d056028ad |
| docs/src/content/docs/guides/client.md | 0ef587cf9f8fd7fbe44dc73117768fb87e214a66 |
| docs/src/content/docs/guides/layouts.md | a49f28513c84f0a9f11c60a2ca9fd6979e4990b7 |
| openspec/changes/client-min-screen/.openspec.yaml | 2a599663a5278a4c738e431dd76f1cdc4131e9a2 |
| openspec/changes/client-min-screen/clarify.md | 10f19ee256f70379d2bb11418984f6d7090ea832 |
| openspec/changes/client-min-screen/design.md | 8fb18785b995d508dc6957203057e71a8bb64e4d |
| openspec/changes/client-min-screen/proposal.md | a002e3ff022ecb9c5e77d13b2cbb879500eafc4e |
| openspec/changes/client-min-screen/specs/client-layout/spec.md | 40ee4d166d8000c469166c6c926170a5175cdc86 |
| openspec/changes/client-min-screen/specs/client-overlay/spec.md | 182ef5e3b6d85c4ea66d11b29a556cb409db02e2 |
| openspec/changes/client-min-screen/specs/client-statusline/spec.md | 2736aaaed7bd6837b1d5dac1d81510cc8114971d |
| openspec/changes/client-min-screen/specs/command-completion/spec.md | cdcc3678a5329ea8b8e2e24fe939cce7fd9e65b7 |
| openspec/changes/client-min-screen/specs/input-editor/spec.md | a978d14bbe011b324010c091286c2325e2ec9352 |
| openspec/changes/client-min-screen/specs/layout-editing/spec.md | 447e155eb8351ab343401667acf08c91eb06bc07 |
| openspec/changes/client-min-screen/specs/terminal-client/spec.md | 7731f3f6462d8b9f772b860740fe4de20af59df3 |
| openspec/changes/client-min-screen/tasks.md | sha256:6e8d4a5f8e048cd8c19073004f9105240e57c905f54f27b986c13f4d933c4162 |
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
