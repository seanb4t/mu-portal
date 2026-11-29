---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-11-29T04:27:11+00:00
head: a48a4922a0f1abe119d2c656d2e1d424b33cdffc
round: 3
next_id: 81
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
| R-17 | verify | blocker | in-change | ver-1.8: Task 7.2 is not done: mise.toml has no task screenshots at head.; ver-2.1: Task 7.2 is not done: mise.toml has no task screenshots, and the pull request holds no screenshots.; ver-3.4: Task 7.2 is not done.; ver-4.2: Task 7.2 is not done: apply.json lists it with done false.; ver-6.6: Task 7.2 is not done: no screenshots task or script is in the diff, and its box is open. | tasks.md > 7. Acceptance — "- [ ] 7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)." | ver-1.8: Add the task screenshots and its script, run it on Rex and Ghostty, put the screenshots in the pull request, and tick 7.2.; ver-2.1: Add the task screenshots and its script, run it on Rex and Ghostty, put the four screenshots in the pull request, and tick 7.2.; ver-3.4: Finish task 7.2 and tick its box when its verification command exits 0.; ver-4.2: Do task 7.2: add the screenshots task and its script, run it on Rex and on Ghostty, and put the four screenshots in the pull request. Then tick the box.; ver-6.6: Add the screenshots task and script, run it on Rex and Ghostty, put the screenshots in the pull request, and tick 7.2. |  | severity? should-fix 0.67 | unmet-requirement |
| R-18 | verify | blocker | in-change | ver-1.9: Task 7.3 is not done: the suite review of the branch has not run.; ver-2.2: Task 7.3 is not done: the suite review of the branch and mise run check are not recorded.; ver-3.5: Task 7.3 is not done.; ver-4.3: Task 7.3 is not done: apply.json lists it with done false.; ver-6.7: Task 7.3 is not done: its box is open. | tasks.md > 7. Acceptance — "- [ ] 7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.9: Run /sb:suite-review after this review passes, fix or triage its findings, run mise run check, and tick 7.3.; ver-2.2: Run /sb:suite-review, fix or triage its blockers and major findings, run mise run check, and tick 7.3.; ver-3.5: Finish task 7.3 and tick its box when its verification command exits 0.; ver-4.3: Run /sb:suite-review on the branch after this review passes, fix or triage each blocker and major finding, run `mise run check`, and tick the box.; ver-6.7: Run /sb:suite-review after this review passes, triage its findings, run mise run check, and tick 7.3. |  |  | unmet-requirement |
| R-19 | verify | blocker | in-change | With no world in focus, statusline::cells looks for `notice` only in the left list (`model.segments.0`). A configuration with `right = ["notice"]` shows `no world` and no notice, although the requirement says that a notice on either side follows `no world`. The guide says the same as the requirement. No scenario tests a notice on the right side. | specs/client-statusline/spec.md > Requirement: No world in focus — "If a side lists `notice`, the segment `notice` SHALL follow `no world` after ` \| `." | In the branch with no world, check `model.segments.0.iter().chain(&model.segments.1)` for `Segment::Notice`, and fix the doc comment of `row`. Add a test in crates/mu-tui/tests/app.rs with `left = []` and `right = ["notice"]` and no world, which asserts that the row starts with `no world \| 💬 `. |  | severity? should-fix 0.72 | unmet-requirement |
| R-20 | verify | blocker | in-change | ver-5.1: Task 7.2 is not done: the task screenshots, its script, the capture of a window for Rex and Ghostty, and the screenshots in the pull request.; ver-7.10: Task 7.2 is not done: the screenshots task and the captures on Rex and Ghostty. | tasks.md > 7. Acceptance — "7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)." | ver-5.1: Do task 7.2: add the screenshots task and its script, record the capture for Rex and Ghostty in design.md, run it, put the images in the pull request and tick the box.; ver-7.10: Do task 7.2, run its verification command, and tick its box. |  | severity? should-fix 0.75 | unmet-requirement |
| R-21 | verify | blocker | in-change | ver-5.2: Task 7.3 is not done: the suite review of the branch and the run of mise run check.; ver-7.11: Task 7.3 is not done: the suite review of the branch and a passing mise run check. | tasks.md > 7. Acceptance — "7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-5.2: Run /sb:suite-review, fix or triage each blocker and major finding, run mise run check, and tick the box.; ver-7.11: Do task 7.3, run `mise run check`, and tick its box. |  |  | unmet-requirement |
| R-56 | verify | blocker | in-change | the requirement 'One registry names each entry' is PARTIAL: The code shows the lines of /help as info replies, but the only test of Help lists the entries accepts a row of any notice level, where the scenario names an info line (ver-2). | review > requirement — "One registry names each entry" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-57 | verify | blocker | in-change | the requirement 'Each front end runs an entry the same way' is PARTIAL: A key and a command give the same focus is covered. An editing entry is not a command is tested only through has_notice, which accepts any notice level, where the scenario names a warning line (ver-1). | review > requirement — "Each front end runs an entry the same way" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-58 | verify | blocker | in-change | the requirement 'A bad command keeps its text' is PARTIAL: The code makes each bad command a warning and keeps the text, and the four tests check the editor and the text. They accept a notice of any level, where each scenario names a warning line (ver-1). | review > requirement — "A bad command keeps its text" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-59 | verify | blocker | in-change | the requirement 'Connect and disconnect a world' is PARTIAL: Connect the world in focus, Disconnect a named world and A trailing space is no argument are covered. The three scenarios that name a warning line are tested with checks that accept any notice level (ver-1, ver-4, ver-5). | review > requirement — "Connect and disconnect a world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-60 | verify | blocker | in-change | the requirement 'Quit by command' is PARTIAL: Quit is covered. Quit twice while a text waits and Another command cancels the quit accept a notice of any level where they name a warning line, and A command with no world in focus accepts any level where it names an info line (ver-6, ver-7, ver-3). | review > requirement — "Quit by command" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-61 | verify | blocker | in-change | the requirement 'A line stays in the output where it arrived' is PARTIAL: The code gives each scenario its THEN, but the only tests of A line with no world goes to the notices accept a notice of any level, not the warning line that the scenario names (ver-6). | review > requirement — "A line stays in the output where it arrived" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-62 | verify | blocker | in-change | the requirement 'The client checks the layout that it gets' is PARTIAL: The code keeps the layout and adds an error notice, but the only test accepts a notice of any level where the scenario asks for an error line (ver-5). | review > requirement — "The client checks the layout that it gets" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-63 | verify | blocker | in-change | the requirement 'A stream with no output gets one notice' is PARTIAL: The Reset test passes with no notice after the Reset, because the strip from before it still holds chan-public (ver-3), and the tests of A channel with no output do not assert the warning level (ver-4). | review > requirement — "A stream with no output gets one notice" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-64 | verify | blocker | in-change | the requirement 'A layout always keeps main and the notices' is PARTIAL: Hide the main output and Hide a second output of the notices hold with strong tests, but the only test of Hide the only output of the notices accepts a notice of any level (ver-7). | review > requirement — "A layout always keeps main and the notices" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-65 | verify | blocker | in-change | the requirement 'An output can show the streams of all worlds' is PARTIAL: The layout checks and the page from another world hold, but the only test of A place command with the scope accepts any notice leader after the owner, where the scenario names the warning leader (ver-8). | review > requirement — "An output can show the streams of all worlds" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-66 | verify | blocker | in-change | the requirement 'A line in an output of all worlds names its owner' is PARTIAL: Two worlds in one pane holds, but the tests of A notice in an output of all worlds accept any notice leader after client:, where the scenario names the warning leader (ver-9). | review > requirement — "A line in an output of all worlds names its owner" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-67 | verify | blocker | in-change | the requirement 'Each kind of line has a leader and a style' is PARTIAL: The code gives each line its leader and one span of the part style, and the system line test holds. The only tests of the warning style read the strip row, which draws with its own style, so the style of the warning line itself is not asserted (ver-2). | review > requirement — "Each kind of line has a leader and a style" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-68 | verify | blocker | in-change | the requirement 'An info notice shows in the statusline' is PARTIAL: The code shows the notice with its leader in the style of notice-info for 5 seconds, and the 4999/5000 test holds. The scenario A rewritten plan names the colour 97/175/239 and an info line in main; its test asserts neither firmly (ver-1). | review > requirement — "An info notice shows in the statusline" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-69 | verify | blocker | in-change | the requirement 'The strip goes after its time or a dismiss' is PARTIAL: The times, the error that stays, Esc and Esc with no strip hold in code and tests. The scenario Esc dismisses the strip names the error line in the outputs, and its test reads the kept texts instead (ver-3). | review > requirement — "The strip goes after its time or a dismiss" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-70 | verify | blocker | in-change | the requirement 'The place command puts a block on the screen' is PARTIAL: The only test of A bad sentence does not assert a warning line on the screen (ver-1). Move the tabs does not assert the rules around the tabs. | review > requirement — "The place command puts a block on the screen" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-71 | verify | blocker | in-change | the requirement 'The pane commands hide and resize a block' is PARTIAL: The tests of The editor stays and A size of the first block do not assert the warning level (ver-1). | review > requirement — "The pane commands hide and resize a block" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-72 | verify | blocker | in-change | the requirement 'The plan commands list and edit the lines' is PARTIAL: The test of Delete a line that others need does not assert the warning level (ver-1). | review > requirement — "The plan commands list and edit the lines" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-73 | verify | blocker | in-change | the requirement 'A failed save puts the layout of the server back' is PARTIAL: The test of The server refuses never asserts that the refusal is a warning line; the bad-layer warning at attach meets its is_notice check (ver-2). | review > requirement — "A failed save puts the layout of the server back" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-74 | verify | blocker | in-change | the requirement 'The layout commands choose and name a layout' is PARTIAL: The test of A save over a built-in name accepts a notice of any level (ver-3). | review > requirement — "The layout commands choose and name a layout" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-75 | verify | blocker | in-change | the requirement 'The layout here command sets the layout of one world' is PARTIAL: The tests of No world in focus and A use behind an entry do not assert a warning line (ver-4, ver-5). | review > requirement — "The layout here command sets the layout of one world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-76 | verify | blocker | in-change | the requirement 'Enter sends the input to the world in focus' is PARTIAL: The code gives the warning level, but the only tests of Enter with no world and A line break that the world refuses accept any notice leader, so they pass with the wrong level (ver-1, ver-2). | review > requirement — "Enter sends the input to the world in focus" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-77 | verify | blocker | in-change | the requirement 'Ctrl+C quits the client only' is PARTIAL: The only test of Quit while lines wait checks has_notice, which takes any level where the scenario names a warning line (ver-3). The other three scenarios hold and are tested. | review > requirement — "Ctrl+C quits the client only" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-78 | verify | blocker | in-change | the requirement 'A refused text stops the sends after it' is PARTIAL: The code gives the levels the scenarios name, but the only tests of A line that the server refuses, The stream ends while lines wait and A refusal during a walk of the history accept any notice leader (ver-4, ver-5, ver-6). | review > requirement — "A refused text stops the sends after it" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-79 | verify | blocker | in-change | the requirement 'Alt+R joins the lines in place' is PARTIAL: The code gives the warning level, but the only tests of A world with no line break, No world in focus and A line break that the client does not know accept any notice leader (ver-7, ver-8, ver-9). | review > requirement — "Alt+R joins the lines in place" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-80 | verify | blocker | in-change | the requirement 'The top row shows the first list' is PARTIAL: The code gives each THEN. But the only tests of three scenarios (A send, An event, A focus key before the first list) accept a notice of any level, where each scenario asks for a warning line (ver-1, ver-2, ver-3). | review > requirement — "The top row shows the first list" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | The helper has_notice, which bad_command uses, accepts a row with the leader of any level. So an_unknown_command, a_missing_world, an_unknown_world, an_argument_to_an_entry_that_takes_none, an_editing_entry_is_not_a_command and connect_with_no_world_in_focus pass if the bad command shows as an info or an error line, where each scenario names a warning line. | crates/mu-tui/tests/app.rs:967 — ".any(\|row\| support::is_notice(row) && row.contains(text))" | Make bad_command check for a row that starts with support::WARNING and contains the text, or with support::warning(text) in it, in place of is_notice. |  |  | false-test |
| R-23 | verify | should-fix | in-change | help_lists_the_entries accepts a notice row of any level, where the scenario names an info line. The lines of /help could be warnings and the test still passes, and no other test pins /help as info. | crates/mu-tui/tests/app.rs:1662 — ".any(\|row\| support::is_notice(row) && row.contains(name))" | Check that the row starts with support::INFO. |  |  | false-test |
| R-24 | verify | should-fix | in-change | a_command_with_no_world_in_focus accepts a notice row of any level, where the scenario names an info line. | crates/mu-tui/tests/app.rs:1636 — ".any(\|row\| support::is_notice(row) && row.contains("connect"))" | Check that the row starts with support::INFO. |  |  | false-test |
| R-25 | verify | should-fix | in-change | disconnect_an_unknown_world accepts a notice row of any level, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:861 — ".any(\|row\| support::is_notice(row) && row.contains("gamma/gil"))" | Check that the row starts with support::WARNING. |  |  | false-test |
| R-26 | verify | should-fix | in-change | a_key_bound_to_connect_with_no_world_in_focus accepts a notice row of any level, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:1416 — ".any(\|row\| support::is_notice(row) && row.contains("no world"))" | Check that the row starts with support::WARNING. |  |  | false-test |
| R-27 | verify | should-fix | in-change | quit_twice_while_a_text_waits accepts a notice row of any level for the first quit, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:909 — ".any(\|row\| support::is_notice(row) && row.contains("1 line not sent yet"))" | Check that the row starts with support::WARNING. |  |  | false-test |
| R-28 | verify | should-fix | in-change | last_hint_holds, which another_command_cancels_the_quit uses for the hint after the last Enter, takes the last notice row of any level, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:921 — ".find(\|row\| support::is_notice(row))" | Give last_hint_holds the leader to look for, and pass support::WARNING. |  |  | false-test |
| R-29 | verify | should-fix | in-change | The Reset test of a stream with no output passes with the behaviour broken: a Reset keeps the strip, so the old strip over main holds chan-public even if no notice comes back. | crates/mu-tui/tests/update.rs:2015 — "count(&rows, \|row\| row.contains("chan-public"))," | Call support::dismiss(&mut model) after the first send_line and before the Reset in the_hint_of_a_stream_with_no_output_comes_back_after_a_reset, and assert the warning leader. |  |  | false-test |
| R-30 | verify | should-fix | in-change | The scenario A channel with no output asks for one warning line, but both tests count a notice of any level, so an info or error notice passes. | crates/mu-cli/tests/client.rs:3098 — "notice_rows(&rows)," | Count rows that start with support::WARNING and contain chan-public and alpha/aria. |  |  | false-test |
| R-31 | verify | should-fix | in-change | The scenario A layout with no editor from the server asks for an error line, but the test accepts a notice of any level. | crates/mu-tui/tests/app.rs:2664 — ".any(\|row\| support::is_notice(row) && row.contains("layout"))," | Assert a row that starts with support::ERROR and contains layout. |  |  | false-test |
| R-32 | verify | should-fix | in-change | The scenario A line with no world goes to the notices asks for a warning line in notices, but both tests accept a notice of any level. | crates/mu-cli/tests/client.rs:2918 — ".wait_rows("the notice", \|rows\| notice_rows(&sides(rows).1) > 0)" | Check that a row of the notices pane starts with support::WARNING. |  |  | false-test |
| R-33 | verify | should-fix | in-change | The scenario Hide the only output of the notices asks for a warning line that contains notices, but the test takes the last notice of any level. | crates/mu-cli/tests/client.rs:3140 — ".rposition(\|row\| support::is_notice(row.trim_start()))" | Find the last row that starts with support::WARNING, and check that it contains notices. |  |  | false-test |
| R-34 | verify | should-fix | in-change | The scenario A place command with the scope asks for a line that starts with alpha/aria and the warning leader, but the test accepts any notice leader after the owner. | crates/mu-cli/tests/client.rs:3208 — ".is_some_and(support::is_notice)" | Check that the row starts with alpha/aria: and support::WARNING, and that the same row contains nowhere/nobody. |  |  | false-test |
| R-35 | verify | should-fix | in-change | The scenario A notice in an output of all worlds asks for a line that starts with client and the warning leader, but both tests accept any notice leader. | crates/mu-cli/tests/client.rs:3261 — ".is_some_and(support::is_notice)" | Check for a row that starts with client: followed by support::WARNING. |  |  | false-test |
| R-36 | verify | should-fix | in-change | a_rewritten_plan does not assert the colour 97/175/239 that the scenario names. Its search for the info line of main also matches the statusline row 23, so when main lacks the line the colour check compares a cell with itself. | crates/mu-tui/tests/app.rs:3749 — ".position(\|row\| row.starts_with(support::INFO) && row.contains("plan"))" | Search for the info line only in the rows of the pane of main (support::rect_of), and assert that each cell of the notice in row 23 has Color::Rgb(97, 175, 239) with truecolor caps. |  |  | false-test |
| R-37 | verify | should-fix | in-change | Both tests of the style of a warning line match the strip first: the strip covers the top row of main and draws with model.part, not with the spans of the line. A notice line with no style still passes. | crates/mu-tui/tests/update.rs:2101 — "let (row, styles) = line_starting(&mut model, support::WARNING).expect("a warning line");" | Dismiss the strip (support::dismiss) or read a row below the top row of main before the check, so the test reads the warning line of the notices output, and assert its colour 229/192/123 on each cell. |  |  | false-test |
| R-38 | verify | should-fix | in-change | esc_dismisses_the_strip checks the error line through Model::notices, the list of kept texts, not the outputs. A dismiss that also cleared the line from the panes would pass. | crates/mu-tui/tests/app.rs:3919 — "assert!(app.notices().iter().any(\|text\| text.contains("boom")));" | Assert that the rows of the pane of main hold the error line (support::error of the text with boom) after Esc. |  |  | false-test |
| R-39 | verify | should-fix | in-change | The helper notice_with reads only the text of the kept notices, not their level or the screen. The scenarios A bad sentence, The editor stays, A size of the first block and Delete a line that others need name a warning line. Their tests pass if the notice is info or error, or has no leader. | crates/mu-tui/tests/app.rs:3033 — ".any(\|line\| texts.iter().all(\|text\| line.contains(text)))" | Make notice_with take the leader of the level and check the rows of the screen (support::WARNING), or expose the level of each kept notice and assert Level::Warning in these four tests. |  |  | false-test |
| R-40 | verify | should-fix | in-change | the_server_refuses checks that any row is a notice of any level. The warning of the bad layer at attach already satisfies it and already names clients/devices/laptop.toml, so the level of the refusal notice is never asserted. | crates/mu-cli/tests/client.rs:2303 — "rows.iter().any(\|row\| support::is_notice(row))" | Assert a row that starts with support::WARNING followed by the server did not take the change of the layout. |  |  | false-test |
| R-41 | verify | should-fix | in-change | a_save_over_a_built_in_name accepts a notice of any level that contains default, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:2476 — ".any(\|row\| support::is_notice(row) && row.contains("default"))" | Check that the row starts with support::WARNING and contains default. |  |  | false-test |
| R-42 | verify | should-fix | in-change | no_world_in_focus_for_layout_here accepts a notice of any level, where the scenario names a warning line. | crates/mu-cli/tests/client.rs:2540 — ".any(\|row\| support::is_notice(row) && row.contains("no world has the focus"))" | Check that the row starts with support::WARNING. |  |  | false-test |
| R-43 | verify | should-fix | in-change | a_use_behind_an_entry checks only that a row contains /layout here. It checks no leader, so the notice can be info, error or bare text and the test still passes, though the scenario names a warning line. | crates/mu-cli/tests/client.rs:2577 — "rows.iter().any(\|row\| row.contains("/layout here"))" | Check for a row that starts with support::WARNING and contains /layout here. |  |  | false-test |
| R-44 | verify | should-fix | in-change | The scenario Enter with no world asks for a warning line, but enter_with_no_world accepts a row with any notice leader (info, warning or error), so a wrong level passes. | specs/terminal-client/spec.md > Scenario: Enter with no world — "**THEN** the screen shows a warning line that contains `no world`" | Assert that the row starts with support::WARNING and contains `no world`. |  |  | false-test |
| R-45 | verify | should-fix | in-change | The scenario A line break that the world refuses asks for a warning line, but its only test accepts any notice leader. | specs/terminal-client/spec.md > Scenario: A line break that the world refuses — "**THEN** the screen shows a warning line that contains `line break`" | Match a row that starts with support::WARNING and contains `line break`. |  |  | false-test |
| R-46 | verify | should-fix | in-change | The scenario Quit while lines wait asks for a warning line, but quit_with_waiting_sends_asks_again checks has_notice, which takes any notice leader. | specs/terminal-client/spec.md > Scenario: Quit while lines wait — "the screen shows a warning line that contains `3 lines not sent yet`" | Assert that a row starts with support::WARNING and contains `3 lines not sent yet`, for example by a has_warning helper. |  |  | false-test |
| R-47 | verify | should-fix | in-change | The scenario A line that the server refuses asks for a warning line, but a_line_that_the_server_refuses checks has_notice, which takes any level. | specs/terminal-client/spec.md > Scenario: A line that the server refuses — "**AND** the screen shows a warning line" | Assert that the line starts with support::WARNING. |  |  | false-test |
| R-48 | verify | should-fix | in-change | The scenario The stream ends while lines wait asks for an error line, but the_stream_ends_while_lines_wait checks has_notice, so a warning or info line passes. The error level is only asserted on the Reset path in update.rs. | specs/terminal-client/spec.md > Scenario: The stream ends while lines wait — "**AND** the screen shows an error line that contains `2 lines that waited`" | Assert that a row starts with support::ERROR and contains `2 lines that waited`. |  |  | false-test |
| R-49 | verify | should-fix | in-change | The scenario A refusal during a walk of the history asks for a warning line, but its test checks has_notice, which takes any level. | specs/terminal-client/spec.md > Scenario: A refusal during a walk of the history — "**AND** the screen shows a warning line that contains `(1 in history)`" | Assert that a row starts with support::WARNING and contains `(1 in history)`. |  |  | false-test |
| R-50 | verify | should-fix | in-change | The scenario A world with no line break asks for a warning line, but join_with_no_line_break accepts any notice leader. | specs/terminal-client/spec.md > Scenario: A world with no line break — "**AND** the screen shows a warning line that contains `line break`" | Match a row that starts with support::WARNING and contains `line break`. |  |  | false-test |
| R-51 | verify | should-fix | in-change | The scenario No world in focus of Alt+R asks for a warning line, but alt_r_with_no_world_names_the_line_break checks has_notice, which takes any level. | specs/terminal-client/spec.md > Scenario: No world in focus — "**AND** the screen shows a warning line that contains `line break`" | Assert that a row starts with support::WARNING and contains `line break`. |  |  | false-test |
| R-52 | verify | should-fix | in-change | The scenario A line break that the client does not know asks for a warning line, but unknown_line_break_asks_the_server checks has_notice, which takes any level. | specs/terminal-client/spec.md > Scenario: A line break that the client does not know — "**AND** the screen shows a warning line that contains `does not know the line break`" | Assert that a row starts with support::WARNING and contains `does not know the line break`. |  |  | false-test |
| R-53 | verify | should-fix | in-change | a_send_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the send hint became an info or an error notice, the test would still pass. No other test checks the level of this hint. | crates/mu-tui/tests/app.rs:2233 — "assert!(has_notice(&mut app, "no world"), "{:?}", rows(&mut app));" | Assert a row that starts with support::WARNING and contains `no world`, for example with a has_warning helper next to has_notice. |  |  | false-test |
| R-54 | verify | should-fix | in-change | an_event_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. | crates/mu-tui/tests/app.rs:2268 — "assert!(has_notice(&mut app, "no world"), "{:?}", rows(&mut app));" | Assert a row that starts with support::WARNING and contains `no world`. |  |  | false-test |
| R-55 | verify | should-fix | in-change | a_focus_key_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. | crates/mu-tui/tests/app.rs:2278 — "assert!(has_notice(&mut app, "no world"), "{:?}", rows(&mut app));" | Assert a row that starts with support::WARNING and contains `no world`. |  |  | false-test |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-18 | blocker | accepted | Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  |
| R-21 | blocker | accepted | Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0b82e9b604ccd7e289cb08c892d0c8832790bf04 | ea1c501c2840f2b883e0e7e1337856de1c5b29e50cce27aff41df4621a219f18 | 3fc027c3a59d | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | f2d375548faaeb67b43d40cb750a505892a50d73 | 7a027a5b13e397267227df69c21555f54d2d7804c30cb832ef0e1ed019f112a9 | e0ed301c991e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | a48a4922a0f1abe119d2c656d2e1d424b33cdffc | be477e85542d747e8356817b679fa414030fbf4368e2825c091b8d77f1b6be4a | e0ed301c991e | changes-requested | 64 | 0 | 0 | 16 |  |

