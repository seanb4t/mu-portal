---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T18:27:39+00:00
head: 0f902cd6bfdb8ebc4f5ad9182f5cf116f8f13d21
round: 3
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
| R-12 | verify | blocker | in-change | ver-1.1: Task 5.1 is not done: apply.json lists it with done false, and its step is a run of the workspace checks, not this review or the archive.; ver-5.1, ver-6.2: Task 5.1 is not done in tasks.md, and its only step is the workspace check, not this review or the archive.; ver-7.1: Task 5.1 is not ticked in tasks.md. Its step is a run of the workspace checks, not this review or the archive. | tasks.md > 5. Integration — "- [ ] 5.1 Run every check of the workspace. Verify with `mise run check`. Covers: none" | ver-1.1: Run `mise run check` at the final head (the controller's run of it at this head exited 0), and tick the box of task 5.1 in tasks.md.; ver-5.1: Run `mise run check` after the review, and tick task 5.1 when it exits 0.; ver-6.2: Run mise run check after this review passes and tick task 5.1.; ver-7.1: Run `mise run check`. The controller recorded it with exit 0, so tick task 5.1 when it exits 0 at head. |  | severity? should-fix 0.65 | unmet-requirement |
| R-15 | verify | blocker | in-change | the requirement 'A resize below the minimum closes a modal' is PARTIAL: The code holds both scenarios, and 'The help closes' is tested, but the only test of 'Output arrives on a small screen' asserts ping on any row of the screen, not on the last row of the pane of alpha/aria (ver-2). | review > requirement — "A resize below the minimum closes a modal" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-16 | verify | blocker | in-change | the requirement 'A new configuration ends an edit of the layout' is PARTIAL: Six scenarios hold and their tests assert the THEN. 'A small screen ends arrange mode' holds in the code (view.rs shrink, take_edits(true)), but its only test picks no block and changes no layout, so its check that the layout from before arrange mode is back cannot fail (ver-1). | review > requirement — "A new configuration ends an edit of the layout" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-13 | verify | should-fix | in-change | The test of 'Output arrives on a small screen' checks that some row of the whole screen equals ping, but the THEN names the last row of the pane of alpha/aria; a pane that shows ping above blank rows or scrolled up still passes. | crates/mu-tui/tests/app.rs:6835 — "assert!(rows.iter().any(\|row\| row == "ping"), "{rows:#?}");" | Assert the last row of the pane, for example with the existing helper pane_rows: assert_eq!(pane_rows(&mut app).last().map(String::as_str), Some("ping")). |  |  | false-test |
| R-14 | verify | should-fix | in-change | The test of 'A small screen ends arrange mode' never picks a block and never changes the layout: Alt+- falls back to the plain '-' of arrange-hide, which does nothing with no pick. So the check that the layout holds its lines from before arrange mode cannot fail; a shrink through take_edits(false) would pass it too. | crates/mu-tui/tests/app.rs:6896 — "press(&mut app, alt(KeyCode::Char('-')));" | In arrange mode, pick a block with its letter and hide it with '-', assert that the layout changed, then draw 30x24 and 80x24 and assert the layout equals sidebar_lines() again. |  |  | false-test |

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

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/model.rs:679 — "matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS \|\| rows < MIN_ROWS)"; crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/src/view.rs:164 — "let text = if model.quit_arm.is_some() {"; crates/mu-tui/tests/app.rs:6745 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:6778 — "assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");"; crates/mu-tui/tests/app.rs:6809 — "assert!(rows[0].starts_with("1 line not sent yet"), "{rows:#?}");"; crates/mu-cli/tests/client.rs:4444 — ".wait_screen("a hidden cursor", vt100::Screen::hide_cursor)" |  | 3 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:659 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:615 — "if model.too_small() {"; crates/mu-tui/src/update.rs:929 — "if model.too_small() {"; crates/mu-tui/src/config.rs:184 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6852 — "assert_eq!((effects, app.input().as_str()), (vec![], "draft"));"; crates/mu-tui/tests/app.rs:6864 — "assert_eq!((effects, app.input().as_str()), (vec![], ""));"; crates/mu-tui/tests/app.rs:6876 — "assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));"; crates/mu-tui/tests/update.rs:3898 — "proptest::prop_assert_eq!(update(&mut model, input), []);"; crates/mu-cli/tests/client.rs:4457 — ".success()" |  | 3 |
| A resize below the minimum closes a modal | PARTIAL | crates/mu-tui/src/view.rs:126 — "model.shrink();"; crates/mu-tui/src/config.rs:181 — "self.modal = None;"; crates/mu-tui/tests/app.rs:6824 — "(app.modal().is_none(), app.input().as_str()),"; crates/mu-tui/tests/app.rs:6835 — "assert!(rows.iter().any(\|row\| row == "ping"), "{rows:#?}");" | The code holds both scenarios, and 'The help closes' is tested, but the only test of 'Output arrives on a small screen' asserts ping on any row of the screen, not on the last row of the pane of alpha/aria (ver-2). | 3 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/src/modal.rs:277 — ".min(screen.width);"; crates/mu-tui/src/modal.rs:284 — "let height = wanted.min(above - screen.y);"; crates/mu-tui/src/view.rs:212 — ".filter(\|&row\| rule_at(row))"; crates/mu-tui/tests/app.rs:5733 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5747 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6370 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5753 — "let world = format!("alpha/{}", "x".repeat(44));"; crates/mu-tui/tests/app.rs:5759 — "assert_eq!((area.x, area.right()), (0, 40));" |  | 3 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:113 — "let (left_cut, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-tui/src/view.rs:732 — "let (text, notices) = crate::statusline::cells(model, row.width);"; crates/mu-tui/tests/app.rs:3037 — "let row = mu_tui::statusline::row(&app, 40);"; crates/mu-tui/tests/app.rs:3039 — "row.starts_with("alpha/x") && row.ends_with("connected"),"; crates/mu-cli/tests/client.rs:2014 — "row.starts_with("alpha/aria \| connected")" |  | 3 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:435 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/completion.rs:428 — "if word.kind == WordKind::Arg && !word.text.is_empty() {"; crates/mu-tui/src/editor.rs:100 — "let room = usize::from(self.area.right().saturating_sub(x));"; crates/mu-tui/src/view.rs:694 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/tests/app.rs:5599 — "let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();"; crates/mu-tui/tests/app.rs:5603 — "assert_eq!(row, "/connect [world]  connect a world, the w");"; crates/mu-tui/tests/app.rs:5561 — ""/focus <world>  give the focus to a world","; crates/mu-tui/tests/app.rs:5592 — "assert_eq!(editor_row(&mut app), "/focus b");" |  | 3 |
| The editor wraps a long line | MET | crates/mu-tui/src/editor.rs:71 — "self.textarea.wrapped_row_count(width)"; crates/mu-tui/tests/editor.rs:117 — "bottom(&mut app, 40, 24, 2),"; crates/mu-tui/tests/editor.rs:98 — ""aaaaa bbbbb ccccc ddddd eeeee fffff"," |  | 3 |
| The editor grows with its text | MET | crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/view.rs:128 — "draw_too_small(model, frame);"; crates/mu-tui/tests/editor.rs:187 — "assert_eq!(app.input(), "");"; crates/mu-tui/tests/editor.rs:195 — "assert_eq!(screen(&mut app, 80, 1), ["need 40x8, have 80x1"]);"; crates/mu-tui/tests/editor.rs:207 — "assert_eq!(rows[1..6], [RULE, "", "", RULE, "12"], "{rows:#?}");" |  | 3 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/view.rs:703 — "frame.set_cursor_position(cursor);"; crates/mu-cli/tests/client.rs:657 — "(24, 40),"; crates/mu-cli/tests/client.rs:688 — "cursor_with_rows(&client, 21, 2, \|rows\| {"; crates/mu-cli/tests/client.rs:699 — "cursor_with_rows(&client, 21, 39, \|rows\| {" |  | 3 |
| A new configuration ends an edit of the layout | PARTIAL | crates/mu-tui/src/view.rs:124 — "if model.too_small() {"; crates/mu-tui/src/view.rs:126 — "model.shrink();"; crates/mu-tui/src/config.rs:182 — "let ended = self.take_edits(true);"; crates/mu-tui/src/config.rs:183 — "self.say_ended("the screen is too small", ended);"; crates/mu-tui/tests/app.rs:6899 — "assert!(!app.arranges());"; crates/mu-tui/tests/app.rs:6922 — "assert_eq!(effects, []);"; crates/mu-tui/tests/arrange.rs:442 — "assert!(!app.arranges());" | Six scenarios hold and their tests assert the THEN. 'A small screen ends arrange mode' holds in the code (view.rs shrink, take_edits(true)), but its only test picks no block and changes no layout, so its check that the layout from before arrange mode is back cannot fail (ver-1). | 3 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/pane.rs:783 — "if rows > 1 { rows - 1 } else { 1 }"; crates/mu-tui/src/update.rs:657 — "if model.too_small() {"; crates/mu-tui/src/view.rs:168 — ""need {}x{}, have {}x{}","; crates/mu-tui/tests/app.rs:811 — "assert!(rows[19].starts_with("30 "), "{rows:#?}");"; crates/mu-tui/tests/app.rs:826 — "assert_eq!(rows, ["need 40x8, have 80x2", ""]);"; crates/mu-tui/tests/app.rs:782 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 3 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 3 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 3 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 3 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 3 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 3 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing | covered | pass | 3 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 3 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen | covered | pass | 3 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 3 |
| The help closes | crates/mu-tui/tests/app.rs: the_help_closes | covered | pass | 3 |
| Output arrives on a small screen | crates/mu-tui/tests/app.rs: output_arrives_on_a_small_screen | partial | pass | 3 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 3 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen; a_short_menu_shows_the_rows_in_view | covered | pass | 3 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 3 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 3 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 3 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 3 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 3 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 3 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 3 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 3 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 3 |
| A line wider than the editor | crates/mu-tui/tests/editor.rs: line_wider_than_the_editor | covered | pass | 3 |
| A word wider than the editor | crates/mu-tui/tests/editor.rs: word_wider_than_the_editor | covered | pass | 3 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 3 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 3 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | covered | pass | 3 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 3 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 3 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 3 |
| A terminal of 8 rows | crates/mu-tui/tests/editor.rs: terminal_of_8_rows | covered | pass | 3 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 3 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 3 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 3 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 3 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 3 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 3 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 3 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 3 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 3 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 3 |
| A small screen ends arrange mode | crates/mu-tui/tests/app.rs: a_small_screen_ends_arrange_mode | partial | pass | 3 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 3 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 3 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 3 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 3 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_in_a_pane_of_one_row | covered | pass | 3 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_in_a_pane_of_no_rows | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`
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

- verify: The rows R-3, R-5, R-9, R-10 and R-11 of prior.json that touch this batch are gone at head: D1 makes the screen an Option and app.rs tests a 0x0 frame after the first frame; client.rs asserts the hidden cursor through vt100; the I3 property test draws both edges; the quit warning is drawn in place of the notice; Not covered lists the quit bound only to a key sequence.
- verify: Invariants I1, I2 and I3 of design.md are each enforced at their Enforced path (view.rs draw_too_small and the shrink call, update.rs gates in on_input_key, on_paste and on_mouse) and each has its named test.
- verify: All verification runs at head exited 0, including the mu-tui app and update suites and the mu-cli client suite that hold the tests cited here.
- verify: Task 5.1 (Run every check of the workspace) is open in apply.json; the recorded run of mise run check exited 0. It concerns the whole change, not this batch's requirement, so this batch writes no open-task finding for it.
- verify: a_short_menu_shows_the_rows_in_view asserts the total as the length of menu_rows rather than the literal 8 of the scenario; the_menu_shows_at_most_8_rows pins that length to 8 for the same input /la, so the scenario's /8 is still asserted across the two tests.
- verify: a_narrow_statusline asserts on mu_tui::statusline::row(&app, 40) and draws no frame. draw_statusline in crates/mu-tui/src/view.rs:732 calls the same cells(model, row.width), and a_screen_at_the_minimum (crates/mu-tui/tests/app.rs:6732) shows that a 40x8 frame draws the statusline at full width with no size notice, so the pair covers the scenario.
- verify: At 40 columns the left side 'alpha/' plus 34 x (40 chars) is cut to 30 chars, one free column, then 'connected' (9 chars): statusline.rs:105-115 produces the THEN.
- verify: the_default_segments writes an empty clients/global.toml through with_layer (client.rs:1036), where the GIVEN says no clients directory. The scenario is unchanged by this change and an empty file gives the default segments; no finding.
- verify: Task 5.1 ('Run every check of the workspace') is open in apply.json; the verification run of mise run check exited 0. Batch 3 leaves the change-wide open-task row to batch 1.
- verify: Task 5.1 ('Run every check of the workspace') is open in apply.json; it belongs to no requirement of this batch, so batch 1 owns the open-task finding. The run 'mise run check' exited 0 in verification-runs.txt.
- verify: The hint code (completion::hint, view::ghost_text, Editor::draw_ghost) is unchanged by the diff; only the test the_hint_stops_at_the_edge moved from 30 to 40 columns, as task 4.4 and D5 say.
- verify: type_text in crates/mu-tui/tests/support/mod.rs sends no Msg::Ghost, so each hint test checks the hint with no pause, as the scenarios ask.
- verify: Task 4.2 names crates/mu-tui/tests/app.rs for the test of A terminal of 3 rows; the test is terminal_of_3_rows in crates/mu-tui/tests/editor.rs, which draws 80x3, types, then draws 80x24, so it orders the keys and the resize as the scenario asks.
- verify: The AND of A line wider than the editor (the server records one player event) is asserted as one Effect::Send of the 59 typed characters, the client side of that event; the test is unchanged by this change.
- verify: The vt100 emulator of PtyClient is fixed at 24x80 (crates/mu-cli/tests/support/process.rs:857) while start_sized sets the pty to 24x40; the narrow cursor tests still read the cells and the cursor that the client drew at 40 columns.
- verify: Prior row R-7 (order of keys and resize in A terminal of 3 rows) is fixed at head: the test drives the frames on a TestBackend in order.
- verify: The drag case of the small screen is tested by app.rs a_small_screen_ends_a_drag (no save, layout back), not in arrange.rs as task 2.1 names; it does not assert the line 'the screen is too small, so the drag ended', which say_ended in config.rs produces. No scenario names that line for a drag.
- verify: ver-2 (task 5.1 open) is the same open task in every batch; merge it with the open-task finding of the other batches.
- verify: Prior row R-6 (A pane of one row planned as a pty test) is resolved at head: page_up_in_a_pane_of_one_row draws 80x3, presses PageUp, then draws 80x24 on a TestBackend, so the order of key and resize is fixed.
- verify: The open-task finding ver-1 is change-wide; other batches may raise the same task 5.1.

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
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Integration"],"- [ ] 5.1 Run every check of the workspace. Verify with `mise run check`. Covers: none"] | fixed | d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  | severity? should-fix 0.65 | ver-1.1: Task 5.1 is not done: apply.json lists it with done false, and its step is a run of the workspace checks, not this review or the archive.; ver-5.1, ver-6.2: Task 5.1 is not done in tasks.md, and its only step is the workspace check, not this review or the archive.; ver-7.1: Task 5.1 is not ticked in tasks.md. Its step is a run of the workspace checks, not this review or the archive. |
| R-13 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",6835] | fixed | d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | The test of 'Output arrives on a small screen' checks that some row of the whole screen equals ping, but the THEN names the last row of the pane of alpha/aria; a pane that shows ping above blank rows or scrolled up still passes. |
| R-14 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",6896] | fixed | d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | The test of 'A small screen ends arrange mode' never picks a block and never changes the layout: Alt+- falls back to the plain '-' of arrange-hide, which does nothing with no pick. So the check that the layout holds its lines from before arrange mode cannot fail; a shrink through take_edits(false) would pass it too. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A resize below the minimum closes a modal"] | fixed | d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | the requirement 'A resize below the minimum closes a modal' is PARTIAL: The code holds both scenarios, and 'The help closes' is tested, but the only test of 'Output arrives on a small screen' asserts ping on any row of the screen, not on the last row of the pane of alpha/aria (ver-2). |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A new configuration ends an edit of the layout"] | fixed | d5af471b0debc9d19befdf8237a2f749da0278ca | 3 |  |  | the requirement 'A new configuration ends an edit of the layout' is PARTIAL: Six scenarios hold and their tests assert the THEN. 'A small screen ends arrange mode' holds in the code (view.rs shrink, take_edits(true)), but its only test picks no block and changes no layout, so its check that the layout from before arrange mode is back cannot fail (ver-1). |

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
| crates/mu-tui/tests/app.rs | eb1aa29a4dccf76cc8c3cb25f63672e825c07661 |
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
| openspec/changes/client-min-screen/specs/client-layout/spec.md | 5c815dd081ae56661349579dbc92ab8f4b3900ba |
| openspec/changes/client-min-screen/specs/client-overlay/spec.md | 51e774cd02b541faf84d5dfaffbcf901d715c204 |
| openspec/changes/client-min-screen/specs/client-statusline/spec.md | 2736aaaed7bd6837b1d5dac1d81510cc8114971d |
| openspec/changes/client-min-screen/specs/command-completion/spec.md | cdcc3678a5329ea8b8e2e24fe939cce7fd9e65b7 |
| openspec/changes/client-min-screen/specs/input-editor/spec.md | a978d14bbe011b324010c091286c2325e2ec9352 |
| openspec/changes/client-min-screen/specs/layout-editing/spec.md | 2f6cb92d0815a69baada4c5cf1bd7e298ac01a26 |
| openspec/changes/client-min-screen/specs/terminal-client/spec.md | 7731f3f6462d8b9f772b860740fe4de20af59df3 |
| openspec/changes/client-min-screen/tasks.md | sha256:725f9cdac9696abd369a2a4028689711bddb826bb1b5e0e80ddc9d1de51da525 |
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
