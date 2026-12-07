---
verdict: approve
phase: implementation
reviewed_at: 2026-12-07T20:22:17+00:00
head: 4358d611ef6ac377746477b3c02123bf20d257ac
round: 4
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | a5fa107b5e09ea4260f8c9c9a90edfcb78014ff7 | 649fd4cece0597430ef7eeb8a414aa971320ebdbeee8863bcd4adb01d7f15264 | 2062ae8799f3 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | f0a122a9b0e902f83a0e20257a13d09ff4186f9b48e3218f24133e10dd139079 | 938673d5f388 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | b3a83c330e7abd71f451566be6ee8cffbb13bb45 | 6a342f07bae545981e4b50cc36c74434ab2c4e0f4090295f341d5f70af30d687 | 938673d5f388 | changes-requested | 4 | 0 | 0 | 15 |  |
| 4 | implementation | pass | 4358d611ef6ac377746477b3c02123bf20d257ac | 352c3a069f52f4a997d72795fe3a347ef4ee7457ed4ff1509eecbd38821253d8 | e1df977bba35 | approve | 0 | 0 | 0 | 4 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The table keys.completion binds the keys of the completion menu | MET | crates/mu-tui/src/keymap.rs:540 — "Binding::None => keymap.bind(chord, EntryId::of("ignore")),"; crates/mu-tui/src/update.rs:759 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/src/update.rs:1499 — "Action::Ignore => Vec::new(),"; crates/mu-tui/src/config.rs:97 — "let keymap = Keymap::with_bindings(context, shadowed, &bindings);"; crates/mu-tui/tests/app.rs:6023 — "(menu_selected(&app), app.input()),"; crates/mu-tui/tests/app.rs:6025 — "(Some(0), "/la".to_owned())"; crates/mu-cli/tests/client.rs:4300 — ".kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)"; crates/mu-cli/tests/config_store.rs:386 — "let line = "\\n\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml\\n";" |  | 4 |
| The alert bar keeps one notice for each world | MET | crates/mu-tui/src/model.rs:828 — "self.alerts.insert(owner.clone(), shown);"; crates/mu-tui/src/model.rs:783 — ".filter(\|shown\| self.shows(shown))"; crates/mu-tui/src/model.rs:784 — ".max_by_key(\|shown\| (shown.since, shown.owner != Owner::Client))"; crates/mu-tui/tests/app.rs:4197 — "(on_alpha, alert_row(&mut app)),"; crates/mu-tui/tests/app.rs:4254 — "assert!(alert_row(&mut app).is_some_and(\|text\| text.contains("unknown command")));"; crates/mu-tui/tests/app.rs:4271 — "tick(&mut app, 11_000);" |  | 4 |
| A warning or an error shows in the alert bar | MET | crates/mu-tui/src/view.rs:456 — "let Some(shown) = model.alert() else {"; crates/mu-tui/src/view.rs:478 — "let style = model.part(kind.part()).add_modifier(Modifier::REVERSED);"; crates/mu-tui/tests/app.rs:4018 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-tui/tests/app.rs:4039 — "row.contains("unknown command") && !row.contains("main"),"; crates/mu-tui/tests/update.rs:2403 — ".is_some_and(\|row\| row.starts_with(support::WARNING)" |  | 4 |
| The alert bar goes after its time or a dismiss | MET | crates/mu-tui/src/model.rs:138 — "self.lasts.is_none_or(\|lasts\| now - self.since < lasts)"; crates/mu-tui/src/model.rs:804 — "if let Some(owner) = self.alert().map(\|shown\| shown.owner.clone()) {"; crates/mu-tui/tests/app.rs:4055 — "(true, false, false, "Welcome, aria.".to_owned())"; crates/mu-tui/tests/app.rs:4124 — "assert!(has_line(&mut app, support::ERROR, "boom"));"; crates/mu-tui/tests/app.rs:4171 — "assert_eq!(alert_row(&mut app), Some(support::warning("down")));"; crates/mu-tui/tests/app.rs:4293 — "Some(support::error("could not list the layouts: boom"))," |  | 4 |
| The completion menu goes below the editor | MET | crates/mu-tui/src/modal.rs:287 — "let below = anchor.below.clamp(screen.y, screen.bottom());"; crates/mu-tui/src/modal.rs:289 — "let height = wanted.min(screen.bottom() - below);"; crates/mu-tui/src/view.rs:187 — "below: if rule_at(under) {"; crates/mu-tui/tests/app.rs:6261 — "("─", editor.bottom() + 1, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:6290 — "assert_eq!((area.y, area.bottom()), (editor.bottom() + 1, 8));"; crates/mu-tui/tests/app.rs:6283 — "assert_eq!((editor.y, area.y), (3, editor.bottom() + 1));" |  | 4 |
| A resize closes a completion menu with no room | MET | crates/mu-tui/src/view.rs:145 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/src/view.rs:147 — "model.modal = None;"; crates/mu-tui/tests/app.rs:6314 — "assert_eq!((short, back, app.input().as_str()), (false, false, "/disc"));"; crates/mu-tui/tests/app.rs:6321 — "assert_eq!((narrow, app.input().as_str()), (false, "/disc"));" |  | 4 |
| The completion menu has its own key context | MET | crates/mu-tui/src/update.rs:759 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/src/update.rs:620 — ".is_some_and(\|open\| open.menu().is_some())"; crates/mu-tui/tests/app.rs:6038 — "(true, "/disc x".to_owned())"; crates/mu-tui/tests/app.rs:5951 — "(true, "/disxc".to_owned())"; crates/mu-tui/tests/app.rs:5969 — "assert_eq!(after_up(true), after_up(false));"; crates/mu-tui/tests/app.rs:5937 — "("/disc".to_owned(), true)" |  | 4 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:283 — "if above - screen.y >= LEAST_HEIGHT {"; crates/mu-tui/src/modal.rs:281 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/tests/app.rs:5730 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5744 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6356 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5755 — "assert_eq!((area.x, area.right()), (0, 10));" |  | 4 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/modal.rs:269 — "if screen.width < LEAST_WIDTH {"; crates/mu-tui/src/update.rs:801 — "if !menu.has_room(model.screen_rect()) {"; crates/mu-tui/tests/app.rs:6234 — "assert!(app.modal().is_none());"; crates/mu-tui/tests/app.rs:6330 — "assert!(app.modal().is_none());" |  | 4 |
| A panic ends the client | MET | crates/mu-tui/src/run.rs:547 — "restore.check()?;"; crates/mu-tui/src/run.rs:346 — "restore.check()?;"; crates/mu-tui/src/run.rs:152 — "error = restore.woken() => return Err(error),"; crates/mu-tui/src/screen.rs:117 — "restore.note_panic();"; crates/mu-tui/tests/send.rs:229 — "let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");"; crates/mu-tui/tests/send.rs:275 — "assert_eq!(error, "a task of the client panicked");"; crates/mu-tui/tests/send.rs:304 — "("the send call panicked".to_owned(), "hi".to_owned())" |  | 4 |
| The error of a panic names its task | MET | crates/mu-tui/src/run.rs:456 — "Self::Call(call) => write!(f, "the {call} call panicked"),"; crates/mu-tui/src/run.rs:510 — "if task.await.is_err_and(\|error\| error.is_panic()) {"; crates/mu-tui/src/run.rs:524 — "Some(call) = answers.panics.recv() => Err(Panic::Call(call).into()),"; crates/mu-tui/src/screen.rs:70 — ".set(Call::current().map_or(Panic::Task, Panic::Call));"; crates/mu-tui/tests/send.rs:190 — "assert_eq!(panic_of(Call::Send).await, "the send call panicked");"; crates/mu-tui/tests/send.rs:195 — "assert_eq!(panic_of(Call::List).await, "the list call panicked");"; crates/mu-tui/tests/send.rs:249 — ""a task of the client panicked".to_owned()," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rebound key of the menu | crates/mu-cli/tests/client.rs: a_rebound_key_of_the_menu | covered | pass | 4 |
| The source of a completion key | crates/mu-cli/tests/config_store.rs: the_source_of_a_completion_key | covered | pass | 4 |
| A key of the menu bound to none | crates/mu-tui/tests/app.rs: a_key_of_the_menu_bound_to_none | covered | pass | 4 |
| A warning of another world keeps an error | crates/mu-tui/tests/app.rs: a_warning_of_another_world_keeps_an_error | covered | pass | 4 |
| A newer notice of no world | crates/mu-tui/tests/app.rs: a_newer_notice_of_no_world | covered | pass | 4 |
| A newer notice of the world | crates/mu-tui/tests/app.rs: a_newer_notice_of_the_world | covered | pass | 4 |
| An older error shows again | crates/mu-tui/tests/app.rs: an_older_error_shows_again | covered | pass | 4 |
| Two notices at the same time | crates/mu-tui/tests/app.rs: two_notices_at_the_same_time | covered | pass | 4 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 4 |
| A newer warning replaces the alert bar | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_alert | covered | pass | 4 |
| A bad layer at the start | crates/mu-tui/tests/update.rs: a_warning_of_the_first_configuration_shows | covered | pass | 4 |
| A warning goes after 10 seconds | crates/mu-tui/tests/app.rs: a_warning_goes_after_10_seconds | covered | pass | 4 |
| An error stays | crates/mu-tui/tests/app.rs: an_error_stays | covered | pass | 4 |
| Esc dismisses the alert bar | crates/mu-tui/tests/app.rs: esc_dismisses_the_alert | covered | pass | 4 |
| Esc with no alert bar | crates/mu-tui/tests/app.rs: esc_with_no_alert | covered | pass | 4 |
| Esc keeps the alert bar of another world | crates/mu-tui/tests/app.rs: esc_keeps_the_alert_of_a_world_without_the_focus | covered | pass | 4 |
| Esc shows the older notice | crates/mu-tui/tests/app.rs: esc_shows_the_older_notice | covered | pass | 4 |
| An editor at the top of the screen | crates/mu-tui/tests/app.rs: the_menu_below_an_editor_at_the_top | covered | pass | 4 |
| A resize to a short screen | crates/mu-tui/tests/app.rs: a_resize_to_a_short_screen | covered | pass | 4 |
| A resize to a narrow screen | crates/mu-tui/tests/app.rs: a_resize_to_a_narrow_screen | covered | pass | 4 |
| A letter reaches the editor | crates/mu-tui/tests/app.rs: a_letter_in_the_menu_reaches_the_editor | covered | pass | 4 |
| Left closes the menu | crates/mu-tui/tests/app.rs: left_closes_the_menu | covered | pass | 4 |
| Up closes the menu | crates/mu-tui/tests/app.rs: up_closes_the_menu | covered | pass | 4 |
| A paste closes the menu | crates/mu-tui/tests/app.rs: a_paste_closes_the_menu | covered | pass | 4 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 4 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen, a_short_menu_shows_the_rows_in_view | covered | pass | 4 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 4 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 4 |
| No room on a screen of 2 columns | crates/mu-tui/tests/app.rs: no_menu_on_a_screen_of_2_columns | covered | pass | 4 |
| No frame after the panic hook | crates/mu-tui/tests/send.rs: no_frame_after_the_panic_hook | covered | pass | 4 |
| A panic while the client waits for a key | crates/mu-tui/tests/send.rs: a_panic_wakes_the_wait | covered | pass | 4 |
| A key after the panic hook | crates/mu-tui/tests/send.rs: no_step_after_the_panic_hook | covered | pass | 4 |
| A send whose task panics | crates/mu-tui/tests/send.rs: a_send_whose_task_panics | covered | pass | 4 |
| A list whose task panics | crates/mu-tui/tests/send.rs: a_list_whose_task_panics | covered | pass | 4 |
| A panic outside a call | crates/mu-tui/tests/send.rs: no_frame_after_a_panic_outside_a_call | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^a_resize_to_a_(short|narrow)_screen$/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^no_menu_(without_room|on_a_screen_of_2)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_menu_(below|above_with)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_menu_(sits|on_a)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/a_key_of_the_menu_bound_to_none|wheel/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/esc_|a_warning_goes_after_10_seconds|an_error_stays/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/keeps_an_error|newer_notice_of|older_error_shows_again|two_notices_at_the_same_time/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_never_covers_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked -E 'test(/alert|a_refused_hide|a_bad_layer_is_a_warning/)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_second_leave_writes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(/whose_task_panics|a_panic_wins_over_a_reply/)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_panic_wakes_the_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_a_panic_outside_a_call)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_step_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=the_words_of_the_calls)'`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate client-robustness --strict`
- exit 0: `rg -n '^verdict:' openspec/changes/client-robustness/review.md`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rebound_key_of_the_menu)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_completion_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_of_the_menu_bound_to_none)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_letter_in_the_menu_reaches_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_notice_of_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_notice_of_the_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_hide)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_to_a_narrow_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_to_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_warning_goes_after_10_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_warning_of_another_world_keeps_an_error)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_error_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_older_error_shows_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_dismisses_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_keeps_the_alert_of_a_world_without_the_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_shows_the_older_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_with_no_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=left_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_on_a_screen_of_2_columns)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_without_room_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_below_an_editor_at_the_top)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_narrow_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_short_menu_shows_the_rows_in_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_sits_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_notices_at_the_same_time)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=up_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_list_whose_task_panics)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_panic_wakes_the_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_send_whose_task_panics)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_a_panic_outside_a_call)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_step_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'`