## Judge

judge: 60 questions, 0.002 USD, stopped: cap of 60 questions

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One registry names each entry | PARTIAL | crates/mu-tui/src/update.rs:1113 — "model.reply(&format!("{}{arg}: {}", entry.name, entry.description));"; crates/mu-tui/tests/app.rs:1662 — ".any(\|row\| support::is_notice(row) && row.contains(name))"; crates/mu-tui/tests/update.rs:1217 — "["main", "editor", "scratch"]" | The code shows the lines of /help as info replies, but the only test of Help lists the entries accepts a row of any notice level, where the scenario names an info line (ver-2). | 3 |
| Each front end runs an entry the same way | PARTIAL | crates/mu-tui/src/update.rs:854 — ""/{name} is not a command, because it edits the text""; crates/mu-tui/src/update.rs:817 — "model.hint(Level::Warning, &reason);"; crates/mu-cli/tests/client.rs:873 — ".wait_top("the focus on beta/bryn", \|top\| top.contains("[beta/bryn]"))"; crates/mu-tui/tests/app.rs:1614 — "bad_command(&mut app, "/undo", "not a command")," | A key and a command give the same focus is covered. An editing entry is not a command is tested only through has_notice, which accepts any notice level, where the scenario names a warning line (ver-1). | 3 |
| A bad command keeps its text | PARTIAL | crates/mu-tui/src/update.rs:817 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/src/update.rs:875 — "(None, Some(_)) => Err(format!("{shown} takes no argument")),"; crates/mu-tui/tests/app.rs:1571 — "(app.input(), has_notice(app, text))" | The code makes each bad command a warning and keeps the text, and the four tests check the editor and the text. They accept a notice of any level, where each scenario names a warning line (ver-1). | 3 |
| Connect and disconnect a world | PARTIAL | crates/mu-tui/src/update.rs:1093 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/src/update.rs:416 — "model.hint(Level::Warning, &format!("{world}: {reason}"));"; crates/mu-cli/tests/client.rs:850 — "(false, true)"; crates/mu-cli/tests/client.rs:861 — ".any(\|row\| support::is_notice(row) && row.contains("gamma/gil"))" | Connect the world in focus, Disconnect a named world and A trailing space is no argument are covered. The three scenarios that name a warning line are tested with checks that accept any notice level (ver-1, ver-4, ver-5). | 3 |
| Quit by command | PARTIAL | crates/mu-tui/src/update.rs:931 — "model.hint(Level::Warning, &text);"; crates/mu-cli/tests/client.rs:883 — "assert!(status.success(), "{status:?}");"; crates/mu-cli/tests/client.rs:909 — ".any(\|row\| support::is_notice(row) && row.contains("1 line not sent yet"))" | Quit is covered. Quit twice while a text waits and Another command cancels the quit accept a notice of any level where they name a warning line, and A command with no world in focus accepts any level where it names an info line (ver-6, ver-7, ver-3). | 3 |
| An output shows the lines of its id | MET | crates/mu-tui/src/model.rs:1158 — "let (keys, _) = self.route(owner.world(), &notices_stream());"; crates/mu-cli/tests/client.rs:2806 — "(true, 0, 1),"; crates/mu-cli/tests/client.rs:2739 — "let notice = "🔶noworldisnamednowhere/nobody";" |  | 3 |
| One output is the main output | MET | crates/mu-config/src/layout/mod.rs:253 — ""a layout holds an `output` with the id `main`","; crates/mu-cli/tests/client.rs:2851 — "(true, 1),"; crates/mu-cli/tests/layout.rs:344 — "bad_layout(&["editor", "output as side above editor"], &[FILE, "main"]).await;" |  | 3 |
| A line stays in the output where it arrived | PARTIAL | crates/mu-tui/src/update.rs:1437 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/src/update.rs:1121 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/tests/app.rs:3451 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/update.rs:1688 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");" | The code gives each scenario its THEN, but the only tests of A line with no world goes to the notices accept a notice of any level, not the warning line that the scenario names (ver-6). | 3 |
| The built-in layouts | MET | crates/mu-config/src/layout/builtin.rs:34 — ""statusline below editor","; crates/mu-cli/tests/client.rs:1911 — "assert_eq!(rules, [1, 20, 22], "{}", client.contents());"; crates/mu-cli/tests/client.rs:1846 — "assert_eq!(column_of(&client, 3, "│"), Some(56));"; crates/mu-cli/tests/layout.rs:66 — "assert_eq!(names, ["default (built-in)"], "{text}");"; crates/mu-cli/tests/client.rs:2979 — "(0, 1)," |  | 3 |
| The client checks the layout that it gets | PARTIAL | crates/mu-tui/src/config.rs:176 — "match Layout::parse(&reply.layout) {"; crates/mu-tui/src/config.rs:182 — "Level::Error,"; crates/mu-tui/tests/app.rs:2664 — ".any(\|row\| support::is_notice(row) && row.contains("layout"))," | The code keeps the layout and adds an error notice, but the only test accepts a notice of any level where the scenario asks for an error line (ver-5). | 3 |
| A stream with no output gets one notice | PARTIAL | crates/mu-tui/src/update.rs:1403 — "Level::Warning,"; crates/mu-tui/src/update.rs:1286 — "model.no_output.clear();"; crates/mu-tui/tests/update.rs:2033 — "(0, 1),"; crates/mu-tui/tests/update.rs:2015 — "count(&rows, \|row\| row.contains("chan-public"))," | The Reset test passes with no notice after the Reset, because the strip from before it still holds chan-public (ver-3), and the tests of A channel with no output do not assert the warning level (ver-4). | 3 |
| A layout always keeps main and the notices | PARTIAL | crates/mu-tui/src/layouts.rs:100 — "self.notice(Level::Warning, &error.to_string());"; crates/mu-tui/tests/app.rs:3813 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-cli/tests/client.rs:3140 — ".rposition(\|row\| support::is_notice(row.trim_start()))" | Hide the main output and Hide a second output of the notices hold with strong tests, but the only test of Hide the only output of the notices accepts a notice of any level (ver-7). | 3 |
| An output can show the streams of all worlds | PARTIAL | crates/mu-tui/src/model.rs:967 — "let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);"; crates/mu-cli/tests/client.rs:3184 — ".any(\|row\| row.trim() == "beta/bryn: You say, \\"[Public] hi\\"")"; crates/mu-cli/tests/client.rs:3208 — ".is_some_and(support::is_notice)" | The layout checks and the page from another world hold, but the only test of A place command with the scope accepts any notice leader after the owner, where the scenario names the warning leader (ver-8). | 3 |
| A line in an output of all worlds names its owner | PARTIAL | crates/mu-tui/src/model.rs:1186 — "let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];"; crates/mu-cli/tests/client.rs:3229 — ""alpha/aria: You say, \\"[Public] one\\"","; crates/mu-cli/tests/client.rs:3261 — ".is_some_and(support::is_notice)" | Two worlds in one pane holds, but the tests of A notice in an output of all worlds accept any notice leader after client:, where the scenario names the warning leader (ver-9). | 3 |
| A notice has a level | MET | crates/mu-tui/src/config.rs:105 — "self.notice(Level::Warning, &notice.text);"; crates/mu-tui/tests/update.rs:2224 — "assert!(shows(" |  | 3 |
| The level follows the cause | MET | crates/mu-tui/src/update.rs:817 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/src/update.rs:385 — "Level::Error,"; crates/mu-tui/tests/update.rs:2116 — "assert!(shows(&mut model, support::WARNING, "unknown command"));"; crates/mu-tui/tests/update.rs:2214 — "assert!(shows(&mut model, support::ERROR, "boom"));" |  | 3 |
| Each kind of line has a leader and a style | PARTIAL | crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/src/update.rs:1371 — "vec![model.line_of(Kind::System, &event.text)]"; crates/mu-tui/tests/update.rs:2132 — "assert!(line_starting(&mut model, &support::system("connect aria ****")).is_some());"; crates/mu-tui/tests/update.rs:2101 — "let (row, styles) = line_starting(&mut model, support::WARNING).expect("a warning line");" | The code gives each line its leader and one span of the part style, and the system line test holds. The only tests of the warning style read the strip row, which draws with its own style, so the style of the warning line itself is not asserted (ver-2). | 3 |
| An empty leader shows the text alone | MET | crates/mu-tui/src/text.rs:127 — "let text = match leader.filter(\|leader\| !leader.is_empty()) {"; crates/mu-tui/tests/update.rs:2150 — "assert!(line_starting(&mut model, "unknown command").is_some());" |  | 3 |
| No line has the mark of a notice | MET | crates/mu-tui/src/text.rs:122 — "pub(crate) fn of_kind("; crates/mu-tui/tests/app.rs:3708 — "holds("alpha/aria: 🔶 unknown command")"; crates/mu-tui/tests/app.rs:3711 — "&& !holds("-- ")," |  | 3 |
| A reply shows only in the notices output | MET | crates/mu-tui/src/model.rs:1140 — "self.add_line(&owner, Kind::Info, text);"; crates/mu-tui/src/update.rs:592 — "model.reply(&format!("layouts: {}", names.join(", ")));"; crates/mu-tui/tests/update.rs:2241 — "assert!(shows(&mut model, support::INFO, "layouts: default"));"; crates/mu-tui/tests/update.rs:2246 — "statusline.starts_with("alpha/aria") && !statusline.contains("layouts:")," |  | 3 |
| An info notice shows in the statusline | PARTIAL | crates/mu-tui/src/model.rs:694 — "Level::Info => (&mut self.status_notice, Some(STATUS_NOTICE_MS)),"; crates/mu-tui/src/view.rs:379 — "Span::styled(text[range.clone()].to_owned(), model.part(Part::NoticeInfo)),"; crates/mu-tui/tests/app.rs:3771 — "(before.contains("plan"), bottom_row(&mut app)),"; crates/mu-tui/tests/app.rs:3758 — "&& notice_fg == buffer[(0, main_row)].fg," | The code shows the notice with its leader in the style of notice-info for 5 seconds, and the 4999/5000 test holds. The scenario A rewritten plan names the colour 97/175/239 and an info line in main; its test asserts neither firmly (ver-1). | 3 |
| A warning or an error shows in the strip | MET | crates/mu-tui/src/view.rs:164 — "let style = model.part(kind.part()).add_modifier(Modifier::REVERSED);"; crates/mu-tui/src/model.rs:695 — "Level::Warning => (&mut self.strip, Some(STRIP_WARNING_MS)),"; crates/mu-tui/tests/app.rs:3813 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-tui/tests/app.rs:3834 — "row.contains("unknown command") && !row.contains("main")," |  | 3 |
| The strip goes after its time or a dismiss | PARTIAL | crates/mu-tui/src/model.rs:696 — "Level::Error => (&mut self.strip, None),"; crates/mu-tui/src/keymap.rs:218 — "keymap.bind(Chord::plain(KeyCode::Escape), EntryId::of("notice-dismiss"));"; crates/mu-tui/tests/app.rs:3850 — "(true, false, false, "Welcome, aria.".to_owned())"; crates/mu-tui/tests/app.rs:3919 — "assert!(app.notices().iter().any(\|text\| text.contains("boom")));" | The times, the error that stays, Esc and Esc with no strip hold in code and tests. The scenario Esc dismisses the strip names the error line in the outputs, and its test reads the kept texts instead (ver-3). | 3 |
| The strip and the statusline notice do not come back | MET | crates/mu-tui/src/model.rs:883 — "let (line, spans) = self.line_of(notice.level.kind(), &notice.text);"; crates/mu-tui/src/update.rs:1508 — "Level::Error,"; crates/mu-tui/tests/update.rs:2265 — "(1, false),"; crates/mu-tui/tests/update.rs:2280 — "&& top.contains("2 lines that waited")," |  | 3 |
| The segments of the statusline | MET | crates/mu-config/src/label.rs:182 — "pub const LEFT_DEFAULT: [Self; 3] = [Self::World, Self::State, Self::Notice];"; crates/mu-tui/src/statusline.rs:43 — "Segment::Typed => Some(model.input().chars().count().to_string()),"; crates/mu-tui/tests/app.rs:2889 — "assert_eq!(bottom_row(&mut app), "5");"; crates/mu-cli/tests/client.rs:2023 — "row.starts_with("alpha/aria \| disconnected")"; crates/mu-cli/tests/client.rs:2037 — "row.split_whitespace().last().is_some_and(is_a_young_time)"; crates/mu-cli/tests/client.rs:2050 — "is_a_young_time(row.trim())"; crates/mu-tui/tests/app.rs:2914 — "assert_eq!(bottom_row(&mut app), "alpha/aria");" |  | 3 |
| No world in focus | MET | crates/mu-tui/src/statusline.rs:87 — "let mut text = NO_WORLD.to_owned();"; crates/mu-tui/src/statusline.rs:89 — "text.push_str(BETWEEN);"; crates/mu-tui/tests/app.rs:2921 — "assert_eq!(bottom_row(&mut app), "no world");"; crates/mu-tui/tests/app.rs:3782 — "row.starts_with(&format!("no world \| {}", support::INFO))," |  | 3 |
| The segment notice | MET | crates/mu-tui/src/statusline.rs:32 — "if segment == Segment::Notice {"; crates/mu-tui/src/model.rs:694 — "Level::Info => (&mut self.status_notice, Some(STATUS_NOTICE_MS)),"; crates/mu-config/src/layer.rs:133 — "left: Some(names(&Segment::LEFT_DEFAULT)),"; crates/mu-cli/tests/config_store.rs:1209 — "let line = "statusline.left = [\\"world\\", \\"state\\", \\"notice\\"] # default";" |  | 3 |
| Each part of the chrome has a style | MET | crates/mu-config/src/theme.rs:48 — "pub const ALL: [Self; 13] = ["; crates/mu-tui/src/model.rs:1058 — "pub(crate) fn part(&self, part: Part) -> ratatui::style::Style {"; crates/mu-cli/tests/client.rs:3336 — "wait_cells(&client, "[alpha/aria]", \|look\| {"; crates/mu-cli/tests/client.rs:3359 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:3380 — "wait_cells(&client, "[main]", \|look\| look.fg == ACCENT && look.bold).await;"; crates/mu-cli/tests/client.rs:3427 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" |  | 3 |
| The theme table sets each field of a style | MET | crates/mu-config/src/theme.rs:313 — ""leader" => self.leader = Some(leader(part, value)?),"; crates/mu-config/src/theme.rs:347 — "let leader = self"; crates/mu-cli/tests/config_store.rs:1381 — ""theme.tab-focus.fg = \\"green\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1382 — ""theme.tab-focus.bold = false # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:3463 — "look.fg == vt100::Color::Idx(2) && look.bold && look.underline" |  | 3 |
| The built-in styles of the notice parts | MET | crates/mu-config/src/theme.rs:392 — "(Part::NoticeError, led("#e06c75", true, "⛔")),"; crates/mu-config/src/theme.rs:393 — "(Part::System, led("#7f848e", false, "🔌")),"; crates/mu-config/tests/theme.rs:118 — "(Part::NoticeError, led(rgb(0xe0, 0x6c, 0x75), true, "⛔")),"; crates/mu-cli/tests/config_store.rs:1424 — ""theme.notice-error.leader = \\"⛔\\" # default","; crates/mu-cli/tests/config_store.rs:1426 — ""theme.system.fg = \\"#7f848e\\" # default"," |  | 3 |
| The leader of a part | MET | crates/mu-config/src/theme.rs:521 — "if !part.has_leader() {"; crates/mu-config/src/theme.rs:537 — "if !crate::filter::STORE.keeps(text) {"; crates/mu-config/src/theme.rs:540 — "if text.graphemes(true).count() > LEADER_GRAPHEMES {"; crates/mu-tui/src/model.rs:1064 — "let leader = self.theme.style(kind.part()).leader.as_deref();"; crates/mu-cli/tests/client.rs:3714 — ".any(\|row\| row.starts_with("!! ") && row.contains("unknown command"))"; crates/mu-cli/tests/config_store.rs:1434 — "bad_theme("[theme.tab]\\nleader = \\"x\\"\\n", "theme.tab.leader").await;"; crates/mu-cli/tests/config_store.rs:1463 — "let line = "theme.system.leader = \\"🇺🇸🇺🇸🇺🇸🇺🇸\\" # clients/global.toml";"; crates/mu-cli/tests/config_store.rs:1483 — "let line = "theme.notice-info.leader = \\"🔵🔵🔵🔵\\" # clients/global.toml";" |  | 3 |
| The place command puts a block on the screen | PARTIAL | crates/mu-tui/src/layouts.rs:111 — "self.notice(Level::Warning, &format!("{sentence}: {error}"));"; crates/mu-tui/tests/app.rs:3059 — "assert!(notice_with(&mut app, &["spawns"]));" | The only test of A bad sentence does not assert a warning line on the screen (ver-1). Move the tabs does not assert the rules around the tabs. | 3 |
| The pane commands hide and resize a block | PARTIAL | crates/mu-tui/src/layouts.rs:100 — "self.notice(Level::Warning, &error.to_string());"; crates/mu-tui/tests/app.rs:3074 — "assert!(notice_with(&mut app, &["editor"]));" | The tests of The editor stays and A size of the first block do not assert the warning level (ver-1). | 3 |
| The plan commands list and edit the lines | PARTIAL | crates/mu-tui/src/layouts.rs:170 — "self.reply(&line);"; crates/mu-tui/tests/app.rs:3208 — "assert!(notice_with(&mut app, &["line 2", "main"]));" | The test of Delete a line that others need does not assert the warning level (ver-1). | 3 |
| A change keeps the other lines of the plan | MET | crates/mu-tui/src/layouts.rs:95 — "self.notice(Level::Info, REWRITTEN);"; crates/mu-tui/tests/app.rs:3749 — ".position(\|row\| row.starts_with(support::INFO) && row.contains("plan"))"; crates/mu-tui/tests/app.rs:3117 — "assert_eq!(lines[4], "output as notices right of main, 40%");" |  | 3 |
| A failed save puts the layout of the server back | PARTIAL | crates/mu-tui/src/update.rs:326 — "model.notice(Level::Warning, &text);"; crates/mu-cli/tests/client.rs:2303 — "rows.iter().any(\|row\| support::is_notice(row))" | The test of The server refuses never asserts that the refusal is a warning line; the bad-layer warning at attach meets its is_notice check (ver-2). | 3 |
| The layout commands choose and name a layout | PARTIAL | crates/mu-tui/src/layouts.rs:274 — "self.notice(Level::Warning, &error.to_string());"; crates/mu-cli/tests/client.rs:2476 — ".any(\|row\| support::is_notice(row) && row.contains("default"))" | The test of A save over a built-in name accepts a notice of any level (ver-3). | 3 |
| The name of a layout saved from a built-in layout | MET | crates/mu-tui/src/layouts.rs:78 — "&format!("the layout is not saved: {error}. Use /layout save <name>"),"; crates/mu-cli/tests/client.rs:2401 — ".any(\|row\| row.starts_with("🔶 the layout is not saved"))"; crates/mu-cli/tests/client.rs:2340 — "place_of(config.path(), "laptop.alpha.aria")," |  | 3 |
| The layout here command sets the layout of one world | PARTIAL | crates/mu-tui/src/layouts.rs:247 — ""no world has the focus, so /layout here sets no layout","; crates/mu-cli/tests/client.rs:2577 — "rows.iter().any(\|row\| row.contains("/layout here"))" | The tests of No world in focus and A use behind an entry do not assert a warning line (ver-4, ver-5). | 3 |
| Lines show their source | MET | crates/mu-tui/src/update.rs:1371 — "vec![model.line_of(Kind::System, &event.text)]"; crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/tests/app.rs:258 — "["🔌 connect aria ****", "> hello", "You say, \\"hello\\""]"; crates/mu-tui/tests/app.rs:568 — "assert_eq!(rows(&mut app), ["before", "abc"]);" |  | 3 |
| Enter sends the input to the world in focus | PARTIAL | crates/mu-tui/src/update.rs:1121 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/src/update.rs:1437 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/tests/app.rs:351 — ""🔶 alpha/aria is not connected""; crates/mu-tui/tests/app.rs:337 — ".any(\|row\| support::is_notice(row) && row.contains("no world"))," | The code gives the warning level, but the only tests of Enter with no world and A line break that the world refuses accept any notice leader, so they pass with the wrong level (ver-1, ver-2). | 3 |
| Ctrl+C quits the client only | PARTIAL | crates/mu-tui/src/update.rs:931 — "model.hint(Level::Warning, &text);"; crates/mu-tui/tests/app.rs:1304 — "assert!(has_notice(&mut app, "3 lines not sent yet"));" | The only test of Quit while lines wait checks has_notice, which takes any level where the scenario names a warning line (ver-3). The other three scenarios hold and are tested. | 3 |
| A refused text stops the sends after it | PARTIAL | crates/mu-tui/src/update.rs:1437 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/src/update.rs:1508 — "Level::Error,"; crates/mu-tui/tests/app.rs:1263 — "assert!(has_notice(&mut app, "2 lines that waited went back"));" | The code gives the levels the scenarios name, but the only tests of A line that the server refuses, The stream ends while lines wait and A refusal during a walk of the history accept any notice leader (ver-4, ver-5, ver-6). | 3 |
| Alt+R joins the lines in place | PARTIAL | crates/mu-tui/src/update.rs:1187 — "model.hint(Level::Warning, &hint);"; crates/mu-tui/src/update.rs:1174 — "model.hint(Level::Warning, &no_world("no line break joins the lines"));"; crates/mu-tui/tests/app.rs:1402 — "assert!(has_notice(&mut app, "line break"));" | The code gives the warning level, but the only tests of A world with no line break, No world in focus and A line break that the client does not know accept any notice leader (ver-7, ver-8, ver-9). | 3 |
| The top row shows the first list | PARTIAL | crates/mu-tui/src/view.rs:392 — "vec![Span::styled("listing worlds", tab)]"; crates/mu-tui/src/model.rs:835 — "if self.first_list {"; crates/mu-tui/src/update.rs:1121 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/src/update.rs:385 — "Level::Error,"; crates/mu-tui/src/update.rs:433 — "model.notice(Level::Warning, WIDTH_NOTICE);"; crates/mu-tui/tests/app.rs:2223 — "assert_eq!(top(&mut app), "listing worlds");"; crates/mu-tui/tests/update.rs:2214 — "assert!(shows(&mut model, support::ERROR, "boom"));"; crates/mu-tui/tests/update.rs:1860 — "(of_beta, count(&of_alpha, \|row\| row == WIDTH_NOTICE)),"; crates/mu-tui/tests/app.rs:2233 — "assert!(has_notice(&mut app, "no world"), "{:?}", rows(&mut app));" | The code gives each THEN. But the only tests of three scenarios (A send, An event, A focus key before the first list) accept a notice of any level, where each scenario asks for a warning line (ver-1, ver-2, ver-3). | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the entries | crates/mu-tui/tests/app.rs: help_lists_the_entries | partial | pass | 3 |
| An entry takes the id of a block | crates/mu-tui/tests/update.rs: a_block_argument_lists_the_ids_of_the_plan | covered | pass | 3 |
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 3 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | partial | pass | 3 |
| An unknown command | crates/mu-tui/tests/app.rs: an_unknown_command | partial | pass | 3 |
| A missing world | crates/mu-tui/tests/app.rs: a_missing_world | partial | pass | 3 |
| An argument to an entry that takes none | crates/mu-tui/tests/app.rs: an_argument_to_an_entry_that_takes_none | partial | pass | 3 |
| An unknown world | crates/mu-tui/tests/app.rs: an_unknown_world | partial | pass | 3 |
| Connect the world in focus | crates/mu-cli/tests/client.rs: connect_the_world_in_focus | covered | pass | 3 |
| Disconnect a named world | crates/mu-cli/tests/client.rs: disconnect_a_named_world | covered | pass | 3 |
| A key bound to connect with no world in focus | crates/mu-cli/tests/client.rs: a_key_bound_to_connect_with_no_world_in_focus | partial | pass | 3 |
| Connect with no world in focus | crates/mu-tui/tests/app.rs: connect_with_no_world_in_focus | partial | pass | 3 |
| A trailing space is no argument | crates/mu-cli/tests/client.rs: a_trailing_space_is_no_argument | covered | pass | 3 |
| Disconnect an unknown world | crates/mu-cli/tests/client.rs: disconnect_an_unknown_world | partial | pass | 3 |
| Quit | crates/mu-cli/tests/client.rs: quit_by_command | covered | pass | 3 |
| Quit twice while a text waits | crates/mu-cli/tests/client.rs: quit_twice_while_a_text_waits | partial | pass | 3 |
| Another command cancels the quit | crates/mu-cli/tests/client.rs: another_command_cancels_the_quit | partial | pass | 3 |
| A command with no world in focus | crates/mu-tui/tests/app.rs: a_command_with_no_world_in_focus | partial | pass | 3 |
| One output shows the notices too | crates/mu-cli/tests/client.rs: one_output_shows_the_notices_too | covered | pass | 3 |
| An output for the notices | crates/mu-cli/tests/client.rs: an_output_for_the_notices | covered | pass | 3 |
| An output with no stream yet | crates/mu-tui/tests/app.rs: an_output_with_no_stream_yet | covered | pass | 3 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 3 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 3 |
| A refused line goes to the notices | crates/mu-tui/tests/app.rs: a_refused_line_goes_to_the_notices_block | covered | pass | 3 |
| A refused line of a world that lost the focus | crates/mu-tui/tests/app.rs: a_refused_line_of_another_world_waits_in_its_notices | covered | pass | 3 |
| A refused line after a Reset | crates/mu-tui/tests/update.rs: a_refused_line_notice_comes_back_after_a_reset | covered | pass | 3 |
| A line with no world goes to the notices | crates/mu-cli/tests/client.rs: a_line_with_no_world_goes_to_the_notices | partial | pass | 3 |
| A notice shows under the world in focus only | crates/mu-tui/tests/app.rs: a_notice_shows_under_the_world_in_focus_only | covered | pass | 3 |
| An output that comes later starts with new lines | crates/mu-cli/tests/client.rs: an_output_that_comes_later_starts_with_new_lines | covered | pass | 3 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 3 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 3 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 3 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 3 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 3 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | covered | pass | 3 |
| A layout with no editor from the server | crates/mu-tui/tests/app.rs: a_layout_with_no_editor_from_the_server | partial | pass | 3 |
| A channel with no output | crates/mu-cli/tests/client.rs: a_channel_with_no_output | partial | pass | 3 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | partial | pass | 3 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 3 |
| Hide the main output | crates/mu-tui/tests/app.rs: a_refused_hide; crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 3 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | partial | pass | 3 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 3 |
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 3 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 3 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 3 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 3 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 3 |
| A place command with the scope | crates/mu-cli/tests/client.rs: a_place_command_with_the_scope | partial | pass | 3 |
| Two worlds in one pane | crates/mu-cli/tests/client.rs: two_worlds_in_one_pane | covered | pass | 3 |
| A notice in an output of all worlds | crates/mu-cli/tests/client.rs: a_notice_in_an_output_of_all_worlds | partial | pass | 3 |
| A bad layer is a warning | crates/mu-tui/tests/update.rs: a_bad_layer_is_a_warning | covered | pass | 3 |
| A bad command is a warning | crates/mu-tui/tests/update.rs: a_bad_command_is_a_warning | covered | pass | 3 |
| A failed list is an error | crates/mu-tui/tests/update.rs: a_failed_list_is_an_error | covered | pass | 3 |
| The leader and the style of a warning | crates/mu-cli/tests/client.rs: the_leader_and_the_style_of_a_warning; crates/mu-tui/tests/update.rs: the_leader_and_the_style_of_a_warning | partial | pass | 3 |
| A system line | crates/mu-tui/tests/update.rs: a_system_line | covered | pass | 3 |
| An empty leader | crates/mu-tui/tests/update.rs: an_empty_leader | covered | pass | 3 |
| No mark | crates/mu-tui/tests/app.rs: no_line_has_the_mark; crates/mu-tui/tests/update.rs: no_mark | covered | pass | 3 |
| The list of the layouts | crates/mu-tui/tests/update.rs: the_list_of_the_layouts | covered | pass | 3 |
| A rewritten plan | crates/mu-tui/tests/app.rs: a_rewritten_plan | partial | pass | 3 |
| The notice goes after 5 seconds | crates/mu-tui/tests/app.rs: the_notice_goes_after_5_seconds | covered | pass | 3 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 3 |
| A newer warning replaces the strip | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_strip | covered | pass | 3 |
| A warning goes after 10 seconds | crates/mu-tui/tests/app.rs: a_warning_goes_after_10_seconds; crates/mu-tui/tests/send.rs: a_notice_takes_the_time_of_its_message | covered | pass | 3 |
| An error stays | crates/mu-tui/tests/app.rs: an_error_stays | covered | pass | 3 |
| Esc dismisses the strip | crates/mu-tui/tests/app.rs: esc_dismisses_the_strip | partial | pass | 3 |
| Esc with no strip | crates/mu-tui/tests/app.rs: esc_with_no_strip | covered | pass | 3 |
| A Reset after a dismiss | crates/mu-tui/tests/update.rs: a_reset_after_a_dismiss | covered | pass | 3 |
| A Reset while lines wait | crates/mu-tui/tests/update.rs: a_reset_while_lines_wait | covered | pass | 3 |
| The typed count | crates/mu-tui/tests/app.rs: the_typed_count | covered | pass | 3 |
| The state after a disconnect | crates/mu-cli/tests/client.rs: the_state_after_a_disconnect | covered | pass | 3 |
| The idle time after a send | crates/mu-cli/tests/client.rs: the_idle_time_after_a_send | covered | pass | 3 |
| The connected time | crates/mu-cli/tests/client.rs: the_connected_time | covered | pass | 3 |
| No connected time while disconnected | crates/mu-tui/tests/app.rs: no_connected_time_while_disconnected | covered | pass | 3 |
| No worlds | crates/mu-tui/tests/app.rs: no_world_in_the_statusline | covered | pass | 3 |
| A notice with no world | crates/mu-tui/tests/app.rs: a_notice_with_no_world | covered | pass | 3 |
| The default left side holds the notice | crates/mu-cli/tests/config_store.rs: the_default_left_side_holds_the_notice | covered | pass | 3 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 3 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 3 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 3 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 3 |
| A device changes one field | crates/mu-cli/tests/config_store.rs: a_device_changes_one_field | covered | pass | 3 |
| The client draws the merged style | crates/mu-cli/tests/client.rs: the_client_draws_the_merged_style | covered | pass | 3 |
| The leader defaults with their source | crates/mu-cli/tests/config_store.rs: the_leader_defaults_with_their_source | covered | pass | 3 |
| A leader of the user | crates/mu-cli/tests/client.rs: a_leader_of_the_user | covered | pass | 3 |
| A leader on another part | crates/mu-cli/tests/config_store.rs: a_leader_on_another_part | covered | pass | 3 |
| A leader that is too long | crates/mu-cli/tests/config_store.rs: a_leader_that_is_too_long | covered | pass | 3 |
| A leader with a control character | crates/mu-cli/tests/config_store.rs: a_leader_with_a_control_character | covered | pass | 3 |
| Four flags | crates/mu-cli/tests/config_store.rs: four_flags | covered | pass | 3 |
| Five flags | crates/mu-cli/tests/config_store.rs: five_flags | covered | pass | 3 |
| Four wide graphemes | crates/mu-cli/tests/config_store.rs: four_wide_graphemes | covered | pass | 3 |
| Add the notices | crates/mu-tui/tests/app.rs: add_the_notices | covered | pass | 3 |
| Move the tabs | crates/mu-tui/tests/app.rs: move_the_tabs | partial | pass | 3 |
| A bad sentence | crates/mu-tui/tests/app.rs: a_bad_sentence | partial | pass | 3 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 3 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | partial | pass | 3 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 3 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 3 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | partial | pass | 3 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 3 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 3 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 3 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | partial | pass | 3 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 3 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 3 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice; crates/mu-tui/tests/app.rs: a_rewritten_plan | covered | pass | 3 |
| The server refuses | crates/mu-cli/tests/client.rs: the_server_refuses | partial | pass | 3 |
| The last good layout comes back | crates/mu-tui/tests/update.rs: the_last_good_layout_comes_back | covered | pass | 3 |
| A change after a failed save | crates/mu-tui/tests/update.rs: a_change_after_a_failed_save_sets_the_choice_again | covered | pass | 3 |
| Use a built-in layout | crates/mu-cli/tests/client.rs: use_a_built_in_layout | covered | pass | 3 |
| Save under a name | crates/mu-cli/tests/client.rs: save_under_a_name | covered | pass | 3 |
| A save over a built-in name | crates/mu-cli/tests/client.rs: a_save_over_a_built_in_name | partial | pass | 3 |
| A save from the built-in layout of one world | crates/mu-cli/tests/client.rs: a_save_from_the_built_in_layout_of_one_world | covered | pass | 3 |
| The other world keeps its layout | crates/mu-cli/tests/client.rs: the_other_world_keeps_its_layout | covered | pass | 3 |
| A name that is too long | crates/mu-cli/tests/client.rs: a_name_that_is_too_long | covered | pass | 3 |
| A device with a built-in name | crates/mu-cli/tests/client.rs: a_device_with_a_built_in_name | covered | pass | 3 |
| A layout for this world | crates/mu-cli/tests/client.rs: a_layout_for_this_world | covered | pass | 3 |
| Remove the layout of this world | crates/mu-cli/tests/client.rs: remove_the_layout_of_this_world | covered | pass | 3 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_for_layout_here | partial | pass | 3 |
| An unknown layout for this world | crates/mu-cli/tests/client.rs: an_unknown_layout_for_this_world | covered | pass | 3 |
| A use behind an entry | crates/mu-cli/tests/client.rs: a_use_behind_an_entry | partial | pass | 3 |
| The next layout of a world entry | crates/mu-cli/tests/client.rs: the_next_layout_of_a_world_entry | covered | pass | 3 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 3 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 3 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 3 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 3 |
| A line goes to the world in focus | crates/mu-tui/tests/app.rs: a_line_goes_to_the_world_in_focus | covered | pass | 3 |
| An empty line | crates/mu-tui/tests/app.rs: an_empty_line | covered | pass | 3 |
| Enter with no world | crates/mu-tui/tests/app.rs: enter_with_no_world | partial | pass | 3 |
| A refused line | crates/mu-tui/tests/app.rs: a_refused_line | covered | pass | 3 |
| A refused line after more text | crates/mu-tui/tests/app.rs: a_refused_line_after_more_text | covered | pass | 3 |
| Ctrl+M sends | crates/mu-tui/tests/app.rs: ctrl_m_sends | covered | pass | 3 |
| A pose of two lines | crates/mu-cli/tests/client.rs: a_pose_of_two_lines | covered | pass | 3 |
| A line break that the world refuses | crates/mu-cli/tests/client.rs: a_line_break_that_the_world_refuses | partial | pass | 3 |
| Quit | crates/mu-cli/tests/client.rs: ctrl_c_quits_client_only | covered | pass | 3 |
| Quit while lines wait | crates/mu-tui/tests/app.rs: quit_with_waiting_sends_asks_again | partial | pass | 3 |
| Quit while only the line with the server waits | crates/mu-tui/tests/app.rs: quit_with_only_the_line_with_the_server_asks_again | covered | pass | 3 |
| Another key between the two | crates/mu-tui/tests/app.rs: another_key_cancels_the_second_quit | covered | pass | 3 |
| A line that the server refuses | crates/mu-tui/tests/app.rs: a_line_that_the_server_refuses | partial | pass | 3 |
| The last line is refused | crates/mu-tui/tests/app.rs: the_last_line_is_refused | covered | pass | 3 |
| A refused send of Enter with a send after it | crates/mu-tui/tests/app.rs: a_refused_send_of_enter_with_a_send_after_it | covered | pass | 3 |
| The sends stay apart | crates/mu-tui/tests/app.rs: the_sends_stay_apart | covered | pass | 3 |
| The stream ends while lines wait | crates/mu-tui/tests/app.rs: the_stream_ends_while_lines_wait | partial | pass | 3 |
| Lines of two worlds wait | crates/mu-tui/tests/app.rs: lines_of_two_worlds_wait | covered | pass | 3 |
| A refusal out of focus | crates/mu-tui/tests/app.rs: a_refusal_out_of_focus | covered | pass | 3 |
| The server resets while lines wait | crates/mu-tui/tests/app.rs: the_server_resets_while_lines_wait | covered | pass | 3 |
| A refusal during a walk of the history | crates/mu-tui/tests/app.rs: a_refusal_during_a_walk_of_the_history | partial | pass | 3 |
| A refusal after the stream ended | crates/mu-tui/tests/app.rs: a_refusal_after_the_stream_ended | covered | pass | 3 |
| The lines become one line | crates/mu-tui/tests/app.rs: lines_become_one_line | covered | pass | 3 |
| A world with no line break | crates/mu-tui/tests/app.rs: join_with_no_line_break | partial | pass | 3 |
| A line break that the editor cannot hold | crates/mu-tui/tests/app.rs: line_break_that_the_editor_cannot_hold_is_no_line_break | covered | pass | 3 |
| A world that the first list did not hold | crates/mu-tui/tests/app.rs: list_takes_the_line_break_of_a_new_world | covered | pass | 3 |
| The server resets while a list is with it | crates/mu-tui/tests/app.rs: reset_during_a_list_asks_again_after_its_reply | covered | pass | 3 |
| A list that failed | crates/mu-tui/tests/app.rs: failed_list_names_its_reason_at_alt_r | covered | pass | 3 |
| A list with a new world | crates/mu-tui/tests/app.rs: list_adds_a_world_that_the_client_did_not_hold | covered | pass | 3 |
| No world in focus | crates/mu-tui/tests/app.rs: alt_r_with_no_world_names_the_line_break | partial | pass | 3 |
| A line break that the client does not know | crates/mu-tui/tests/app.rs: unknown_line_break_asks_the_server | partial | pass | 3 |
| Before the first list | crates/mu-tui/tests/app.rs: before_the_first_list | covered | pass | 3 |
| A send before the first list | crates/mu-tui/tests/app.rs: a_send_before_the_first_list | partial | pass | 3 |
| Text typed before the first list | crates/mu-tui/tests/app.rs: text_typed_before_the_first_list | covered | pass | 3 |
| An event before the first list | crates/mu-tui/tests/app.rs: an_event_before_the_first_list | partial | pass | 3 |
| A focus key before the first list | crates/mu-tui/tests/app.rs: a_focus_key_before_the_first_list | partial | pass | 3 |
| A failed first list after an event | crates/mu-tui/tests/app.rs: a_failed_first_list_after_an_event | covered | pass | 3 |
| A notice before the first list | crates/mu-tui/tests/update.rs: the_first_focus_carries_the_notices_of_no_world; crates/mu-tui/tests/app.rs: a_notice_before_the_first_list | covered | pass | 3 |
| The first list fails | crates/mu-tui/tests/app.rs: the_first_list_fails; crates/mu-tui/tests/update.rs: a_failed_list_is_an_error | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked && mise run deny`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-cli --test config_store --locked`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test config_store --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test send --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked && cargo nextest run -p mu-cli --test client --locked -E 'test(=a_leader_of_the_user)'`
- exit 0: `cargo nextest run -p mu-tui --test width --test app --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `gh issue view 218 --json milestone,projectItems`
- exit 0: `mise run docs:check`
- exit 0: `rg -n 'emoji-data' openspec/changes/client-notices/design.md`
- exit 0: `rg -n 'graphemes' openspec/changes/client-notices/design.md`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_channel_with_no_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_device_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_bound_to_connect_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_leader_of_the_user)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_break_that_the_world_refuses)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_from_another_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_place_command_with_the_scope)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_pose_of_two_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_over_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_trailing_space_is_no_argument)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_use_behind_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_unknown_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=another_command_cancels_the_quit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=connect_the_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_quits_client_only)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=disconnect_a_named_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=disconnect_an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_for_layout_here)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_twice_while_a_text_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=remove_the_layout_of_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_under_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_connected_time)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_idle_time_after_a_send)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_leader_and_the_style_of_a_warning)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_next_layout_of_a_world_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_other_world_keeps_its_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_state_after_a_disconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=two_worlds_in_one_pane)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=use_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_another_part)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_with_a_control_character)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=five_flags)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_flags)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_wide_graphemes)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_left_side_holds_the_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_leader_defaults_with_their_source)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=patterns_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_id_all)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_main_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_scope_after_the_place)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_bad_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_failed_first_list_after_an_event)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_key_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layout_with_no_editor_from_the_server)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_line_goes_to_the_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_line_that_the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_missing_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_strip)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_with_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_after_the_stream_ended)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_during_a_walk_of_the_history)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_out_of_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_hide)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_after_more_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_send_of_enter_with_a_send_after_it)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rewritten_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_warning_goes_after_10_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=add_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_r_with_no_world_names_the_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_argument_to_an_entry_that_takes_none)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_empty_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_error_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_event_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_the_second_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=connect_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_m_sends)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=delete_a_line_that_others_need)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_a_line_by_its_id)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_dismisses_the_strip)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_with_no_strip)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=failed_list_names_its_reason_at_alt_r)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=help_lists_the_entries)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=join_with_no_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_break_that_the_editor_cannot_hold_is_no_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_become_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_adds_a_world_that_the_client_did_not_hold)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_takes_the_line_break_of_a_new_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=move_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_connected_time_while_disconnected)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_line_has_the_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_world_in_the_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_only_the_line_with_the_server_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_waiting_sends_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=reset_during_a_list_asks_again_after_its_reply)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=text_typed_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_first_list_fails)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_last_line_is_refused)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_notice_goes_after_5_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_sends_stay_apart)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_typed_count)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=unknown_line_break_asks_the_server)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=a_notice_takes_the_time_of_its_message)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_command_is_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_layer_is_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_block_argument_lists_the_ids_of_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_after_a_failed_save_sets_the_choice_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_list_is_an_error)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_after_a_dismiss)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_system_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_empty_leader)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_first_focus_carries_the_notices_of_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_good_layout_comes_back)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_and_the_style_of_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_list_of_the_layouts)'`

