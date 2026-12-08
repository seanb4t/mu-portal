---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-08T18:00:35+00:00
head: ea17e7160e31f87a582d086498978f77df47edb4
round: 1
next_id: 12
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
| Give `mu client` a minimum screen size. The size is 40 columns and 8 rows. | goal | The client needs a screen of 40 columns and 8 rows |
| Below it the client keeps running and draws only a notice of the size that it needs | goal | The client needs a screen of 40 columns and 8 rows |
| any open modal closes | goal | A resize below the minimum closes a modal |
| every key except quit does nothing until the screen is big enough again | goal | Below the minimum only quit acts |
| `mu client` gets a minimum screen size of 40 columns and 8 rows. A phone held upright shows about 49 columns. A phone held sideways with the keyboard open shows about 6 to 9 rows, so 8 rows keeps most of those screens. | what-changes | The client needs a screen of 40 columns and 8 rows |
| Below the minimum, the client keeps running. It draws only a notice of the size that it needs, and hides the terminal cursor. | what-changes | The client needs a screen of 40 columns and 8 rows |
| When the screen goes below the minimum, any open modal closes, and arrange mode and a drag of a border end with no save. The client shows a line that says what ended the edit. | what-changes | A resize below the minimum closes a modal; A new configuration ends an edit of the layout |
| Below the minimum, every key, paste and mouse event does nothing, except a key that runs the entry `quit`. A key sequence that waits for its next key ends. | what-changes | Below the minimum only quit acts |
| Below the minimum, the editor keeps its text, and world output keeps arriving. When the screen is big enough again, the client draws as before, with no modal open. | what-changes | A resize below the minimum closes a modal; The client needs a screen of 40 columns and 8 rows |
| Some scenarios use a screen under 40 by 8, and their outcome is no longer true. Each moves to a screen at or over the minimum that reaches the same outcome. If no such screen reaches it, the scenario keeps its name and states what the client does below the minimum. | what-changes | A resize with no room is refused; Keys and the mouse scroll the pane; The editor wraps a long line; The editor grows with its text; The terminal cursor is at the insertion point; The statusline shows two lists of segments; The completion menu sits on the editor; A whole name shows its argument and description |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | At 40 columns the solver raises the split of notices and log to its least width, 21 columns, so percent_range has a range and `>` sets log to 52% instead of refusing with `no room`. | specs/layout-editing/spec.md > Scenario: A larger block in a small split — "**THEN** the line of `log` still holds `50%`, and the last row contains `no room`" | Give the scenario a layout whose least width exceeds 40 columns, such as a third nested output, so the split of log is 20 columns or less; else apply the fallback of D5. |  | severity? should-fix 0.66 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | At 40 columns the drag of the divider between notices and log resizes within a split of 21 columns, so resize_border clamps to a good percent and the release saves; nothing is refused. | specs/layout-editing/spec.md > Scenario: A border that cannot move — "**THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`" | Use a layout whose split of the dragged border is 20 columns or less at 40 columns, or apply the fallback of D5; the guard of task 4.5 then has no case to stop on. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | Not covered promises that a 0x0 screen after the first frame takes only quit, but D1 makes too_small() false at (0, 0), so the gate opens there and no task enforces or tests the promise. | design.md > D1: The minimum is two constants of `mu-tui` — "Before the first frame, `Model::screen` is `(0, 0)`. `too_small()` is false then, so keys before the first frame act as " | Tell the first frame apart with a flag set by view (or an Option for Model::screen) rather than the (0, 0) sentinel, and add to task 1.1 a test in crates/mu-tui/tests/app.rs that draws 80x24, then 0x0, presses `h` and pastes, and asserts no effect and an unchanged editor. Or reword Not covered to say a 0x0 screen takes every key. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | The requirement ends a drag when the screen goes under the minimum, and D2 does it through take_edits(true), but no task tests the drag case: task 2.1 tests only arrange mode. | specs/layout-editing/spec.md > Requirement: A new configuration ends an edit of the layout — "when the focus moves to another world, and when the screen goes under 40 columns or under 8 rows" | Add to task 2.1 a test in crates/mu-tui/tests/arrange.rs, after the drag tests of "A focus move ends a drag": hold a moved drag at 80x24, draw 30x24, draw 80x24, release the mouse; assert no SaveLayout effect and a notices line with `the drag ended`. Verify with `cargo nextest run -p mu-tui --test arrange --locked`. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | The THEN of 'A screen one column too narrow' says the terminal cursor is hidden, but task 1.1 plans its test in app.rs on TestBackend, which exposes no cursor visibility, so that part goes unasserted. | specs/client-layout/spec.md > Scenario: A screen one column too narrow — "row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden" | Add to task 1.1 a pty test in crates/mu-cli/tests/client.rs started with PtyClient::start_sized((24, 39)) that waits for row 1 `need 40x8, have 39x24` and asserts screen.hide_cursor(), following cursor_at at client.rs:634. Verify with `cargo nextest run -p mu-cli --test client --locked`. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | 'A pane of one row' resizes the terminal after a dropped key, but task 4.1 plans it as a pty test, and PtyClient can only start at a size; the dropped PageUp draws no frame to wait on, so the test cannot order the key before the resize. | specs/terminal-client/spec.md > Scenario: A pane of one row — "the user presses PageUp, and then the terminal becomes 80 columns and 24 rows" | Prove the THEN in crates/mu-tui/tests/app.rs: draw at 80x3 on a TestBackend, press PageUp, resize the backend to 80x24 and draw, then assert the newest line is on the last row of the pane. Or plan a PtyClient::resize in crates/mu-cli/tests/support/process.rs with a sync point before it. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | 'A terminal of 3 rows' types at 80x3 and then resizes, but task 4.2 plans it as a pty test with no resize helper and no frame to wait on after the dropped keys, so the order of the keys and the resize is not controlled. | specs/input-editor/spec.md > Scenario: A terminal of 3 rows — "and then the terminal becomes 80 columns and 24 rows" | Prove the THEN in crates/mu-tui/tests/app.rs: draw at 80x3, type `one`, Ctrl+J, `two`, Ctrl+J, `three`, resize the TestBackend to 80x24 and draw, then assert the editor text is empty. Or plan a PtyClient::resize with a sync point. |  |  | unmet-requirement |
| R-8 | plan-approach | suggestion | in-change | D2 refuses a resize message in the update because the loop reads no resize event, but the loop reads every terminal event and hands it to the update, which drops it. | design.md > D2: `view` does the change of state at the first small frame — "Refused, because the loop in `crates/mu-tui/src/run.rs` reads no resize event" | Restate the reason in D2: the update gets `Event::WindowResized` today and drops it; the frame stays the one size that the client draws with. |  | scope? deviates-design 0.83; severity? should-fix 0.63 |  |
| R-9 | plan-edges | suggestion | in-change | I3 holds over every screen under 40x8, but its planned property test fixes the screen at 30x24, so the edges 39 columns and 7 rows of the gate are never drawn for input. | design.md > Invariants — "Test: a property test in `crates/mu-tui/tests/update.rs` over arbitrary keys, pastes and mouse events on a screen of 30x" | With proptest 1.12, draw the size from (1..40, 1..=200) and (40..=200, 1..8), and add a second property that at sizes at or over 40x8 a typed letter reaches the editor; follow focus_is_always_valid in crates/mu-tui/tests/app.rs. |  | severity? should-fix 0.80 |  |
| R-10 | plan-edges | suggestion | in-change | Below the minimum, a quit with lines waiting arms and writes its warning to a screen that draws only the notice, so a second Ctrl+C drops the lines with no visible warning; no scenario or Not covered entry names it. | specs/client-layout/spec.md > Requirement: Below the minimum only quit acts — "a key that runs the entry `quit` SHALL run it as on a larger screen." | List the case in Not covered of design.md, or add a scenario with a line waiting below the minimum and decide what the first Ctrl+C shows. |  | severity? should-fix 0.82 |  |
| R-11 | plan-edges | suggestion | in-change | A player keymap can bind quit to a key sequence; D3 passes only a single key that keymap maps to quit, and the spec ends every sequence, so such a player cannot quit below the minimum. Not covered does not list it. | specs/client-layout/spec.md > Requirement: Below the minimum only quit acts — "A key sequence that waits for its next key SHALL end with no entry run." | List a quit bound only to a sequence in Not covered of design.md, or let the gate follow a sequence whose steps lead to quit. |  | severity? should-fix 0.64 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | ea17e7160e31f87a582d086498978f77df47edb4 | 5b5fe40e0d185f4b923c2d56ce02cb73b1692b52ef503716cdc6ff7b51798015 | cdcb1330456e | changes-requested | 11 | 0 | 0 | 0 |  |

