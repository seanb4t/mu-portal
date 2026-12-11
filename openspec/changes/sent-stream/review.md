---
verdict: approve
phase: plan
reviewed_at: 2026-12-11T18:20:18+00:00
head: 2a9f334a960f31383de9bc0466d968c072897a25
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | bf49d98707cbf253534e7a6330944b4eba5ddab8 | 476fa03281ce81c42e4a2e1508a8336f47b5ea9f25efe056a509fc1923c5a6bf | b5a4a2b5b0a7 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 2a9f334a960f31383de9bc0466d968c072897a25 | b5d586c89c64ff3af6c11436f58a358f0d5f5024869c1ae9027205ffec3956cd | e34dff4380db | approve | 0 | 0 | 0 | 0 |  |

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
