---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-11-28T14:47:04+00:00
head: c9d8d7d4a01a04ef2df57211173b92e669fd2f9a
round: 3
next_id: 202
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: partial
  second-opinion: not-applicable
---
# Review

## Incomplete lenses

- verify: partial, gaps: 7
  - client-layout: not graded: An output shows the lines of its id; A line stays in the output where it arrived; One editor has the input focus; A layout is a plan of numbered lines; The editor grows with its text; The client applies a new layout live; The client checks the layout that it gets; The client draws the layout of the world in focus; A line shows in each output that matches it; A stream with no output gets one notice; The client remembers a limited number of streams with no output; A layout always keeps main and the notices; An output can show the streams of all worlds; A world sends a line by its own layout.
  - client-statusline: not graded: The statusline shows two lists of segments; The segments of the statusline; No world in focus; The times count each second.
  - client-config: not graded: The fields of a client layer.
  - config-store: not graded: none of its 16 MODIFIED requirements, from The layout files to EditLayout of a built-in layout can name a world.
  - input-editor: not graded: The editor grows with its text; The terminal cursor is at the insertion point.
  - layout-editing: not graded: the 16 MODIFIED requirements, from The place command puts a block on the screen to The layout here command sets the layout of one world.
  - Decisions D4 to D7 and D10 are not checked in full: layer.rs check_fields, ClientLayer::defaults, the proto field and the docs pages were matched by name only.