## Judge

judge: 22 questions, 0.001 USD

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

- plan-approach: D1 makes too_small() false at a screen of (0, 0) so keys before the first frame act. A terminal that reports 0x0 after the first frame then also gets all keys, while Not covered of design.md says it still takes only quit.
- plan-approach: D1 places MIN_COLUMNS, MIN_ROWS and too_small() beside the view, while Reuse of design.md and task 1.1 place them in crates/mu-tui/src/model.rs.
- plan-approach: Tasks 4.1 and 4.2 verify resize scenarios with mu-cli --test client, but PtyClient in crates/mu-cli/tests/support/process.rs has no resize method and its vt100 screen stays 80 by 24; the tasks do not name the harness change.
- plan-approach: At startup the loop handles the early messages, including keys typed during the probe, before the first frame, so on a small terminal those keys act (D1). No scenario covers it.
- plan-approach: Not verified in the ratatui source that a frame with no cursor position hides the cursor; D2 relies on it.
- plan-edges: I1: Below the minimum the screen holds only the notice on row 1 \| enforced at crates/mu-tui/src/view.rs (planned, task 1.1) \| boundary test app.rs at 39x24, 80x7, 1x1, with 40x8 from the scenario A screen at the minimum
- plan-edges: I2: Below the minimum no modal is open and arrange mode and a drag are off after the first small frame \| enforced at crates/mu-tui/src/view.rs shrink (task 2.1); modals open only at update.rs:805 and update.rs:1653, both behind the key gate \| boundary test The help closes and A small screen ends arrange mode; none for the drag (ped-2)
- plan-edges: I3: Below the minimum no input but a quit key returns an effect or changes the editor \| enforced at on_input_key, on_paste, on_mouse in crates/mu-tui/src/update.rs (task 3.1) \| boundary test property test at 30x24 only (ped-6)
- plan-edges: I4: too_small() is false before the first frame \| enforced at Model::too_small (task 1.1) \| boundary test the existing update.rs tests that draw no frame; 0x0 after the first frame untested (ped-1)
- plan-edges: I5: The shrink runs once, at the first frame under the minimum \| enforced at view.rs by comparing the last frame size (task 2.1) \| boundary test none for a second small frame; say_ended with Ended::Nothing says nothing, so a repeat is harmless
- plan-edges: I6: The shrink leaves the editor text unchanged \| enforced at view.rs (task 2.1) \| boundary test The help closes (editor holds draft)
- plan-edges: I7: A quit armed by a key stays armed across the shrink \| enforced at view.rs, which clears waiting and not quit_arm (D2) \| boundary test none planned
- plan-edges: I8: Lines from the worlds reach their panes below the minimum \| enforced at none (no gate on Msg::Client, D4) \| boundary test Output arrives on a small screen
- plan-edges: No enforcement script exists yet: every enforcement point is Rust code that the change will write, so no probe ran.
- plan-edges: World id of 50 characters for the narrow-screen scenario is valid: PART_MAX is 64 in crates/mu-config/src/world_id.rs:64.
- plan-fit: D1 says the constants sit beside the view, while Reuse says model.rs. Both name an existing mu-tui location, so this is not a fit defect.
- plan-fit: No existing minimum-size constant or too_small helper exists in crates, so the plan adds no second copy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A larger block in a small split"],"**THEN** the line of `log` still holds `50%`, and the last row contains `no room`"] |  |  |  |  | severity? should-fix 0.66 | At 40 columns the solver raises the split of notices and log to its least width, 21 columns, so percent_range has a range and `>` sets log to 52% instead of refusing with `no room`. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A border that cannot move"],"**THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`"] |  |  |  |  |  | At 40 columns the drag of the divider between notices and log resizes within a split of 21 columns, so resize_border clamps to a good percent and the release saves; nothing is refused. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The minimum is two constants of `mu-tui`"],"Before the first frame, `Model::screen` is `(0, 0)`. `too_small()` is false then, so keys before the first frame act as they do today."] |  |  |  |  |  | Not covered promises that a 0x0 screen after the first frame takes only quit, but D1 makes too_small() false at (0, 0), so the gate opens there and no task enforces or tests the promise. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A new configuration ends an edit of the layout"],"when the focus moves to another world, and when the screen goes under 40 columns or under 8 rows"] |  |  |  |  |  | The requirement ends a drag when the screen goes under the minimum, and D2 does it through take_edits(true), but no task tests the drag case: task 2.1 tests only arrange mode. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A screen one column too narrow"],"row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden"] |  |  |  |  |  | The THEN of 'A screen one column too narrow' says the terminal cursor is hidden, but task 1.1 plans its test in app.rs on TestBackend, which exposes no cursor visibility, so that part goes unasserted. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A pane of one row"],"the user presses PageUp, and then the terminal becomes 80 columns and 24 rows"] |  |  |  |  |  | 'A pane of one row' resizes the terminal after a dropped key, but task 4.1 plans it as a pty test, and PtyClient can only start at a size; the dropped PageUp draws no frame to wait on, so the test cannot order the key before the resize. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/input-editor/spec.md","Scenario: A terminal of 3 rows"],"and then the terminal becomes 80 columns and 24 rows"] |  |  |  |  |  | 'A terminal of 3 rows' types at 80x3 and then resizes, but task 4.2 plans it as a pty test with no resize helper and no frame to wait on after the dropped keys, so the order of the keys and the resize is not controlled. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: `view` does the change of state at the first small frame"],"Refused, because the loop in `crates/mu-tui/src/run.rs` reads no resize event"] |  |  |  |  | scope? deviates-design 0.83; severity? should-fix 0.63 | D2 refuses a resize message in the update because the loop reads no resize event, but the loop reads every terminal event and hands it to the update, which drops it. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: a property test in `crates/mu-tui/tests/update.rs` over arbitrary keys, pastes and mouse events on a screen of 30x24."] |  |  |  |  | severity? should-fix 0.80 | I3 holds over every screen under 40x8, but its planned property test fixes the screen at 30x24, so the edges 39 columns and 7 rows of the gate are never drawn for input. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-layout/spec.md","Requirement: Below the minimum only quit acts"],"a key that runs the entry `quit` SHALL run it as on a larger screen."] |  |  |  |  | severity? should-fix 0.82 | Below the minimum, a quit with lines waiting arms and writes its warning to a screen that draws only the notice, so a second Ctrl+C drops the lines with no visible warning; no scenario or Not covered entry names it. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-layout/spec.md","Requirement: Below the minimum only quit acts"],"A key sequence that waits for its next key SHALL end with no entry run."] |  |  |  |  | severity? should-fix 0.64 | A player keymap can bind quit to a key sequence; D3 passes only a single key that keymap maps to quit, and the spec ends every sequence, so such a player cannot quit below the minimum. Not covered does not list it. |
