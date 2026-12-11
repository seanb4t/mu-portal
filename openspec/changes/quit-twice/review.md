---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-11T14:59:23+00:00
head: 5b4db0efaa1260ffb0159f8e9c5ae4018e2e3235
round: 1
next_id: 17
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Ctrl+C twice within a short time quits the client. | goal | Ctrl+C quits the client only; The first press of a quit shows a hint; A key that is not a next key ends the sequence; Below the minimum only quit acts |
| Ctrl+D twice within a short time quits the client. | goal | Ctrl+C quits the client only; The default keys of the modal context; The default keys of the completion context; The default keys of arrange mode; The detail area shows the selected entry |
| A key of the entry `quit` quits the client only on its second press within 2 seconds. The first press arms the quit and shows a hint in the alert bar, for example `press ctrl+c again to quit`. The hint goes after 2 seconds, and then the next press arms the quit again. | what-changes | Ctrl+C quits the client only; The first press of a quit shows a hint; The alert bar goes after its time or a dismiss; A key that is not a next key ends the sequence |
| Any other key between the two presses cancels the quit and removes the hint. This is the rule of the warning about texts not sent, which now holds for every quit by a key. | what-changes | Ctrl+C quits the client only; The first press of a quit shows a hint; Below the minimum only quit acts |
| If texts wait for the server, the first press also shows their count, as now: `3 lines not sent yet; press ctrl+c again to quit and drop them`. | what-changes | Ctrl+C quits the client only; The first press of a quit shows a hint |
| Ctrl+D becomes a second default key of `quit`, in the panes, in a modal, in the completion menu and in arrange mode. Two presses of Ctrl+D quit, whatever the editor holds. | what-changes | Ctrl+C quits the client only; The default keys of the modal context; The default keys of the completion context; The default keys of arrange mode; The detail area shows the selected entry |
| The screen that is too small uses the same two presses. Its row shows the hint while the quit is armed. | what-changes | The client needs a screen of 40 columns and 8 rows; A small screen shows the hint of a quit; Below the minimum only quit acts |
| `/quit` stays immediate. If no text waits, it quits at once. If texts wait, it keeps its own arm, as now. | what-changes | Quit by command |
| The default key tables of the client guide and the key table of the first-run guide get the row of Ctrl+D. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The What Changes item on the guides maps to no requirement of the delta specs. The main spec of client-config already has a requirement on the Default keys tables, but no delta names it, and nothing states the first-run key table. | proposal.md > What Changes — "The default key tables of the client guide and the key table of the first-run guide get the row of Ctrl+D." | Add a MODIFIED delta of client-config for "The guide lists the default keys of each context" with a scenario on the row `ctrl+d` with `quit`, enforced by review alone, and map D7 to it. Move the first-run row to Impact or give it a requirement. |  | severity? should-fix 0.85 | unmet-requirement |
| R-2 | plan-approach,plan-edges | blocker | in-change | pap-2: In arrange mode, a key with no entry and Ctrl+Z (undo) do not reach run_entry, so no decision cancels a key arm there. Ctrl+C, Tab, Ctrl+C then quits, and the hint stays.; ped-4: In arrange mode a key the arrange keymap does not bind, and Ctrl+Z, never reach run_entry, so they do not cancel the arm; Ctrl+C, Tab, Ctrl+C quits. D3 keeps arrange mode on after the first press, and no task disarms there. | specs/terminal-client/spec.md > Requirement: Ctrl+C quits the client only — "Any other key between the two SHALL cancel the quit." | pap-2: State in D2 or D3 that `arrange_key` with no entry, and the `undo` branch of `arrange_entry`, call `Model::disarm_quit`. Add a test in crates/mu-tui/tests/arrange.rs: Ctrl+C, Tab, Ctrl+C does not quit.; ped-4: In task 2.2, call Model::disarm_quit in arrange_key for an unbound key and in arrange_entry before the undo branch. Add `another_key_cancels_the_quit_in_arrange_mode` to crates/mu-tui/tests/arrange.rs: Ctrl+C, Tab, Ctrl+C gives []; Ctrl+C, Ctrl+Z, Ctrl+C gives []. |  | severity? should-fix 0.66 | unmet-requirement |
| R-3 | plan-edges | blocker | in-change | No task names a test that presses Ctrl+C and then Ctrl+D; the scenario 'Two different keys of quit' has no step that could prove its THEN. D1 stores the key of the arm, so a check that compares keys would pass every planned test. | specs/terminal-client/spec.md > Scenario: Two different keys of quit — "- **WHEN** the user presses Ctrl+C and then Ctrl+D" | In task 3.1, add `ctrl_c_then_ctrl_d_quits` to crates/mu-tui/tests/app.rs: press Ctrl+C at 0 with update_at, then Ctrl+D at 500, assert the second press gives [Effect::Quit]. Add the scenario to the task's Covers line; verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_then_ctrl_d_quits)'`. |  | severity? should-fix 0.67 | unmet-requirement |
| R-4 | plan-edges | blocker | in-change | A quit bound to a key sequence can never quit: the leader key of the second press reaches Next::Wait, which disarms the Key arm and removes the hint, so Q arms again. The hint 'press leader q again to quit' asks for a press that cannot work. | specs/terminal-client/spec.md > Requirement: Ctrl+C quits the client only — "A second press less than 2000 milliseconds after it, by the clock of the client, SHALL quit." | In D2 and task 2.2, keep a Key arm through Next::Wait and disarm only on Next::Stop or a non-quit entry. Add `a_key_sequence_quits_on_its_second_press` to crates/mu-tui/tests/app.rs with the layer `"leader q" = "quit"`: Ctrl+G, Q, Ctrl+G, Q within 2000 ms gives [Effect::Quit] on the last Q. |  |  | wrong-behaviour |
| R-5 | plan-edges | blocker | in-change | Esc while the hint shows removes two notices: run_entry disarms before act, so disarm_quit removes the hint, then alert-dismiss removes the older notice of the other owner that the hint hid. | specs/client-notices/spec.md > Requirement: The alert bar goes after its time or a dismiss — "The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL " | In D3 and task 2.2, let alert-dismiss only disarm when the hint is the shown alert, or disarm without removing the alert for AlertDismiss. Add `esc_on_the_hint_shows_the_older_notice` to crates/mu-tui/tests/app.rs: an error of no world at 0, alpha/aria in focus, Ctrl+C at 100, Esc; assert the alert bar shows the error. |  | severity? should-fix 0.69 | wrong-behaviour |
| R-6 | plan-approach | should-fix | in-change | D2 says on_mouse has two wheel paths, but it has three: the modal, arrange mode and the panes. If only the panes set `press`, a wheel step bound to quit in a modal or arrange mode quits at once. | design.md > D2: The press marks the source of the entry `quit` — "The two wheel paths of `on_mouse` set it to `wheel-up` or `wheel-down`." | In D2, set `press` once from `step` after it is computed at the top of `on_mouse`, before the modal and arrange branches, so all three wheel paths carry the name. |  |  | wrong-behaviour |
| R-7 | plan-approach | should-fix | in-change | Task 4.1 keeps another_key_cancels_a_quit unchanged. Its second Ctrl+C now sets a Key arm with a waiting line, so under D5 the row is `1 unsent; ctrl+c again quits`, and the kept assertion fails. | tasks.md > 4. The screen under the minimum — "Keep `another_key_cancels_a_quit` and `another_key_cancels_a_quit_command`." | In task 4.1, change the assertion of `another_key_cancels_a_quit` to `1 unsent; ctrl+c again quits` instead of keeping it. |  |  | next-change |
| R-8 | plan-edges | should-fix | in-change | I3 is tested only with no text waiting. The waiting branch is the one that today calls model.hint and adds a line, and the_hint_adds_no_line would pass with it unchanged. | design.md > Invariants — "I3: The hint adds no line to any output. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_hint_adds_no_line` in `crate" | In task 2.3, add `the_hint_with_a_text_that_waits_adds_no_line` to crates/mu-tui/tests/app.rs from three_lines_sent(): one Ctrl+C, then assert no output of the stream notices holds `not sent yet`. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | disarm_quit matches the alert on since and text, but the arm holds only since_ms and key. If the waiting count changes between the press and the other key, a rebuilt text differs and the hint stays. No test passes that edge. | design.md > D1: The arm of a key holds the time and the name of its press — "`QuitArm::Key` gets the fields `since_ms` and `key`, the name of the first press." | Name the match key in D1 (store the hint text in the arm, or match on since and owner). Add `another_key_removes_the_hint_after_the_line_is_sent` to crates/mu-tui/tests/app.rs: one line waits, Ctrl+C, the server takes the line, type x; assert no alert bar. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | D5 relies on the hint alert's end for the tick that redraws the small-screen row. A newer error of the same owner replaces the hint and has no end, so needs_tick goes false and the row keeps the hint after the arm ends. | design.md > D5: The row of a small screen shows the hint — "The hint alert has an end. So the tick redraws the row after the arm runs out." | Make Model::needs_tick true while a Key arm is armed, in task 2.1. Add `needs_tick_while_a_quit_is_armed` to crates/mu-tui/tests/update.rs: Ctrl+C at 0, an error of the focused world at 500, assert needs_tick at 1000 and not at 2000. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | Task 3.1 changes ctrl_c_quits_in_arrange_mode to press two times, and names no check that arrange mode is still on after the first press, which the scenario's first THEN asks. | specs/layout-editing/spec.md > Scenario: Ctrl+C quits in arrange mode — "- **THEN** the client still runs, and arrange mode is still on" | In ctrl_c_quits_in_arrange_mode, assert the first press gives [] and that arrange mode is still on (app.arrange.is_some() or its accessor) before the second press. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | Task 5.1 has ctrl_c_still_quits wait for the hint row only; the scenario's THEN also says the modal closes, and no app.rs test checks that with no text waiting. | specs/client-overlay/spec.md > Scenario: Ctrl+C still quits — "- **THEN** the modal closes, the alert bar shows `press ctrl+c again to quit`, and the client still runs" | In ctrl_c_still_quits, call help_closed(&client) after the first \\x03 and before the second. |  |  | false-test |
| R-13 | plan-approach | suggestion | in-change | Keymap::next lets only Ctrl+C skip the fallback to the plain key. While `leader w` waits, Ctrl+D runs `leader w d`, which is disconnect, and does not end the wait or arm the quit as Ctrl+C does. | crates/mu-tui/src/keymap.rs:260 — "(!waiting.is_empty() && exact != Chord::ctrl('c'))" | In D4, also exclude Ctrl+D from the fallback of Keymap::next, and add Ctrl+D to the key-sequences scenario. Or list the case in Not covered. |  | severity? should-fix 0.84 |  |
| R-14 | plan-approach | suggestion | in-change | D3 removes the hint by matching the arm's text, but D1 gives the arm no text. If the server takes a waiting line between the presses, the text built again differs, and another key leaves the hint. | design.md > D3: The hint is a short alert with no line — "`Model::disarm_quit` removes the alert whose `since` and text equal those of the arm." | Match the alert on `since` and the level alone, or store the text of the hint in `QuitArm::Key`. |  | severity? should-fix 0.65 |  |
| R-15 | plan-edges | suggestion | in-change | Every first press now places a warning in the alert slot of the focused world, so an error of that world, which stays until a dismiss, is lost from the alert bar by one Ctrl+C. Not covered does not list it. | crates/mu-tui/src/model.rs:859 — "self.alerts.insert(owner.clone(), shown);" | List the case in Not covered of design.md, or keep the replaced alert and restore it in disarm_quit and when the hint ends, with a test `the_hint_keeps_an_error_of_the_world` in crates/mu-tui/tests/app.rs. |  | severity? should-fix 0.75 |  |
| R-16 | plan-fit | suggestion | in-change | The hint text `press <key> again to quit` is built in D3 (model/update) and again in D5 (view); the shared part can take one helper. | design.md > D3: The hint is a short alert with no line — "The text is `press <key> again to quit`, or `<count> not sent yet; press <key> again to quit and drop them`" | Name one function that builds the hint text from the arm key and the waiting count, and call it from `Model::flash` callers and `draw_too_small`. The count form differs on purpose, so give it a short flag. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5b4db0efaa1260ffb0159f8e9c5ae4018e2e3235 | a9b3df20d9c087a30085bca4c52682087b9b28211d811b6c331344cd997d7692 | 3ab1992b5241 | changes-requested | 16 | 0 | 0 | 0 |  |

## Judge

judge: 32 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: Task 5.1 names three binary tests, but crates/mu-cli/tests/client.rs also quits on one \\x03 at lines 31, 454 (output_at_exit), 595, 718, 765 and 1263. Those tests need a second press too.
- plan-approach: docs/src/content/docs/guides/client.md has more text that the change makes stale and that D7 does not name: line 169 (a warning shows for 10 seconds), line 185 (Enter runs the entry as its key does), line 223 (Ctrl+C row of the keys of the view) and line 629 (Esc and Ctrl+C end a sequence wait).
- plan-approach: Task 1.1 settles how termina 0.4.0 decodes 0x04. The Cargo registry sources were not at the default path, so that was not read here.
- plan-edges: I1: Presses of a key of quit 2000 ms or more apart never quit \| enforced at Model::quit_armed and quit_key (planned, update.rs/model.rs) \| boundary test the_second_press_just_in_time (1999) and the_second_press_too_late (2000), property test presses_apart_never_quit.
- plan-edges: I2: Below the minimum only a quit acts \| enforced at on_input_key too_small branch, update.rs:657 \| boundary test no_input_acts_below_the_minimum, with Ctrl+D filtered out by task 3.1.
- plan-edges: I3: The hint adds no line \| enforced at Model::flash (planned) \| boundary test the_hint_adds_no_line, no-wait case only (ped-5).
- plan-edges: I4: Any other key between the two presses cancels the quit \| enforced at on_input_key and run_entry; none in arrange_key or the undo path (ped-4) \| boundary test another_key_cancels_the_second_quit, panes only.
- plan-edges: I5: A second press of the same key sequence within 2000 ms quits \| enforced at none: Next::Wait disarms (ped-2) \| boundary test none.
- plan-edges: I6: alert-dismiss removes only the notice the alert bar shows \| enforced at Model::dismiss_alert, preceded by disarm_quit in run_entry (ped-3) \| boundary test none for the hint.
- plan-edges: I7: The field press never reaches a later message \| enforced at the clear after dispatch in on_input_key; D2 names no clear in on_mouse after a wheel step that runs no entry \| boundary test none. Benign today, since no non-key path runs quit.
- plan-edges: I8: The screen redraws after the arm ends \| enforced at needs_tick through the hint end, which a newer same-owner error defeats (ped-7) \| boundary test a_quit_hint_on_a_small_screen with update_at, not the tick.
- plan-edges: I9: A Command arm has no time \| enforced at Model::quit_armed \| boundary test a_key_quits_after_a_quit_command at 5000 ms.
- plan-edges: I10: The hint shows for 2000 ms \| enforced at Model::flash lasts \| boundary test the_hint_goes_after_2_seconds at 1999 and 2000.
- plan-edges: No enforcement script exists for these invariants; all are Rust code paths, so no probe was run.
- plan-edges: Task 2.3 lists the_hint_names_the_key, whose scenario presses Ctrl+D, but Ctrl+D is bound only in task 3.1; the task 2.3 verify run fails until then unless the test moves to 3.1.
- plan-edges: The clock jump back is listed in Not covered, so it gets no finding.
- plan-edges: termina 0.4.0 parse.rs:213 decodes 0x04 as KeyCode::Char(d) with Modifiers::CONTROL, so D4 matches the parser.
- plan-fit: Reuse rows checked: Shown::shows_at, Model::hint, place_notice, line_count and the four ctrl-c binds in keymap.rs exist and fit. D3 extends place_notice with a time argument instead of a second notice path, which fits.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The default key tables of the client guide and the key table of the first-run guide get the row of Ctrl+D."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.85 | The What Changes item on the guides maps to no requirement of the delta specs. The main spec of client-config already has a requirement on the Default keys tables, but no delta names it, and nothing states the first-run key table. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: Ctrl+C quits the client only"],"Any other key between the two SHALL cancel the quit."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.66 | pap-2: In arrange mode, a key with no entry and Ctrl+Z (undo) do not reach run_entry, so no decision cancels a key arm there. Ctrl+C, Tab, Ctrl+C then quits, and the hint stays.; ped-4: In arrange mode a key the arrange keymap does not bind, and Ctrl+Z, never reach run_entry, so they do not cancel the arm; Ctrl+C, Tab, Ctrl+C quits. D3 keeps arrange mode on after the first press, and no task disarms there. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: Two different keys of quit"],"- **WHEN** the user presses Ctrl+C and then Ctrl+D"] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.67 | No task names a test that presses Ctrl+C and then Ctrl+D; the scenario 'Two different keys of quit' has no step that could prove its THEN. D1 stores the key of the arm, so a check that compares keys would pass every planned test. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: Ctrl+C quits the client only"],"A second press less than 2000 milliseconds after it, by the clock of the client, SHALL quit."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | A quit bound to a key sequence can never quit: the leader key of the second press reaches Next::Wait, which disarms the Key arm and removes the hint, so Q arms again. The hint 'press leader q again to quit' asks for a press that cannot work. |
| R-5 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-notices/spec.md","Requirement: The alert bar goes after its time or a dismiss"],"The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL then show."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.69 | Esc while the hint shows removes two notices: run_entry disarms before act, so disarm_quit removes the hint, then alert-dismiss removes the older notice of the other owner that the hint hid. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The press marks the source of the entry `quit`"],"The two wheel paths of `on_mouse` set it to `wheel-up` or `wheel-down`."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | D2 says on_mouse has two wheel paths, but it has three: the modal, arrange mode and the panes. If only the panes set `press`, a wheel step bound to quit in a modal or arrange mode quits at once. |
| R-7 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["tasks.md","4. The screen under the minimum"],"Keep `another_key_cancels_a_quit` and `another_key_cancels_a_quit_command`."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 4.1 keeps another_key_cancels_a_quit unchanged. Its second Ctrl+C now sets a Key arm with a waiting line, so under D5 the row is `1 unsent; ctrl+c again quits`, and the kept assertion fails. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I3: The hint adds no line to any output. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_hint_adds_no_line` in `crates/mu-tui/tests/app.rs`."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | I3 is tested only with no text waiting. The waiting branch is the one that today calls model.hint and adds a line, and the_hint_adds_no_line would pass with it unchanged. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The arm of a key holds the time and the name of its press"],"`QuitArm::Key` gets the fields `since_ms` and `key`, the name of the first press."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | disarm_quit matches the alert on since and text, but the arm holds only since_ms and key. If the waiting count changes between the press and the other key, a rebuilt text differs and the hint stays. No test passes that edge. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The row of a small screen shows the hint"],"The hint alert has an end. So the tick redraws the row after the arm runs out."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | D5 relies on the hint alert's end for the tick that redraws the small-screen row. A newer error of the same owner replaces the hint and has no end, so needs_tick goes false and the row keeps the hint after the arm ends. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: Ctrl+C quits in arrange mode"],"- **THEN** the client still runs, and arrange mode is still on"] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 3.1 changes ctrl_c_quits_in_arrange_mode to press two times, and names no check that arrange mode is still on after the first press, which the scenario's first THEN asks. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-overlay/spec.md","Scenario: Ctrl+C still quits"],"- **THEN** the modal closes, the alert bar shows `press ctrl+c again to quit`, and the client still runs"] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | Task 5.1 has ctrl_c_still_quits wait for the hint row only; the scenario's THEN also says the modal closes, and no app.rs test checks that with no text waiting. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/keymap.rs",260] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.84 | Keymap::next lets only Ctrl+C skip the fallback to the plain key. While `leader w` waits, Ctrl+D runs `leader w d`, which is disconnect, and does not end the wait or arm the quit as Ctrl+C does. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The hint is a short alert with no line"],"`Model::disarm_quit` removes the alert whose `since` and text equal those of the arm."] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.65 | D3 removes the hint by matching the arm's text, but D1 gives the arm no text. If the server takes a waiting line between the presses, the text built again differs, and another key leaves the hint. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/model.rs",859] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  | severity? should-fix 0.75 | Every first press now places a warning in the alert slot of the focused world, so an error of that world, which stays until a dismiss, is lost from the alert bar by one Ctrl+C. Not covered does not list it. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The hint is a short alert with no line"],"The text is `press <key> again to quit`, or `<count> not sent yet; press <key> again to quit and drop them`"] | fixed | 12aef574cedf1ec350a5e3b5bd17a58e25380212 | 1 |  |  | The hint text `press <key> again to quit` is built in D3 (model/update) and again in D5 (view); the shared part can take one helper. |