The verdict covers only what the lenses checked. While the `ctl-lens` row of an incomplete lens is open, the verdict cannot be `approve`.

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-21 | verify | blocker | in-change | Task 9.2 is not done: the by-hand run in Rex and Ghostty with screenshots in the pull request. Its verification run gh pr view --json body exited 1. | tasks.md > 9. Checks of the whole change — "9.2 Run the client by hand in Rex and in Ghostty on macOS (design.md D9): two fake worlds, no world, a terminal of 40 co" | Do the by-hand run of task 9.2, put a screenshot of each case in the pull request, and tick the task. |  | severity? should-fix 0.77 | unmet-requirement |
| R-22 | verify | blocker | in-change | The test suite client.rs fails some of the time. Two of the six recorded runs of cargo nextest run -p mu-cli --test client exited 100: the Verify of task 6.1 and the Verify of task 7.1. Both tasks are ticked anyway. A likely cause is a_notice_in_an_output_of_all_worlds. attached_env waits only for the top row no worlds, and that row shows under the default layout too, before the layout of the reply applies. A line sent then stays in main, so the right pane never gets it. The five single runs of that test passed, so this cause is not proven. | tasks.md > 6. The client draws the theme — "Make sure that the existing tests of `client.rs` pass. Verify with `cargo nextest run -p mu-cli --test client --locked`." | Find the failing test in the nextest output of the failed runs. Make it wait for the state that it needs, such as the divider of the layout of the reply before it sends hi. Then run the client suite until it passes again and again, and only then keep tasks 6.1 and 7.1 ticked. |  | severity? should-fix 0.66 | unmet-requirement |
| R-23 | verify | blocker | in-change | The Test of I1 names the scenario No rule on the outer edge in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is no_rule_on_the_outer_edge in crates/mu-cli/tests/client.rs. The property tests of I1 in crates/mu-config/tests/layout.rs exist. | design.md > Invariants — "Test: the scenario "No rule on the outer edge" in `crates/mu-cli/tests/layout.rs`." | Change the Test of I1 in design.md to name crates/mu-cli/tests/client.rs. |  | severity? should-fix 0.83 | wrong-behaviour |
| R-24 | verify | blocker | in-change | The Test of I3 names the scenario The joins of a rule in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is the_joins_of_a_rule in crates/mu-cli/tests/client.rs. | design.md > Invariants — "Test: the scenario "The joins of a rule" in `crates/mu-cli/tests/layout.rs`, and the snapshot tests of `mu layout show`." | Change the Test of I3 in design.md to name crates/mu-cli/tests/client.rs. |  | severity? should-fix 0.86 | wrong-behaviour |
| R-27 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "cargo nextest run -p mu-cli --test client --locked" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "cargo nextest run -p mu-tui --test screen --test app --locked && cargo nextest run -p mu-cli --test client --locked" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "rg -n 'Verdict' openspec/changes/client-chrome/review.md" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "gh pr view --json body" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | I5 says that its test draws a layout with a divider, a hover and no world. a_plain_theme_draws_plain_chrome has two worlds and no hover, so it never draws the hint or a rule in rule-active. A fixed color in the hint path or in the accent path of draw_rules still passes it. | design.md > Invariants — "and draws a layout with a divider, a hover and no world." | In the same test, or in a second one with the same plain theme, send MouseEventKind::Moved onto a movable divider, and also draw a model with no world after the first list. Assert that every cell is plain in each draw. |  |  | false-test |
| R-26 | verify | should-fix | in-change | The test of the scenario A world with another layout still gives beta/bryn the removed name classic. The scenario gives it the layout default. The entry is now dropped as a name of no good layout, so the test runs the fallback path. It never runs an entry that names default. Task 2.2 asked for each such old name to move. | crates/mu-cli/tests/client.rs:3208 — ""[world-layouts]\\n\\"alpha/aria\\" = \\"chat\\"\\n\\"beta/bryn\\" = \\"classic\\"\\n"," | Write "beta/bryn" = "default" in the test. |  |  | false-test |
| R-31 | verify | should-fix | in-change | delta scenario 'A server table' has no matrix row | review > absent-row — "A server table" | add the row with its covering task or test |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | delta scenario 'An unknown field' has no matrix row | review > absent-row — "An unknown field" | add the row with its covering task or test |  |  | unmet-requirement |
| R-33 | verify | should-fix | in-change | delta scenario 'Not TOML' has no matrix row | review > absent-row — "Not TOML" | add the row with its covering task or test |  |  | unmet-requirement |
| R-34 | verify | should-fix | in-change | delta scenario 'A file that cannot be read' has no matrix row | review > absent-row — "A file that cannot be read" | add the row with its covering task or test |  |  | unmet-requirement |
| R-35 | verify | should-fix | in-change | delta scenario 'The three new fields' has no matrix row | review > absent-row — "The three new fields" | add the row with its covering task or test |  |  | unmet-requirement |
| R-36 | verify | should-fix | in-change | delta scenario 'A layout table' has no matrix row | review > absent-row — "A layout table" | add the row with its covering task or test |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | delta scenario 'An unknown field of tabs' has no matrix row | review > absent-row — "An unknown field of tabs" | add the row with its covering task or test |  |  | unmet-requirement |
| R-38 | verify | should-fix | in-change | delta scenario 'A world layouts table' has no matrix row | review > absent-row — "A world layouts table" | add the row with its covering task or test |  |  | unmet-requirement |
| R-39 | verify | should-fix | in-change | delta scenario 'One output shows the notices too' has no matrix row | review > absent-row — "One output shows the notices too" | add the row with its covering task or test |  |  | unmet-requirement |
| R-40 | verify | should-fix | in-change | delta scenario 'An output for the notices' has no matrix row | review > absent-row — "An output for the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-41 | verify | should-fix | in-change | delta scenario 'An output with no stream yet' has no matrix row | review > absent-row — "An output with no stream yet" | add the row with its covering task or test |  |  | unmet-requirement |
| R-42 | verify | should-fix | in-change | delta scenario 'A refused line goes to the notices' has no matrix row | review > absent-row — "A refused line goes to the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-43 | verify | should-fix | in-change | delta scenario 'A refused line of a world that lost the focus' has no matrix row | review > absent-row — "A refused line of a world that lost the focus" | add the row with its covering task or test |  |  | unmet-requirement |
| R-44 | verify | should-fix | in-change | delta scenario 'A refused line after a Reset' has no matrix row | review > absent-row — "A refused line after a Reset" | add the row with its covering task or test |  |  | unmet-requirement |
| R-45 | verify | should-fix | in-change | delta scenario 'A line with no world goes to the notices' has no matrix row | review > absent-row — "A line with no world goes to the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-46 | verify | should-fix | in-change | delta scenario 'A notice shows under the world in focus only' has no matrix row | review > absent-row — "A notice shows under the world in focus only" | add the row with its covering task or test |  |  | unmet-requirement |
| R-47 | verify | should-fix | in-change | delta scenario 'An output that comes later starts with new lines' has no matrix row | review > absent-row — "An output that comes later starts with new lines" | add the row with its covering task or test |  |  | unmet-requirement |
| R-48 | verify | should-fix | in-change | delta scenario 'The key moves the input focus' has no matrix row | review > absent-row — "The key moves the input focus" | add the row with its covering task or test |  |  | unmet-requirement |
| R-49 | verify | should-fix | in-change | delta scenario 'A click moves the input focus' has no matrix row | review > absent-row — "A click moves the input focus" | add the row with its covering task or test |  |  | unmet-requirement |
| R-50 | verify | should-fix | in-change | delta scenario 'One editor' has no matrix row | review > absent-row — "One editor" | add the row with its covering task or test |  |  | unmet-requirement |
| R-51 | verify | should-fix | in-change | delta scenario 'The input focus after a change of the world' has no matrix row | review > absent-row — "The input focus after a change of the world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-52 | verify | should-fix | in-change | delta scenario 'The output above the tabs' has no matrix row | review > absent-row — "The output above the tabs" | add the row with its covering task or test |  |  | unmet-requirement |
| R-53 | verify | should-fix | in-change | delta scenario 'A block beside another' has no matrix row | review > absent-row — "A block beside another" | add the row with its covering task or test |  |  | unmet-requirement |
| R-54 | verify | should-fix | in-change | delta scenario 'The numbers of the lines' has no matrix row | review > absent-row — "The numbers of the lines" | add the row with its covering task or test |  |  | unmet-requirement |
| R-55 | verify | should-fix | in-change | delta scenario 'The editor stops at its max' has no matrix row | review > absent-row — "The editor stops at its max" | add the row with its covering task or test |  |  | unmet-requirement |
| R-56 | verify | should-fix | in-change | delta scenario 'The default max' has no matrix row | review > absent-row — "The default max" | add the row with its covering task or test |  |  | unmet-requirement |
| R-57 | verify | should-fix | in-change | delta scenario 'A reload changes the layout' has no matrix row | review > absent-row — "A reload changes the layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-58 | verify | should-fix | in-change | delta scenario 'A layout with no editor from the server' has no matrix row | review > absent-row — "A layout with no editor from the server" | add the row with its covering task or test |  |  | unmet-requirement |
| R-59 | verify | should-fix | in-change | delta scenario 'A world with its own layout' has no matrix row | review > absent-row — "A world with its own layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-60 | verify | should-fix | in-change | delta scenario 'The focus moves to a world with no entry' has no matrix row | review > absent-row — "The focus moves to a world with no entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-61 | verify | should-fix | in-change | delta scenario 'A layout for a game' has no matrix row | review > absent-row — "A layout for a game" | add the row with its covering task or test |  |  | unmet-requirement |
| R-62 | verify | should-fix | in-change | delta scenario 'The world entry comes before the game entry' has no matrix row | review > absent-row — "The world entry comes before the game entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-63 | verify | should-fix | in-change | delta scenario 'No world in focus' has no matrix row | review > absent-row — "No world in focus" | add the row with its covering task or test |  |  | unmet-requirement |
| R-64 | verify | should-fix | in-change | delta scenario 'A world keeps its text across a change of layout' has no matrix row | review > absent-row — "A world keeps its text across a change of layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-65 | verify | should-fix | in-change | delta scenario 'Two outputs show main' has no matrix row | review > absent-row — "Two outputs show main" | add the row with its covering task or test |  |  | unmet-requirement |
| R-66 | verify | should-fix | in-change | delta scenario 'A line in two streams of one output' has no matrix row | review > absent-row — "A line in two streams of one output" | add the row with its covering task or test |  |  | unmet-requirement |
| R-67 | verify | should-fix | in-change | delta scenario 'A channel with no output' has no matrix row | review > absent-row — "A channel with no output" | add the row with its covering task or test |  |  | unmet-requirement |
| R-68 | verify | should-fix | in-change | delta scenario 'The notice of a stream comes back after a Reset' has no matrix row | review > absent-row — "The notice of a stream comes back after a Reset" | add the row with its covering task or test |  |  | unmet-requirement |
| R-69 | verify | should-fix | in-change | delta scenario 'The notice of a stream goes to the world of the line' has no matrix row | review > absent-row — "The notice of a stream goes to the world of the line" | add the row with its covering task or test |  |  | unmet-requirement |
| R-70 | verify | should-fix | in-change | delta scenario 'The oldest stream gets its notice again' has no matrix row | review > absent-row — "The oldest stream gets its notice again" | add the row with its covering task or test |  |  | unmet-requirement |
| R-71 | verify | should-fix | in-change | delta scenario 'Hide the main output' has no matrix row | review > absent-row — "Hide the main output" | add the row with its covering task or test |  |  | unmet-requirement |
| R-72 | verify | should-fix | in-change | delta scenario 'Hide the only output of the notices' has no matrix row | review > absent-row — "Hide the only output of the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-73 | verify | should-fix | in-change | delta scenario 'Hide a second output of the notices' has no matrix row | review > absent-row — "Hide a second output of the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-74 | verify | should-fix | in-change | delta scenario 'A page from another world' has no matrix row | review > absent-row — "A page from another world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-75 | verify | should-fix | in-change | delta scenario 'Patterns of all worlds' has no matrix row | review > absent-row — "Patterns of all worlds" | add the row with its covering task or test |  |  | unmet-requirement |
| R-76 | verify | should-fix | in-change | delta scenario 'The main output of all worlds' has no matrix row | review > absent-row — "The main output of all worlds" | add the row with its covering task or test |  |  | unmet-requirement |
| R-77 | verify | should-fix | in-change | delta scenario 'The id all' has no matrix row | review > absent-row — "The id all" | add the row with its covering task or test |  |  | unmet-requirement |
| R-78 | verify | should-fix | in-change | delta scenario 'The scope after the place' has no matrix row | review > absent-row — "The scope after the place" | add the row with its covering task or test |  |  | unmet-requirement |
| R-79 | verify | should-fix | in-change | delta scenario 'A place command with the scope' has no matrix row | review > absent-row — "A place command with the scope" | add the row with its covering task or test |  |  | unmet-requirement |
| R-80 | verify | should-fix | in-change | delta scenario 'A world with another layout' has no matrix row | review > absent-row — "A world with another layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-81 | verify | should-fix | in-change | delta scenario 'The default segments' has no matrix row | review > absent-row — "The default segments" | add the row with its covering task or test |  |  | unmet-requirement |
| R-82 | verify | should-fix | in-change | delta scenario 'A narrow terminal' has no matrix row | review > absent-row — "A narrow terminal" | add the row with its covering task or test |  |  | unmet-requirement |
| R-83 | verify | should-fix | in-change | delta scenario 'The typed count' has no matrix row | review > absent-row — "The typed count" | add the row with its covering task or test |  |  | unmet-requirement |
| R-84 | verify | should-fix | in-change | delta scenario 'The state after a disconnect' has no matrix row | review > absent-row — "The state after a disconnect" | add the row with its covering task or test |  |  | unmet-requirement |
| R-85 | verify | should-fix | in-change | delta scenario 'The idle time after a send' has no matrix row | review > absent-row — "The idle time after a send" | add the row with its covering task or test |  |  | unmet-requirement |
| R-86 | verify | should-fix | in-change | delta scenario 'The connected time' has no matrix row | review > absent-row — "The connected time" | add the row with its covering task or test |  |  | unmet-requirement |
| R-87 | verify | should-fix | in-change | delta scenario 'No connected time while disconnected' has no matrix row | review > absent-row — "No connected time while disconnected" | add the row with its covering task or test |  |  | unmet-requirement |
| R-88 | verify | should-fix | in-change | delta scenario 'A tick moves the idle time' has no matrix row | review > absent-row — "A tick moves the idle time" | add the row with its covering task or test |  |  | unmet-requirement |
| R-89 | verify | should-fix | in-change | delta scenario 'No tick without a time segment' has no matrix row | review > absent-row — "No tick without a time segment" | add the row with its covering task or test |  |  | unmet-requirement |
| R-90 | verify | should-fix | in-change | delta scenario 'A layout file in use' has no matrix row | review > absent-row — "A layout file in use" | add the row with its covering task or test |  |  | unmet-requirement |
| R-91 | verify | should-fix | in-change | delta scenario 'A bad layout file at start' has no matrix row | review > absent-row — "A bad layout file at start" | add the row with its covering task or test |  |  | unmet-requirement |
| R-92 | verify | should-fix | in-change | delta scenario 'A file with a built-in name' has no matrix row | review > absent-row — "A file with a built-in name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-93 | verify | should-fix | in-change | delta scenario 'An unknown field of a layout file' has no matrix row | review > absent-row — "An unknown field of a layout file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-94 | verify | should-fix | in-change | delta scenario 'The device names another layout' has no matrix row | review > absent-row — "The device names another layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-95 | verify | should-fix | in-change | delta scenario 'A layout that does not exist' has no matrix row | review > absent-row — "A layout that does not exist" | add the row with its covering task or test |  |  | unmet-requirement |
| R-96 | verify | should-fix | in-change | delta scenario 'A change to a layout file changes the revision' has no matrix row | review > absent-row — "A change to a layout file changes the revision" | add the row with its covering task or test |  |  | unmet-requirement |
| R-97 | verify | should-fix | in-change | delta scenario 'The list with one player layout' has no matrix row | review > absent-row — "The list with one player layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-98 | verify | should-fix | in-change | delta scenario 'The list with a bad layout file' has no matrix row | review > absent-row — "The list with a bad layout file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-99 | verify | should-fix | in-change | delta scenario 'A save writes the file' has no matrix row | review > absent-row — "A save writes the file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-100 | verify | should-fix | in-change | delta scenario 'A save of a bad layout' has no matrix row | review > absent-row — "A save of a bad layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-101 | verify | should-fix | in-change | delta scenario 'A save with a built-in name' has no matrix row | review > absent-row — "A save with a built-in name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-102 | verify | should-fix | in-change | delta scenario 'A save with a bad name' has no matrix row | review > absent-row — "A save with a bad name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-103 | verify | should-fix | in-change | delta scenario 'A save with the name of two dots' has no matrix row | review > absent-row — "A save with the name of two dots" | add the row with its covering task or test |  |  | unmet-requirement |
| R-104 | verify | should-fix | in-change | delta scenario 'A refused save writes no layout file' has no matrix row | review > absent-row — "A refused save writes no layout file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-105 | verify | should-fix | in-change | delta scenario 'A refused edit of a built-in layout writes no layout file' has no matrix row | review > absent-row — "A refused edit of a built-in layout writes no layout file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-106 | verify | should-fix | in-change | delta scenario 'A write to a linked device file' has no matrix row | review > absent-row — "A write to a linked device file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-107 | verify | should-fix | in-change | delta scenario 'A link to a directory' has no matrix row | review > absent-row — "A link to a directory" | add the row with its covering task or test |  |  | unmet-requirement |
| R-108 | verify | should-fix | in-change | delta scenario 'A link to nothing' has no matrix row | review > absent-row — "A link to nothing" | add the row with its covering task or test |  |  | unmet-requirement |
| R-109 | verify | should-fix | in-change | delta scenario 'A refused call makes no directory' has no matrix row | review > absent-row — "A refused call makes no directory" | add the row with its covering task or test |  |  | unmet-requirement |
| R-110 | verify | should-fix | in-change | delta scenario 'A save that makes a good layer bad' has no matrix row | review > absent-row — "A save that makes a good layer bad" | add the row with its covering task or test |  |  | unmet-requirement |
| R-111 | verify | should-fix | in-change | delta scenario 'A write keeps the permissions' has no matrix row | review > absent-row — "A write keeps the permissions" | add the row with its covering task or test |  |  | unmet-requirement |
| R-112 | verify | should-fix | in-change | delta scenario 'An error holds no line of the file' has no matrix row | review > absent-row — "An error holds no line of the file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-113 | verify | should-fix | in-change | delta scenario 'A save stores the lines as mu writes them' has no matrix row | review > absent-row — "A save stores the lines as mu writes them" | add the row with its covering task or test |  |  | unmet-requirement |
| R-114 | verify | should-fix | in-change | delta scenario 'A device file with a comment' has no matrix row | review > absent-row — "A device file with a comment" | add the row with its covering task or test |  |  | unmet-requirement |
| R-115 | verify | should-fix | in-change | delta scenario 'No device file' has no matrix row | review > absent-row — "No device file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-116 | verify | should-fix | in-change | delta scenario 'An unknown layout' has no matrix row | review > absent-row — "An unknown layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-117 | verify | should-fix | in-change | delta scenario 'A bad device layer' has no matrix row | review > absent-row — "A bad device layer" | add the row with its covering task or test |  |  | unmet-requirement |
| R-118 | verify | should-fix | in-change | delta scenario 'A use from the command line' has no matrix row | review > absent-row — "A use from the command line" | add the row with its covering task or test |  |  | unmet-requirement |
| R-119 | verify | should-fix | in-change | delta scenario 'The picture of classic' has no matrix row | review > absent-row — "The picture of classic" | add the row with its covering task or test |  |  | unmet-requirement |
| R-120 | verify | should-fix | in-change | delta scenario 'The picture of default' has no matrix row | review > absent-row — "The picture of default" | add the row with its covering task or test |  |  | unmet-requirement |
| R-121 | verify | should-fix | in-change | delta scenario 'An edit of a built-in layout' has no matrix row | review > absent-row — "An edit of a built-in layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-122 | verify | should-fix | in-change | delta scenario 'A bad edit' has no matrix row | review > absent-row — "A bad edit" | add the row with its covering task or test |  |  | unmet-requirement |
| R-123 | verify | should-fix | in-change | delta scenario 'Describe gives each block' has no matrix row | review > absent-row — "Describe gives each block" | add the row with its covering task or test |  |  | unmet-requirement |
| R-124 | verify | should-fix | in-change | delta scenario 'Describe of an unknown layout' has no matrix row | review > absent-row — "Describe of an unknown layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-125 | verify | should-fix | in-change | delta scenario 'A device adds an entry' has no matrix row | review > absent-row — "A device adds an entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-126 | verify | should-fix | in-change | delta scenario 'A device replaces an entry' has no matrix row | review > absent-row — "A device replaces an entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-127 | verify | should-fix | in-change | delta scenario 'An entry for a world that the server does not have' has no matrix row | review > absent-row — "An entry for a world that the server does not have" | add the row with its covering task or test |  |  | unmet-requirement |
| R-128 | verify | should-fix | in-change | delta scenario 'A change to the layout file of an entry changes the revision' has no matrix row | review > absent-row — "A change to the layout file of an entry changes the revision" | add the row with its covering task or test |  |  | unmet-requirement |
| R-129 | verify | should-fix | in-change | delta scenario 'A key with two slashes' has no matrix row | review > absent-row — "A key with two slashes" | add the row with its covering task or test |  |  | unmet-requirement |
| R-130 | verify | should-fix | in-change | delta scenario 'An entry with a layout that does not exist' has no matrix row | review > absent-row — "An entry with a layout that does not exist" | add the row with its covering task or test |  |  | unmet-requirement |
| R-131 | verify | should-fix | in-change | delta scenario 'A use for one world' has no matrix row | review > absent-row — "A use for one world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-132 | verify | should-fix | in-change | delta scenario 'A use for a game' has no matrix row | review > absent-row — "A use for a game" | add the row with its covering task or test |  |  | unmet-requirement |
| R-133 | verify | should-fix | in-change | delta scenario 'Forget the layout of a world' has no matrix row | review > absent-row — "Forget the layout of a world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-134 | verify | should-fix | in-change | delta scenario 'Forget an entry that is not there' has no matrix row | review > absent-row — "Forget an entry that is not there" | add the row with its covering task or test |  |  | unmet-requirement |
| R-135 | verify | should-fix | in-change | delta scenario 'Forget an entry that is not there, in each form of the file' has no matrix row | review > absent-row — "Forget an entry that is not there, in each form of the file" | add the row with its covering task or test |  |  | unmet-requirement |
| R-136 | verify | should-fix | in-change | delta scenario 'A use with a bad world id' has no matrix row | review > absent-row — "A use with a bad world id" | add the row with its covering task or test |  |  | unmet-requirement |
| R-137 | verify | should-fix | in-change | delta scenario 'An edit of the built-in layout of one world' has no matrix row | review > absent-row — "An edit of the built-in layout of one world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-138 | verify | should-fix | in-change | delta scenario 'Three lines' has no matrix row | review > absent-row — "Three lines" | add the row with its covering task or test |  |  | unmet-requirement |
| R-139 | verify | should-fix | in-change | delta scenario 'More rows than the limit' has no matrix row | review > absent-row — "More rows than the limit" | add the row with its covering task or test |  |  | unmet-requirement |
| R-140 | verify | should-fix | in-change | delta scenario 'A short terminal' has no matrix row | review > absent-row — "A short terminal" | add the row with its covering task or test |  |  | unmet-requirement |
| R-141 | verify | should-fix | in-change | delta scenario 'A terminal of 17 rows' has no matrix row | review > absent-row — "A terminal of 17 rows" | add the row with its covering task or test |  |  | unmet-requirement |
| R-142 | verify | should-fix | in-change | delta scenario 'A terminal of 3 rows' has no matrix row | review > absent-row — "A terminal of 3 rows" | add the row with its covering task or test |  |  | unmet-requirement |
| R-143 | verify | should-fix | in-change | delta scenario 'A terminal of 1 row' has no matrix row | review > absent-row — "A terminal of 1 row" | add the row with its covering task or test |  |  | unmet-requirement |
| R-144 | verify | should-fix | in-change | delta scenario 'Back to one row' has no matrix row | review > absent-row — "Back to one row" | add the row with its covering task or test |  |  | unmet-requirement |
| R-145 | verify | should-fix | in-change | delta scenario 'The cursor after typing' has no matrix row | review > absent-row — "The cursor after typing" | add the row with its covering task or test |  |  | unmet-requirement |
| R-146 | verify | should-fix | in-change | delta scenario 'The cursor on a wrapped row after a wide grapheme' has no matrix row | review > absent-row — "The cursor on a wrapped row after a wide grapheme" | add the row with its covering task or test |  |  | unmet-requirement |
| R-147 | verify | should-fix | in-change | delta scenario 'The cursor after a full row' has no matrix row | review > absent-row — "The cursor after a full row" | add the row with its covering task or test |  |  | unmet-requirement |
| R-148 | verify | should-fix | in-change | delta scenario 'Add the notices' has no matrix row | review > absent-row — "Add the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-149 | verify | should-fix | in-change | delta scenario 'Move the tabs' has no matrix row | review > absent-row — "Move the tabs" | add the row with its covering task or test |  |  | unmet-requirement |
| R-150 | verify | should-fix | in-change | delta scenario 'A bad sentence' has no matrix row | review > absent-row — "A bad sentence" | add the row with its covering task or test |  |  | unmet-requirement |
| R-151 | verify | should-fix | in-change | delta scenario 'Hide the tabs' has no matrix row | review > absent-row — "Hide the tabs" | add the row with its covering task or test |  |  | unmet-requirement |
| R-152 | verify | should-fix | in-change | delta scenario 'The editor stays' has no matrix row | review > absent-row — "The editor stays" | add the row with its covering task or test |  |  | unmet-requirement |
| R-153 | verify | should-fix | in-change | delta scenario 'Hide a second editor' has no matrix row | review > absent-row — "Hide a second editor" | add the row with its covering task or test |  |  | unmet-requirement |
| R-154 | verify | should-fix | in-change | delta scenario 'Resize the notices' has no matrix row | review > absent-row — "Resize the notices" | add the row with its covering task or test |  |  | unmet-requirement |
| R-155 | verify | should-fix | in-change | delta scenario 'A size of the first block' has no matrix row | review > absent-row — "A size of the first block" | add the row with its covering task or test |  |  | unmet-requirement |
| R-156 | verify | should-fix | in-change | delta scenario 'List the plan' has no matrix row | review > absent-row — "List the plan" | add the row with its covering task or test |  |  | unmet-requirement |
| R-157 | verify | should-fix | in-change | delta scenario 'Insert in the middle' has no matrix row | review > absent-row — "Insert in the middle" | add the row with its covering task or test |  |  | unmet-requirement |
| R-158 | verify | should-fix | in-change | delta scenario 'Edit a line by its id' has no matrix row | review > absent-row — "Edit a line by its id" | add the row with its covering task or test |  |  | unmet-requirement |
| R-159 | verify | should-fix | in-change | delta scenario 'Delete a line that others need' has no matrix row | review > absent-row — "Delete a line that others need" | add the row with its covering task or test |  |  | unmet-requirement |
| R-160 | verify | should-fix | in-change | delta scenario 'Arrange mode writes the plan again' has no matrix row | review > absent-row — "Arrange mode writes the plan again" | add the row with its covering task or test |  |  | unmet-requirement |
| R-161 | verify | should-fix | in-change | delta scenario 'A resize changes one line' has no matrix row | review > absent-row — "A resize changes one line" | add the row with its covering task or test |  |  | unmet-requirement |
| R-162 | verify | should-fix | in-change | delta scenario 'A hide of an anchor writes the plan again' has no matrix row | review > absent-row — "A hide of an anchor writes the plan again" | add the row with its covering task or test |  |  | unmet-requirement |
| R-163 | verify | should-fix | in-change | delta scenario 'A drag to the left' has no matrix row | review > absent-row — "A drag to the left" | add the row with its covering task or test |  |  | unmet-requirement |
| R-164 | verify | should-fix | in-change | delta scenario 'A drag past the smallest pane' has no matrix row | review > absent-row — "A drag past the smallest pane" | add the row with its covering task or test |  |  | unmet-requirement |
| R-165 | verify | should-fix | in-change | delta scenario 'A selection beside a divider' has no matrix row | review > absent-row — "A selection beside a divider" | add the row with its covering task or test |  |  | unmet-requirement |
| R-166 | verify | should-fix | in-change | delta scenario 'The letters' has no matrix row | review > absent-row — "The letters" | add the row with its covering task or test |  |  | unmet-requirement |
| R-167 | verify | should-fix | in-change | delta scenario 'Typing in arrange mode' has no matrix row | review > absent-row — "Typing in arrange mode" | add the row with its covering task or test |  |  | unmet-requirement |
| R-168 | verify | should-fix | in-change | delta scenario 'The tabs go below the output' has no matrix row | review > absent-row — "The tabs go below the output" | add the row with its covering task or test |  |  | unmet-requirement |
| R-169 | verify | should-fix | in-change | delta scenario 'A refused stack' has no matrix row | review > absent-row — "A refused stack" | add the row with its covering task or test |  |  | unmet-requirement |
| R-170 | verify | should-fix | in-change | delta scenario 'Add the statusline' has no matrix row | review > absent-row — "Add the statusline" | add the row with its covering task or test |  |  | unmet-requirement |
| R-171 | verify | should-fix | in-change | delta scenario 'Undo' has no matrix row | review > absent-row — "Undo" | add the row with its covering task or test |  |  | unmet-requirement |
| R-172 | verify | should-fix | in-change | delta scenario 'A letter bound to undo still picks' has no matrix row | review > absent-row — "A letter bound to undo still picks" | add the row with its covering task or test |  |  | unmet-requirement |
| R-173 | verify | should-fix | in-change | delta scenario 'Enter with no change' has no matrix row | review > absent-row — "Enter with no change" | add the row with its covering task or test |  |  | unmet-requirement |
| R-174 | verify | should-fix | in-change | delta scenario 'Esc restores' has no matrix row | review > absent-row — "Esc restores" | add the row with its covering task or test |  |  | unmet-requirement |
| R-175 | verify | should-fix | in-change | delta scenario 'A command that changes nothing' has no matrix row | review > absent-row — "A command that changes nothing" | add the row with its covering task or test |  |  | unmet-requirement |
| R-176 | verify | should-fix | in-change | delta scenario 'A drag back to its start' has no matrix row | review > absent-row — "A drag back to its start" | add the row with its covering task or test |  |  | unmet-requirement |
| R-177 | verify | should-fix | in-change | delta scenario 'A save from a built-in layout' has no matrix row | review > absent-row — "A save from a built-in layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-178 | verify | should-fix | in-change | delta scenario 'A save to a player layout' has no matrix row | review > absent-row — "A save to a player layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-179 | verify | should-fix | in-change | delta scenario 'A second client gets the change' has no matrix row | review > absent-row — "A second client gets the change" | add the row with its covering task or test |  |  | unmet-requirement |
| R-180 | verify | should-fix | in-change | delta scenario 'A new configuration ends arrange mode' has no matrix row | review > absent-row — "A new configuration ends arrange mode" | add the row with its covering task or test |  |  | unmet-requirement |
| R-181 | verify | should-fix | in-change | delta scenario 'A new configuration ends a drag' has no matrix row | review > absent-row — "A new configuration ends a drag" | add the row with its covering task or test |  |  | unmet-requirement |
| R-182 | verify | should-fix | in-change | delta scenario 'The same configuration keeps arrange mode' has no matrix row | review > absent-row — "The same configuration keeps arrange mode" | add the row with its covering task or test |  |  | unmet-requirement |
| R-183 | verify | should-fix | in-change | delta scenario 'A failed save ends arrange mode' has no matrix row | review > absent-row — "A failed save ends arrange mode" | add the row with its covering task or test |  |  | unmet-requirement |
| R-184 | verify | should-fix | in-change | delta scenario 'A focus move ends arrange mode' has no matrix row | review > absent-row — "A focus move ends arrange mode" | add the row with its covering task or test |  |  | unmet-requirement |
| R-185 | verify | should-fix | in-change | delta scenario 'A focus move ends a drag' has no matrix row | review > absent-row — "A focus move ends a drag" | add the row with its covering task or test |  |  | unmet-requirement |
| R-186 | verify | should-fix | in-change | delta scenario 'The server refuses' has no matrix row | review > absent-row — "The server refuses" | add the row with its covering task or test |  |  | unmet-requirement |
| R-187 | verify | should-fix | in-change | delta scenario 'The last good layout comes back' has no matrix row | review > absent-row — "The last good layout comes back" | add the row with its covering task or test |  |  | unmet-requirement |
| R-188 | verify | should-fix | in-change | delta scenario 'A change after a failed save' has no matrix row | review > absent-row — "A change after a failed save" | add the row with its covering task or test |  |  | unmet-requirement |
| R-189 | verify | should-fix | in-change | delta scenario 'Use a built-in layout' has no matrix row | review > absent-row — "Use a built-in layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-190 | verify | should-fix | in-change | delta scenario 'Save under a name' has no matrix row | review > absent-row — "Save under a name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-191 | verify | should-fix | in-change | delta scenario 'A save over a built-in name' has no matrix row | review > absent-row — "A save over a built-in name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-192 | verify | should-fix | in-change | delta scenario 'A save from the built-in layout of one world' has no matrix row | review > absent-row — "A save from the built-in layout of one world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-193 | verify | should-fix | in-change | delta scenario 'The other world keeps its layout' has no matrix row | review > absent-row — "The other world keeps its layout" | add the row with its covering task or test |  |  | unmet-requirement |
| R-194 | verify | should-fix | in-change | delta scenario 'A name that is too long' has no matrix row | review > absent-row — "A name that is too long" | add the row with its covering task or test |  |  | unmet-requirement |
| R-195 | verify | should-fix | in-change | delta scenario 'A device with a built-in name' has no matrix row | review > absent-row — "A device with a built-in name" | add the row with its covering task or test |  |  | unmet-requirement |
| R-196 | verify | should-fix | in-change | delta scenario 'A layout for this world' has no matrix row | review > absent-row — "A layout for this world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-197 | verify | should-fix | in-change | delta scenario 'Remove the layout of this world' has no matrix row | review > absent-row — "Remove the layout of this world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-198 | verify | should-fix | in-change | delta scenario 'An unknown layout for this world' has no matrix row | review > absent-row — "An unknown layout for this world" | add the row with its covering task or test |  |  | unmet-requirement |
| R-199 | verify | should-fix | in-change | delta scenario 'A use behind an entry' has no matrix row | review > absent-row — "A use behind an entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-200 | verify | should-fix | in-change | delta scenario 'The next layout of a world entry' has no matrix row | review > absent-row — "The next layout of a world entry" | add the row with its covering task or test |  |  | unmet-requirement |
| R-201 | verify | should-fix | in-change | lens verify reported partial, gaps: 7 | review > lens-status — "verify partial" | rerun the lens or accept the gap in the review |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-21 | blocker | accepted | Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  |
| R-30 | blocker | accepted | Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | full | d17a22651839a9e20f0a3dbe8248110c13480248 | ac1f10f2d6fa003135d701c8d6ae3ff3cf73b618616d49b364c229b82b97a9af |  | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | follow-up | 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777 | bc6894d451c71dee5d7195235b3fdc7a8704ff413ad91e936ae2fcca89cc03ea |  | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | c9d8d7d4a01a04ef2df57211173b92e669fd2f9a | 4125eaad71d6fdecd675c7af5c6bc2b02b144e48721e33624b8b4e0a7efade2a | 225b4f7ad062 | changes-requested | 181 | 0 | 0 | 0 |  |

