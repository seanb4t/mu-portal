---
verdict: approve
phase: implementation
reviewed_at: 2026-12-08T18:41:16+00:00
head: 9ce5e425f6a7543be9cd4384782040a25ddf6a95
round: 4
next_id: 17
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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/src/view.rs:164 — "let text = if model.quit_arm.is_some() {"; crates/mu-tui/tests/app.rs:6745 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:6778 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-tui/tests/app.rs:6809 — "assert!(rows[0].starts_with("1 line not sent yet"), "{rows:#?}");"; crates/mu-cli/tests/client.rs:4444 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)" |  | 4 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:615 — "if model.too_small() {"; crates/mu-tui/src/update.rs:929 — "if model.too_small() {"; crates/mu-tui/tests/app.rs:6854 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:6878 — "assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));"; crates/mu-cli/tests/client.rs:4457 — ".success()"; crates/mu-tui/tests/update.rs:3898 — "proptest::prop_assert_eq!(update(&mut model, input), []);" |  | 4 |
| A resize below the minimum closes a modal | MET | crates/mu-tui/src/config.rs:181 — "self.modal = None;"; crates/mu-tui/src/view.rs:126 — "model.shrink();"; crates/mu-tui/tests/app.rs:6823 — "assert_eq!("; crates/mu-tui/tests/app.rs:6824 — "(app.modal().is_none(), app.input().as_str()),"; crates/mu-tui/tests/app.rs:6837 — "assert_eq!(newest.map(String::as_str), Some("ping"), "{rows:#?}");" |  | 4 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:277 — ".min(screen.width);"; crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/modal.rs:284 — "let height = wanted.min(above - screen.y);"; crates/mu-tui/src/view.rs:145 — "let anchor = anchor_in(model_input(&solved, &model.input_id()), &solved, area);"; crates/mu-tui/src/view.rs:275 — "let area = open.area(screen);"; crates/mu-tui/tests/app.rs:5733 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5747 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6370 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5753 — "let world = format!("alpha/{}", "x".repeat(44));"; crates/mu-tui/tests/app.rs:5759 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 4 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:105 — "let (right_cut, right_width) = profile.cut(&right, width, true);"; crates/mu-tui/src/statusline.rs:113 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-tui/src/view.rs:732 — "let (text, notices) = crate::statusline::cells(model, row.width);"; crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/tests/app.rs:3039 — "row.starts_with("alpha/x") && row.ends_with("connected"),"; crates/mu-tui/tests/app.rs:3030 — "let world = format!("alpha/{}", "x".repeat(34));"; crates/mu-cli/tests/client.rs:2014 — "row.starts_with("alpha/aria \| connected")" |  | 4 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:433 — "1 + word.name.len(),"; crates/mu-tui/src/completion.rs:435 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/editor.rs:100 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/src/view.rs:694 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/tests/app.rs:5599 — "let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();"; crates/mu-tui/tests/app.rs:5603 — "assert_eq!(row, "/connect [world]  connect a world, the w");"; crates/mu-tui/tests/app.rs:5557 — "let ghost = cells[7..].iter().all(\|cell\| cell.fg == ghost_fg());" |  | 4 |
| The editor wraps a long line | MET | crates/mu-tui/src/view.rs:697 — "frame.render_stateful_widget(Editor, rect(pane.area), state);"; crates/mu-tui/tests/editor.rs:94 — "let rows = bottom(&mut app, 40, 24, 2);"; crates/mu-tui/tests/editor.rs:118 — "["x".repeat(40), "x".repeat(10)]" |  | 4 |
| The editor grows with its text | MET | crates/mu-config/src/layout/solve.rs:209 — ".min(total / 2)"; crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/tests/editor.rs:187 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor.rs:195 — "assert_eq!(screen(&mut app, 80, 1), ["need 40x8, have 80x1"]);"; crates/mu-tui/tests/editor.rs:207 — "assert_eq!(rows[1..6], [RULE, "", "", RULE, "12"], "{rows:#?}");" |  | 4 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/view.rs:703 — "frame.set_cursor_position(cursor);"; crates/mu-cli/tests/client.rs:688 — "cursor_with_rows(&client, 21, 2, \|rows\| {"; crates/mu-cli/tests/client.rs:699 — "cursor_with_rows(&client, 21, 39, \|rows\| {"; crates/mu-cli/tests/client.rs:647 — "cursor_at(&client, 21, 5).await;" |  | 4 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/src/view.rs:126 — "model.shrink();"; crates/mu-tui/src/config.rs:182 — "let ended = self.take_edits(true);"; crates/mu-tui/src/config.rs:183 — "self.say_ended("the screen is too small", ended);"; crates/mu-tui/src/config.rs:135 — "self.end_edits("the configuration changed", false);"; crates/mu-tui/tests/app.rs:6900 — "assert_ne!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6904 — "assert_eq!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:6908 — ".any(\|notice\| notice.contains("the screen is too small")),"; crates/mu-tui/tests/app.rs:6926 — "assert_eq!(effects, []);"; crates/mu-tui/tests/arrange.rs:446 — "assert_eq!(app.layout().lines(), other);"; crates/mu-tui/tests/app.rs:3730 — "assert!(rows.contains("the drag ended"), "{rows}");" |  | 4 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/pane.rs:782 — "pub(crate) const fn page_step(rows: usize) -> usize {"; crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/update.rs:929 — "if model.too_small() {"; crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/src/view.rs:168 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/app.rs:742 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "35");"; crates/mu-tui/tests/app.rs:751 — "assert_eq!(pane_rows(&mut app), before);"; crates/mu-tui/tests/app.rs:768 — "assert_eq!(pane_rows(&mut app).last().unwrap(), "You say, \\"hi\\"");"; crates/mu-tui/tests/app.rs:782 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));"; crates/mu-tui/tests/app.rs:811 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:826 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 4 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 4 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 4 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 4 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 4 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 4 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing | covered | pass | 4 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 4 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen | covered | pass | 4 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 4 |
| The help closes | crates/mu-tui/tests/app.rs: the_help_closes | covered | pass | 4 |
| Output arrives on a small screen | crates/mu-tui/tests/app.rs: output_arrives_on_a_small_screen | covered | pass | 4 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 4 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen; a_short_menu_shows_the_rows_in_view; the_menu_shows_at_most_8_rows | covered | pass | 4 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 4 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 4 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 4 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 4 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 4 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 4 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 4 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 4 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 4 |
| A line wider than the editor | crates/mu-tui/tests/editor.rs: line_wider_than_the_editor | covered | pass | 4 |
| A word wider than the editor | crates/mu-tui/tests/editor.rs: word_wider_than_the_editor | covered | pass | 4 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 4 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 4 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | covered | pass | 4 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 4 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 4 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 4 |
| A terminal of 8 rows | crates/mu-tui/tests/editor.rs: terminal_of_8_rows | covered | pass | 4 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 4 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 4 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 4 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 4 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 4 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 4 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 4 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 4 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 4 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 4 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | covered | pass | 4 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 4 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 4 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 4 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 4 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_in_a_pane_of_one_row | covered | pass | 4 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_in_a_pane_of_no_rows | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_at_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_column_too_narrow)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=only_the_notice_shows_below_the_minimum)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_screen_one_column_too_narrow_hides_the_cursor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_row_too_short)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_of_one_cell)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_warning_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_grows_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_does_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_works_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_sequence_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_closes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=output_arrives_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_sits_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_short_menu_shows_the_rows_in_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_at_most_8_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_narrow_screen)'`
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
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_pane_of_one_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_in_a_pane_of_no_rows)'`

