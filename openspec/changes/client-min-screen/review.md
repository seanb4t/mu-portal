---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T18:58:32+00:00
head: 54b8d91e2f79f8d6ef25ff07ce0c22425481cfa3
round: 5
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
| R-18 | verify | blocker | in-change | the requirement 'The statusline shows two lists of segments' is PARTIAL: The code at head gives both scenarios: it shows the right side in full and cuts the left side at 40 columns to `alpha/` and 24 x, a space and `connected`. 'The default segments' is tested. The only test of 'A narrow terminal' cannot fail if the left side is not cut, because it bounds no width (ver-1). | review > requirement — "The statusline shows two lists of segments" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The test of 'A narrow terminal' calls statusline::row(&app, 40) and draws no 40-column frame, so the row has no width bound. It checks only a prefix and a suffix. If row() skipped the cut of the left side and returned the 40-character id, a space and `connected` (50 columns), the test would still pass. A 40-column terminal would then clip `connected`. This test is the only one of the branch that cuts the left side next to a right side. | crates/mu-tui/tests/app.rs:3038 — "let row = mu_tui::statusline::row(&app, 40);" | Assert the exact row: assert_eq!(row, format!("alpha/{} connected", "x".repeat(24))). As an alternative, draw a 40-column frame and assert that its statusline row starts with alpha/x and ends with connected. |  |  | false-test |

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

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/src/view.rs:166 — "let text = if model.quit_arm.is_some() && model.waiting_lines() > 0 {"; crates/mu-tui/src/view.rs:175 — "height: area.height.min(1),"; crates/mu-tui/tests/app.rs:6756 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:6789 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-tui/tests/app.rs:6820 — "assert!(rows[0].starts_with("1 line not sent yet"), "{rows:#?}");"; crates/mu-tui/tests/app.rs:6902 — "assert_eq!(rows_sized(&mut app, 30, 24)[0], "need 40x8, have 30x24");"; crates/mu-cli/tests/client.rs:4444 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)" |  | 5 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:614 — "if model.too_small() {"; crates/mu-tui/src/update.rs:933 — "if model.too_small() {"; crates/mu-tui/src/config.rs:192 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6865 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:6877 — "assert_eq!((effects, app.input().as_str()), (vec![], ""));"; crates/mu-tui/tests/app.rs:6913 — "assert_eq!(press(&mut app, ctrl('c')), []);"; crates/mu-tui/tests/app.rs:6889 — "assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));"; crates/mu-cli/tests/client.rs:4457 — ".success()"; crates/mu-tui/tests/update.rs:3898 — "proptest::prop_assert_eq!(update(&mut model, input), []);" |  | 5 |
| A resize below the minimum closes a modal | MET | crates/mu-tui/src/view.rs:127 — "model.shrink();"; crates/mu-tui/src/config.rs:182 — "self.modal = None;"; crates/mu-tui/tests/app.rs:6834 — "assert_eq!("; crates/mu-tui/tests/app.rs:6836 — "(true, "draft")"; crates/mu-tui/tests/app.rs:6848 — "assert_eq!(newest.map(String::as_str), Some("ping"), "{rows:#?}");" |  | 5 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:277 — ".min(screen.width);"; crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/modal.rs:285 — "return Some(Rect::new(x, above - height, width, height));"; crates/mu-tui/tests/app.rs:5734 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5748 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6381 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5754 — "let world = format!("alpha/{}", "x".repeat(44));"; crates/mu-tui/tests/app.rs:5760 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 5 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/modal.rs:269 — "if screen.width < LEAST_WIDTH {"; crates/mu-tui/src/modal.rs:288 — "(screen.bottom() - below >= LEAST_HEIGHT).then(\|\| {"; crates/mu-tui/tests/app.rs:6242 — "sized(&mut app, 80, 3);"; crates/mu-tui/tests/app.rs:6247 — "(true, "/disc")"; crates/mu-tui/tests/app.rs:6349 — "sized(&mut app, 2, 24);"; crates/mu-tui/tests/app.rs:6275 — "("─", editor.bottom() + 1, "/disc".to_owned())" |  | 5 |
| The statusline shows two lists of segments | PARTIAL | crates/mu-tui/src/statusline.rs:105 — "let (right_cut, right_width) = profile.cut(&right, width, true);"; crates/mu-tui/src/statusline.rs:113 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-cli/tests/client.rs:2014 — "row.starts_with("alpha/aria \| connected")"; crates/mu-tui/tests/app.rs:3040 — "row.starts_with("alpha/x") && row.ends_with("connected")," | The code at head gives both scenarios: it shows the right side in full and cuts the left side at 40 columns to `alpha/` and 24 x, a space and `connected`. 'The default segments' is tested. The only test of 'A narrow terminal' cannot fail if the left side is not cut, because it bounds no width (ver-1). | 5 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:435 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/editor.rs:100 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/src/view.rs:716 — "let (after_name, hint) = crate::completion::hint(&text, cursor)?;"; crates/mu-tui/tests/app.rs:5600 — "let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();"; crates/mu-tui/tests/app.rs:5604 — "assert_eq!(row, "/connect [world]  connect a world, the w");"; crates/mu-tui/tests/app.rs:5558 — "let ghost = cells[7..].iter().all(\|cell\| cell.fg == ghost_fg());" |  | 5 |
| The editor wraps a long line | MET | crates/mu-tui/src/editor.rs:71 — "self.textarea.wrapped_row_count(width)"; crates/mu-tui/tests/editor.rs:94 — "let rows = bottom(&mut app, 40, 24, 2);"; crates/mu-tui/tests/editor.rs:98 — ""aaaaa bbbbb ccccc ddddd eeeee fffff","; crates/mu-tui/tests/editor.rs:105 — "[Effect::Send {"; crates/mu-tui/tests/editor.rs:118 — "["x".repeat(40), "x".repeat(10)]" |  | 5 |
| The editor grows with its text | MET | crates/mu-tui/src/view.rs:115 — "solve(model.layout(), Area::new(width, height), &rows_of)"; crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/view.rs:170 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/editor.rs:145 — "assert_eq!(rows[17..22], ["", RULE, "one", "two", "three"]);"; crates/mu-tui/tests/editor.rs:162 — "assert_eq!(rows[4..8], [RULE, "10", "11", "12"]);"; crates/mu-tui/tests/editor.rs:187 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor.rs:195 — "assert_eq!(screen(&mut app, 80, 1), ["need 40x8, have 80x1"]);"; crates/mu-tui/tests/editor.rs:207 — "assert_eq!(rows[1..6], [RULE, "", "", RULE, "12"], "{rows:#?}");"; crates/mu-tui/tests/editor.rs:217 — "assert_eq!(screen(&mut app, 80, 24)[19..22], ["", RULE, ""]);" |  | 5 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/editor.rs:88 — ".min(last_column);"; crates/mu-tui/src/view.rs:705 — "frame.set_cursor_position(cursor);"; crates/mu-cli/tests/client.rs:647 — "cursor_at(&client, 21, 5).await;"; crates/mu-cli/tests/client.rs:688 — "cursor_with_rows(&client, 21, 2, \|rows\| {"; crates/mu-cli/tests/client.rs:700 — "editor_rows(rows, 1) == [full.as_str()] && !rows[20].contains('x')" |  | 5 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/view.rs:126 — "if !was_small {"; crates/mu-tui/src/config.rs:183 — "let ended = self.take_edits(true);"; crates/mu-tui/src/config.rs:184 — "self.say_ended("the screen is too small", ended);"; crates/mu-tui/tests/app.rs:6948 — "assert_ne!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6952 — "assert_eq!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6974 — "assert_eq!(effects, []);"; crates/mu-tui/tests/arrange.rs:446 — "assert_eq!(app.layout().lines(), other);"; crates/mu-tui/tests/app.rs:3731 — "assert!(rows.contains("the drag ended"), "{rows}");" |  | 5 |
| A resize with no room is refused | MET | crates/mu-config/src/layout/change.rs:403 — ""the split has no room for another size","; crates/mu-tui/src/update.rs:1121 — "model.hint(Level::Warning, reason);"; crates/mu-tui/tests/arrange.rs:776 — "assert_eq!(app.layout().lines(), NESTED);"; crates/mu-tui/tests/arrange.rs:778 — "assert!(shown[23].contains("no room"), "{shown:#?}");"; crates/mu-tui/tests/arrange.rs:810 — "assert!(words.join(" ").contains("has no room"), "{shown}");" |  | 5 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:933 — "if model.too_small() {"; crates/mu-tui/src/view.rs:125 — "if model.too_small() {"; crates/mu-tui/src/view.rs:170 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/app.rs:743 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "35");"; crates/mu-tui/tests/app.rs:752 — "assert_eq!(pane_rows(&mut app), before);"; crates/mu-tui/tests/app.rs:769 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "You say, \\"hi\\"");"; crates/mu-tui/tests/app.rs:783 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:812 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:827 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 5 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 5 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 5 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 5 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 5 |
| The line is sent while a quit waits | crates/mu-tui/tests/app.rs: the_line_is_sent_while_a_quit_waits | covered | pass | 5 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 5 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing | covered | pass | 5 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 5 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen | covered | pass | 5 |
| Another key cancels a quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit | covered | pass | 5 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 5 |
| The help closes | crates/mu-tui/tests/app.rs: the_help_closes | covered | pass | 5 |
| Output arrives on a small screen | crates/mu-tui/tests/app.rs: output_arrives_on_a_small_screen | covered | pass | 5 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 5 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen, a_short_menu_shows_the_rows_in_view, the_menu_shows_at_most_8_rows | covered | pass | 5 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 5 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 5 |
| No room on a screen of 2 columns | crates/mu-tui/tests/app.rs: no_menu_on_a_screen_of_2_columns | covered | pass | 5 |
| An editor at the top of the screen | crates/mu-tui/tests/app.rs: the_menu_below_an_editor_at_the_top | covered | pass | 5 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 5 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | partial | pass | 5 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 5 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 5 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 5 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 5 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 5 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 5 |
| A line wider than the editor | crates/mu-tui/tests/editor.rs: line_wider_than_the_editor | covered | pass | 5 |
| A word wider than the editor | crates/mu-tui/tests/editor.rs: word_wider_than_the_editor | covered | pass | 5 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 5 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 5 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | covered | pass | 5 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 5 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 5 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 5 |
| A terminal of 8 rows | crates/mu-tui/tests/editor.rs: terminal_of_8_rows | covered | pass | 5 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 5 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 5 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 5 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 5 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 5 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 5 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 5 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 5 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 5 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 5 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | covered | pass | 5 |
| A larger block in a small split | crates/mu-tui/tests/arrange.rs: a_larger_block_in_a_small_split_keeps_its_size | covered | pass | 5 |
| A border that cannot move | crates/mu-tui/tests/arrange.rs: a_border_that_cannot_move_says_why | covered | pass | 5 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 5 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 5 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 5 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 5 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_in_a_pane_of_one_row | covered | pass | 5 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_in_a_pane_of_no_rows | covered | pass | 5 |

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
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_pane_of_one_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_in_a_pane_of_no_rows)'`

## Dropped

None.

## Lens notes

- verify: Every task of apply.json is done, and the 7 verification runs exited 0.
- verify: I1, I2 and I3 of design.md are enforced at their Enforced paths (view.rs view/draw_too_small, config.rs shrink called from view.rs, update.rs gates in on_input_key, on_paste and on_mouse), and their tests exist: only_the_notice_shows_below_the_minimum, the_help_closes with a_small_screen_ends_arrange_mode, and the proptests no_input_acts_below_the_minimum and a_letter_acts_at_or_over_the_minimum in crates/mu-tui/tests/update.rs.
- verify: Prior rows R-13 and R-15 (the test of Output arrives on a small screen) stay closed: the test now asserts that the newest non-empty row of the output pane is ping.
- verify: The `/8` of 'A short screen' is asserted in two tests: a_short_menu_shows_the_rows_in_view checks `1-{rows}/{count}` with count read from the model, and the_menu_shows_at_most_8_rows asserts that the menu of `/la` has 8 rows. Neither test is in the diff.
- verify: Below 40x8 the gate of on_input_key drops Ctrl+Space before the room check of menu_area runs, so the two no-room scenarios pass through the gate. design.md lists this under Not covered, and the tests would fail if a menu opened at 80x3 or 2x24 and survived the redraw at 80x24.
- verify: The test the_default_segments writes an empty clients/global.toml, while the GIVEN of 'The default segments' says that the configuration directory holds no clients directory. The test is not in the diff, and an empty layer gives the default segments.
- verify: Model::too_small is false at 40 columns (columns < MIN_COLUMNS), so a 40-column screen draws the statusline as the scenario 'A narrow terminal' needs. The verification runs of mu-tui app and of mu-cli client exited 0.
- verify: The only scenario this change modifies, 'The hint stops at the edge', moves from 30 to 40 columns as D5 and task 4.4 say; the test draws a 40x24 TestBackend and asserts the exact 40-character row.
- verify: At 40 columns the default editor spans the whole screen width, so the cut in EditorState::draw_ghost and the clip of the buffer fall on the same column; the test pins the THEN value but cannot tell the two apart. The scenario names the last column of the editor, which is the last column here, so this is no finding.
- verify: Batch 5 grades only the three input-editor requirements; the decisions D1 to D3 were read at the code that these scenarios go through (view.rs gate and notice, update.rs key gate), and no drift from them was found there.
- verify: The 40-column pty tests run the client at 40 columns while vt100 parses an 80-column screen, as start_sized documents; the client writes only the first 40 columns, so the asserted rows and cursor cells hold.
- verify: The test a_small_screen_ends_a_drag (crates/mu-tui/tests/app.rs:6963) checks that the drag ends with no save and that the layout is back, but not the line that names what ended it. The requirement prose asks for that line, and no scenario names the drag case. say_ended gives the line as a hint in config.rs:202.
- verify: Task 2.1 places the drag test in crates/mu-tui/tests/arrange.rs, but it is in crates/mu-tui/tests/app.rs as a_small_screen_ends_a_drag. The behaviour that the task names is tested.
- verify: prior R-14 and R-16 stay closed: a_small_screen_ends_arrange_mode now picks the notices block with c, presses >, and asserts that the layout changed (app.rs:6947-6948) before it checks that the lines from before arrange mode are back.
- verify: Tasks 1.1 to 5.1 are all done in apply.json, so no open-task finding.
- verify: 'A pane of one row' draws its first frame at 80x3 with no earlier 80x24 frame, so the gate is set by the first frame, as in the scenario; a PageUp that acted would leave the pane scrolled back at 24 rows and fail the row-19 check.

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
| R-17 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3038] | fixed | fc5d9c286d64bd99c7d8adb87aa9b6741bb512b5 | 5 |  |  | The test of 'A narrow terminal' calls statusline::row(&app, 40) and draws no 40-column frame, so the row has no width bound. It checks only a prefix and a suffix. If row() skipped the cut of the left side and returned the 40-character id, a space and `connected` (50 columns), the test would still pass. A 40-column terminal would then clip `connected`. This test is the only one of the branch that cuts the left side next to a right side. |
| R-18 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The statusline shows two lists of segments"] | fixed | fc5d9c286d64bd99c7d8adb87aa9b6741bb512b5 | 5 |  |  | the requirement 'The statusline shows two lists of segments' is PARTIAL: The code at head gives both scenarios: it shows the right side in full and cuts the left side at 40 columns to `alpha/` and 24 x, a space and `connected`. 'The default segments' is tested. The only test of 'A narrow terminal' cannot fail if the left side is not cut, because it bounds no width (ver-1). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 516a333ef498e42b633d1940c07d264d9573bd26 |
| crates/mu-tui/src/config.rs | 3e6112800f4c3ec076a6bd4cbb25f6685b222917 |
| crates/mu-tui/src/lib.rs | 826ac0158be9910e940fca57b45c96662d792257 |
| crates/mu-tui/src/model.rs | 8517ee841bdcdeed9aa6364f12ea8f7f0721eaec |
| crates/mu-tui/src/update.rs | 3451ee02369f5b6ae6664a908220f1b8f08f3e84 |
| crates/mu-tui/src/view.rs | ee770cfdf14ad5d8db23d93d929a24da9721b82f |
| crates/mu-tui/tests/app.rs | 0b08b9fd492cf47ed2a5bceb2c81bea58b30bb3a |
| crates/mu-tui/tests/arrange.rs | 6c499b5db0f975c0d291fe1f7b3e444bbe9e24c0 |
| crates/mu-tui/tests/editor.rs | 6e98058e6e9746216d5f99626658ba0c5168a3b7 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | 8bff824dce616d63da9cc2458ec314ede1f0272e |
| crates/mu-tui/tests/update.rs | ec1bf0c4dbd6c037980587383b76953d056028ad |
| docs/src/content/docs/guides/client.md | 229fd76c2e0268a49d36f8704446ba786cdc8573 |
| docs/src/content/docs/guides/layouts.md | a49f28513c84f0a9f11c60a2ca9fd6979e4990b7 |
| openspec/changes/client-min-screen/.openspec.yaml | 2a599663a5278a4c738e431dd76f1cdc4131e9a2 |
| openspec/changes/client-min-screen/clarify.md | 10f19ee256f70379d2bb11418984f6d7090ea832 |
| openspec/changes/client-min-screen/design.md | fb469a9a82b14bcca42511d545f9390ab2129567 |
| openspec/changes/client-min-screen/proposal.md | c1979df4147bb327b4601b40da12f58713425447 |
| openspec/changes/client-min-screen/specs/client-layout/spec.md | 6468a977afaca596d066926d2d51bce4aa9cdbc9 |
| openspec/changes/client-min-screen/specs/client-overlay/spec.md | 182ef5e3b6d85c4ea66d11b29a556cb409db02e2 |
| openspec/changes/client-min-screen/specs/client-statusline/spec.md | 2736aaaed7bd6837b1d5dac1d81510cc8114971d |
| openspec/changes/client-min-screen/specs/command-completion/spec.md | cdcc3678a5329ea8b8e2e24fe939cce7fd9e65b7 |
| openspec/changes/client-min-screen/specs/input-editor/spec.md | a978d14bbe011b324010c091286c2325e2ec9352 |
| openspec/changes/client-min-screen/specs/layout-editing/spec.md | 447e155eb8351ab343401667acf08c91eb06bc07 |
| openspec/changes/client-min-screen/specs/terminal-client/spec.md | 7731f3f6462d8b9f772b860740fe4de20af59df3 |
| openspec/changes/client-min-screen/tasks.md | sha256:153346b365616ec681edcf0de385d484201c5435aea1d6737d97c8a5313f0953 |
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