## Judge

judge: 12 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The fields of a client layer | not graded |  | osr-verify reported partial | 3 |
| An output shows the lines of its id | not graded |  | osr-verify reported partial | 3 |
| A line stays in the output where it arrived | not graded |  | osr-verify reported partial | 3 |
| One editor has the input focus | not graded |  | osr-verify reported partial | 3 |
| A layout is a plan of numbered lines | not graded |  | osr-verify reported partial | 3 |
| The editor grows with its text | not graded |  | osr-verify reported partial | 3 |
| The built-in layouts | MET | crates/mu-config/src/layout/solve.rs:446 — "solve_with(layout, area, rows_of, 1, outputs > 1)"; crates/mu-cli/tests/client.rs:1876 — "assert_eq!(rules, [1, 20, 22], "{}", client.contents());"; crates/mu-cli/tests/layout.rs:66 — "assert_eq!(names, ["default (built-in)"], "{text}");"; crates/mu-cli/tests/config_store.rs:1079 — "one_line_with(&output, &["clients/global.toml", "classic"]);" |  | 3 |
| The client draws dividers and title rows | MET | crates/mu-tui/src/view.rs:252 — "frame.render_widget(Paragraph::new(title_row(model, pane)), rect(row));"; crates/mu-tui/tests/app.rs:2499 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);"; crates/mu-tui/tests/app.rs:2491 — "assert_eq!(block_rows(&mut app, "main"), ["Welcome, aria."]);" |  | 3 |
| The client applies a new layout live | not graded |  | osr-verify reported partial | 3 |
| The client checks the layout that it gets | not graded |  | osr-verify reported partial | 3 |
| The client draws the layout of the world in focus | not graded |  | osr-verify reported partial | 3 |
| A line shows in each output that matches it | not graded |  | osr-verify reported partial | 3 |
| A stream with no output gets one notice | not graded |  | osr-verify reported partial | 3 |
| The client remembers a limited number of streams with no output | not graded |  | osr-verify reported partial | 3 |
| A layout always keeps main and the notices | not graded |  | osr-verify reported partial | 3 |
| An output can show the streams of all worlds | not graded |  | osr-verify reported partial | 3 |
| A world sends a line by its own layout | not graded |  | osr-verify reported partial | 3 |
| A rule lies between each two panes | MET | crates/mu-config/src/layout/solve.rs:380 — "if size > 0 && placed && end - at > gap {"; crates/mu-tui/src/view.rs:55 — "for cell in mu_config::layout::rule_cells(solved, Area::new(area.width, area.height)) {"; crates/mu-cli/tests/client.rs:1893 — ".all(\|(index, mark)\| *mark == if index == 55 { '┬' } else { '─' }),"; crates/mu-cli/tests/client.rs:1918 — "(edges, rows[0].contains('─'), rows[23].contains('─'))," |  | 3 |
| The statusline shows two lists of segments | not graded |  | osr-verify reported partial | 3 |
| The segments of the statusline | not graded |  | osr-verify reported partial | 3 |
| No world in focus | not graded |  | osr-verify reported partial | 3 |
| The times count each second | not graded |  | osr-verify reported partial | 3 |
| Each part of the chrome has a style | MET | crates/mu-tui/src/view.rs:391 — "(format!("[{label}]"), Part::TabFocus)"; crates/mu-tui/src/view.rs:344 — "Paragraph::new(text).style(model.part(Part::Statusline)),"; crates/mu-cli/tests/client.rs:3279 — ".all(\|look\| look.fg == rgb(127, 132, 142) && !look.bold),"; crates/mu-cli/tests/client.rs:3353 — "look.fg == vt100::Color::Default && look.bg == vt100::Color::Default && !look.italic" |  | 3 |
| The built-in theme | MET | crates/mu-config/src/theme.rs:332 — "(Part::TabFocus, style("#61afef", true, false)),"; crates/mu-cli/src/config_verb.rs:168 — "let _ = writeln!(text, "{path} = {value} # {}", source(&path));"; crates/mu-cli/tests/config_store.rs:1356 — ""theme.tab-focus.fg = \\"#61afef\\" # default","; crates/mu-cli/tests/client.rs:3371 — ".filter(\|(_, look)\| look.bg != vt100::Color::Default)" |  | 3 |
| The theme table sets each field of a style | MET | crates/mu-server/src/store.rs:661 — ".map(move \|field\| format!("{THEME_TABLE}.{part}.{field}"))"; crates/mu-cli/tests/config_store.rs:1375 — ""theme.tab-focus.bold = false # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:3387 — "look.fg == vt100::Color::Idx(2) && look.bold && look.underline" |  | 3 |
| The values of a color | MET | crates/mu-config/src/theme.rs:204 — "if digits.len() != 6 \|\| !digits.bytes().all(\|byte\| byte.is_ascii_hexdigit()) {"; crates/mu-config/src/theme.rs:182 — "ThemeValue::Int(index) => u8::try_from(*index)"; crates/mu-cli/tests/client.rs:3401 — "look.fg == vt100::Color::Idx(244)"; crates/mu-cli/tests/client.rs:3432 — "look.fg == vt100::Color::Default && look.bold" |  | 3 |
| A bad theme makes its layer bad | MET | crates/mu-config/src/layer.rs:200 — "Theme::from_table(theme)?;"; crates/mu-config/src/theme.rs:382 — ".map_err(\|error\| (path(name, Some(field)), error))?;"; crates/mu-cli/tests/config_store.rs:1385 — "one_line_with(&output, &["clients/global.toml", path]);"; crates/mu-cli/tests/config_store.rs:1395 — "bad_theme("[theme.tab]\\nblink = true\\n", "theme.tab.blink").await;" |  | 3 |
| A terminal without 24-bit color gets the closest indexed color | MET | crates/mu-tui/src/theme.rs:20 — "anstyle_lossy::rgb_to_xterm(anstyle::RgbColor(red, green, blue)).index(),"; crates/mu-tui/src/pane.rs:75 — "truecolor: anstyle_query::truecolor(),"; crates/mu-cli/tests/client.rs:3441 — "look.fg == vt100::Color::Idx(75)"; crates/mu-cli/tests/client.rs:3461 — "look.fg == vt100::Color::Idx(6)" |  | 3 |
| The client applies a new theme live | MET | crates/mu-tui/src/config.rs:87 — "Ok(theme) => self.theme = theme,"; crates/mu-cli/tests/client.rs:3477 — "look.fg == vt100::Color::Idx(5)" |  | 3 |
| The layout files | not graded |  | osr-verify reported partial | 3 |
| The layout field names the layout in use | not graded |  | osr-verify reported partial | 3 |
| ListLayouts gives every layout | not graded |  | osr-verify reported partial | 3 |
| SaveLayout writes a layout file | not graded |  | osr-verify reported partial | 3 |
| A write checks first, and keeps links and permissions | not graded |  | osr-verify reported partial | 3 |
| UseLayout sets the layout of a device | not graded |  | osr-verify reported partial | 3 |
| UseLayout refuses what it cannot apply | not graded |  | osr-verify reported partial | 3 |
| An attached client gets a saved layout | not graded |  | osr-verify reported partial | 3 |
| mu layout prints layouts | not graded |  | osr-verify reported partial | 3 |
| EditLayout refuses what it cannot save | not graded |  | osr-verify reported partial | 3 |
| DescribeLayout gives the panes of a layout | not graded |  | osr-verify reported partial | 3 |
| The world layouts table names a layout for a world | not graded |  | osr-verify reported partial | 3 |
| A bad world layouts entry | not graded |  | osr-verify reported partial | 3 |
| UseLayout can set the layout of one world | not graded |  | osr-verify reported partial | 3 |
| EditLayout of a built-in layout can name a world | not graded |  | osr-verify reported partial | 3 |
| The terminal cursor is at the insertion point | not graded |  | osr-verify reported partial | 3 |
| The place command puts a block on the screen | not graded |  | osr-verify reported partial | 3 |
| The pane commands hide and resize a block | not graded |  | osr-verify reported partial | 3 |
| The plan commands list and edit the lines | not graded |  | osr-verify reported partial | 3 |
| A change keeps the other lines of the plan | not graded |  | osr-verify reported partial | 3 |
| A drag of a divider resizes two panes | not graded |  | osr-verify reported partial | 3 |
| A drag inside a pane still selects text | not graded |  | osr-verify reported partial | 3 |
| Arrange mode marks each block | not graded |  | osr-verify reported partial | 3 |
| Arrange mode moves a block with three keys | not graded |  | osr-verify reported partial | 3 |
| Arrange mode adds, hides and resizes | not graded |  | osr-verify reported partial | 3 |
| Enter saves and Esc restores | not graded |  | osr-verify reported partial | 3 |
| Each finished change saves the layout | not graded |  | osr-verify reported partial | 3 |
| A new configuration ends an edit of the layout | not graded |  | osr-verify reported partial | 3 |
| A failed save puts the layout of the server back | not graded |  | osr-verify reported partial | 3 |
| The layout commands choose and name a layout | not graded |  | osr-verify reported partial | 3 |
| The name of a layout saved from a built-in layout | not graded |  | osr-verify reported partial | 3 |
| The layout here command sets the layout of one world | not graded |  | osr-verify reported partial | 3 |
| A drag of a rule of rows resizes two panes | MET | crates/mu-tui/src/update.rs:601 — "border.line.holds(column, row)"; crates/mu-tui/src/update.rs:657 — "let at = (i32::from(line) + i32::from(at) - i32::from(from)).max(0);"; crates/mu-tui/tests/app.rs:3235 — "(rules[1] - 4, true),"; crates/mu-tui/tests/app.rs:3290 — "assert_eq!((effects, app.layout().lines()), (vec![], before));" |  | 3 |
| The active rule shows the accent | MET | crates/mu-tui/src/view.rs:89 — ".find(\|border\| border.line.holds(column, row) && movable(model, border))"; crates/mu-tui/src/view.rs:79 — "border.dir == dragged.dir"; crates/mu-cli/tests/client.rs:3549 — "look.fg == ACCENT && look.bold"; crates/mu-cli/tests/client.rs:3619 — "cell.contents() == "─" && look.fg == ACCENT && look.bold" |  | 3 |
| The screen has three parts | MET | crates/mu-tui/src/view.rs:356 — "vec![Span::styled("no worlds", tab)]"; crates/mu-tui/tests/app.rs:180 — "assert_eq!(screen[19..22], ["", RULE, "look"]);"; crates/mu-tui/tests/app.rs:201 — "assert_eq!(top(&mut app), "[alpha/aria] alpha/bea alpha-2/cy");"; crates/mu-cli/tests/client.rs:3488 — "&& rows.iter().any(\|row\| row.contains("No worlds yet"))" |  | 3 |
| The top row is the tabs block | MET | crates/mu-tui/src/view.rs:334 — "frame.render_widget(Paragraph::new(top_row(model)), rect(row));"; crates/mu-cli/tests/client.rs:1930 — "client.rows()[0].starts_with("[alpha/aria]")," |  | 3 |
| A hint with no world | MET | crates/mu-tui/src/view.rs:259 — "&& model.worlds.is_empty()"; crates/mu-cli/tests/client.rs:3496 — "let hint = \|look: &Look\| look.fg == rgb(127, 132, 142) && look.italic;"; crates/mu-tui/tests/app.rs:3598 — "assert_eq!((before, rows_with(&mut app, "No worlds yet")), (1, 0));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 3 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 3 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 3 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 3 |
| The defaults with their source | crates/mu-cli/tests/config_store.rs: the_defaults_with_their_source | covered | pass | 3 |
| No background | crates/mu-cli/tests/client.rs: no_background | covered | pass | 3 |
| A device changes one field | crates/mu-cli/tests/config_store.rs: a_device_changes_one_field | covered | pass | 3 |
| The client draws the merged style | crates/mu-cli/tests/client.rs: the_client_draws_the_merged_style | covered | pass | 3 |
| An index | crates/mu-cli/tests/client.rs: an_index | covered | pass | 3 |
| Upper-case digits | crates/mu-cli/tests/client.rs: upper_case_digits | covered | pass | 3 |
| The default color | crates/mu-cli/tests/client.rs: the_default_color | covered | pass | 3 |
| An unknown part | crates/mu-cli/tests/config_store.rs: an_unknown_part | covered | pass | 3 |
| An unknown field of a theme | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_a_theme | covered | pass | 3 |
| A bad color | crates/mu-cli/tests/config_store.rs: a_bad_color | covered | pass | 3 |
| An index out of range | crates/mu-cli/tests/config_store.rs: an_index_out_of_range | covered | pass | 3 |
| An attribute that is not a boolean | crates/mu-cli/tests/config_store.rs: an_attribute_that_is_not_a_boolean | covered | pass | 3 |
| No COLORTERM | crates/mu-cli/tests/client.rs: no_colorterm | covered | pass | 3 |
| 24bit | crates/mu-cli/tests/client.rs: colorterm_24bit | covered | pass | 3 |
| A name stays a name | crates/mu-cli/tests/client.rs: a_name_stays_a_name | covered | pass | 3 |
| A reload changes a color | crates/mu-cli/tests/client.rs: a_reload_changes_a_color | covered | pass | 3 |
| The joins of a rule | crates/mu-cli/tests/client.rs: the_joins_of_a_rule | covered | pass | 3 |
| No rule on the outer edge | crates/mu-cli/tests/client.rs: no_rule_on_the_outer_edge | covered | pass | 3 |
| A drag of the rule up | crates/mu-tui/tests/app.rs: a_drag_of_the_rule_up | covered | pass | 3 |
| A press on a rule with no move | crates/mu-tui/tests/app.rs: a_press_on_a_rule_with_no_move | covered | pass | 3 |
| A rule that no drag can move | crates/mu-tui/tests/app.rs: a_rule_that_no_drag_can_move | covered | pass | 3 |
| Hover over a divider | crates/mu-cli/tests/client.rs: hover_over_a_divider | covered | pass | 3 |
| The mouse moves away | crates/mu-cli/tests/client.rs: the_mouse_moves_away | covered | pass | 3 |
| Hover over a rule that no drag can move | crates/mu-cli/tests/client.rs: hover_over_a_rule_that_no_drag_can_move | covered | pass | 3 |
| The rule of a drag | crates/mu-cli/tests/client.rs: the_rule_of_a_drag | covered | pass | 3 |
| The hint | crates/mu-cli/tests/client.rs: the_hint | covered | pass | 3 |
| The hint goes | crates/mu-tui/tests/app.rs: the_hint_goes | covered | pass | 3 |
| The first view | crates/mu-tui/tests/app.rs: the_first_view | covered | pass | 3 |
| The order of the worlds | crates/mu-tui/tests/app.rs: world_order | covered | pass | 3 |
| No worlds | crates/mu-cli/tests/client.rs: no_worlds | covered | pass | 3 |
| The default layout puts the tabs first | crates/mu-cli/tests/client.rs: the_default_layout_puts_the_tabs_first | covered | pass | 3 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 3 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 3 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 3 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 3 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 3 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | covered | pass | 3 |
| Two text panes | crates/mu-tui/tests/app.rs: two_text_panes | covered | pass | 3 |
| One text pane has no title row | crates/mu-tui/tests/app.rs: one_text_pane_has_no_title_row | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 213 --json milestone,projectItems`
- exit 0: `rg -n 'italic' openspec/changes/client-chrome/tasks.md`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked && mise run deny`
- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test config_store --test layout --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-config --test layout --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_picture_of_each_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test config_store --locked`
- exit 0: `mise run docs:check`
- exit 100: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test update -E 'test(=a_bad_theme_from_the_server_keeps_the_last)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app -E 'test(=a_plain_theme_draws_plain_chrome)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app -E 'test(=the_hint_goes)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 100: `cargo nextest run -p mu-tui --test screen --test app --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 1: `rg -n 'Verdict' openspec/changes/client-chrome/review.md`
- exit 1: `gh pr view --json body`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_stays_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_changes_a_color)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_index)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=colorterm_24bit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_divider)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_rule_that_no_drag_can_move)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_colorterm)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_rule_on_the_outer_edge)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_color)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_layout_puts_the_tabs_first)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_hint)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_joins_of_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_mouse_moves_away)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rule_of_a_drag)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=upper_case_digits)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_color)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_attribute_that_is_not_a_boolean)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_index_out_of_range)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_a_theme)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_part)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_with_their_source)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_of_the_rule_up)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_press_on_a_rule_with_no_move)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rule_that_no_drag_can_move)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_pane_has_no_title_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_first_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_goes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_text_panes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=world_order)'`