## Dropped

None.

## Lens notes

- verify: Task 5.1 (prior R-12) is now ticked in tasks.md and done in apply.json; every task of the change is done.
- verify: Prior R-13 is gone: output_arrives_on_a_small_screen now takes the newest non-empty row of the pane rows of alpha/aria at 80x24 and compares it with ping.
- verify: A screen of one cell: the clause 'the client is still running' is checked at the model level only as a draw at 1x1 that completes without a panic and returns ['n']; no pty run at 1x1 exists. The view has no exit path, so this is judged sufficient.
- verify: D1, D2, D3 and D4 hold as written: Model::screen is an Option, the shrink in config.rs closes the modal, calls take_edits(true) and say_ended and clears waiting, and too_small() gates only on_input_key, on_paste and on_mouse.
- verify: I1, I2 and I3 are enforced at their Enforced paths, and their tests exist: only_the_notice_shows_below_the_minimum, the_help_closes with a_small_screen_ends_arrange_mode, and no_input_acts_below_the_minimum with a_letter_acts_at_or_over_the_minimum.
- verify: Of this requirement only the scenario 'A narrow screen' changed (10 to 40 columns, with a world id of 50 characters); the test builds alpha/ plus 44 characters, so the menu wants 52 columns and the width cap of menu_area is exercised at 40 columns.
- verify: The batch has no prior.json row for this requirement, and task 4.4, which covers it, is done in apply.json.
- verify: a_narrow_statusline calls mu_tui::statusline::row(&app, 40) directly and draws no 40-column frame, so on its own it would also pass if the gate closed at 40 columns. The view at 40 columns is covered by first_view_snapshot (40x8, statusline row alpha/aria at full width) and too_small() compares with < MIN_COLUMNS, so the scenario holds at head.
- verify: The Default segments scenario is not changed by this change in content; its pty test runs through with_layer, which writes an empty clients/global.toml rather than no clients directory. An empty layer gives the same defaults (Segment::LEFT_DEFAULT and RIGHT_DEFAULT in crates/mu-server/src/store.rs).
- verify: The change touches this requirement only in the scenario 'The hint stops at the edge': the test moved from 30 to 40 columns (app.rs lines 5599 to 5603), as task 4.4 and D5 say. The other five scenarios and their tests are unchanged.
- verify: Each test types with support::type_text and sends no Msg::Ghost, so the hint shows with no pause, as the scenarios ask.
- verify: Prior row R-12 (task 5.1 not done) belongs to no requirement of this batch; tasks.md at head ticks 5.1 and apply.json lists it done, so batch 5 raises nothing on it.
- verify: R-14 is gone at head: a_small_screen_ends_arrange_mode now picks a block with c, grows it with >, asserts the layout changed, and after 30x24 and 80x24 asserts the lines from before arrange mode are back, so a shrink through take_edits(false) would fail it.
- verify: Task 2.1 places the drag test in crates/mu-tui/tests/arrange.rs; it is a_small_screen_ends_a_drag in crates/mu-tui/tests/app.rs instead. It asserts no save on release and the layout put back, but not the line that names the end of the drag.
- verify: Verification run 'cargo nextest run -p mu-tui --locked' exited 0, and it covers every test cited in the matrix.
- verify: page_up_in_a_pane_of_one_row draws its first frame at 80x3, so the pane has no geometry yet and Pane::scroll_pages returns early (crates/mu-tui/src/pane.rs:483) even with the gate of on_input_key removed. The test asserts the THEN of the scenario as written. The gate itself is proved by the I3 property test of crates/mu-tui/tests/update.rs, which batch 7 does not grade. A draw at 80x24 before the 80x3 frame would make this test fail without the gate too.
- verify: The clause 'The step SHALL be at least one row' no longer has a scenario, because the scenario of a one-row pane now describes the screen below the minimum. page_step in crates/mu-tui/src/pane.rs:782 still enforces it. This asks for no action.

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

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 516a333ef498e42b633d1940c07d264d9573bd26 |
| crates/mu-config/src/layout/change.rs | 59792976bb6826975c4a28d4f5f509365490f2de |
| crates/mu-config/tests/layout.proptest-regressions | f9eec3ff29f480ef3b689c3f45d05a42dedb9acc |
| crates/mu-config/tests/layout.rs | dc4915c203760f0d8b2a43df5430c0f466440204 |
| crates/mu-tui/src/config.rs | 749690cfa135ce47c0ad1a6003983f586d8aa7ba |
| crates/mu-tui/src/lib.rs | 826ac0158be9910e940fca57b45c96662d792257 |
| crates/mu-tui/src/model.rs | 5d893bcadeda28cb700313b6a17330b9eb83c0dd |
| crates/mu-tui/src/update.rs | 464e1858dc12af179c8380b893978bc6d1db42a9 |
| crates/mu-tui/src/view.rs | 131c3bee8298383544bec62a55aeff974476f355 |
| crates/mu-tui/tests/app.rs | 2f6f42389a413bb27b3096e155ae276a13417330 |
| crates/mu-tui/tests/arrange.rs | ba9675ba5a9c5286122a6640aae48865e3d21b0c |
| crates/mu-tui/tests/editor.rs | 6e98058e6e9746216d5f99626658ba0c5168a3b7 |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | 8bff824dce616d63da9cc2458ec314ede1f0272e |
| crates/mu-tui/tests/update.proptest-regressions | a133bc1bbf97b884b0431ee7e93cfc6db6be6449 |
| crates/mu-tui/tests/update.rs | ec1bf0c4dbd6c037980587383b76953d056028ad |
| docs/src/content/docs/guides/client.md | 98cd7a9e3fc21161a9bc7b058088c0b7a66f6d9d |
| docs/src/content/docs/guides/layouts.md | 98798859fbf20fda823028fadd152290f08c4a83 |
| openspec/changes/client-min-screen/.openspec.yaml | 2a599663a5278a4c738e431dd76f1cdc4131e9a2 |
| openspec/changes/client-min-screen/clarify.md | 10f19ee256f70379d2bb11418984f6d7090ea832 |
| openspec/changes/client-min-screen/design.md | c4fb949273ced70bc4d8de17fda2369b509f84fa |
| openspec/changes/client-min-screen/proposal.md | faa7dfda304e8c42178b645b913a148b91ece34d |
| openspec/changes/client-min-screen/specs/client-layout/spec.md | 582c0a295e5f0b43b9137c669f4b7e14a9b019e0 |
| openspec/changes/client-min-screen/specs/client-overlay/spec.md | 51e774cd02b541faf84d5dfaffbcf901d715c204 |
| openspec/changes/client-min-screen/specs/client-statusline/spec.md | 2736aaaed7bd6837b1d5dac1d81510cc8114971d |
| openspec/changes/client-min-screen/specs/command-completion/spec.md | cdcc3678a5329ea8b8e2e24fe939cce7fd9e65b7 |
| openspec/changes/client-min-screen/specs/input-editor/spec.md | a978d14bbe011b324010c091286c2325e2ec9352 |
| openspec/changes/client-min-screen/specs/layout-editing/spec.md | 2f6cb92d0815a69baada4c5cf1bd7e298ac01a26 |
| openspec/changes/client-min-screen/specs/terminal-client/spec.md | 7731f3f6462d8b9f772b860740fe4de20af59df3 |
| openspec/changes/client-min-screen/tasks.md | sha256:ba22bf80d6049cee2802f96d62d5be9f4bdb4b60cd21837610b199929dee5438 |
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