## Dropped

None.

## Lens notes

- verify: Task 5.1 is open, but its only step is this review, so it is no open-task finding.
- verify: Prior rows R-16 to R-19 named the old tasks 4.2 and 4.3. The tasks are now 5.2 and 5.3, and apply.json lists both as done, so this batch raises none of them again.
- verify: Scenario 'A key of the menu bound to none' is a binary-level scenario. Its test drives Model::apply_config with a completion binding, the same path as a server reply. The server passes keys.completion through unchanged (crates/mu-server/src/store.rs:685), and check_keys accepts none in each context (crates/mu-config/src/layer.rs:412).
- verify: Task 5.1 is open, and it is this review, so it is no open-task finding. The prior rows R-16 to R-19 name tasks of an old numbering that are now 5.2 and 5.3, both done; they belong to no requirement of this batch.
- verify: a_warning_of_another_world_keeps_an_error keeps the focus on alpha/aria while the warning of beta/bryn comes, so the move of the focus to alpha/aria in the WHEN is a no-op. The test still fails with one slot, because the warning would replace the error.
- verify: The scenario A bad layer at the start is also asserted by a_bad_layer_is_a_warning in tests/update.rs, which finds any row that starts with the leader and so cannot tell the alert bar from the notice line. a_warning_of_the_first_configuration_shows asserts the reversed row, so the scenario is covered.
- verify: Task 5.1 is open in apply.json, but its only step is this review, so it is no open-task finding.
- verify: I3 and I4 of design.md are enforced where their Enforced paths say: menu_area in crates/mu-tui/src/modal.rs gives no box under 3 columns or with no room above and below, and view in crates/mu-tui/src/view.rs closes the modal before draw_modal. Each named test exists and passed in the run of cargo nextest run -p mu-tui --locked.
- verify: The event loop uses draw_frame, take and woken (run.rs:138, 150-152, 159), and every tokio::spawn in mu-tui goes through spawn_reply with a Call kind (run.rs:504, 509). Design I1 says the loop wiring is checked only by review. I read it and found no gap.
- verify: The stderr line `mu client: <error>` and exit status 1 come from crate::fail, through client.rs:152. No test checks them in the built binary, and design.md lists that under Not covered.
- verify: Batch 4 grades only its two requirements. Open tasks and the fixed rows R-16 to R-19 belong to batch 1. The one open task in apply.json is 5.1, and its only step is this review.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: A call that panics ends the client"],"THEN the client SHALL stop at once and draw no more frames"] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D1 does not produce 'draw no more frames': the loop draws before each select, an unbiased select can take another ready branch first, and the hook returns the terminal before the watcher task sends. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A send whose task panics"],"**THEN** the loop ends with the error `the send call panicked`"] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? should-fix 0.67 | The THEN of both panic scenarios needs the event loop to end with the error, but `event_loop` is private, needs a real terminal and a client, and D1 creates no public seam that `tests/send.rs` can drive. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"A dismiss removes the notice that shows."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The proposal says a dismiss removes the notice that shows, but D2 and the spec remove both keys, so Esc also drops a hidden error that the user did not see then. D2 records no reason. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Context"],"`open_menu` in `crates/mu-tui/src/update.rs` refuses a box under 3 rows."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? blocker 0.69 | The check in `open_menu` refuses a box under 3 columns as well as under 3 rows. D3 and task 3.2 replace it with a check of rows alone, so a screen under 3 columns opens a menu that draws nothing but takes keys, and D4 never closes it. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A send whose task panics"],"the loop ends with the error `the send call panicked`"] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The panic tests of task 1.3 sit in tests/send.rs, which can reach only public items, and event_loop is private and needs a Screen and a PortalClient. The plan names no seam, and its mutation removes only the watch, so a test of the watch alone passes with the select arm of the loop missing. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: After a task of the client panics, the event loop draws no frame and ends with an error."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I1 says the loop draws no frame after a panic. The loop draws before each select, and an unbiased tokio::select! can take a ready reply before the panic and draw again on the returned terminal. D1 names no bias and no check before the draw. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. One alert notice for each world"],"Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/alert/)'`. Covers: A warning or an error shows in the alert bar"] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 rewrites alert(), dismiss_alert and needs_tick, and the Verify filters of the covering tasks skip the tests of the scenarios they cover. The filter /alert/ of task 2.1 misses a_refused_hide and a_bad_layer_is_a_warning. Task 2.3 runs one new test, and misses the 9999/10000 edge of a_warning_goes_after_10_seconds and an_error_stays. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One alert notice for each owner"],"It keeps each one that still shows by its time, and gives the newer by `since`."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 filters each notice by its time before it picks the newer one. No task tests the edge where the newer notice expires: an older error of the world must show again at the ms its newer warning of no world goes. An alert() that picks the newer first hides the error and passes every planned test. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One alert notice for each owner"],"When the two have the same `since`, the notice of the world wins."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 settles a tie of `since` for the notice of the world, but the planned tests only use times 0 and 1000. A notice of the world and a notice of no world at the same clock time (one update, or one fixed test clock) are untested, so a flipped comparison passes. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: A resize closes a completion menu with no room"],"WHEN a resize leaves an open completion menu no room for its frame and one row, above or below the editor, the client SHALL close the menu."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I3 promises an open menu always has a box of its frame. D3 decides the box by rows only, and task 3.2 removes the old check, which also refused a box under 3 columns. On a screen of 1 or 2 columns, menu_area gives a box, draw_menu draws nothing, and the open menu takes the keys. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The menu box above or below the editor"],"Else, if the rows below hold the frame and one row, the box goes below the editor."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? suggestion 0.66 | The switch from above to below sits at exactly frame plus one row (3 rows) above the editor. The only planned below-test has 0 rows above, and the existing tests use the default layout, so neither side of the equality is tested. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: The completion menu goes below the editor"],"IF the frame and all its rows do not fit below the editor, THEN it SHALL show the rows that fit, down to the last row of the screen."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The new requirement cuts a menu below the editor at the last row of the screen. No task tests a menu below that does not fit whole, so the cut box and its row count are untested. A box that runs past the bottom, or a wrong rows_in_view, passes task 3.3. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-overlay/spec.md","Scenario: An editor at the top of the screen"],"the top row of the frame of the modal is the first row below the editor and the rule under it"] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The scenario puts the frame below both the editor and the rule under it, but task 3.3 names no assertion on the rule. A box that starts on the rule row passes a test that checks only that the menu is below the editor. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: A frame with no box closes the menu"],"Rejected, because `update` does not know the new size or the layout of the editor until `view` solves the layout."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? should-fix 0.70 | D4 rejects a close in `update` because it does not know the new size or layout, but the resize event of termina carries the size, and `update` already solves the layout through `menu_anchor`. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: An open completion menu always has a box of its frame and one row on the screen."] | resolved | resolved in round 3 from fixed 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I3 holds over every screen size, layout and sequence of resizes, which is an unbounded domain. The existing proptest covers only widths 10..120, heights 6..40 and no resize. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false, and it is not this review or the archive. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  | severity? should-fix 0.64 | Task 4.3 is not done: apply.json lists it with done false. The controller run of mise run check exited 0, but the box stays open. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  | severity? should-fix 0.69 | Task 4.3 is not done: apply.json lists it with done false, though the run of mise run check exited 0. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 2ff3af1424bfb79433e6e1cfaf5358d4bca38bd7 |
| crates/mu-tui/src/completion.rs | ad21d1cabc5dc9502bdf78a20b3ce8942eb4b0d6 |
| crates/mu-tui/src/keymap.rs | 3f38fb9b72340ea55af98547e39f0a901bf68422 |
| crates/mu-tui/src/lib.rs | 35926b64a717108d4de6f187442094d688af929a |
| crates/mu-tui/src/modal.rs | 8273c84507fe5f958ea728e19762acd0f7e9d423 |
| crates/mu-tui/src/model.rs | 8333f8fcc2d9160094ee0e2123c3fc28890a50ab |
| crates/mu-tui/src/registry.rs | f920985f7723bea234a0695998d7041cfb8c31b2 |
| crates/mu-tui/src/run.rs | 14e25085473bc441e380255780d3b1d1a70a18b6 |
| crates/mu-tui/src/screen.rs | 8039f20c5b9d6915c9192d48afa9fdaae9378580 |
| crates/mu-tui/src/update.rs | 37716734c5057f2aace0aed6d22300b298c2cff9 |
| crates/mu-tui/src/view.rs | 069b8f1198a1aa1fdeef85571354cf2b0e894f5b |
| crates/mu-tui/tests/app.rs | dedbe56359c14f6cc302b8844d5023b2f70dad6a |
| crates/mu-tui/tests/screen.rs | f56e26c98dbb14885e9c0e395236319f35c49754 |
| crates/mu-tui/tests/send.rs | 08ede55554ea7eeee04f6fc88cb567cb4fa2ad0b |
| docs/src/content/docs/contributing/tui-style.md | f8bb1be65aaceb49b890fa6219c24a21cdb3e91c |
| docs/src/content/docs/decisions/client-notices.md | c3ac181dc78920f9a4130a5c32a6555d574db0b9 |
| docs/src/content/docs/guides/client.md | 3999b619837c1951e9f2de60bab949eeb3373913 |
| docs/src/content/docs/guides/first-run.md | be796f92d8bd20f4a8160e24fc0ebe4b21f71bc2 |
| openspec/changes/client-robustness/.openspec.yaml | dd9db674952aa299fcc4e943331687f7f50ab45c |
| openspec/changes/client-robustness/clarify.md | 4f65b3dd52c9905262fb1e3d729affa5007b96ed |
| openspec/changes/client-robustness/design.md | ad903391d9e42450227076a498bc08a2c51334d5 |
| openspec/changes/client-robustness/proposal.md | e7a8508eabee73f38de74bd05f959dc87649d616 |
| openspec/changes/client-robustness/specs/client-config/spec.md | 1427fea4841be15f224bf10a36d09413c5e1f07b |
| openspec/changes/client-robustness/specs/client-notices/spec.md | 3c971e6cf005a3a94fa3b903ff5812f48779d9b4 |
| openspec/changes/client-robustness/specs/client-overlay/spec.md | 1effabf66f04f8eb9a95985b1053e2caa7ca38d3 |
| openspec/changes/client-robustness/specs/terminal-client/spec.md | 5a59f46f8e4607527e7a5689207b5e8f962331f4 |
| openspec/changes/client-robustness/tasks.md | sha256:5b22abeba80475a4bfb113d99abd0ace9a6764841d04490899f1e1b6d79bb0b2 |
| openspec/review.json | absent |

## Plan review (2026-12-07)

Verdict approve at head 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