## Dropped

None.

## Lens notes

- verify: D3 says that preview calls rule_cells. preview calls the private joins (solve.rs:573), and rule_cells is a wrapper around the same function. So one join algorithm serves both, as the goal asks.
- verify: The heading The editor grows with its text names one requirement in client-layout and another in input-editor. A grade by heading alone cannot tell them apart.
- verify: The scenario A game line keeps its colors sets [theme.title], but the default layout has no title row. So the theme of that scenario never draws on the screen. The test follows the scenario, and the no_background test also checks the background of every cell.
- verify: The verification runs 23 and 24 exited 1 because review.md has no verdict yet and no pull request exists. Task 9.1 is this review, so it is no finding. Task 9.2 is ver-1.
- verify: Every MET grade rests on the passed runs 17 to 19 and 21 of the client suite, the passed runs of mu-tui, mu-config and config_store, and a read of each cited assertion.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/config-store/spec.md","Scenario: A use from the command line"],"**WHEN** the user runs `mu layout use status --device laptop` in another terminal"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The scenario A use from the command line still runs mu layout use status, a name that D1 removes. The use fails, and the THEN still holds because default already ends with the statusline. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page records the chrome: one built-in layout, rules of one cell, a configurable theme, and no style that the user cannot see in a test or a screenshot."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | The What Changes item of the decision page has no requirement in the delta specs. Only D10 and task 8.1 carry it. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Scenario: No tick without a time segment"],"**GIVEN** a model with the layout `default`"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.66 | The scenario No tick without a time segment now uses default. Under D1 that layout holds the statusline, and the default right segments hold idle, so the requirement asks for a tick and the THEN cannot hold. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D7: Hover and drag state in the model"],"While `Model::drag` holds a border, that border is active, and the hover does not count. `view` draws the cells of the active border's line with `rule-active`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.63 | D7 draws the line of the border that Model::drag holds. That Border is the copy taken at the press and is never solved again, so after a move the accent stays on the old row and the rule at its new row is drawn in rule. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: The defaults with their source"],"**THEN** stdout holds `theme.tab-focus.fg = \\"#61afef\\"` and `theme.tab-focus.bold = true`, each with the source `default`"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | No decision or task changes render of mu config show, which prints only FIELD_PATHS, world-layouts and keys. D4 adds the theme paths to the store only, so no theme line reaches stdout. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A run of the client by hand on a real terminal becomes an acceptance step of this change, with screenshots in the pull request."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.70 | The What Changes item of the by-hand run has no requirement in the delta specs. Only D9 and task 9.2 carry it. |
| R-7 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D5: The reply carries the theme as text"],"The client reads each value with `toml` and checks it with `Color::parse` and the checks of D4."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D5 has the client read each theme value with toml, but mu-tui has no toml dependency and the boundary test allows none. Task 1.6 adds only the anstyle crates to the row of mu-tui, so task 6.2 breaks the boundary test. |
| R-8 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`ClientLayer` gets `theme: Option<BTreeMap<String, BTreeMap<String, toml::Value>>>`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? blocker 0.83 | D4 puts toml::Value into ClientLayer, which derives Eq, as do State and ClientPart of the store. toml 1.2.3 derives only PartialEq for Value, so task 4.2 does not compile as designed. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-config/src/layout/solve.rs",360] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I1 names solve.rs as its enforcement point, but split pushes a divider whenever any cell is left, even when the next part then gets 0 cells. At a height of 2 the default layout puts the rule on the last row. No task changes split, and Not covered wrongly says the rules go with the panes. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: The style of a game line is never changed by the theme."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I6 is tested only with a game line that is red by SGR. The null case, a line with no SGR, is untested. A pane or title style that spreads over the pane area would change only unstyled cells, and the red line would still pass. No background excludes game lines. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`u8::from_str_radix` reads the digits, so no parser library is needed."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D4 reads the hex digits with u8::from_str_radix, which accepts a leading plus sign, so #+f+f+f parses as a color (probed: from_str_radix of +f gives Ok(15)). No planned test of Color::parse passes a sign. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"a string of a name or of `#` and six hexadecimal digits, or an integer from 0 to 255"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | A string of # and six bytes that holds a non-ASCII character, such as #aéaaa, has the byte length of a good color. If Color::parse slices it in byte pairs, the server panics while it checks a layer (probed: slicing [1..3] panics). No planned test passes non-ASCII text. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-theme/spec.md","Requirement: The values of a color"],"an integer from 0 to 255: that index of the 256-color table"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The index range 0 to 255 is tested only at 244 and at 256. A TOML integer of -1, and the top value 255, have no test. A check of i <= 255 followed by a cast to u8 passes every planned test and takes -1 as 255. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Hover and drag state in the model"],"It finds the `Border` whose `line` holds the cell of the mouse and stores its index in `Model::hover`, or none."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D7 keeps the hovered border as an index into the solved borders, but no task clears or re-finds it when the layout changes by a reload, a focus move, an arrange edit or a resize. The old index then lights another rule, or points past the end of the list, until the mouse moves again. The drag has this reset (config.rs:91); the hover has none and no test. |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",901] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 5.1 proves the scenario An unknown field of client-theme with the test an_unknown_field in config_store.rs. That file already has an_unknown_field, which checks a layer with colour and never touches theme.tab.blink. So the task passes by name with the theme check missing. |
| R-16 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The client draws the theme"],"`the_hint_goes` in `crates/mu-tui/tests/app.rs` pass. Verify with `cargo nextest run -p mu-tui -p mu-cli --test client --locked`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 6.4 names the_hint_goes in crates/mu-tui/tests/app.rs, but its Verify command selects only the test target client. Cargo then builds no target of mu-tui, so the command passes without running the test of the scenario The hint goes. |
| R-17 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The reply carries the theme as text"],"If a value fails the check, the client keeps its last theme."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The bad-reply edge of D5, a theme value that fails the check, has its test a_bad_theme_from_the_server_keeps_the_last in crates/mu-tui/tests/update.rs. The Verify of task 6.2 selects only the test target client, so it never runs that test. |
| R-18 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"Enforced: review alone. Test: none: a test cannot list the colors that the code does not use."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I5 has review as its only enforcement and no test, but one test can enforce it: a theme of defaults. With each part set to fg and bg default and every attribute false, a draw function that sets a fixed color leaves a cell that is not plain. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The client maps a theme color to a ratatui color"],"If `anstyle_query::truecolor` reads only `COLORTERM`, the client uses it. Otherwise the client compares the value with `truecolor` and `24bit` itself."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | D6 and task 1.3 leave open whether anstyle_query::truecolor reads only COLORTERM. The locked anstyle-query 1.1.5 already answers it: it compares COLORTERM with truecolor and 24bit, as the spec asks. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The step-down to the 256-color table keeps the colors close. The user can set `COLORTERM`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.67 | The risk of a missing COLORTERM is mitigated by the user setting COLORTERM, but no task documents that. Task 5.2 documents only the theme table. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","9. Checks of the whole change"],"9.2 Run the client by hand in Rex and in Ghostty on macOS (design.md D9): two fake worlds, no world, a terminal of 40 columns"] | accepted | ticket: none; reason: Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  | operator override | severity? should-fix 0.77 | Task 9.2 is not done: the by-hand run in Rex and Ghostty with screenshots in the pull request. Its verification run gh pr view --json body exited 1. |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The client draws the theme"],"Make sure that the existing tests of `client.rs` pass. Verify with `cargo nextest run -p mu-cli --test client --locked`."] | fixed | 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  | severity? should-fix 0.66 | The test suite client.rs fails some of the time. Two of the six recorded runs of cargo nextest run -p mu-cli --test client exited 100: the Verify of task 6.1 and the Verify of task 7.1. Both tasks are ticked anyway. A likely cause is a_notice_in_an_output_of_all_worlds. attached_env waits only for the top row no worlds, and that row shows under the default layout too, before the layout of the reply applies. A line sent then stays in main, so the right pane never gets it. The five single runs of that test passed, so this cause is not proven. |
| R-23 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: the scenario \\"No rule on the outer edge\\" in `crates/mu-cli/tests/layout.rs`."] | fixed | f4afdec98b5e67d562a543f52415d60229f4b74f | 3 |  | severity? should-fix 0.83 | The Test of I1 names the scenario No rule on the outer edge in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is no_rule_on_the_outer_edge in crates/mu-cli/tests/client.rs. The property tests of I1 in crates/mu-config/tests/layout.rs exist. |
| R-24 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: the scenario \\"The joins of a rule\\" in `crates/mu-cli/tests/layout.rs`, and the snapshot tests of `mu layout show`."] | fixed | f4afdec98b5e67d562a543f52415d60229f4b74f | 3 |  | severity? should-fix 0.86 | The Test of I3 names the scenario The joins of a rule in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is the_joins_of_a_rule in crates/mu-cli/tests/client.rs. |
| R-25 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"and draws a layout with a divider, a hover and no world."] | fixed | e5b5d9b372d2849a69f13811ab3a9e02e72ba462 | 3 |  |  | I5 says that its test draws a layout with a divider, a hover and no world. a_plain_theme_draws_plain_chrome has two worlds and no hover, so it never draws the hint or a rule in rule-active. A fixed color in the hint path or in the accent path of draw_rules still passes it. |
| R-26 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3208] | fixed | 620184074775e5b66e68ce3dead50ad47a4c30af | 3 |  |  | The test of the scenario A world with another layout still gives beta/bryn the removed name classic. The scenario gives it the layout default. The entry is now dropped as a name of no good layout, so the test runs the fallback path. It never runs an entry that names default. Task 2.2 asked for each such old name to move. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-cli --test client --locked"] | fixed | 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-tui --test screen --test app --locked && cargo nextest run -p mu-cli --test client --locked"] | fixed | 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"rg -n 'Verdict' openspec/changes/client-chrome/review.md"] | fixed | f4afdec98b5e67d562a543f52415d60229f4b74f | 3 |  |  | a verification run failed and matches no matrix row: exit 1 |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"gh pr view --json body"] | accepted | ticket: none; reason: Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-31 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A server table"] |  |  |  |  |  | delta scenario 'A server table' has no matrix row |
| R-32 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field"] |  |  |  |  |  | delta scenario 'An unknown field' has no matrix row |
| R-33 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Not TOML"] |  |  |  |  |  | delta scenario 'Not TOML' has no matrix row |
| R-34 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A file that cannot be read"] |  |  |  |  |  | delta scenario 'A file that cannot be read' has no matrix row |
| R-35 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The three new fields"] |  |  |  |  |  | delta scenario 'The three new fields' has no matrix row |
| R-36 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout table"] |  |  |  |  |  | delta scenario 'A layout table' has no matrix row |
| R-37 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field of tabs"] |  |  |  |  |  | delta scenario 'An unknown field of tabs' has no matrix row |
| R-38 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world layouts table"] |  |  |  |  |  | delta scenario 'A world layouts table' has no matrix row |
| R-39 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"One output shows the notices too"] |  |  |  |  |  | delta scenario 'One output shows the notices too' has no matrix row |
| R-40 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output for the notices"] |  |  |  |  |  | delta scenario 'An output for the notices' has no matrix row |
| R-41 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output with no stream yet"] |  |  |  |  |  | delta scenario 'An output with no stream yet' has no matrix row |
| R-42 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line goes to the notices"] |  |  |  |  |  | delta scenario 'A refused line goes to the notices' has no matrix row |
| R-43 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line of a world that lost the focus"] |  |  |  |  |  | delta scenario 'A refused line of a world that lost the focus' has no matrix row |
| R-44 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line after a Reset"] |  |  |  |  |  | delta scenario 'A refused line after a Reset' has no matrix row |
| R-45 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A line with no world goes to the notices"] |  |  |  |  |  | delta scenario 'A line with no world goes to the notices' has no matrix row |
| R-46 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A notice shows under the world in focus only"] |  |  |  |  |  | delta scenario 'A notice shows under the world in focus only' has no matrix row |
| R-47 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output that comes later starts with new lines"] |  |  |  |  |  | delta scenario 'An output that comes later starts with new lines' has no matrix row |
| R-48 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The key moves the input focus"] |  |  |  |  |  | delta scenario 'The key moves the input focus' has no matrix row |
| R-49 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A click moves the input focus"] |  |  |  |  |  | delta scenario 'A click moves the input focus' has no matrix row |
| R-50 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"One editor"] |  |  |  |  |  | delta scenario 'One editor' has no matrix row |
| R-51 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The input focus after a change of the world"] |  |  |  |  |  | delta scenario 'The input focus after a change of the world' has no matrix row |
| R-52 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The output above the tabs"] |  |  |  |  |  | delta scenario 'The output above the tabs' has no matrix row |
| R-53 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A block beside another"] |  |  |  |  |  | delta scenario 'A block beside another' has no matrix row |
| R-54 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The numbers of the lines"] |  |  |  |  |  | delta scenario 'The numbers of the lines' has no matrix row |
| R-55 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The editor stops at its max"] |  |  |  |  |  | delta scenario 'The editor stops at its max' has no matrix row |
| R-56 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The default max"] |  |  |  |  |  | delta scenario 'The default max' has no matrix row |
| R-57 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A reload changes the layout"] |  |  |  |  |  | delta scenario 'A reload changes the layout' has no matrix row |
| R-58 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout with no editor from the server"] |  |  |  |  |  | delta scenario 'A layout with no editor from the server' has no matrix row |
| R-59 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world with its own layout"] |  |  |  |  |  | delta scenario 'A world with its own layout' has no matrix row |
| R-60 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The focus moves to a world with no entry"] |  |  |  |  |  | delta scenario 'The focus moves to a world with no entry' has no matrix row |
| R-61 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout for a game"] |  |  |  |  |  | delta scenario 'A layout for a game' has no matrix row |
| R-62 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The world entry comes before the game entry"] |  |  |  |  |  | delta scenario 'The world entry comes before the game entry' has no matrix row |
| R-63 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No world in focus"] |  |  |  |  |  | delta scenario 'No world in focus' has no matrix row |
| R-64 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world keeps its text across a change of layout"] |  |  |  |  |  | delta scenario 'A world keeps its text across a change of layout' has no matrix row |
| R-65 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Two outputs show main"] |  |  |  |  |  | delta scenario 'Two outputs show main' has no matrix row |
| R-66 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A line in two streams of one output"] |  |  |  |  |  | delta scenario 'A line in two streams of one output' has no matrix row |
| R-67 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A channel with no output"] |  |  |  |  |  | delta scenario 'A channel with no output' has no matrix row |
| R-68 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The notice of a stream comes back after a Reset"] |  |  |  |  |  | delta scenario 'The notice of a stream comes back after a Reset' has no matrix row |
| R-69 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The notice of a stream goes to the world of the line"] |  |  |  |  |  | delta scenario 'The notice of a stream goes to the world of the line' has no matrix row |
| R-70 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The oldest stream gets its notice again"] |  |  |  |  |  | delta scenario 'The oldest stream gets its notice again' has no matrix row |
| R-71 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the main output"] |  |  |  |  |  | delta scenario 'Hide the main output' has no matrix row |
| R-72 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the only output of the notices"] |  |  |  |  |  | delta scenario 'Hide the only output of the notices' has no matrix row |
| R-73 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide a second output of the notices"] |  |  |  |  |  | delta scenario 'Hide a second output of the notices' has no matrix row |
| R-74 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A page from another world"] |  |  |  |  |  | delta scenario 'A page from another world' has no matrix row |
| R-75 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Patterns of all worlds"] |  |  |  |  |  | delta scenario 'Patterns of all worlds' has no matrix row |
| R-76 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The main output of all worlds"] |  |  |  |  |  | delta scenario 'The main output of all worlds' has no matrix row |
| R-77 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The id all"] |  |  |  |  |  | delta scenario 'The id all' has no matrix row |
| R-78 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The scope after the place"] |  |  |  |  |  | delta scenario 'The scope after the place' has no matrix row |
| R-79 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A place command with the scope"] |  |  |  |  |  | delta scenario 'A place command with the scope' has no matrix row |
| R-80 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world with another layout"] |  |  |  |  |  | delta scenario 'A world with another layout' has no matrix row |
| R-81 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The default segments"] |  |  |  |  |  | delta scenario 'The default segments' has no matrix row |
| R-82 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A narrow terminal"] |  |  |  |  |  | delta scenario 'A narrow terminal' has no matrix row |
| R-83 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The typed count"] |  |  |  |  |  | delta scenario 'The typed count' has no matrix row |
| R-84 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The state after a disconnect"] |  |  |  |  |  | delta scenario 'The state after a disconnect' has no matrix row |
| R-85 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The idle time after a send"] |  |  |  |  |  | delta scenario 'The idle time after a send' has no matrix row |
| R-86 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The connected time"] |  |  |  |  |  | delta scenario 'The connected time' has no matrix row |
| R-87 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No connected time while disconnected"] |  |  |  |  |  | delta scenario 'No connected time while disconnected' has no matrix row |
| R-88 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A tick moves the idle time"] |  |  |  |  |  | delta scenario 'A tick moves the idle time' has no matrix row |
| R-89 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No tick without a time segment"] |  |  |  |  |  | delta scenario 'No tick without a time segment' has no matrix row |
| R-90 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout file in use"] |  |  |  |  |  | delta scenario 'A layout file in use' has no matrix row |
| R-91 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad layout file at start"] |  |  |  |  |  | delta scenario 'A bad layout file at start' has no matrix row |
| R-92 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A file with a built-in name"] |  |  |  |  |  | delta scenario 'A file with a built-in name' has no matrix row |
| R-93 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field of a layout file"] |  |  |  |  |  | delta scenario 'An unknown field of a layout file' has no matrix row |
| R-94 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The device names another layout"] |  |  |  |  |  | delta scenario 'The device names another layout' has no matrix row |
| R-95 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout that does not exist"] |  |  |  |  |  | delta scenario 'A layout that does not exist' has no matrix row |
| R-96 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change to a layout file changes the revision"] |  |  |  |  |  | delta scenario 'A change to a layout file changes the revision' has no matrix row |
| R-97 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The list with one player layout"] |  |  |  |  |  | delta scenario 'The list with one player layout' has no matrix row |
| R-98 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The list with a bad layout file"] |  |  |  |  |  | delta scenario 'The list with a bad layout file' has no matrix row |
| R-99 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save writes the file"] |  |  |  |  |  | delta scenario 'A save writes the file' has no matrix row |
| R-100 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save of a bad layout"] |  |  |  |  |  | delta scenario 'A save of a bad layout' has no matrix row |
| R-101 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with a built-in name"] |  |  |  |  |  | delta scenario 'A save with a built-in name' has no matrix row |
| R-102 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with a bad name"] |  |  |  |  |  | delta scenario 'A save with a bad name' has no matrix row |
| R-103 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with the name of two dots"] |  |  |  |  |  | delta scenario 'A save with the name of two dots' has no matrix row |
| R-104 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused save writes no layout file"] |  |  |  |  |  | delta scenario 'A refused save writes no layout file' has no matrix row |
| R-105 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused edit of a built-in layout writes no layout file"] |  |  |  |  |  | delta scenario 'A refused edit of a built-in layout writes no layout file' has no matrix row |
| R-106 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A write to a linked device file"] |  |  |  |  |  | delta scenario 'A write to a linked device file' has no matrix row |
| R-107 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A link to a directory"] |  |  |  |  |  | delta scenario 'A link to a directory' has no matrix row |
| R-108 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A link to nothing"] |  |  |  |  |  | delta scenario 'A link to nothing' has no matrix row |
| R-109 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused call makes no directory"] |  |  |  |  |  | delta scenario 'A refused call makes no directory' has no matrix row |
| R-110 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save that makes a good layer bad"] |  |  |  |  |  | delta scenario 'A save that makes a good layer bad' has no matrix row |
| R-111 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A write keeps the permissions"] |  |  |  |  |  | delta scenario 'A write keeps the permissions' has no matrix row |
| R-112 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An error holds no line of the file"] |  |  |  |  |  | delta scenario 'An error holds no line of the file' has no matrix row |
| R-113 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save stores the lines as mu writes them"] |  |  |  |  |  | delta scenario 'A save stores the lines as mu writes them' has no matrix row |
| R-114 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device file with a comment"] |  |  |  |  |  | delta scenario 'A device file with a comment' has no matrix row |
| R-115 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No device file"] |  |  |  |  |  | delta scenario 'No device file' has no matrix row |
| R-116 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown layout"] |  |  |  |  |  | delta scenario 'An unknown layout' has no matrix row |
| R-117 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad device layer"] |  |  |  |  |  | delta scenario 'A bad device layer' has no matrix row |
| R-118 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use from the command line"] |  |  |  |  |  | delta scenario 'A use from the command line' has no matrix row |
| R-119 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The picture of classic"] |  |  |  |  |  | delta scenario 'The picture of classic' has no matrix row |
| R-120 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The picture of default"] |  |  |  |  |  | delta scenario 'The picture of default' has no matrix row |
| R-121 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An edit of a built-in layout"] |  |  |  |  |  | delta scenario 'An edit of a built-in layout' has no matrix row |
| R-122 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad edit"] |  |  |  |  |  | delta scenario 'A bad edit' has no matrix row |
| R-123 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Describe gives each block"] |  |  |  |  |  | delta scenario 'Describe gives each block' has no matrix row |
| R-124 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Describe of an unknown layout"] |  |  |  |  |  | delta scenario 'Describe of an unknown layout' has no matrix row |
| R-125 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device adds an entry"] |  |  |  |  |  | delta scenario 'A device adds an entry' has no matrix row |
| R-126 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device replaces an entry"] |  |  |  |  |  | delta scenario 'A device replaces an entry' has no matrix row |
| R-127 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An entry for a world that the server does not have"] |  |  |  |  |  | delta scenario 'An entry for a world that the server does not have' has no matrix row |
| R-128 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change to the layout file of an entry changes the revision"] |  |  |  |  |  | delta scenario 'A change to the layout file of an entry changes the revision' has no matrix row |
| R-129 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A key with two slashes"] |  |  |  |  |  | delta scenario 'A key with two slashes' has no matrix row |
| R-130 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An entry with a layout that does not exist"] |  |  |  |  |  | delta scenario 'An entry with a layout that does not exist' has no matrix row |
| R-131 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use for one world"] |  |  |  |  |  | delta scenario 'A use for one world' has no matrix row |
| R-132 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use for a game"] |  |  |  |  |  | delta scenario 'A use for a game' has no matrix row |
| R-133 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget the layout of a world"] |  |  |  |  |  | delta scenario 'Forget the layout of a world' has no matrix row |
| R-134 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget an entry that is not there"] |  |  |  |  |  | delta scenario 'Forget an entry that is not there' has no matrix row |
| R-135 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget an entry that is not there, in each form of the file"] |  |  |  |  |  | delta scenario 'Forget an entry that is not there, in each form of the file' has no matrix row |
| R-136 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use with a bad world id"] |  |  |  |  |  | delta scenario 'A use with a bad world id' has no matrix row |
| R-137 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An edit of the built-in layout of one world"] |  |  |  |  |  | delta scenario 'An edit of the built-in layout of one world' has no matrix row |
| R-138 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Three lines"] |  |  |  |  |  | delta scenario 'Three lines' has no matrix row |
| R-139 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"More rows than the limit"] |  |  |  |  |  | delta scenario 'More rows than the limit' has no matrix row |
| R-140 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A short terminal"] |  |  |  |  |  | delta scenario 'A short terminal' has no matrix row |
| R-141 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 17 rows"] |  |  |  |  |  | delta scenario 'A terminal of 17 rows' has no matrix row |
| R-142 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 3 rows"] |  |  |  |  |  | delta scenario 'A terminal of 3 rows' has no matrix row |
| R-143 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 1 row"] |  |  |  |  |  | delta scenario 'A terminal of 1 row' has no matrix row |
| R-144 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Back to one row"] |  |  |  |  |  | delta scenario 'Back to one row' has no matrix row |
| R-145 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor after typing"] |  |  |  |  |  | delta scenario 'The cursor after typing' has no matrix row |
| R-146 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor on a wrapped row after a wide grapheme"] |  |  |  |  |  | delta scenario 'The cursor on a wrapped row after a wide grapheme' has no matrix row |
| R-147 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor after a full row"] |  |  |  |  |  | delta scenario 'The cursor after a full row' has no matrix row |
| R-148 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Add the notices"] |  |  |  |  |  | delta scenario 'Add the notices' has no matrix row |
| R-149 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Move the tabs"] |  |  |  |  |  | delta scenario 'Move the tabs' has no matrix row |
| R-150 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad sentence"] |  |  |  |  |  | delta scenario 'A bad sentence' has no matrix row |
| R-151 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the tabs"] |  |  |  |  |  | delta scenario 'Hide the tabs' has no matrix row |
| R-152 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The editor stays"] |  |  |  |  |  | delta scenario 'The editor stays' has no matrix row |
| R-153 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide a second editor"] |  |  |  |  |  | delta scenario 'Hide a second editor' has no matrix row |
| R-154 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Resize the notices"] |  |  |  |  |  | delta scenario 'Resize the notices' has no matrix row |
| R-155 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A size of the first block"] |  |  |  |  |  | delta scenario 'A size of the first block' has no matrix row |
| R-156 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"List the plan"] |  |  |  |  |  | delta scenario 'List the plan' has no matrix row |
| R-157 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Insert in the middle"] |  |  |  |  |  | delta scenario 'Insert in the middle' has no matrix row |
| R-158 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Edit a line by its id"] |  |  |  |  |  | delta scenario 'Edit a line by its id' has no matrix row |
| R-159 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Delete a line that others need"] |  |  |  |  |  | delta scenario 'Delete a line that others need' has no matrix row |
| R-160 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Arrange mode writes the plan again"] |  |  |  |  |  | delta scenario 'Arrange mode writes the plan again' has no matrix row |
| R-161 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A resize changes one line"] |  |  |  |  |  | delta scenario 'A resize changes one line' has no matrix row |
| R-162 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A hide of an anchor writes the plan again"] |  |  |  |  |  | delta scenario 'A hide of an anchor writes the plan again' has no matrix row |
| R-163 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag to the left"] |  |  |  |  |  | delta scenario 'A drag to the left' has no matrix row |
| R-164 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag past the smallest pane"] |  |  |  |  |  | delta scenario 'A drag past the smallest pane' has no matrix row |
| R-165 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A selection beside a divider"] |  |  |  |  |  | delta scenario 'A selection beside a divider' has no matrix row |
| R-166 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The letters"] |  |  |  |  |  | delta scenario 'The letters' has no matrix row |
| R-167 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Typing in arrange mode"] |  |  |  |  |  | delta scenario 'Typing in arrange mode' has no matrix row |
| R-168 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The tabs go below the output"] |  |  |  |  |  | delta scenario 'The tabs go below the output' has no matrix row |
| R-169 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused stack"] |  |  |  |  |  | delta scenario 'A refused stack' has no matrix row |
| R-170 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Add the statusline"] |  |  |  |  |  | delta scenario 'Add the statusline' has no matrix row |
| R-171 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Undo"] |  |  |  |  |  | delta scenario 'Undo' has no matrix row |
| R-172 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A letter bound to undo still picks"] |  |  |  |  |  | delta scenario 'A letter bound to undo still picks' has no matrix row |
| R-173 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Enter with no change"] |  |  |  |  |  | delta scenario 'Enter with no change' has no matrix row |
| R-174 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Esc restores"] |  |  |  |  |  | delta scenario 'Esc restores' has no matrix row |
| R-175 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A command that changes nothing"] |  |  |  |  |  | delta scenario 'A command that changes nothing' has no matrix row |
| R-176 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag back to its start"] |  |  |  |  |  | delta scenario 'A drag back to its start' has no matrix row |
| R-177 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save from a built-in layout"] |  |  |  |  |  | delta scenario 'A save from a built-in layout' has no matrix row |
| R-178 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save to a player layout"] |  |  |  |  |  | delta scenario 'A save to a player layout' has no matrix row |
| R-179 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A second client gets the change"] |  |  |  |  |  | delta scenario 'A second client gets the change' has no matrix row |
| R-180 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A new configuration ends arrange mode"] |  |  |  |  |  | delta scenario 'A new configuration ends arrange mode' has no matrix row |
| R-181 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A new configuration ends a drag"] |  |  |  |  |  | delta scenario 'A new configuration ends a drag' has no matrix row |
| R-182 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The same configuration keeps arrange mode"] |  |  |  |  |  | delta scenario 'The same configuration keeps arrange mode' has no matrix row |
| R-183 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A failed save ends arrange mode"] |  |  |  |  |  | delta scenario 'A failed save ends arrange mode' has no matrix row |
| R-184 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A focus move ends arrange mode"] |  |  |  |  |  | delta scenario 'A focus move ends arrange mode' has no matrix row |
| R-185 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A focus move ends a drag"] |  |  |  |  |  | delta scenario 'A focus move ends a drag' has no matrix row |
| R-186 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The server refuses"] |  |  |  |  |  | delta scenario 'The server refuses' has no matrix row |
| R-187 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The last good layout comes back"] |  |  |  |  |  | delta scenario 'The last good layout comes back' has no matrix row |
| R-188 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change after a failed save"] |  |  |  |  |  | delta scenario 'A change after a failed save' has no matrix row |
| R-189 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Use a built-in layout"] |  |  |  |  |  | delta scenario 'Use a built-in layout' has no matrix row |
| R-190 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Save under a name"] |  |  |  |  |  | delta scenario 'Save under a name' has no matrix row |
| R-191 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save over a built-in name"] |  |  |  |  |  | delta scenario 'A save over a built-in name' has no matrix row |
| R-192 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save from the built-in layout of one world"] |  |  |  |  |  | delta scenario 'A save from the built-in layout of one world' has no matrix row |
| R-193 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The other world keeps its layout"] |  |  |  |  |  | delta scenario 'The other world keeps its layout' has no matrix row |
| R-194 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A name that is too long"] |  |  |  |  |  | delta scenario 'A name that is too long' has no matrix row |
| R-195 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device with a built-in name"] |  |  |  |  |  | delta scenario 'A device with a built-in name' has no matrix row |
| R-196 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout for this world"] |  |  |  |  |  | delta scenario 'A layout for this world' has no matrix row |
| R-197 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Remove the layout of this world"] |  |  |  |  |  | delta scenario 'Remove the layout of this world' has no matrix row |
| R-198 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown layout for this world"] |  |  |  |  |  | delta scenario 'An unknown layout for this world' has no matrix row |
| R-199 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use behind an entry"] |  |  |  |  |  | delta scenario 'A use behind an entry' has no matrix row |
| R-200 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The next layout of a world entry"] |  |  |  |  |  | delta scenario 'The next layout of a world entry' has no matrix row |
| R-201 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"verify partial"] |  |  |  |  |  | lens verify reported partial, gaps: 7 |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 80e2083114cbebaaf811b0cb2c373a85d210f9ae |
| Cargo.toml | 211c769a12b764d23a97e5315eca8d1194cf0259 |
| crates/mu-cli/src/config_verb.rs | aa34551f989c13bf4ca1ac487ec044b0d160d1b4 |
| crates/mu-cli/tests/client.rs | 313f0e3003d35f87a2eecc2974859dbe25eda164 |
| crates/mu-cli/tests/config_store.rs | b31a3456bc8f980f05d0c4f416b2b9481dab61c1 |
| crates/mu-cli/tests/layout.rs | 989d85df59a3df134f8a6b8253265a2ac8a2ccf6 |
| crates/mu-cli/tests/support/mod.rs | 8974789cd8eb7640a2f27dc12ecc8bb275d8f07b |
| crates/mu-cli/tests/support/process.rs | f8a321764d35aeab02918e73fb8fcc0f6d3d6839 |
| crates/mu-cli/tests/workspace_boundary.rs | 1233fca35adfceddf20f2b52bc7056edb4c0401e |
| crates/mu-config/Cargo.toml | e9aa332f0fce212130b33509f3045bdf81e8f894 |
| crates/mu-config/src/layer.rs | 4c7c39f6a06d81b9a2d593b9ef19b8f3e6117425 |
| crates/mu-config/src/layout/builtin.rs | 7a7406f7c84e1ad7cc58ae4925a5f5d38de0253e |
| crates/mu-config/src/layout/change.rs | 67fef533d7b44f25adc42479f113166bab02139b |
| crates/mu-config/src/layout/mod.rs | b91cd5c42d0d97d12a8a57db636efb55d11f398a |
| crates/mu-config/src/layout/solve.rs | 9c07f7eafc691bbc47b2cac597cb5267a35180a8 |
| crates/mu-config/src/lib.rs | 8dbe8f88de5445d65ca02b92c41937d47fe8d85e |
| crates/mu-config/src/theme.rs | 4f8ff36cbe7c40180b9c066efd61c21833f5790a |
| crates/mu-config/tests/layer.rs | 990c4d693a300c5bcab3707a5bd70e0549379ce9 |
| crates/mu-config/tests/layout.rs | 886f8a75b537828e57719e62b58a1b1713f2d269 |
| crates/mu-config/tests/names.rs | 6c4781720a15174f981ad4c25cc65de23d24a954 |
| crates/mu-config/tests/theme.rs | 848f958fd891f6c8776ed4fd4f7d7f2adb9cb2be |
| crates/mu-proto/proto/mu/v1/portal.proto | 8e337e5271200ac7eea5d9713261dcc4a5484737 |
| crates/mu-server/src/service.rs | db16c3647e2e5fd712bd750f422addd5ecf68ea5 |
| crates/mu-server/src/store.rs | 17b018677770bbf0b44010056e405c85153f5ea1 |
| crates/mu-server/tests/store.rs | d88f5ef02a94b4ce3601a3dea03a5ae977b172bb |
| crates/mu-tui/Cargo.toml | cf4fc1f209334ba5df3aa4dfdcb12d97c78fe89d |
| crates/mu-tui/src/config.rs | ab303ae9f38ce57fdfd8c99505f50d3e80669721 |
| crates/mu-tui/src/lib.rs | ceed866f2063862219fc2c413d72c9eee792f398 |
| crates/mu-tui/src/model.rs | 03624bb460a45e896facfcc94b02079315d9d777 |
| crates/mu-tui/src/pane.rs | 9ca8bd5e21b834337b410158ddfdf1d462446090 |
| crates/mu-tui/src/screen.rs | 7650e91910ad49682fb43021263535b0aa67c8fb |
| crates/mu-tui/src/theme.rs | f31615c375d4296a4b57fffb2265d5741840fa3d |
| crates/mu-tui/src/update.rs | e1cb871c9533dbdb5a1b0bafafe173c1d84ab9c8 |
| crates/mu-tui/src/view.rs | d12772b0a26c6aeaa7038e1dbbe9e7d7800a9e3e |
| crates/mu-tui/tests/app.rs | 2d0a3a8e7cff895b01c6b38a2476974ff73ec1e1 |
| crates/mu-tui/tests/arrange.rs | dc1fc969750fbf1de2c0f35c23dc0f34751187c3 |
| crates/mu-tui/tests/editor.rs | 15977fe556fe45f46cc2eaea72652e0ccede6897 |
| crates/mu-tui/tests/keymap.rs | 84b5f79f9362cf6f40c94e55c5c9dcc9cbb5ee78 |
| crates/mu-tui/tests/pane.rs | 4f66c335a5597e82f31d419ede664242bdf1d5af |
| crates/mu-tui/tests/screen.rs | a1b74cbbbf84e8281a9bdda771ee1ee158f175bb |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | c7e2d323f7d9f0232007388c740a5a98d099dce7 |
| crates/mu-tui/tests/snapshots/app__the_picture_of_each_built_in_layout.snap | 993bdd3e04addc9d9dad79290525ae051b5feb5e |
| crates/mu-tui/tests/support/mod.rs | 24b59aeddda23c4ddbbdf5ae0a06118970b34bd7 |
| crates/mu-tui/tests/update.rs | 85cf9a3b12f9f0298bc8f8b7dec66b18b2531081 |
| docs/src/content/docs/architecture/terminal-client.mdx | 7a00eb942784c50b6f9327a38ad433f4356d85e6 |
| docs/src/content/docs/decisions/client-chrome.md | e2e6c566276caafad4d76cacccd53af124b19101 |
| docs/src/content/docs/decisions/layout-model.md | 42aa0931517ae3de6083b6d2b7a12f91896e55ca |
| docs/src/content/docs/guides/client.md | 9b9629f60c761001b00c2a9e12be123b3a5fa347 |
| docs/src/content/docs/guides/configuration.md | aa94261780c7edce6791038f20f8b4eabd2a9da3 |
| docs/src/content/docs/guides/first-run.md | e02f026cba40f9c49d19c8409ed9dc215cb57ca3 |
| docs/src/content/docs/guides/layouts.md | 30c8adf1463db2e9bbd7c05ae80cf591df3f5466 |
| docs/src/content/docs/guides/telemetry.md | 1e94810ddfaa77aa129284b2fb21e4a69421bab7 |
| openspec/changes/client-chrome/.openspec.yaml | 4e6d15301d953b0885cbde1ec8a01796120d3dde |
| openspec/changes/client-chrome/clarify.md | 487f1410b0c2db0ff083431c9ad35bd298dc0786 |
| openspec/changes/client-chrome/design.md | f592f745dde21909344d83f1f5ccd9f29dce5d75 |
| openspec/changes/client-chrome/proposal.md | 63ea589eda15fc8e9b96980b406905ed2c154d18 |
| openspec/changes/client-chrome/specs/client-config/spec.md | b6886aeb9d06542eb25de17e41437a0e13ae2dd8 |
| openspec/changes/client-chrome/specs/client-layout/spec.md | 482c440eef7b15f4680260b0da9d3d4905a5aa60 |
| openspec/changes/client-chrome/specs/client-statusline/spec.md | 37cf0a134c247098cc18715999e5b246e043d19e |
| openspec/changes/client-chrome/specs/client-theme/spec.md | b8bb6d5e558e35d120da5d4cb1cfe7ba57794bb6 |
| openspec/changes/client-chrome/specs/config-store/spec.md | 294bd8fb3beecfe62ca015033260ac31687166b2 |
| openspec/changes/client-chrome/specs/input-editor/spec.md | 37b2d14b96688149dc34bd2243e8fee15f8c1fd8 |
| openspec/changes/client-chrome/specs/layout-editing/spec.md | 648f76d6482e94af1de87c7fe673b4a9b7a309d7 |
| openspec/changes/client-chrome/specs/terminal-client/spec.md | d29576cafa711a0f2f35af4170b6cb343a48ae86 |
| openspec/changes/client-chrome/tasks.md | sha256:ec0f4cf2f4c09aa153659de2fc671c954722738e222b24cce2bc6ca932f10295 |
| openspec/review.json | absent |

## Plan review (2026-11-27)

Verdict approve at head 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
