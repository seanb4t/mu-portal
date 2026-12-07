---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-07T01:56:32+00:00
head: b3a83c330e7abd71f451566be6ee8cffbb13bb45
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
| R-16 | verify | blocker | in-change | Task 4.2 is not done: apply.json lists it with done false, and it is not this review or the archive. | tasks.md > 4. Reviews and the whole check — "- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run its Verify command, and tick 4.2. |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | Task 4.3 is not done: apply.json lists it with done false. The controller run of mise run check exited 0, but the box stays open. | tasks.md > 4. Reviews and the whole check — "- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Run mise run check on the branch after the fixes of the reviews, and tick 4.3 when it exits 0. |  | severity? should-fix 0.64 | unmet-requirement |
| R-18 | verify | blocker | in-change | Task 4.2 is not done: apply.json lists it with done false. | tasks.md > 4. Reviews and the whole check — "4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, then tick task 4.2. |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | Task 4.3 is not done: apply.json lists it with done false, though the run of mise run check exited 0. | tasks.md > 4. Reviews and the whole check — "4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Tick task 4.3 once mise run check passes on the final branch. |  | severity? should-fix 0.69 | unmet-requirement |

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

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The alert bar keeps one notice for each world | MET | crates/mu-tui/src/model.rs:828 — "self.alerts.insert(owner.clone(), shown);"; crates/mu-tui/src/model.rs:780 — "[Owner::of(self.focused()), Owner::Client]"; crates/mu-tui/src/model.rs:783 — ".filter(\|shown\| self.shows(shown))"; crates/mu-tui/src/model.rs:784 — ".max_by_key(\|shown\| (shown.since, shown.owner != Owner::Client))"; crates/mu-tui/tests/app.rs:4200 — "Some(support::error("could not list the layouts: boom")),"; crates/mu-tui/tests/app.rs:4238 — "assert!(alert_row(&mut app).is_some_and(\|text\| text.contains("no world")));"; crates/mu-tui/tests/app.rs:4254 — "assert!(alert_row(&mut app).is_some_and(\|text\| text.contains("unknown command")));"; crates/mu-tui/tests/app.rs:4279 — "Some(support::error("could not list the layouts: boom"))" |  | 3 |
| A warning or an error shows in the alert bar | MET | crates/mu-tui/src/model.rs:779 — "pub(crate) fn alert(&self) -> Option<&Shown> {"; crates/mu-tui/src/model.rs:828 — "self.alerts.insert(owner.clone(), shown);"; crates/mu-tui/tests/app.rs:4018 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-tui/tests/app.rs:4039 — "row.contains("unknown command") && !row.contains("main"),"; crates/mu-tui/tests/update.rs:2404 — "&& row.contains("clients/devices/laptop.toml"))," |  | 3 |
| The alert bar goes after its time or a dismiss | MET | crates/mu-tui/src/model.rs:138 — "self.lasts.is_none_or(\|lasts\| now - self.since < lasts)"; crates/mu-tui/src/model.rs:804 — "if let Some(owner) = self.alert().map(\|shown\| shown.owner.clone()) {"; crates/mu-tui/src/model.rs:805 — "self.alerts.remove(&owner);"; crates/mu-tui/tests/app.rs:4055 — "(true, false, false, "Welcome, aria.".to_owned())"; crates/mu-tui/tests/app.rs:4078 — "row.starts_with(support::ERROR) && row.contains("boom") && reversed,"; crates/mu-tui/tests/app.rs:4171 — "assert_eq!(alert_row(&mut app), Some(support::warning("down")));"; crates/mu-tui/tests/app.rs:4293 — "Some(support::error("could not list the layouts: boom"))," |  | 3 |
| The completion menu goes below the editor | MET | crates/mu-tui/src/modal.rs:283 — "let below = anchor.below.clamp(screen.y, screen.bottom());"; crates/mu-tui/src/modal.rs:285 — "let height = wanted.min(screen.bottom() - below);"; crates/mu-tui/src/view.rs:187 — "below: if rule_at(under) {"; crates/mu-tui/tests/app.rs:6231 — "("─", editor.bottom() + 1, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:6256 — "assert_eq!((area.y, area.bottom()), (editor.bottom() + 1, 8));" |  | 3 |
| A resize closes a completion menu with no room | MET | crates/mu-tui/src/view.rs:145 — ".is_some_and(\|open\| !open.has_room(area))"; crates/mu-tui/src/view.rs:147 — "model.modal = None;"; crates/mu-tui/tests/app.rs:6280 — "assert_eq!((short, back, app.input().as_str()), (false, false, "/disc"));"; crates/mu-tui/tests/app.rs:6287 — "assert_eq!((narrow, app.input().as_str()), (false, "/disc"));" |  | 3 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/modal.rs:279 — "if above - screen.y >= LEAST_HEIGHT {"; crates/mu-tui/src/modal.rs:277 — "let x = anchor.x.min(screen.right() - width).max(screen.x);"; crates/mu-tui/tests/app.rs:5730 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:6322 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5755 — "assert_eq!((area.x, area.right()), (0, 10));" |  | 3 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/modal.rs:265 — "if screen.width < LEAST_WIDTH {"; crates/mu-tui/src/update.rs:801 — "if !menu.has_room(model.screen_rect()) {"; crates/mu-tui/tests/app.rs:6204 — "assert!(app.modal().is_none());"; crates/mu-tui/tests/app.rs:6296 — "assert!(app.modal().is_none());" |  | 3 |
| A call that panics ends the client | MET | crates/mu-tui/src/run.rs:438 — "let task = tokio::spawn(kind.scope(async move {"; crates/mu-tui/src/run.rs:444 — "if task.await.is_err_and(\|error\| error.is_panic()) {"; crates/mu-tui/src/run.rs:458 — "Some(call) = answers.panics.recv() => Err(panicked(call)),"; crates/mu-tui/src/run.rs:125 — "msg = next_reply(&mut answers) => msg?,"; crates/mu-tui/src/run.rs:479 — "if let Some(call) = restore.panicked() {"; crates/mu-tui/src/screen.rs:157 — "hook_restore.note_panic();"; crates/mu-cli/src/lib.rs:44 — "report(&format_args!("mu {verb}: {error}"));"; crates/mu-tui/tests/send.rs:185 — "assert_eq!(panic_of(Call::Send).await, "the send call panicked");"; crates/mu-tui/tests/send.rs:190 — "assert_eq!(panic_of(Call::List).await, "the list call panicked");"; crates/mu-tui/tests/send.rs:210 — "let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");"; crates/mu-tui/tests/send.rs:215 — "Buffer::empty(ratatui::layout::Rect::new(0, 0, 20, 4))" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A warning of another world keeps an error | crates/mu-tui/tests/app.rs: a_warning_of_another_world_keeps_an_error | covered | pass | 3 |
| A newer notice of no world | crates/mu-tui/tests/app.rs: a_newer_notice_of_no_world | covered | pass | 3 |
| A newer notice of the world | crates/mu-tui/tests/app.rs: a_newer_notice_of_the_world | covered | pass | 3 |
| An older error shows again | crates/mu-tui/tests/app.rs: an_older_error_shows_again | covered | pass | 3 |
| Two notices at the same time | crates/mu-tui/tests/app.rs: two_notices_at_the_same_time | covered | pass | 3 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 3 |
| A newer warning replaces the alert bar | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_alert | covered | pass | 3 |
| A bad layer at the start | crates/mu-tui/tests/update.rs: a_warning_of_the_first_configuration_shows | covered | pass | 3 |
| A warning goes after 10 seconds | crates/mu-tui/tests/app.rs: a_warning_goes_after_10_seconds | covered | pass | 3 |
| An error stays | crates/mu-tui/tests/app.rs: an_error_stays | covered | pass | 3 |
| Esc dismisses the alert bar | crates/mu-tui/tests/app.rs: esc_dismisses_the_alert | covered | pass | 3 |
| Esc with no alert bar | crates/mu-tui/tests/app.rs: esc_with_no_alert | covered | pass | 3 |
| Esc keeps the alert bar of another world | crates/mu-tui/tests/app.rs: esc_keeps_the_alert_of_a_world_without_the_focus | covered | pass | 3 |
| Esc shows the older notice | crates/mu-tui/tests/app.rs: esc_shows_the_older_notice | covered | pass | 3 |
| An editor at the top of the screen | crates/mu-tui/tests/app.rs: the_menu_below_an_editor_at_the_top | covered | pass | 3 |
| A resize to a short screen | crates/mu-tui/tests/app.rs: a_resize_to_a_short_screen | covered | pass | 3 |
| A resize to a narrow screen | crates/mu-tui/tests/app.rs: a_resize_to_a_narrow_screen | covered | pass | 3 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 3 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen, a_short_menu_shows_the_rows_in_view | covered | pass | 3 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 3 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 3 |
| No room on a screen of 2 columns | crates/mu-tui/tests/app.rs: no_menu_on_a_screen_of_2_columns | covered | pass | 3 |
| A send whose task panics | crates/mu-tui/tests/send.rs: a_send_whose_task_panics | covered | pass | 3 |
| A list whose task panics | crates/mu-tui/tests/send.rs: a_list_whose_task_panics | covered | pass | 3 |
| No frame after the panic hook | crates/mu-tui/tests/send.rs: no_frame_after_the_panic_hook | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate client-robustness --strict`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=the_words_of_the_calls)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(/whose_task_panics|a_panic_wins_over_a_reply/)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked -E 'test(/alert|a_refused_hide|a_bad_layer_is_a_warning/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/keeps_an_error|newer_notice_of|older_error_shows_again|two_notices_at_the_same_time/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/esc_|a_warning_goes_after_10_seconds|an_error_stays/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_menu_(sits|on_a)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^no_menu_(without_room|on_a_screen_of_2)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_menu_(below|above_with)/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^a_resize_to_a_(short|narrow)_screen$/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_never_covers_the_editor)'`
- exit 0: `rg -n '^verdict:' openspec/changes/client-robustness/review.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_notice_of_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_notice_of_the_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_alert)'`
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
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_on_a_screen_of_2_columns)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_without_room_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_below_an_editor_at_the_top)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_narrow_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_short_menu_shows_the_rows_in_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_sits_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_notices_at_the_same_time)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_list_whose_task_panics)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_send_whose_task_panics)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'`

