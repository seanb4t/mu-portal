---
verdict: approve
phase: plan
reviewed_at: 2026-12-11T16:51:42+00:00
head: 7228af9a457c69fb77ec71eeedc5c87661f5bc2a
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5b4db0efaa1260ffb0159f8e9c5ae4018e2e3235 | a9b3df20d9c087a30085bca4c52682087b9b28211d811b6c331344cd997d7692 | 3ab1992b5241 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 7228af9a457c69fb77ec71eeedc5c87661f5bc2a | 2345d4ad22426c8c87e02e478b7521f7fe788300bb5f9f01d24a7c8d1f2c0d87 | fe20ecaec549 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
