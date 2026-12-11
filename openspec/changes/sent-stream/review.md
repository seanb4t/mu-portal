---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-11T18:18:28+00:00
head: bf49d98707cbf253534e7a6330944b4eba5ddab8
round: 1
next_id: 14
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
| The client shows sent lines in their own stream `sent` | goal | The echo of a send is in the stream sent; Lines show their source; The echo line shows each line of a pose; The echo field sets the echo line |
| not in the output `main` | goal | An output shows the lines of its id; The echo of a send is in the stream sent |
| The client puts the echo of each sent line in a new stream, `sent`. The output `main` does not show `sent`, so by default no pane shows the echo. | what-changes | The echo of a send is in the stream sent; An output shows the lines of its id; Lines show their source; The echo line shows each line of a pose |
| A user gets the echo back with an output that shows `sent`, for example the layout line `output as sent right of main` or the command `/place output as sent right of main`. | what-changes | The echo of a send is in the stream sent; The echo field sets the echo line; An attached client gets a new configuration; A client gets the notices of its bad layers at attach; The client names itself to the server |
| A layout can name its quiet streams: the streams that never give the notice of a stream with no output. The plan of a layout takes a new last line, `quiet <pattern>, <pattern>, ...`. Each pattern is a glob, as after `showing`, for example `quiet sent, chan-*`. | what-changes | A layout names its quiet streams; A quiet stream gets no notice; A stream with no output gets one notice; A layout is a plan of numbered lines |
| The built-in layout `default` gets the last line `quiet sent`. So the echo gives no notice in the default layout. The code has no special case for the stream `sent`. | what-changes | The built-in layouts; A layout is a plan of numbered lines; mu layout prints layouts; The plan commands list and edit the lines |
| The plan commands `/layout insert`, `/layout edit` and `/layout delete` take the `quiet` line as they take a line of a block. So do the verbs `mu layout insert`, `mu layout edit` and `mu layout delete`. | what-changes | The plan commands take the quiet line; EditLayout refuses what it cannot save |
| `/place`, the pane commands, the mouse and arrange mode keep the `quiet` line as the last line of the plan. | what-changes | The place command puts a block on the screen; A change keeps the other lines of the plan; A plan that mu writes again gives the same screen; Each finished change saves the layout; The name of a layout saved from a built-in layout |
| The guides of the client and of the layouts describe the stream `sent` and the `quiet` line. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The What Changes item about the guides has no requirement in any delta spec, and task 4.1 covers no requirement. | proposal.md > What Changes — "The guides of the client and of the layouts describe the stream `sent` and the `quiet` line." | Add a requirement that states what the two guides hold about the stream `sent` and the `quiet` line, as client-config already does for the part "Default keys" of guides/client.md. State in design.md that review alone enforces it, and make task 4.1 cover it. |  | severity? should-fix 0.83 | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | No task checks the quiet line as mu writes it. `quiet a,b,...` of 255 characters reads, but mu writes it with `, ` joins at 379 characters, so the next save or load of the plan fails. I2 depends on this check. | crates/mu-config/src/layout/mod.rs:147 — "// The limit is on the line as mu writes it, so each plan reads back." | In task 1.2, make `Layout::from_lines` refuse a `quiet` line whose `Display` text has more than 256 characters, as `from_steps` does for a step. Add `a_quiet_line_that_mu_writes_with_more_than_256_characters_is_refused` to crates/mu-config/tests/layout.rs: 256 characters as read, joined with bare commas, expecting an error that names the line number and `256`. Verify with `cargo nextest run -p mu-config --locked`. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | Task 3.2 leaves `hide` of crates/mu-cli/tests/client.rs on the layout `default`. After D1 that layout shows no echo in any pane, so `!has_echo` holds whether or not `echo = "hide"` works. | crates/mu-cli/tests/client.rs:1055 — "let (_session, mut client, _config) = with_layer(&["alpha/aria"], "echo = \\"hide\\"\\n").await;" | Add `hide` to the list of task 3.2. Give it the layout `output`, `editor below main`, `output as sent right of main`, and assert that the `sent` pane, read as in ped-9, holds no `> ` row after `You say, "hello"` shows. Or delete it as a duplicate of the model test `hide` of crates/mu-tui/tests/app.rs. Verify with `cargo nextest run -p mu-cli --test client --locked`. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | The task plans the 256-character limit for the quiet line, but no test reads a quiet line at 256 or at 257 characters. Line::parse could split on the word `quiet` before the length check of `read` and no planned test would fail. | proposal.md > Choices the owner will notice — "The `quiet` line counts in the limit of 32 lines and in the limit of 256 characters of a line." | In task 1.1, add `a_quiet_line_of_256_characters_is_read` and `a_quiet_line_of_257_characters_is_refused` to crates/mu-config/tests/layout.rs, both after `Line::parse`. Use one pattern padded with trailing spaces, as `a_line_of_257_characters_is_refused` does. Verify with `cargo nextest run -p mu-config --locked`. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The existing screen-change property draws only Hide, Resize and a Move of a block on the screen. If the I4 property reuses it, `fill` and `place` of a new block can drop the quiet line, and the property still passes. | crates/mu-config/tests/layout.rs:940 — "(0_usize..64).prop_map(Change::Hide)," | In task 1.3, add cases for `Fill(index)` and `Place` of a step whose id is not on the screen to the change strategy of `a_change_of_the_screen_keeps_the_quiet_line`. Each case asserts that `after.lines().last()` is the quiet line of `before`. Verify with `cargo nextest run -p mu-config --locked`. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | Every planned quiet-stream test uses one layout. A check that reads the quiet line from the layout of the world in focus, not the world of the line, passes them all. | specs/client-layout/spec.md > Requirement: A quiet stream gets no notice — "A stream that no output of the layout of its world shows, and that is a quiet stream of that layout, SHALL give no notic" | In task 3.1, add `a_quiet_stream_of_the_layout_of_the_world_of_the_line` to crates/mu-tui/tests/update.rs. Give `beta/bob` a world layout with no `quiet` line and keep the focus on `alpha/aria` with `default`. A line of `sent` for `beta/bob` must give the notice after `/focus beta/bob`, and a line for `alpha/aria` must give none. Verify with `cargo nextest run -p mu-tui --locked`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | Task 2.1 makes the server read the Replace sentence with Line::parse, but only the insert is tested from the command line. If the server's Replace still uses Step::parse, `mu layout edit <name> <n> quiet ...` is refused and no planned test fails. | crates/mu-server/src/service.rs:527 — "step(&replace.sentence)?," | In task 2.2, add `an_edit_of_the_quiet_line_from_the_command_line` to crates/mu-cli/tests/layout.rs, after `an_insert_from_the_command_line`. Run `mu layout edit mine 3 quiet sent, chan-*` on a plan whose line 3 is `quiet sent`, and assert that `mu layout show mine` prints `3. quiet sent, chan-*`. Verify with `cargo nextest run -p mu-cli --test layout --locked`. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The three layer scenarios require that the pane of `sent` holds no row starting with `> `. `hides_with` checks only whole screen rows. A `> hello` in a pane right of main starts mid-row, so with the layer ignored the check still passes. | crates/mu-cli/tests/client.rs:1036 — "client.rows().iter().any(\|row\| row.starts_with("> "))" | In task 3.2, have `has_echo` read the cells of the `sent` pane: the part of each row after the divider column of `output as sent right of main`. Add a mutation step: with `echo = "show"` in place of the layer file, `hides_with` must fail. Verify with `cargo nextest run -p mu-cli --test client --locked`. |  |  | false-test |
| R-9 | plan-fit | should-fix | in-change | D5 shares only the match rule, but Quiet needs the same list checks (non-empty, one pattern without !) that Selection::new holds, with a showing-worded error. A second copy is likely. | design.md > D2: The `quiet` line is `quiet <pattern>, ...` — "at least one pattern without `!`, and the same refusals" | Name in D5 one shared function for the list check and the match rule, with the word of the line as a parameter of the message, called by Selection::new and Quiet::new. |  |  | drift |
| R-10 | plan-approach | suggestion | in-change | Invariant I6 names two tests in crates/mu-tui/tests/app.rs, but task 3.1 adds them to crates/mu-tui/tests/update.rs. | design.md > Invariants — "Test: `a_quiet_stream_by_a_glob` and `a_quiet_stream_does_not_fill_the_memory_of_the_notices` in `crates/mu-tui/tests/ap" | Name one file for the two tests in I6 and in task 3.1. |  | severity? should-fix 0.70 |  |
| R-11 | plan-edges | suggestion | in-change | D5 says quiet patterns follow each rule of `showing` patterns. Agreement between `Quiet::matches` and `Selection::shows` over any list of patterns and any stream name is an unbounded invariant, and one example test (`a_quiet_glob_and_an_exclusion`) checks it. | design.md > D5: The quiet patterns reuse the matcher of `showing` — "moves from `Selection::shows` to one function that `Selection::shows` and `Quiet::matches` both call." | In task 1.1, add a proptest property `quiet_and_showing_agree` to crates/mu-config/tests/stream.rs, on the model of `any_order_of_the_patterns_shows_the_same`. Over any good pattern list and stream name, `Quiet::matches` must equal `Selection::shows`. Verify with `cargo nextest run -p mu-config --locked`. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | With `echo = "hide"`, a layout with no quiet line and no output for `sent`, on_event returns before the notice loop. The first send gives no notice, which the proposal's statement does not qualify. No scenario covers it and `Not covered` does not list it. | crates/mu-tui/src/update.rs:1988 — "Echo::Hide => return effects," | List the hidden echo in `## Not covered` of design.md. Or add `a_hidden_echo_gives_no_notice` to crates/mu-tui/tests/update.rs in task 3.1, which pins the behaviour that the owner chooses. |  | severity? should-fix 0.64 |  |
| R-13 | plan-edges | suggestion | in-change | The proposal promises that `output as sent of all worlds` shows the echo of each world with its name in front. No scenario or task tests a pane of `sent` of all worlds. | proposal.md > Choices the owner will notice — "A pane of `sent` of all worlds, `output as sent of all worlds`, shows the echo of each world with the name of the world " | Add `an_output_for_the_echo_of_all_worlds` to crates/mu-tui/tests/app.rs in task 3.1. Send from `alpha/aria` and `beta/bob` and assert that both prefixed rows are in the one pane. Or list the case in `## Not covered`. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | bf49d98707cbf253534e7a6330944b4eba5ddab8 | 476fa03281ce81c42e4a2e1508a8336f47b5ea9f25efe056a509fc1923c5a6bf | b5a4a2b5b0a7 | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: The MODIFIED requirement "A layout is a plan of numbered lines" still states "Each later line SHALL place one new block next to an anchor", while the ADDED requirement "A layout names its quiet streams" states "A `quiet` line SHALL place no block". The archived spec then holds two statements that conflict on the last line of a plan. The proposal names that requirement as the one that lets a plan end with a `quiet` line. No category of this lens fits, so this is a note for the controller.
- plan-approach: The verbs `mu layout insert`, `edit` and `delete` (What Changes, item 5) get the `quiet` line through the unchanged requirement "EditLayout changes one line of a layout" of config-store, which applies "the rules of the client commands of the same names". No delta scenario runs a verb on a `quiet` line, although task 2.2 adds `an_insert_of_a_quiet_line_from_the_command_line`.
- plan-approach: crates/mu-tui/tests/update.rs line 929 holds a second copy `DEFAULT` of the lines of the built-in layout `default`. Task 2.1 names only the copy in crates/mu-tui/tests/arrange.rs. This is for plan-fit or plan-edges.
- plan-approach: Checked at head and found to hold: on_event takes Streams::from_wire (update.rs:1979). Model::route returns the streams that no output shows (model.rs:1175). NO_OUTPUT_MAX is 256. Layout { steps, tree } (mod.rs:95). Pattern wraps wildmatch (stream.rs:155), and wildmatch 2.7.0 is in Cargo.toml while globset is not. Selection::shows holds the rule that D5 moves. The line-rules spec gives a player line the one stream `main`. EditLayout reads with Step::parse (service.rs:511), and layouts.rs does the same at lines 177 and 215. Every change of the screen in change.rs builds through from_steps or settle, and resize_by and resize_border go through resize. The guide of the layouts states the glob rule that D5 cites.
- plan-edges: I1: A checked layout holds at most one quiet line, last, after at least one block line \| enforced at crates/mu-config/src/layout/mod.rs Layout::from_lines (planned, task 1.2) \| boundary test a_quiet_line_that_is_not_the_last_line, two_quiet_lines, a_quiet_line_alone (task 1.2), insert_a_block_after_the_quiet_line (task 1.3)
- plan-edges: I2: The written plan reads back to an equal layout with the same quiet streams \| enforced at crates/mu-config/src/layout/mod.rs Layout::written (planned) \| boundary test any_layout_reads_back (property). The written-length edge has no check or test, see ped-1
- plan-edges: I3: Each line reads back from its written text, a quiet line too \| enforced at crates/mu-config/src/layout/parse.rs Line::parse (planned) \| boundary test a_line_reads_back (property). The 256/257 read edge is not tested, see ped-2
- plan-edges: I4: A change of the screen keeps the quiet line last \| enforced at crates/mu-config/src/layout/change.rs (planned) \| boundary test a_change_of_the_screen_keeps_the_quiet_line, a_rewrite_keeps_the_quiet_line, a_moved_block_goes_before_the_quiet_line. fill and place of a new block fall outside the existing change strategy, see ped-3
- plan-edges: I5: The echo of a player event goes only to outputs that show `sent` \| enforced at crates/mu-tui/src/update.rs on_event, line 1979 is the single place that takes wire streams \| boundary test the_default_layout_shows_no_echo, an_output_for_the_echo, the_main_output_shows_no_echo (task 3.1)
- plan-edges: I6: A quiet stream gives no notice and never enters the 256-pair memory \| enforced at crates/mu-tui/src/update.rs before first_no_output (planned) \| boundary test a_quiet_stream_does_not_fill_the_memory_of_the_notices: 300 streams is past the 256 limit, so the test fails when quiet pairs enter the memory. The per-world side is not tested, see ped-4
- plan-edges: I7: Quiet patterns obey the showing rules: at least one pattern, at least one without `!`, the reserved prefixes refused \| enforced at crates/mu-config/src/stream.rs Quiet::new (planned) \| boundary test a_quiet_line_of_only_exclusions, a_quiet_line_with_no_pattern, a_quiet_line_with_a_bad_pattern (tasks 1.2 and 2.2)
- plan-edges: I8: A plan has at most 32 lines, the quiet line included \| enforced at crates/mu-config/src/layout/mod.rs count_lines \| boundary test a_quiet_line_counts_in_the_limit_of_lines. The catalog limits a valid plan to 14 block lines (tabs 1, output 8, editor 4, statusline 1), so a checked layout never reaches 32 lines and only the raw count in Layout::parse can trip the limit
- plan-edges: Design I6 names a_quiet_stream_by_a_glob and a_quiet_stream_does_not_fill_the_memory_of_the_notices in crates/mu-tui/tests/app.rs, but task 3.1 adds them to crates/mu-tui/tests/update.rs.
- plan-edges: No enforcement point exists yet as a runnable script (every point is Rust code the change adds), so I ran no probe. The written-length growth in ped-1 comes from reading Step's Display and Layout::from_steps.
- plan-edges: The modified requirements lose no scenario and drop no check (compared with openspec/specs). No weakened finding.
- plan-edges: The THEN of the client-config scenario Hide reads the whole screen (`no row that starts with > `), which a right-hand `sent` pane cannot fail. Task 3.1 asks app.rs `hide` to read the pane of `sent`, which proves more than that THEN.
- plan-fit: Other Reuse rows fit: wildmatch behind Pattern, Step/Line, showing parser, change.rs, existing test helpers.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guides of the client and of the layouts describe the stream `sent` and the `quiet` line."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.83 | The What Changes item about the guides has no requirement in any delta spec, and task 4.1 covers no requirement. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/src/layout/mod.rs",147] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | No task checks the quiet line as mu writes it. `quiet a,b,...` of 255 characters reads, but mu writes it with `, ` joins at 379 characters, so the next save or load of the plan fails. I2 depends on this check. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1055] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Task 3.2 leaves `hide` of crates/mu-cli/tests/client.rs on the layout `default`. After D1 that layout shows no echo in any pane, so `!has_echo` holds whether or not `echo = "hide"` works. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["proposal.md","Choices the owner will notice"],"The `quiet` line counts in the limit of 32 lines and in the limit of 256 characters of a line."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The task plans the 256-character limit for the quiet line, but no test reads a quiet line at 256 or at 257 characters. Line::parse could split on the word `quiet` before the length check of `read` and no planned test would fail. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-config/tests/layout.rs",940] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The existing screen-change property draws only Hide, Resize and a Move of a block on the screen. If the I4 property reuses it, `fill` and `place` of a new block can drop the quiet line, and the property still passes. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A quiet stream gets no notice"],"A stream that no output of the layout of its world shows, and that is a quiet stream of that layout, SHALL give no notice of a stream with no output."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Every planned quiet-stream test uses one layout. A check that reads the quiet line from the layout of the world in focus, not the world of the line, passes them all. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",527] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Task 2.1 makes the server read the Replace sentence with Line::parse, but only the insert is tested from the command line. If the server's Replace still uses Step::parse, `mu layout edit <name> <n> quiet ...` is refused and no planned test fails. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1036] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The three layer scenarios require that the pane of `sent` holds no row starting with `> `. `hides_with` checks only whole screen rows. A `> hello` in a pane right of main starts mid-row, so with the layer ignored the check still passes. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The `quiet` line is `quiet <pattern>, ...`"],"at least one pattern without `!`, and the same refusals"] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | D5 shares only the match rule, but Quiet needs the same list checks (non-empty, one pattern without !) that Selection::new holds, with a showing-worded error. A second copy is likely. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: `a_quiet_stream_by_a_glob` and `a_quiet_stream_does_not_fill_the_memory_of_the_notices` in `crates/mu-tui/tests/app.rs`."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.70 | Invariant I6 names two tests in crates/mu-tui/tests/app.rs, but task 3.1 adds them to crates/mu-tui/tests/update.rs. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The quiet patterns reuse the matcher of `showing`"],"moves from `Selection::shows` to one function that `Selection::shows` and `Quiet::matches` both call."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | D5 says quiet patterns follow each rule of `showing` patterns. Agreement between `Quiet::matches` and `Selection::shows` over any list of patterns and any stream name is an unbounded invariant, and one example test (`a_quiet_glob_and_an_exclusion`) checks it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/update.rs",1988] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.64 | With `echo = "hide"`, a layout with no quiet line and no output for `sent`, on_event returns before the notice loop. The first send gives no notice, which the proposal's statement does not qualify. No scenario covers it and `Not covered` does not list it. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"A pane of `sent` of all worlds, `output as sent of all worlds`, shows the echo of each world with the name of the world in front."] | fixed | 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The proposal promises that `output as sent of all worlds` shows the echo of each world with its name in front. No scenario or task tests a pane of `sent` of all worlds. |