## Dropped

None.

## Lens notes

- verify: Task 4.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: The open-task findings ver-1 and ver-2 belong to no requirement, so batch 1 raises them.
- verify: Every prior row of prior.json is a plan-phase row on the artifacts. None names a requirement of this batch in the code, so none is raised again.
- verify: needs_tick also reads the alerts of worlds without the focus, so a hidden warning keeps the clock ticking for its 10 seconds. No scenario depends on it, and no wrong result follows.
- verify: The test a_bad_layer_is_a_warning matches the first row that starts with the warning leader, which can be the line of the notices and not the alert bar. The scenario A bad layer at the start is still covered, by a_warning_of_the_first_configuration_shows, which asserts a reversed row.
- verify: Every test named in the matrix ran in a passing verification run: the filtered runs of tasks 3.1 to 3.5, and a_short_menu_shows_the_rows_in_view through mise run check (cargo nextest run --workspace), exit 0.
- verify: D3 and D4 match the code at head: Anchor has x, above and below; menu_area returns Option<Rect>; open_menu refuses through has_room; view closes the modal with no box before draw_modal. I3 and I4 are enforced at their Enforced paths and their tests exist.
- verify: Prior rows R-10 to R-13 of this batch's requirements are fixed at head: menu_area refuses under 3 columns (R-10), the_menu_above_with_3_rows_above tests the above side of the switch (R-11), the_menu_below_on_a_short_screen tests the cut box (R-12), and the_menu_below_an_editor_at_the_top asserts the rule cell (R-13).
- verify: the_menu_below_with_2_rows_above leaves 1 row above the rule, not 2, so a LEAST_HEIGHT of 2 passes it; the proptest assertion area.height >= 3 still guards that edge.
- verify: The open-task findings ver-1 and ver-2 are change-wide and may also come from another batch. Task 4.1 is this review and stays open by rule.
- verify: unlisted-edge: on the multi-thread runtime of mu client, the check of Restore::panicked in draw_frame (crates/mu-tui/src/run.rs:479) and terminal.draw are not atomic with the hook, so a frame that started just before the hook can flush after the leave sequences onto the main screen. Design D1 and Not covered do not name this race.
- verify: unlisted-edge: effects of the step that runs between the hook and the next draw_frame, Effect::TransmitImage and Effect::ClipboardWrite (crates/mu-tui/src/run.rs:131-140), still write to the returned terminal. They are not frames, so the requirement holds, but no artifact names them.
- verify: The event loop wires next_reply with `msg = next_reply(&mut answers) => msg?` (crates/mu-tui/src/run.rs:125) and draws only through draw_frame (run.rs:116); no test drives event_loop itself, which design D1 accepts by making next_reply and draw_frame the public seams.
- verify: a_panic_wins_over_a_reply (crates/mu-tui/tests/send.rs:194) guards the biased select of next_reply, but with the bias removed it fails only about half the runs, because tokio::select! picks a random branch.
- verify: Design D1 names next_reply(replies, panics) and a read of CALL with try_with; the code takes one Answers value and reads CALL with try_get. Both keep the rule of D1, so this is no drift.
- verify: The exit status 1 and the stderr line come from crate::fail in crates/mu-cli/src/lib.rs:43-45 (`mu {verb}: {error}`, ExitCode::from(1)); design Not covered lists the missing test of a real panic in the built binary.
- verify: Open tasks 4.1 to 4.3 and requirements of other batches are left to their batches.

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
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false, and it is not this review or the archive. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  | severity? should-fix 0.64 | Task 4.3 is not done: apply.json lists it with done false. The controller run of mise run check exited 0, but the box stays open. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | c8a30def2c291b03f2279f78857c97b733ac8e95 | 3 |  | severity? should-fix 0.69 | Task 4.3 is not done: apply.json lists it with done false, though the run of mise run check exited 0. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-tui/src/completion.rs | 72e512cea8ca4426aecdc5c4437307b68fa7da02 |
| crates/mu-tui/src/lib.rs | 029aacbdddc974d931879ba9696eca3fbeac7c8c |
| crates/mu-tui/src/modal.rs | c099a1bdf586db0473227d1a6c8c151d264dfb2c |
| crates/mu-tui/src/model.rs | 5d894a87a2c7c2bf585a76f19417c29abcbc299d |
| crates/mu-tui/src/run.rs | c04f4dd86ceaa304e9278ae678b94995c5afe7fb |
| crates/mu-tui/src/screen.rs | 47c95b82c4eafeba1d2fc0d764e374bd0915a215 |
| crates/mu-tui/src/update.rs | 76f5fd1ef46dccebb8eabc3053f45ea7747386ec |
| crates/mu-tui/src/view.rs | a3bedb3233304f3af40645245fa41c666ab2f094 |
| crates/mu-tui/tests/app.rs | 39065d40407796f0edb518374b52429c7f2512f9 |
| crates/mu-tui/tests/send.rs | 3da8b7250ca728b9ed59fda1bc76f19c922d4206 |
| docs/src/content/docs/guides/client.md | 540c68902848de14c10a04ee58ac933394eab062 |
| openspec/changes/client-robustness/.openspec.yaml | dd9db674952aa299fcc4e943331687f7f50ab45c |
| openspec/changes/client-robustness/clarify.md | e5dbe2563a8b3dce478937ff74a58914ab797095 |
| openspec/changes/client-robustness/design.md | ee15f21fccb8d399591f1625dc520a90483b86b9 |
| openspec/changes/client-robustness/proposal.md | b30e9309d59fd0f54a019ee783910af3340ec968 |
| openspec/changes/client-robustness/specs/client-notices/spec.md | 3c971e6cf005a3a94fa3b903ff5812f48779d9b4 |
| openspec/changes/client-robustness/specs/client-overlay/spec.md | 3f2af1f4c543cbe009e3b67d3bee9b2eba29f96b |
| openspec/changes/client-robustness/specs/terminal-client/spec.md | b7a168a19f8e5fc9db65b77b69b66dfb6f8bcab2 |
| openspec/changes/client-robustness/tasks.md | sha256:0534f2b9dce84920c1498d78502c451804127eccd8ebc40100a5e94eae1e5f31 |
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
