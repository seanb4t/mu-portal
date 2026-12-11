---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-11T17:23:02+00:00
head: 538a3f117d5eb1f1d82b10c2e2eba8107da452ce
round: 3
next_id: 20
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
| R-17 | verify | blocker | in-change | ver-1.1: Task 7.3 is not done in tasks.md. Its step is a run of mise run check, not this review or the archive, so the exception does not hold. The recorded run of mise run check exited 0, so only the box is open.; ver-4.1: Task 7.3 is not done: apply.json lists it with done false. It is the whole check after the review, not the review or the archive itself.; ver-6.1: Task 7.3 is not done: its box in tasks.md is open. It is a final check, not this review or the archive, so the exception does not cover it.; ver-7.1: Task 7.3 is not done in apply.json, and it is not this review or the archive.; ver-8.1: Task 7.3 is not done: apply.json lists it with done false, and its box in tasks.md is open.; ver-9.1: Task 7.3 is not done: apply.json lists it with done false, and its box in tasks.md is open, though the recorded run of mise run check exited 0. | tasks.md > 7. Reviews and the whole check — "- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none" | ver-1.1: Run mise run check on the branch after the review fixes, and tick task 7.3 when it exits 0.; ver-4.1: Run `mise run check` on the branch after the review, and tick task 7.3 when it exits 0.; ver-6.1: Run `mise run check` on the branch at the final head, and tick task 7.3 when it exits 0. The controller's run of `mise run check` exited 0 at this head.; ver-7.1: Run `mise run check` on the branch at head and tick task 7.3 when it exits 0.; ver-8.1: Run `mise run check` at the final head after the review, and tick 7.3 when it exits 0.; ver-9.1: Run mise run check on the branch at head, and tick task 7.3 when it exits 0. |  | severity? should-fix 0.68 | unmet-requirement |
| R-18 | verify | blocker | in-change | Task 7.3 is not done in tasks.md. It is not the review or the archive, so it does not stay open while the review runs. | tasks.md > 7. Reviews and the whole check — "- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Run mise run check on the branch (the controller's run of it exited 0) and tick task 7.3. |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | D3 says Model::alert gives the hint first. At head, Model::alert still gives only the notice, and a new Model::alert_bar gives the hint first. design.md records no deviation. The behaviour matches the requirement, because dismiss_alert must keep using the notice alone. | design.md > D3: The hint is computed from the arm, and is no notice — "`Model::alert` gives the hint first, as a warning of no world, while it shows. Else it gives the notice of today." | Change D3 (and task 2.1) to say that `Model::alert_bar` gives the hint first, and that `Model::alert` stays the notice that `dismiss_alert` removes. |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5b4db0efaa1260ffb0159f8e9c5ae4018e2e3235 | a9b3df20d9c087a30085bca4c52682087b9b28211d811b6c331344cd997d7692 | 3ab1992b5241 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 7228af9a457c69fb77ec71eeedc5c87661f5bc2a | 2345d4ad22426c8c87e02e478b7521f7fe788300bb5f9f01d24a7c8d1f2c0d87 | fe20ecaec549 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 538a3f117d5eb1f1d82b10c2e2eba8107da452ce | 985bfca87c8035f4a5fe8558a823d58406ea483b461f4337695d198880bab6cc | c8f5b5f3c5ed | changes-requested | 3 | 0 | 0 | 16 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Quit by command | MET | crates/mu-tui/src/update.rs:1211 — "None => quit_command(model),"; crates/mu-tui/src/update.rs:1244 — "if model.waiting_lines() == 0 \|\| model.quit_armed() {"; crates/mu-tui/src/model.rs:876 — "Some(QuitArm::Command) => true,"; crates/mu-tui/src/update.rs:1298 — "if entry != Some(quit) {"; crates/mu-tui/src/update.rs:1761 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:1474 — "run_entry(model, entry, arg)"; crates/mu-cli/tests/client.rs:877 — "assert_eq!(session.client.list_worlds().await.unwrap().len(), 2);"; crates/mu-tui/tests/update.rs:3392 — "assert_eq!(effects, [Effect::Quit]);"; crates/mu-cli/tests/client.rs:902 — ".any(\|row\| support::is_warning(row) && row.contains("1 line not sent yet"))"; crates/mu-tui/tests/app.rs:1632 — "assert!(quits_at(&mut app, 5000, ctrl('c')));"; crates/mu-cli/tests/client.rs:944 — "b"/fly\\r","; crates/mu-tui/tests/app.rs:1947 — "assert!(help_has(&app, "connect"));" |  | 3 |
| The guide lists the default keys of each context | MET | docs/src/content/docs/guides/client.md:459 — "\| `ctrl+d` \| `quit` \|"; docs/src/content/docs/guides/client.md:592 — "\| `ctrl+d` \| `quit` \|"; crates/mu-tui/src/keymap.rs:451 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/src/keymap.rs:648 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");"; crates/mu-tui/tests/keymap.rs:388 — "assert_eq!(tables.len(), keymaps.len());" |  | 3 |
| The client needs a screen of 40 columns and 8 rows | MET | crates/mu-tui/src/view.rs:172 — "let text = if let Some(hint) = model.quit_hint(HintForm::Row) {"; crates/mu-tui/src/view.rs:178 — ""need {}x{}, have {}x{}","; crates/mu-tui/src/model.rs:902 — "(count, HintForm::Row) => format!("{count} unsent; {key} again quits"),"; crates/mu-tui/tests/app.rs:7034 — "assert_eq!(rows[0], "need 40x8, have 39x24");"; crates/mu-tui/tests/app.rs:7098 — "assert_eq!(rows[0], "1 unsent; ctrl+c again quits");"; crates/mu-tui/tests/app.rs:7208 — ""press ctrl+c again to quit"" |  | 3 |
| Below the minimum only quit acts | MET | crates/mu-tui/src/update.rs:669 — "Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),"; crates/mu-tui/src/update.rs:671 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:1210 — "Some(key) => quit_key(model, key),"; crates/mu-tui/src/config.rs:191 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:7265 — "(first, press(&mut app, ctrl('c'))),"; crates/mu-tui/tests/app.rs:7243 — "assert_eq!(press(&mut app, ctrl('c')), []);"; crates/mu-cli/tests/client.rs:4443 — "client.send(b"\\x03\\x03");" |  | 3 |
| A small screen shows the hint of a quit | MET | crates/mu-tui/src/model.rs:885 — "Some(QuitArm::Key { since_ms, key }) if self.now_ms - since_ms < QUIT_WINDOW_MS => {"; crates/mu-tui/src/model.rs:823 — "\|\| self.armed_key().is_some()"; crates/mu-tui/src/view.rs:175 — "format!("{waiting} unsent; quit again drops them")"; crates/mu-tui/tests/app.rs:7111 — "("press ctrl+c again to quit", "need 40x8, have 30x24")"; crates/mu-tui/tests/app.rs:7122 — "rows[0].starts_with("1 unsent; quit again drops")," |  | 3 |
| The hint of a quit is no notice | MET | crates/mu-tui/src/model.rs:865 — "if let Some(hint) = self.quit_hint(HintForm::Bar) {"; crates/mu-tui/src/update.rs:1215 — "Action::AlertDismiss if model.quit_hint(HintForm::Bar).is_some() => {"; crates/mu-tui/tests/app.rs:1570 — "error.contains("could not list the worlds")"; crates/mu-tui/tests/app.rs:1535 — "hint.contains("press ctrl+c again to quit") && after.contains("boom")," |  | 3 |
| The default keys of the modal context | MET | crates/mu-tui/src/keymap.rs:514 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/src/update.rs:1236 — "model.modal = None;"; crates/mu-tui/src/model.rs:897 — "(0, _) => format!("press {key} again to quit"),"; crates/mu-tui/tests/app.rs:1599 — "!first && closed && alert.contains("press ctrl+d again to quit"),"; crates/mu-tui/tests/app.rs:1350 — "app.modal().is_none() && support::is_warning(&alert) && alert.contains("not sent yet"),"; crates/mu-cli/tests/client.rs:3849 — "wait_for_the_hint(&client, "ctrl+c").await;"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");" |  | 3 |
| The default keys of the completion context | MET | crates/mu-tui/src/keymap.rs:471 — "(Chord::ctrl('d'), "quit"),"; crates/mu-tui/src/update.rs:779 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/tests/app.rs:1613 — "assert_eq!((first, quits(&mut app, ctrl('d'))), (false, true));"; crates/mu-tui/tests/app.rs:6266 — "assert_eq!((after_tab, menu_selected(&app)), (Some(1), Some(0)));"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");" |  | 3 |
| The detail area shows the selected entry | MET | crates/mu-tui/src/keymap.rs:648 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/src/entry_view.rs:506 — "if keys.is_empty() { "no key" } else { keys }"; crates/mu-tui/src/entry_view.rs:464 — "Span::styled(self.keys_text(id).to_owned(), styles.key),"; crates/mu-tui/tests/app.rs:5377 — "&& detail.starts_with("ctrl+c, ctrl+d · leave the client")"; crates/mu-tui/tests/app.rs:5378 — "&& detail.ends_with("the lines not sent yet")"; crates/mu-tui/tests/app.rs:5389 — "detail_of(&app, &buffer).starts_with("no key · set the layout of this device")," |  | 3 |
| A key that is not a next key ends the sequence | MET | crates/mu-tui/src/keymap.rs:278 — "(!waiting.is_empty() && exact != Chord::ctrl('c') && exact != Chord::ctrl('d'))"; crates/mu-tui/src/update.rs:702 — "Next::Stop if !model.waiting.is_empty() => {"; crates/mu-tui/tests/app.rs:1621 — "(effects, app.waiting().is_empty(), app.shows_an_alert()),"; crates/mu-tui/tests/app.rs:6805 — "(true, true, false, false, vec![Effect::Quit])"; crates/mu-tui/tests/app.rs:6774 — "assert_eq!((alert, waiting, app.shows_an_alert()), (true, true, false));" |  | 3 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:451 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/src/arrange.rs:453 — "self.disarm_quit();"; crates/mu-tui/src/arrange.rs:462 — "self.disarm_quit();"; crates/mu-tui/src/update.rs:1210 — "Some(key) => quit_key(model, key),"; crates/mu-tui/src/update.rs:979 — "None => Vec::new(),"; crates/mu-tui/tests/arrange.rs:616 — "assert_eq!((first, app.arranges()), (vec![], true));"; crates/mu-tui/tests/arrange.rs:630 — "(vec![], vec![Effect::Quit])"; crates/mu-tui/tests/arrange.rs:648 — "assert!(!effects.contains(&Effect::Quit), "{effects:?}");"; crates/mu-tui/tests/arrange.rs:662 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 3 |
| Ctrl+C quits the client only | MET | crates/mu-tui/src/update.rs:1229 — "if model.quit_armed() {"; crates/mu-tui/src/model.rs:885 — "Some(QuitArm::Key { since_ms, key }) if self.now_ms - since_ms < QUIT_WINDOW_MS => {"; crates/mu-tui/src/keymap.rs:648 — "keymap.bind(Chord::ctrl('d'), EntryId::of("quit"));"; crates/mu-tui/src/update.rs:718 — "model.disarm_quit();"; crates/mu-tui/tests/app.rs:1418 — "assert_eq!((first, quits_at(&mut app, 1999, ctrl('c'))), (false, true));"; crates/mu-tui/tests/app.rs:1439 — "assert_eq!((first, second), ([false, false], [false, true]));"; crates/mu-tui/tests/app.rs:1589 — "assert_eq!((first, quits(&mut app, ctrl('d'))), (false, true));"; crates/mu-cli/tests/client.rs:218 — "client.send(b"\\x03\\x03");"; crates/mu-cli/tests/client.rs:3872 — "editor_holds(&client, "hi").await;" |  | 3 |
| The client restores the terminal | MET | crates/mu-tui/src/screen.rs:158 — "private_mode(DecPrivateModeCode::BracketedPaste, false)"; crates/mu-tui/src/screen.rs:160 — "if restore.grapheme_mode.load(Ordering::Relaxed) {"; crates/mu-tui/src/update.rs:1230 — "return vec![Effect::Quit];"; crates/mu-cli/tests/client.rs:454 — "client.send(b"\\x03\\x03");"; crates/mu-cli/tests/client.rs:480 — "assert_eq!(off, [true; 5], "{}", output.escape_ascii());"; crates/mu-cli/tests/client.rs:504 — "(vec![true; 4], false),"; crates/mu-cli/tests/client.rs:598 — ".wait_output("bracketed paste off", b"\\x1b[?2004l")" |  | 3 |
| The client turns on the kitty keyboard protocol | MET | crates/mu-tui/src/screen.rs:136 — "write!(out, "{}", Csi::Keyboard(Keyboard::PushFlags(flags)))?;"; crates/mu-tui/src/screen.rs:171 — "write!(out, "{}", Csi::Keyboard(Keyboard::PopFlags(1)))?;"; crates/mu-cli/tests/client.rs:718 — "client.send(b"\\x03\\x03");"; crates/mu-cli/tests/client.rs:720 — "client.wait_output("the pop of the flag", POP_FLAG).await;"; crates/mu-cli/tests/client.rs:727 — "(holds(&output, PUSH_FLAG), holds(&output, POP_FLAG)),"; crates/mu-cli/tests/client.rs:770 — "assert!(!holds(&client.output(), PUSH_FLAG));" |  | 3 |
| The first press of a quit shows a hint | MET | crates/mu-tui/src/model.rs:865 — "if let Some(hint) = self.quit_hint(HintForm::Bar) {"; crates/mu-tui/src/model.rs:897 — "(0, _) => format!("press {key} again to quit"),"; crates/mu-tui/src/update.rs:694 — "model.press = model"; crates/mu-tui/tests/app.rs:1447 — "assert!(alert.contains("press leader q again to quit"), "{alert}");"; crates/mu-tui/tests/app.rs:1472 — "&& alert.contains("1 line not sent yet; press ctrl+c again to quit and drop them"),"; crates/mu-tui/tests/app.rs:1485 — "before.contains("press ctrl+c again to quit") && !app.shows_an_alert(),"; crates/mu-tui/tests/app.rs:1535 — "hint.contains("press ctrl+c again to quit") && after.contains("boom"),"; crates/mu-tui/tests/app.rs:1582 — "assert!(alert.contains("press ctrl+d again to quit"), "{alert}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Quit | crates/mu-cli/tests/client.rs: quit_by_command | covered | pass | 3 |
| Quit from the list of commands | crates/mu-tui/tests/update.rs: quit_from_the_palette | covered | pass | 3 |
| Quit twice while a text waits | crates/mu-cli/tests/client.rs: quit_twice_while_a_text_waits | covered | pass | 3 |
| A key of quit after a /quit while a text waits | crates/mu-tui/tests/app.rs: a_key_quits_after_a_quit_command | covered | pass | 3 |
| Another command cancels the quit | crates/mu-cli/tests/client.rs: another_command_cancels_the_quit | covered | pass | 3 |
| A command with no world in focus | crates/mu-tui/tests/app.rs: a_command_with_no_world_in_focus | covered | pass | 3 |
| The arrange table of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The quit rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The wheel rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The sequence rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| A screen at the minimum | crates/mu-tui/tests/app.rs: a_screen_at_the_minimum | covered | pass | 3 |
| A screen one column too narrow | crates/mu-tui/tests/app.rs: a_screen_one_column_too_narrow, only_the_notice_shows_below_the_minimum; crates/mu-cli/tests/client.rs: a_screen_one_column_too_narrow_hides_the_cursor | covered | pass | 3 |
| A screen one row too short | crates/mu-tui/tests/app.rs: a_screen_one_row_too_short, only_the_notice_shows_below_the_minimum | covered | pass | 3 |
| A screen of one cell | crates/mu-tui/tests/app.rs: a_screen_of_one_cell | covered | pass | 3 |
| A quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_warning_on_a_small_screen | covered | pass | 3 |
| The line is sent while a quit waits | crates/mu-tui/tests/app.rs: the_line_is_sent_while_a_quit_waits | covered | pass | 3 |
| The screen grows back | crates/mu-tui/tests/app.rs: the_screen_grows_back | covered | pass | 3 |
| Typing does nothing | crates/mu-tui/tests/app.rs: typing_does_nothing | covered | pass | 3 |
| A paste does nothing | crates/mu-tui/tests/app.rs: a_paste_does_nothing | covered | pass | 3 |
| Quit works | crates/mu-cli/tests/client.rs: quit_works_on_a_small_screen; crates/mu-tui/tests/app.rs: quit_acts_on_a_small_screen | covered | pass | 3 |
| Another key cancels a quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit | covered | pass | 3 |
| Another key cancels a /quit | crates/mu-tui/tests/app.rs: another_key_cancels_a_quit_command | covered | pass | 3 |
| A key sequence ends | crates/mu-tui/tests/app.rs: a_key_sequence_ends | covered | pass | 3 |
| A quit hint on a small screen | crates/mu-tui/tests/app.rs: a_quit_hint_on_a_small_screen | covered | pass | 3 |
| A /quit warning on a small screen | crates/mu-tui/tests/app.rs: a_quit_command_warning_on_a_small_screen | covered | pass | 3 |
| Esc on the hint of a quit | crates/mu-tui/tests/app.rs: esc_on_the_hint_shows_the_older_notice | covered | pass | 3 |
| Ctrl+C still quits | crates/mu-cli/tests/client.rs: ctrl_c_still_quits | covered | pass | 3 |
| Ctrl+D quits from a modal | crates/mu-tui/tests/app.rs: ctrl_d_quits_from_a_modal | covered | pass | 3 |
| Ctrl+C with a text that waits closes the modal | crates/mu-tui/tests/app.rs: ctrl_c_with_a_text_that_waits_closes_the_modal | covered | pass | 3 |
| A modal entry is no command | crates/mu-tui/tests/update.rs: a_modal_entry_is_no_command | covered | pass | 3 |
| Tab moves the selection of the menu | crates/mu-tui/tests/app.rs: tab_moves_the_selection_of_the_menu | covered | pass | 3 |
| Ctrl+Space closes the menu | crates/mu-tui/tests/app.rs: ctrl_space_closes_the_menu | covered | pass | 3 |
| Ctrl+D quits from the menu | crates/mu-tui/tests/app.rs: ctrl_d_quits_from_the_menu | covered | pass | 3 |
| Tab in the help does nothing | crates/mu-tui/tests/app.rs: tab_in_the_help_does_nothing | covered | pass | 3 |
| The detail of the selected entry | crates/mu-tui/tests/app.rs: the_detail_of_the_selected_entry | covered | pass | 3 |
| An entry with no key | crates/mu-tui/tests/app.rs: an_entry_with_no_key | covered | pass | 3 |
| Esc ends the sequence and keeps the alert | crates/mu-tui/tests/app.rs: esc_ends_the_sequence_and_keeps_the_alert | covered | pass | 3 |
| A wrong key does nothing | crates/mu-tui/tests/app.rs: a_wrong_key_does_nothing | covered | pass | 3 |
| Ctrl+C ends the sequence and does not quit | crates/mu-tui/tests/app.rs: ctrl_c_ends_the_sequence | covered | pass | 3 |
| Ctrl+D ends the sequence and does not disconnect | crates/mu-tui/tests/app.rs: ctrl_d_ends_the_sequence | covered | pass | 3 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 3 |
| Ctrl+D quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_d_quits_in_arrange_mode | covered | pass | 3 |
| Another key cancels a quit in arrange mode | crates/mu-tui/tests/arrange.rs: another_key_cancels_a_quit_in_arrange_mode | covered | pass | 3 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 3 |
| Quit | crates/mu-cli/tests/client.rs: ctrl_c_quits_client_only | covered | pass | 3 |
| One press does not quit | crates/mu-tui/tests/app.rs: one_press_does_not_quit | covered | pass | 3 |
| Ctrl+D quits | crates/mu-cli/tests/client.rs: ctrl_d_quits_with_text_in_the_editor | covered | pass | 3 |
| A key sequence of quit | crates/mu-tui/tests/app.rs: a_key_sequence_quits_on_its_second_press | covered | pass | 3 |
| Two different keys of quit | crates/mu-tui/tests/app.rs: ctrl_c_then_ctrl_d_quits | covered | pass | 3 |
| The second press just in time | crates/mu-tui/tests/app.rs: the_second_press_just_in_time | covered | pass | 3 |
| The second press too late | crates/mu-tui/tests/app.rs: the_second_press_too_late | covered | pass | 3 |
| Quit while lines wait | crates/mu-tui/tests/app.rs: quit_with_waiting_sends_asks_again | covered | pass | 3 |
| Quit while only the line with the server waits | crates/mu-tui/tests/app.rs: quit_with_only_the_line_with_the_server_asks_again | covered | pass | 3 |
| Another key between the two | crates/mu-tui/tests/app.rs: another_key_cancels_the_second_quit | covered | pass | 3 |
| The modes at exit | crates/mu-cli/tests/client.rs: modes_at_exit | covered | pass | 3 |
| Mode 2027 was already on | crates/mu-cli/tests/client.rs: mode_2027_already_on | covered | pass | 3 |
| Bracketed paste at the start and at exit | crates/mu-cli/tests/client.rs: bracketed_paste_at_the_start_and_at_exit | covered | pass | 3 |
| A terminal with the protocol | crates/mu-cli/tests/client.rs: terminal_with_kitty_keyboard | covered | pass | 3 |
| A terminal without the protocol | crates/mu-cli/tests/client.rs: terminal_without_kitty_keyboard | covered | pass | 3 |
| Shift+Enter with the protocol | crates/mu-cli/tests/client.rs: shift_enter_with_kitty_keyboard | covered | pass | 3 |
| A late answer of the kitty keyboard query | crates/mu-cli/tests/client.rs: late_kitty_keyboard_answer | covered | pass | 3 |
| The hint names the key | crates/mu-tui/tests/app.rs: the_hint_names_the_key | covered | pass | 3 |
| The hint names a key sequence | crates/mu-tui/tests/app.rs: the_hint_names_a_key_sequence | covered | pass | 3 |
| The hint with a text that waits | crates/mu-tui/tests/app.rs: the_hint_with_a_text_that_waits | covered | pass | 3 |
| The hint goes after 2 seconds | crates/mu-tui/tests/app.rs: the_hint_goes_after_2_seconds | covered | pass | 3 |
| Another key removes the hint | crates/mu-tui/tests/app.rs: another_key_removes_the_hint | covered | pass | 3 |
| The hint adds no line | crates/mu-tui/tests/app.rs: the_hint_adds_no_line | covered | pass | 3 |
| The hint keeps an error of the world | crates/mu-tui/tests/app.rs: the_hint_keeps_an_error_of_the_world | covered | pass | 3 |
| The count follows the lines that wait | crates/mu-tui/tests/app.rs: the_count_follows_the_lines_that_wait | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate quit-twice`
- exit 0: `cargo build -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=presses_apart_never_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_screen_one_column_too_narrow_hides_the_cursor)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=another_command_cancels_the_quit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=bracketed_paste_at_the_start_and_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_quits_client_only)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_still_quits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_d_quits_with_text_in_the_editor)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=late_kitty_keyboard_answer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2027_already_on)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=modes_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_twice_while_a_text_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_works_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=shift_enter_with_kitty_keyboard)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=terminal_with_kitty_keyboard)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=terminal_without_kitty_keyboard)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_quits_after_a_quit_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_sequence_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_sequence_quits_on_its_second_press)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_command_warning_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_hint_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quit_warning_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_at_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_of_one_cell)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_column_too_narrow)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_one_row_too_short)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_wrong_key_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_entry_with_no_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_a_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_a_quit_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_the_second_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_removes_the_hint)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_ends_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_then_ctrl_d_quits)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_with_a_text_that_waits_closes_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_d_ends_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_d_quits_from_a_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_d_quits_from_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_space_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_ends_the_sequence_and_keeps_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_on_the_hint_shows_the_older_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_press_does_not_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=only_the_notice_shows_below_the_minimum)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_acts_on_a_small_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_only_the_line_with_the_server_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_waiting_sends_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_in_the_help_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_moves_the_selection_of_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_count_follows_the_lines_that_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_detail_of_the_selected_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_adds_no_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_goes_after_2_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_keeps_an_error_of_the_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_names_a_key_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_names_the_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_with_a_text_that_waits)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_line_is_sent_while_a_quit_waits)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_screen_grows_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_press_just_in_time)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_second_press_too_late)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=another_key_cancels_a_quit_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_d_quits_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_guide_lists_every_default_key)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_modal_entry_is_no_command)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=quit_from_the_palette)'`