## Dropped

None.

## Lens notes

- verify: The code at head gives each bad command, each connect or disconnect with no world or an unknown world, and the quit hint the level warning, and gives the lines of /help as info replies. The grades below MET rest on the tests only, which check for a notice of any level.
- verify: Only a_bad_command_is_a_warning in crates/mu-tui/tests/update.rs and the_leader_and_the_style_of_a_warning pin a level for this batch, and only for an unknown command.
- verify: Task 7.1 is this review and stays open. Task 7.3 runs after this review by the operation guidance of apply.json, but it is not this review, so it is raised as open.
- verify: Every verification run passed, including cargo nextest run -p mu-tui -p mu-cli --locked, which runs each test that this batch cites.
- verify: Task 7.1 is this review, so it gets no open-task finding.
- verify: Several tests of this batch count rows with support::is_notice, which takes any of the three notice leaders. The tests that use unknown_focus are strong, because its wait needs the warning leader in the text.
- verify: a_stream_with_no_output_gives_one_notice in crates/mu-tui/tests/update.rs does not dismiss the strip, so the strip can stand in for the notice line. The PTY test a_channel_with_no_output dismisses first, so the line itself is proven there.
- verify: unlisted-edge: after a Reset, update.rs clears no_output and the journal replay makes the hint of a stream with no output again through show_notice, so that warning shows in the strip again after a dismiss. design.md Not covered does not list it.
- verify: design.md Not covered says a warning of a world without the focus can show over main of the world in focus, but D5 and Model::shows filter the strip by its owner. The code follows D5; the Not covered line contradicts it.
- verify: Tasks 7.2 and 7.3 are open. apply.json operationGuidance runs suite-review after the implementation review passes, and 7.2 needs the pull request, so both follow this review in practice; they are raised as open-task by the rule.
- verify: The timers tick once a second, so a strip or a statusline notice can leave up to one second after its time on a live screen. The model and its tests use the exact time.
- verify: The grades of No world in focus rest on its two scenarios, which hold. The rule on a notice in the right list with no world fails, and ver-1 carries it.
- verify: Task 5.2 names `no_worlds` for the scenario No worlds, but both tests of that name assert the top row of the tabs. The statusline row of that scenario is asserted by `no_world_in_the_statusline` in crates/mu-tui/tests/app.rs, a test from before the change with the lines of the built-in layout default.
- verify: D7 says that `statusline::row` gives the row as spans. At head `row` gives a String, and `statusline::cells` gives the byte range of the notice, from which view.rs draw_statusline makes the spans. The cells of the notice take the style of notice-info as D7 asks, so this note asks for no fix.
- verify: The scenario A notice with no world names the layout default, but its test a_notice_with_no_world uses the layout of A rewritten plan to make an info notice. The statusline path does not depend on the other blocks of the layout.
- verify: Reply lines go through Model::reply and add_line, which do not call place_notice, so a reply never sets the segment notice.
- verify: The open-task findings ver-1 and ver-2 concern the whole change and not the requirements of batch 5. Other batches may raise the same two tasks; the merge can collapse them.
- verify: Task 7.1 is this review and stays open while it runs, so it gets no finding.
- verify: a_leader_of_the_user checks any screen row that starts with the leader. The strip and the pane line both come from Model::line_of, so the assertion holds for the pane line too.
- verify: The scenario The client draws the merged style names mu client --device laptop. The test starts the client with no device. The layer is clients/global.toml, so the device does not change the result.
- verify: The code at head gives each refusal of this batch Level::Warning, REWRITTEN Level::Info and /layout plan a reply, as D2 says. The PARTIAL grades come from the tests, not the code.
- verify: The open-task findings ver-6 and ver-7 do not depend on the batch; other verify batches may raise the same tasks.
- verify: crates/mu-tui/src/layouts.rs line 231 is not in rustfmt layout; rustfmt may leave it as is because of the long string literal. mise run check (task 7.3) will tell.
- verify: The code at head gives each call site of this batch the level that the scenarios name: Level::Warning for no world, a refused send, the first Ctrl+C and each Alt+R hint, and Level::Error for return_waiting at the end of the stream and at a Reset. Only the tests do not pin the level.
- verify: The weak assertions share one cause: support::is_notice and has_notice in crates/mu-tui/tests/app.rs accept the leaders of all three levels, although support::warning and support::error exist for D9.
- verify: Task 7.1 is the review that runs now, so it gets no open-task finding.
- verify: The production code gives the levels that the scenarios name: the send hint is Level::Warning at crates/mu-tui/src/update.rs:1121, the width notice is Level::Warning at update.rs:433, and the failed first list is Level::Error at update.rs:385. The PARTIAL grade comes from the tests alone.
- verify: enter_with_no_world (crates/mu-tui/tests/app.rs:337) and crates/mu-cli/tests/client.rs:1416 and :2540 use the same any-level check. They belong to the requirements of other batches.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: An info notice shows in the statusline"],"It SHALL show with its leader and the style of `notice-info`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.76 | D7 draws the segment notice as plain text in the style of the statusline, but the requirement asks for the style of notice-info. No scenario checks that style, so no test forces it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: The strip and the statusline notice do not come back"],"A Reset SHALL replay the kept notices into the outputs, with the level, the leader and the style that each had."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The requirement replays each kept notice with the leader and style it had. D1 replays it with the theme at the time of the Reset, and refuses the old leader as its rejected alternative. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A channel with no output"],"the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.74 | The scenario A channel with no output needs a warning line. Its call site bypasses Model::notice and Model::hint of D1. D2 has no row for it, and the rule of the requirement does not clearly make it a warning. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A use behind an entry"],"the screen shows a warning line that contains `/layout here`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.69 | The scenario A use behind an entry needs a warning line, but /layout use is not refused: it sends its effect. So the rule of the requirement makes the notice info. D2 has no row for it. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: A leader of the user"],"**THEN** the pane of `main` shows a line that starts with `!! ` and contains `unknown command`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.73 | The scenario 'A leader of the user' has no planned test: tasks 2.1 and 2.2 cover its requirement but name only the refusal tests and four_wide_graphemes, none of which draws a user leader on the screen. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",683] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | scope? deviates-design 0.64 | The main-spec scenario 'A place command with the scope' still requires the mark after the owner prefix. The delta of client-layout does not modify its requirement, and no task rewrites its test, so after D3 the test fails or the spec keeps the mark. |
| R-7 | 1 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",723] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.66 | The main-spec scenario 'A notice in an output of all worlds' still requires `client: -- `. The delta does not modify its requirement and no task rewrites its test. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A Reset shows no notice in the strip or the statusline."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I4 says a Reset shows no notice in the strip, but the Reset path itself makes a new hint when sends wait (return_waiting). D2 lists no level for it; as the return of refused sends it reads as a warning, and by D5 a warning sets the strip. No planned test pins which rule wins for that edge. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A `Shown` holds the level, the full text and the `now_ms` of its arrival."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s and 10 s times count from Model::now_ms at arrival, but now_ms only moves on Msg::Clock at start and Msg::Tick, and no tick runs while no time segment and no flash or strip shows. A warning that comes after a quiet minute gets a stale `since` and leaves the strip at the first tick, within 1 s. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"`flash` shows while `now_ms - since < 5000`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s rule of the statusline notice has only its outer edge tested (gone at 5000). No test asserts it still shows at 4999, so a notice that goes after 1 s passes a_rewritten_plan and the_notice_goes_after_5_seconds. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A warning in `strip` shows while `now_ms - since < 10000`, and an error shows until a dismiss."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 10 s rule of a warning has only its outer edge tested (gone at 10000). No test asserts the strip still shows at 9999, so a strip that goes early passes. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader of more than 4 graphemes, by `unicode-segmentation`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The grapheme limit has edges that do not tell graphemes from chars: 'abcde' is 5 of each and the four blue circles are 4 of each. A check by chars().count() passes both, and would refuse a leader of 4 flags or 4 skin-tone emoji (8 chars, 4 graphemes). |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"The server refuses it, and the client cleans the leader of a reply."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I2 names a_leader_of_a_reply_is_cleaned, but a reply with a control character in a leader never reaches a clean: the client reads the reply with Theme::from_reply, which runs Style::set, which D4 makes refuse it. The test cannot pass the edge value to the clean that it names. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: No line that the client adds starts with `-- `. Enforced: `crates/mu-tui/src/text.rs`. Test: `no_line_has_the_mark` in `crates/mu-tui/tests/app.rs`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I1 and the scenario 'No mark' check that a line starts with `-- `. In a pane of all worlds each line starts with its owner prefix, so a line `client: -- x` passes the check; no_line_has_the_mark cannot catch the mark where ped-2 and ped-3 show it stays. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Migration Plan"],"None. The rule a6n6mqwf1n holds: no release exists, so the change has no migration."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The Migration Plan cites a rule id that no file of the repository holds at head. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader that is not a string, and one with a control character."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | D4 refuses a leader with a control character but names no check. mu-config already has a control-character test in filter.rs. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"- [ ] 7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)."] | fixed | 016a652a59b064e24f89985dc168f18ece940f84 | 3 |  | severity? should-fix 0.67 | ver-1.8: Task 7.2 is not done: mise.toml has no task screenshots at head.; ver-2.1: Task 7.2 is not done: mise.toml has no task screenshots, and the pull request holds no screenshots.; ver-3.4: Task 7.2 is not done.; ver-4.2: Task 7.2 is not done: apply.json lists it with done false.; ver-6.6: Task 7.2 is not done: no screenshots task or script is in the diff, and its box is open. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"- [ ] 7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | accepted | ticket: none; reason: Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  | operator override |  | ver-1.9: Task 7.3 is not done: the suite review of the branch has not run.; ver-2.2: Task 7.3 is not done: the suite review of the branch and mise run check are not recorded.; ver-3.5: Task 7.3 is not done.; ver-4.3: Task 7.3 is not done: apply.json lists it with done false.; ver-6.7: Task 7.3 is not done: its box is open. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Requirement: No world in focus"],"If a side lists `notice`, the segment `notice` SHALL follow `no world` after ` \| `."] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  | severity? should-fix 0.72 | With no world in focus, statusline::cells looks for `notice` only in the left list (`model.segments.0`). A configuration with `right = ["notice"]` shows `no world` and no notice, although the requirement says that a notice on either side follows `no world`. The guide says the same as the requirement. No scenario tests a notice on the right side. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)."] | fixed | 016a652a59b064e24f89985dc168f18ece940f84 | 3 |  | severity? should-fix 0.75 | ver-5.1: Task 7.2 is not done: the task screenshots, its script, the capture of a window for Rex and Ghostty, and the screenshots in the pull request.; ver-7.10: Task 7.2 is not done: the screenshots task and the captures on Rex and Ghostty. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | accepted | ticket: none; reason: Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  | operator override |  | ver-5.2: Task 7.3 is not done: the suite review of the branch and the run of mise run check.; ver-7.11: Task 7.3 is not done: the suite review of the branch and a passing mise run check. |
| R-22 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",967] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The helper has_notice, which bad_command uses, accepts a row with the leader of any level. So an_unknown_command, a_missing_world, an_unknown_world, an_argument_to_an_entry_that_takes_none, an_editing_entry_is_not_a_command and connect_with_no_world_in_focus pass if the bad command shows as an info or an error line, where each scenario names a warning line. |
| R-23 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1662] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | help_lists_the_entries accepts a notice row of any level, where the scenario names an info line. The lines of /help could be warnings and the test still passes, and no other test pins /help as info. |
| R-24 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1636] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_command_with_no_world_in_focus accepts a notice row of any level, where the scenario names an info line. |
| R-25 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",861] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | disconnect_an_unknown_world accepts a notice row of any level, where the scenario names a warning line. |
| R-26 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1416] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_key_bound_to_connect_with_no_world_in_focus accepts a notice row of any level, where the scenario names a warning line. |
| R-27 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",909] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | quit_twice_while_a_text_waits accepts a notice row of any level for the first quit, where the scenario names a warning line. |
| R-28 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",921] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | last_hint_holds, which another_command_cancels_the_quit uses for the hint after the last Enter, takes the last notice row of any level, where the scenario names a warning line. |
| R-29 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2015] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The Reset test of a stream with no output passes with the behaviour broken: a Reset keeps the strip, so the old strip over main holds chan-public even if no notice comes back. |
| R-30 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3098] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A channel with no output asks for one warning line, but both tests count a notice of any level, so an info or error notice passes. |
| R-31 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2664] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A layout with no editor from the server asks for an error line, but the test accepts a notice of any level. |
| R-32 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2918] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line with no world goes to the notices asks for a warning line in notices, but both tests accept a notice of any level. |
| R-33 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3140] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Hide the only output of the notices asks for a warning line that contains notices, but the test takes the last notice of any level. |
| R-34 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3208] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A place command with the scope asks for a line that starts with alpha/aria and the warning leader, but the test accepts any notice leader after the owner. |
| R-35 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3261] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A notice in an output of all worlds asks for a line that starts with client and the warning leader, but both tests accept any notice leader. |
| R-36 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3749] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_rewritten_plan does not assert the colour 97/175/239 that the scenario names. Its search for the info line of main also matches the statusline row 23, so when main lacks the line the colour check compares a cell with itself. |
| R-37 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2101] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | Both tests of the style of a warning line match the strip first: the strip covers the top row of main and draws with model.part, not with the spans of the line. A notice line with no style still passes. |
| R-38 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3919] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | esc_dismisses_the_strip checks the error line through Model::notices, the list of kept texts, not the outputs. A dismiss that also cleared the line from the panes would pass. |
| R-39 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3033] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The helper notice_with reads only the text of the kept notices, not their level or the screen. The scenarios A bad sentence, The editor stays, A size of the first block and Delete a line that others need name a warning line. Their tests pass if the notice is info or error, or has no leader. |
| R-40 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2303] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the_server_refuses checks that any row is a notice of any level. The warning of the bad layer at attach already satisfies it and already names clients/devices/laptop.toml, so the level of the refusal notice is never asserted. |
| R-41 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2476] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_save_over_a_built_in_name accepts a notice of any level that contains default, where the scenario names a warning line. |
| R-42 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2540] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | no_world_in_focus_for_layout_here accepts a notice of any level, where the scenario names a warning line. |
| R-43 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2577] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_use_behind_an_entry checks only that a row contains /layout here. It checks no leader, so the notice can be info, error or bare text and the test still passes, though the scenario names a warning line. |
| R-44 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Enter with no world"],"**THEN** the screen shows a warning line that contains `no world`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Enter with no world asks for a warning line, but enter_with_no_world accepts a row with any notice leader (info, warning or error), so a wrong level passes. |
| R-45 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line break that the world refuses"],"**THEN** the screen shows a warning line that contains `line break`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line break that the world refuses asks for a warning line, but its only test accepts any notice leader. |
| R-46 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Quit while lines wait"],"the screen shows a warning line that contains `3 lines not sent yet`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Quit while lines wait asks for a warning line, but quit_with_waiting_sends_asks_again checks has_notice, which takes any notice leader. |
| R-47 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line that the server refuses"],"**AND** the screen shows a warning line"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line that the server refuses asks for a warning line, but a_line_that_the_server_refuses checks has_notice, which takes any level. |
| R-48 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: The stream ends while lines wait"],"**AND** the screen shows an error line that contains `2 lines that waited`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario The stream ends while lines wait asks for an error line, but the_stream_ends_while_lines_wait checks has_notice, so a warning or info line passes. The error level is only asserted on the Reset path in update.rs. |
| R-49 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A refusal during a walk of the history"],"**AND** the screen shows a warning line that contains `(1 in history)`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A refusal during a walk of the history asks for a warning line, but its test checks has_notice, which takes any level. |
| R-50 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A world with no line break"],"**AND** the screen shows a warning line that contains `line break`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A world with no line break asks for a warning line, but join_with_no_line_break accepts any notice leader. |
| R-51 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: No world in focus"],"**AND** the screen shows a warning line that contains `line break`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario No world in focus of Alt+R asks for a warning line, but alt_r_with_no_world_names_the_line_break checks has_notice, which takes any level. |
| R-52 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line break that the client does not know"],"**AND** the screen shows a warning line that contains `does not know the line break`"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line break that the client does not know asks for a warning line, but unknown_line_break_asks_the_server checks has_notice, which takes any level. |
| R-53 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2233] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_send_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the send hint became an info or an error notice, the test would still pass. No other test checks the level of this hint. |
| R-54 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2268] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | an_event_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. |
| R-55 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2278] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_focus_key_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. |
| R-56 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One registry names each entry"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'One registry names each entry' is PARTIAL: The code shows the lines of /help as info replies, but the only test of Help lists the entries accepts a row of any notice level, where the scenario names an info line (ver-2). |
| R-57 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each front end runs an entry the same way"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Each front end runs an entry the same way' is PARTIAL: A key and a command give the same focus is covered. An editing entry is not a command is tested only through has_notice, which accepts any notice level, where the scenario names a warning line (ver-1). |
| R-58 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bad command keeps its text"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A bad command keeps its text' is PARTIAL: The code makes each bad command a warning and keeps the text, and the four tests check the editor and the text. They accept a notice of any level, where each scenario names a warning line (ver-1). |
| R-59 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Connect and disconnect a world"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Connect and disconnect a world' is PARTIAL: Connect the world in focus, Disconnect a named world and A trailing space is no argument are covered. The three scenarios that name a warning line are tested with checks that accept any notice level (ver-1, ver-4, ver-5). |
| R-60 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Quit by command"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Quit by command' is PARTIAL: Quit is covered. Quit twice while a text waits and Another command cancels the quit accept a notice of any level where they name a warning line, and A command with no world in focus accepts any level where it names an info line (ver-6, ver-7, ver-3). |
| R-61 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line stays in the output where it arrived"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A line stays in the output where it arrived' is PARTIAL: The code gives each scenario its THEN, but the only tests of A line with no world goes to the notices accept a notice of any level, not the warning line that the scenario names (ver-6). |
| R-62 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client checks the layout that it gets"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The client checks the layout that it gets' is PARTIAL: The code keeps the layout and adds an error notice, but the only test accepts a notice of any level where the scenario asks for an error line (ver-5). |
| R-63 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stream with no output gets one notice"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A stream with no output gets one notice' is PARTIAL: The Reset test passes with no notice after the Reset, because the strip from before it still holds chan-public (ver-3), and the tests of A channel with no output do not assert the warning level (ver-4). |
| R-64 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A layout always keeps main and the notices"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A layout always keeps main and the notices' is PARTIAL: Hide the main output and Hide a second output of the notices hold with strong tests, but the only test of Hide the only output of the notices accepts a notice of any level (ver-7). |
| R-65 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An output can show the streams of all worlds"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'An output can show the streams of all worlds' is PARTIAL: The layout checks and the page from another world hold, but the only test of A place command with the scope accepts any notice leader after the owner, where the scenario names the warning leader (ver-8). |
| R-66 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line in an output of all worlds names its owner"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A line in an output of all worlds names its owner' is PARTIAL: Two worlds in one pane holds, but the tests of A notice in an output of all worlds accept any notice leader after client:, where the scenario names the warning leader (ver-9). |
| R-67 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each kind of line has a leader and a style"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Each kind of line has a leader and a style' is PARTIAL: The code gives each line its leader and one span of the part style, and the system line test holds. The only tests of the warning style read the strip row, which draws with its own style, so the style of the warning line itself is not asserted (ver-2). |
| R-68 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An info notice shows in the statusline"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'An info notice shows in the statusline' is PARTIAL: The code shows the notice with its leader in the style of notice-info for 5 seconds, and the 4999/5000 test holds. The scenario A rewritten plan names the colour 97/175/239 and an info line in main; its test asserts neither firmly (ver-1). |
| R-69 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The strip goes after its time or a dismiss"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The strip goes after its time or a dismiss' is PARTIAL: The times, the error that stays, Esc and Esc with no strip hold in code and tests. The scenario Esc dismisses the strip names the error line in the outputs, and its test reads the kept texts instead (ver-3). |
| R-70 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The place command puts a block on the screen"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The place command puts a block on the screen' is PARTIAL: The only test of A bad sentence does not assert a warning line on the screen (ver-1). Move the tabs does not assert the rules around the tabs. |
| R-71 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The pane commands hide and resize a block"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The pane commands hide and resize a block' is PARTIAL: The tests of The editor stays and A size of the first block do not assert the warning level (ver-1). |
| R-72 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The plan commands list and edit the lines"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The plan commands list and edit the lines' is PARTIAL: The test of Delete a line that others need does not assert the warning level (ver-1). |
| R-73 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A failed save puts the layout of the server back"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A failed save puts the layout of the server back' is PARTIAL: The test of The server refuses never asserts that the refusal is a warning line; the bad-layer warning at attach meets its is_notice check (ver-2). |
| R-74 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The layout commands choose and name a layout"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The layout commands choose and name a layout' is PARTIAL: The test of A save over a built-in name accepts a notice of any level (ver-3). |
| R-75 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The layout here command sets the layout of one world"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The layout here command sets the layout of one world' is PARTIAL: The tests of No world in focus and A use behind an entry do not assert a warning line (ver-4, ver-5). |
| R-76 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Enter sends the input to the world in focus"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Enter sends the input to the world in focus' is PARTIAL: The code gives the warning level, but the only tests of Enter with no world and A line break that the world refuses accept any notice leader, so they pass with the wrong level (ver-1, ver-2). |
| R-77 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Ctrl+C quits the client only"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Ctrl+C quits the client only' is PARTIAL: The only test of Quit while lines wait checks has_notice, which takes any level where the scenario names a warning line (ver-3). The other three scenarios hold and are tested. |
| R-78 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A refused text stops the sends after it"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A refused text stops the sends after it' is PARTIAL: The code gives the levels the scenarios name, but the only tests of A line that the server refuses, The stream ends while lines wait and A refusal during a walk of the history accept any notice leader (ver-4, ver-5, ver-6). |
| R-79 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Alt+R joins the lines in place"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Alt+R joins the lines in place' is PARTIAL: The code gives the warning level, but the only tests of A world with no line break, No world in focus and A line break that the client does not know accept any notice leader (ver-7, ver-8, ver-9). |
| R-80 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The top row shows the first list"] | fixed | fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The top row shows the first list' is PARTIAL: The code gives each THEN. But the only tests of three scenarios (A send, An event, A focus key before the first list) accept a notice of any level, where each scenario asks for a warning line (ver-1, ver-2, ver-3). |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 9c2b669d9628095ef0f89d677dec97eb866cae02 |
| crates/mu-cli/Cargo.toml | 4f2ebf9e24be28c7cff9a7ba165c14275008b425 |
| crates/mu-cli/src/client.rs | c0250cfad6d143f344b4fcf76bfcb768c1b38303 |
| crates/mu-cli/tests/client.rs | fafdcd053e812ab4f52ca0dbcec193cd79acad58 |
| crates/mu-cli/tests/config_store.rs | 0669488b2f72856ab668338c9b773c12c28a1c43 |
| crates/mu-cli/tests/support/mod.rs | 001a849b96cb9ae2c390777adb8fd4e7baee6665 |
| crates/mu-cli/tests/workspace_boundary.rs | d00482ecb4529dbc9323615b2c44980ffae9fc99 |
| crates/mu-config/Cargo.toml | db83f111b4c596969ff09589172733e07485f03a |
| crates/mu-config/src/entries.rs | be98ffd40235a08609a0cd5fba1e5addd61286f7 |
| crates/mu-config/src/label.rs | c49ed1c293ba9c38a9bfa48bd16b64c5a9e0a85f |
| crates/mu-config/src/theme.rs | 743c47e9bbf149c3fc2683117a6594e5b42c862f |
| crates/mu-config/tests/layer.rs | 230dd4fc466cf9a009a47afdd2662f2fccf7cd91 |
| crates/mu-config/tests/theme.rs | 03d31630f574c473cc0889680f195e74112d41c1 |
| crates/mu-tui/src/arrange.rs | fe39c505d1f9f8ad73a19398e012870d9f02ffb5 |
| crates/mu-tui/src/config.rs | 717745209dc9bafad1b9d50e3f85df3108d44d4f |
| crates/mu-tui/src/keymap.rs | e078c9662f7a2cff0f2bcbb9480b20fab1638c54 |
| crates/mu-tui/src/layouts.rs | 62cbebb9709f73b9885f6d6f2769a2d7be0aa074 |
| crates/mu-tui/src/lib.rs | e9eab96bf2b749c24151f2d1fb713d2eb96f08ce |
| crates/mu-tui/src/model.rs | 985d1bfbdf2f6e54e00e5c297b4d350c1f43c16b |
| crates/mu-tui/src/registry.rs | 7826feb88917c4c303041061c58437b849478cf3 |
| crates/mu-tui/src/run.rs | 62fcc74574e10a760dec977e9788d92bf788c52e |
| crates/mu-tui/src/statusline.rs | 298d46e87e63b37fb0bd91bfec9a7b242814988d |
| crates/mu-tui/src/text.rs | 055130e9ad1f9b2b84e83eb8ef3193aa2e89090a |
| crates/mu-tui/src/update.rs | 994abcdc97cdc4d0321f171dd1e0c9c159f231ef |
| crates/mu-tui/src/view.rs | e83d4be15d8b3ee2fdf35466ff20ca8e87cc3860 |
| crates/mu-tui/tests/app.rs | 21ec0df87f5e27ca57e7deeb8fddd5e675a48494 |
| crates/mu-tui/tests/arrange.rs | 74d4bd00a03e3574de32bdffa635a585e591476e |
| crates/mu-tui/tests/send.rs | 7de566fc4318be3132fa57a2aeadbb7312d1dfe7 |
| crates/mu-tui/tests/support/mod.rs | d0d02398a7cdb42e89648c42c81ff7b5a7e1513b |
| crates/mu-tui/tests/update.rs | 48518406890d75472b27a4c923587a92643e4b13 |
| crates/mu-tui/tests/width.rs | e20cdef51d6e64d2db181c6fd3ac6f854831e94e |
| docs/src/content/docs/contributing/tui-style.md | 389a26a2d249611922f445746abe33791eb2c276 |
| docs/src/content/docs/decisions/client-chrome.md | a07b92696dfaadacbbdc0f678873192340fe6497 |
| docs/src/content/docs/decisions/client-notices.md | 5186acee4bc39f709ab09e39799bd5a594d76b0f |
| docs/src/content/docs/guides/client.md | 9493fc28756bbf6bd7e5ac014bc467a9a275d926 |
| openspec/changes/client-notices/.openspec.yaml | c5e7f8ee3b5811bf1cfbe02bac369bb87a21f998 |
| openspec/changes/client-notices/clarify.md | 7e7104809e612d45cb87ba98659291a75964ffd6 |
| openspec/changes/client-notices/design.md | 3e11cc8964a1a06ccd3e4f9edef77e547f1d6a31 |
| openspec/changes/client-notices/proposal.md | a69e7bd773fca82a31f1a67809fff099d8fc2bed |
| openspec/changes/client-notices/specs/client-commands/spec.md | 894d873148d81c6c8e0eaef87811f421525ecdef |
| openspec/changes/client-notices/specs/client-layout/spec.md | 2c8e2410287c8a3b9f091987bf18b963f30cbe2a |
| openspec/changes/client-notices/specs/client-notices/spec.md | 9114af65b7b27de36de21ba775994ad8b8dc5774 |
| openspec/changes/client-notices/specs/client-statusline/spec.md | abc589e52447d6fc25e899a75118ba7cc5c11bb1 |
| openspec/changes/client-notices/specs/client-theme/spec.md | 21e380451d78309a9d735a6c19b5e521f25453a7 |
| openspec/changes/client-notices/specs/layout-editing/spec.md | 70ebc2b96832f8c8cfb5aae4c24994b07a881282 |
| openspec/changes/client-notices/specs/terminal-client/spec.md | d5b7905dfeb6407b476f3cd7b2f3759534522c23 |
| openspec/changes/client-notices/tasks.md | sha256:6ddc888bc438c49a59e1b5e1b607d4894815b854f12fe980d6f33593756dd0da |
| openspec/review.json | absent |

## Plan review (2026-11-29)

Verdict approve at head f2d375548faaeb67b43d40cb750a505892a50d73.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