## Dropped

None.

## Lens notes

- verify: Task 7.1 is open, and its only step is this review, so it gets no open-task finding.
- verify: D2 and D6 hold at head: run_entry takes Model::press, a run with no name goes to quit_command, and run_command no longer turns a Key arm into a Command arm.
- verify: Typed keys between two /quit keep the Command arm, because disarm_quit ends only a Key arm. quit_twice_while_a_text_waits proves this on the built binary.
- verify: Batch 2 grades only its requirement. Task 7.3 (Run `mise run check` on the branch) is still open in apply.json; verification-runs.txt records `mise run check` with exit 0. Completeness findings for the change as a whole are left to batch 1 and are not raised here.
- verify: The covering test the_guide_lists_every_default_key is not in the diff; it predates the change and compares the guide tables with the four default keymaps. It ran in the passed runs `cargo nextest run -p mu-tui --locked` and `mise run check`.
- verify: D8 holds at head: the four tables have the ctrl+d row, and the passages on the small screen, the alert-bar hint, the list of commands, the keys of the view and the end of a sequence wait name the two presses or Ctrl+D. first-run.md line 71 says a quit needs two presses within 2 seconds. Neither page names a GitHub issue.
- verify: ver-1 is a change-wide completeness finding; other verify batches may raise the same open task 7.3.
- verify: another_key_cancels_a_quit_command submits /quit before any draw, so the screen is unset rather than 80x24; with no screen too_small is false, so it acts as the large screen of the GIVEN.
- verify: Invariant I2 holds: dispatch_key in crates/mu-tui/src/update.rs routes only the pane keymap's quit entry below the minimum, and no_input_acts_below_the_minimum filters out Ctrl+C and Ctrl+D.
- verify: The hint is computed from the arm (Model::quit_hint, model.rs:894) and never stored, so it replaces no notice; the_hint_keeps_an_error_of_the_world (app.rs:1527) asserts the error shows again after another key.
- verify: The hint shows only while armed_key holds (now_ms - since_ms < QUIT_WINDOW_MS, model.rs:885), not for ALERT_WARNING_MS; the_hint_goes_after_2_seconds (app.rs:1478) asserts it at 1999 and 2000 ms.
- verify: Task 7.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: No row of prior.json belongs to this batch's requirement in a way that is still open: R-5 (Esc removes two notices) is gone, because run_entry returns after disarm_quit for AlertDismiss while the hint shows (update.rs:1215).
- verify: ctrl_d_quits_from_the_menu would still pass if Keymap::completion lacked Ctrl+D, because on_menu_key closes the menu and hands an unbound key to the panes keymap, which binds Ctrl+D. The binding itself is asserted by the_guide_lists_every_default_key in crates/mu-tui/tests/keymap.rs, which compares each default keymap with the guide table that lists ctrl+d.
- verify: Tasks 7.1 (this review) and 7.3 (mise run check) are open in apply.json. 7.1 is the review itself. The verification run of mise run check exited 0. This batch leaves the open-task finding for 7.3 to the batch that checks completeness of the whole change.
- verify: All ten verification runs exited 0, including cargo nextest run -p mu-tui --locked and cargo nextest run -p mu-cli --test client --locked, which run every test cited here.
- verify: ver-1 comes from the Completeness check of the whole change. Another batch may raise the same open task. Task 7.1 is this review, so it gets no finding.
- verify: The entry view takes the keys of `quit` from the panes keymap, because `quit` is not a modal entry (entry_view.rs lines 142-148). So the scenario depends only on the order of the binds in `Keymap::default`, which binds Ctrl+C and then Ctrl+D.
- verify: Task 7.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: ctrl_d_ends_the_sequence asserts empty effects and no alert after Ctrl+G, W, Ctrl+D. A run of the default `leader w d` (disconnect) gives Effect::Disconnect or a warning, so the test fails if the fallback to the plain key returns for Ctrl+D.
- verify: The verification runs `cargo nextest run -p mu-tui --test arrange --locked` and `cargo nextest run -p mu-tui --locked` exited 0, so the four arrange tests passed.
- verify: another_key_cancels_a_quit_in_arrange_mode runs every press at the clock of support::clocked (0 ms), so each Ctrl+C falls inside the window; dropping the disarm in arrange_key or in the undo branch of arrange_entry makes it fail.
- verify: Task 7.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: unlisted-edge: an unbound wheel step in arrange mode between two presses of Ctrl+C does not cancel the quit (update.rs line 979 returns with no disarm_quit). No scenario covers it and Not covered does not list it. No stated scenario is wrong on it, because the scenarios speak of keys.
- verify: Task 7.1 is open, but its only step is this review, so it is no finding.
- verify: The hint scenarios that name the top row of the pane of main read Model::shows_an_alert, which is alert_bar().is_some(), the same function draw_alert_bar in view.rs draws from.
- verify: The Shift+Enter, late-answer and 2027 scenarios are unchanged in substance; their binary tests changed only to send two Ctrl+C bytes in one write.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The default key tables of the client guide and the key table of the first-run guide get the row of Ctrl+D."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.85 | The What Changes item on the guides maps to no requirement of the delta specs. The main spec of client-config already has a requirement on the Default keys tables, but no delta names it, and nothing states the first-run key table. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: Ctrl+C quits the client only"],"Any other key between the two SHALL cancel the quit."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.66 | pap-2: In arrange mode, a key with no entry and Ctrl+Z (undo) do not reach run_entry, so no decision cancels a key arm there. Ctrl+C, Tab, Ctrl+C then quits, and the hint stays.; ped-4: In arrange mode a key the arrange keymap does not bind, and Ctrl+Z, never reach run_entry, so they do not cancel the arm; Ctrl+C, Tab, Ctrl+C quits. D3 keeps arrange mode on after the first press, and no task disarms there. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: Two different keys of quit"],"- **WHEN** the user presses Ctrl+C and then Ctrl+D"] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.67 | No task names a test that presses Ctrl+C and then Ctrl+D; the scenario 'Two different keys of quit' has no step that could prove its THEN. D1 stores the key of the arm, so a check that compares keys would pass every planned test. |
| R-4 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: Ctrl+C quits the client only"],"A second press less than 2000 milliseconds after it, by the clock of the client, SHALL quit."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | A quit bound to a key sequence can never quit: the leader key of the second press reaches Next::Wait, which disarms the Key arm and removes the hint, so Q arms again. The hint 'press leader q again to quit' asks for a press that cannot work. |
| R-5 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-notices/spec.md","Requirement: The alert bar goes after its time or a dismiss"],"The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL then show."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.69 | Esc while the hint shows removes two notices: run_entry disarms before act, so disarm_quit removes the hint, then alert-dismiss removes the older notice of the other owner that the hint hid. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The press marks the source of the entry `quit`"],"The two wheel paths of `on_mouse` set it to `wheel-up` or `wheel-down`."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | D2 says on_mouse has two wheel paths, but it has three: the modal, arrange mode and the panes. If only the panes set `press`, a wheel step bound to quit in a modal or arrange mode quits at once. |
| R-7 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["tasks.md","4. The screen under the minimum"],"Keep `another_key_cancels_a_quit` and `another_key_cancels_a_quit_command`."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 4.1 keeps another_key_cancels_a_quit unchanged. Its second Ctrl+C now sets a Key arm with a waiting line, so under D5 the row is `1 unsent; ctrl+c again quits`, and the kept assertion fails. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I3: The hint adds no line to any output. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_hint_adds_no_line` in `crates/mu-tui/tests/app.rs`."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | I3 is tested only with no text waiting. The waiting branch is the one that today calls model.hint and adds a line, and the_hint_adds_no_line would pass with it unchanged. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The arm of a key holds the time and the name of its press"],"`QuitArm::Key` gets the fields `since_ms` and `key`, the name of the first press."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | disarm_quit matches the alert on since and text, but the arm holds only since_ms and key. If the waiting count changes between the press and the other key, a rebuilt text differs and the hint stays. No test passes that edge. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The row of a small screen shows the hint"],"The hint alert has an end. So the tick redraws the row after the arm runs out."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | D5 relies on the hint alert's end for the tick that redraws the small-screen row. A newer error of the same owner replaces the hint and has no end, so needs_tick goes false and the row keeps the hint after the arm ends. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: Ctrl+C quits in arrange mode"],"- **THEN** the client still runs, and arrange mode is still on"] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 3.1 changes ctrl_c_quits_in_arrange_mode to press two times, and names no check that arrange mode is still on after the first press, which the scenario's first THEN asks. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-overlay/spec.md","Scenario: Ctrl+C still quits"],"- **THEN** the modal closes, the alert bar shows `press ctrl+c again to quit`, and the client still runs"] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 5.1 has ctrl_c_still_quits wait for the hint row only; the scenario's THEN also says the modal closes, and no app.rs test checks that with no text waiting. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/keymap.rs",260] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.84 | Keymap::next lets only Ctrl+C skip the fallback to the plain key. While `leader w` waits, Ctrl+D runs `leader w d`, which is disconnect, and does not end the wait or arm the quit as Ctrl+C does. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The hint is a short alert with no line"],"`Model::disarm_quit` removes the alert whose `since` and text equal those of the arm."] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.65 | D3 removes the hint by matching the arm's text, but D1 gives the arm no text. If the server takes a waiting line between the presses, the text built again differs, and another key leaves the hint. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/model.rs",859] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.75 | Every first press now places a warning in the alert slot of the focused world, so an error of that world, which stays until a dismiss, is lost from the alert bar by one Ctrl+C. Not covered does not list it. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The hint is a short alert with no line"],"The text is `press <key> again to quit`, or `<count> not sent yet; press <key> again to quit and drop them`"] | resolved | resolved in round 3 from fixed 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | The hint text `press <key> again to quit` is built in D3 (model/update) and again in D5 (view); the shared part can take one helper. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | 8c3e366568a541c2080b4d42d7cfc5c6dc8ab1da | 3 |  | severity? should-fix 0.68 | ver-1.1: Task 7.3 is not done in tasks.md. Its step is a run of mise run check, not this review or the archive, so the exception does not hold. The recorded run of mise run check exited 0, so only the box is open.; ver-4.1: Task 7.3 is not done: apply.json lists it with done false. It is the whole check after the review, not the review or the archive itself.; ver-6.1: Task 7.3 is not done: its box in tasks.md is open. It is a final check, not this review or the archive, so the exception does not cover it.; ver-7.1: Task 7.3 is not done in apply.json, and it is not this review or the archive.; ver-8.1: Task 7.3 is not done: apply.json lists it with done false, and its box in tasks.md is open.; ver-9.1: Task 7.3 is not done: apply.json lists it with done false, and its box in tasks.md is open, though the recorded run of mise run check exited 0. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | 8c3e366568a541c2080b4d42d7cfc5c6dc8ab1da | 3 |  |  | Task 7.3 is not done in tasks.md. It is not the review or the archive, so it does not stay open while the review runs. |
| R-19 | 3 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The hint is computed from the arm, and is no notice"],"`Model::alert` gives the hint first, as a warning of no world, while it shows. Else it gives the notice of today."] | fixed | 600221819fbd8caeaf1b3a6a52b84aa8eb4f417f | 3 |  |  | D3 says Model::alert gives the hint first. At head, Model::alert still gives only the notice, and a new Model::alert_bar gives the hint first. design.md records no deviation. The behaviour matches the requirement, because dismiss_alert must keep using the notice alone. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | c2e05283fbf5b53536dafd1cb698e193da3d3a51 |
| crates/mu-tui/src/arrange.rs | d57f895234c4a88ff023c9f9867af2595d2e4abf |
| crates/mu-tui/src/keymap.rs | f9ea4bfee7ecc7c311ad078fd26a29acbc42f1c4 |
| crates/mu-tui/src/model.rs | 17542b09acc38d8b03605bc7911b207582a0af4f |
| crates/mu-tui/src/update.rs | 15090eee1afc46cb1bebd8a1ed06ec83e507093a |
| crates/mu-tui/src/view.rs | 0edf6828619e4a592f33baab94e5355c2b07a80c |
| crates/mu-tui/tests/app.rs | 5c36a59f0773581085c2a904b2620e3c91a1a03a |
| crates/mu-tui/tests/arrange.rs | 16e7f8b52718cafe4c3dee5eb49cff7b7dc4838b |
| crates/mu-tui/tests/update.rs | 2c5ad82f0ff2f04ba4e2fd17f1bba2dfa4b3d4b4 |
| docs/src/content/docs/guides/client.md | 07aeaac2b90c8292b08e3b0e7bf151fcec076b82 |
| docs/src/content/docs/guides/first-run.md | 967e624cc9efd949554d2266a9b6367ede599b94 |
| openspec/changes/quit-twice/.openspec.yaml | 4df70a9fc84b2f2a02755c8822f55ee419ab6e87 |
| openspec/changes/quit-twice/clarify.md | 7b96030bd2b138df8012855357bd029a13d66fa0 |
| openspec/changes/quit-twice/design.md | 4c2136ce198d69a4f8bdbf172853bbdf9351d9c7 |
| openspec/changes/quit-twice/proposal.md | de60ef32cef58e3204ff9aa2e05bf8ff58529013 |
| openspec/changes/quit-twice/specs/client-commands/spec.md | 00c421e2632e21ff1864c94533e89110cdd8fb08 |
| openspec/changes/quit-twice/specs/client-config/spec.md | 664ce39109dc9c6d6d694f5887e6ee7133d3de29 |
| openspec/changes/quit-twice/specs/client-layout/spec.md | 3ccb2b8e1ace961074b7d14253e676e7dc35c560 |
| openspec/changes/quit-twice/specs/client-notices/spec.md | c8be5b76a88a53cffb5880c0dc8be5c845c3b0da |
| openspec/changes/quit-twice/specs/client-overlay/spec.md | cb049e424c2067947c44b0a58bc1d6a61d909466 |
| openspec/changes/quit-twice/specs/entry-view/spec.md | 03a7e5ccfc1d94f075884a3c17fd2d26d57bb6c6 |
| openspec/changes/quit-twice/specs/key-sequences/spec.md | 7adb23c10cf2890122616193a6eea4366ba8bcd4 |
| openspec/changes/quit-twice/specs/layout-editing/spec.md | 30d824566454853910854b8bfb3612a2c882a3fe |
| openspec/changes/quit-twice/specs/terminal-client/spec.md | 25dcbef56abf0ef1e2921446103a4eb5f60a8708 |
| openspec/changes/quit-twice/tasks.md | sha256:258b79f467564a89c4172896e70f6bc161875ad77f1d6fd40363d24a9d6f6e5a |
| openspec/review.json | absent |

## Plan review (2026-12-11)

Verdict approve at head 7228af9a457c69fb77ec71eeedc5c87661f5bc2a.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
