# Design

## Context

See proposal.md for the motivation. Three facts of the code shape the approach.

- The server gives each player event the one stream `main`, as the spec `line-rules` states. The client takes the streams of each event from the wire in `on_event` of `crates/mu-tui/src/update.rs`, and `Model::route` of `crates/mu-tui/src/model.rs` finds the panes. A stream that no output shows goes through `Model::first_no_output`, the memory of 256 pairs, and then gives the notice.
- A layout is `Layout { steps, tree }` in `crates/mu-config/src/layout/mod.rs`. Each step is the line of one block. The plan edits and the changes of the screen in `crates/mu-config/src/layout/change.rs` work on the index of a step. The line number of an error is the index plus 1.
- The patterns after `showing` are `Pattern` values in `crates/mu-config/src/stream.rs`. Each one wraps a matcher of the crate `wildmatch`, which the workspace already uses.

## Goals / Non-Goals

Goals: the design keeps the line numbers and the indexes of the block lines as they are. It adds no case for the stream `sent`, except in the one place that names the stream of the echo.

Non-goals: no change to `crates/mu-core`, to the API schema or to the server rules of the streams.

## Decisions

### D1: The client gives the echo the stream `sent`

`on_event` takes `Streams` of the one name `sent` for a player event, in place of the streams of the wire. The name is a constant `SENT` beside `MAIN` and `NOTICES` in `crates/mu-config/src/stream.rs`. Then the echo goes through `Model::route` as each other line does.

Alternative: the server writes the stream `sent` to the journal. Rejected: the spec `line-rules` gives each event that is not game text the stream `main`, and the server is out of scope for this change.

### D2: The `quiet` line is `quiet <pattern>, ...`

The line takes the word `quiet`, then one or more patterns with commas between them, as after `showing`. Each pattern follows each rule of a pattern after `showing`: the same characters, `!` to exclude, at least one pattern without `!`, and the same refusals. The parser in `crates/mu-config/src/layout/parse.rs` reads it with the word and comma parsers of `showing`. It shares the checks of the length of a line and of the column of an error.

Alternatives: patterns with spaces between them, as in the example of the issue. Rejected, because `showing` already takes a list with commas, and one form of a list is easier to learn. A TOML field `quiet` beside `place` in the layout file. Rejected: the owner asked for a line of the plan. Then the plan commands, `mu layout show` and the numbers of the lines cover it with no new command.

### D3: The `quiet` line is the last line of the plan

A `quiet` line on any other line makes the plan bad, with the number of that line. A second `quiet` line is then not the last line, so the rule also gives at most one. A plan of only a `quiet` line is bad, because its first line is no block.

Alternative: a `quiet` line at any place after the first line. Rejected: each block line after it would get a number one higher than its index. Each edit and each error of `change.rs` then needs a map between the two. Also, the writer of a plan from the tree cannot know the old place of the line after a rewrite.

### D4: A plan line is a block line or the `quiet` line

A new type `Line` in `crates/mu-config/src/layout/step.rs` has two variants: `Block(Step)` and `Quiet(Quiet)`. `Line::parse` reads one line. `Layout` keeps `steps` and a new field `quiet: Option<Quiet>`. `Layout::lines` and `Layout::numbered` give the block lines and then the `quiet` line.

- `Layout::parse` reads each line to a `Line`, and `Layout::from_lines` checks D3 and builds the layout. It also refuses a `quiet` line whose text, as mu writes it, has more than 256 characters, as `from_steps` does for a block line. mu writes `, ` between the patterns, so a line read with bare commas can grow. `Layout::from_steps` stays for a plan with no `quiet` line, which the writer and the tests use.
- `Change::Insert` and `Change::Replace` carry a `Line`. `insert`, `replace` and `delete` edit the list of lines, and build the result with `from_lines`. So the rules of D3 decide each plan edit, and a number names the `quiet` line as it names a block line.
- The changes of the screen are `place`, `hide`, `resize`, `fill` and the rewrite of `settle`. Each builds its new layout from new steps and the `quiet` line of the old layout. So a new block goes after the last block line, and the `quiet` line stays last.
- `Change::place` still reads only a placement sentence, so `/place quiet ...` stays an unknown block.
- `EditLayout` of `crates/mu-server/src/service.rs` and the plan commands of `crates/mu-tui/src/layouts.rs` read the sentence with `Line::parse`. The API schema does not change, because a layout goes over the wire as its lines.

### D5: The quiet patterns reuse the matcher of `showing`

`Quiet` holds a list of `Pattern`. A new type `Patterns` in `crates/mu-config/src/stream.rs` owns the list. `Patterns::new` takes the word of the line, `showing` or `quiet`, for its messages, and checks that the list holds a pattern and a pattern without `!`. `Patterns::matches` holds the rule "one pattern without `!` matches, and no pattern with `!` matches". `Selection` and `Quiet` both hold a `Patterns`, so neither copies a check or the rule.

Alternative: the crate `globset`, which the issue names as an example. Rejected: the workspace already matches stream names with `wildmatch` behind `Pattern`. A second crate gives two match rules for one kind of name, against the house rule to reuse what fits. The Context7 documentation of `wildmatch` states that a pattern matches the whole text, that `*` matches any text and that `?` matches one character. That is the rule that the guide of the layouts states for `showing`.

### D6: A quiet stream skips the notice and the memory

`Model::route` returns the streams that no output shows. In `on_event`, if the layout of the world of the line has such a stream as a quiet stream, the stream gives no notice. The check comes before `Model::first_no_output`, so the pair does not enter the memory of 256 pairs.

With `echo = "hide"`, `on_event` returns before the notice, as now. So a hidden echo gives no notice, also in a layout with no output for `sent` and no `quiet` line. The notice says that lines do not show, and the user chose that.

Alternative: `Model::route` leaves out the quiet streams. Rejected: `route` is the one rule of where a line goes, and its result names the streams that no output shows. The notice is a separate rule.

### D7: The built-in layout `default` ends with `quiet sent`

`BUILT_IN` of `crates/mu-config/src/layout/builtin.rs` gets the fifth line `quiet sent`. A layout that the client saves from `default` keeps the line, by D4.

## Requirement map

| Requirement | Decision |
|---|---|
| The echo of a send is in the stream sent | D1 |
| Lines show their source | D1 |
| The echo line shows each line of a pose | D1 |
| A layout names its quiet streams | D2, D3, D4, D5 |
| A quiet stream gets no notice | D5, D6 |
| An output shows the lines of its id | D1 |
| A layout is a plan of numbered lines | D4, D7 |
| A plan that mu writes again gives the same screen | D4 |
| The built-in layouts | D7 |
| A stream with no output gets one notice | D1, D6 |
| The plan commands take the quiet line | D3, D4 |
| The place command puts a block on the screen | D4 |
| The plan commands list and edit the lines | D4, D7 |
| A change keeps the other lines of the plan | D4 |
| Each finished change saves the layout | D7 |
| The name of a layout saved from a built-in layout | D7 |
| The echo field sets the echo line | D1, D6 |
| The guide of the layouts describes the quiet line | D2, D7 |
| The guide of the client names the stream of the echo | D1 |
| An attached client gets a new configuration | D1 |
| A client gets the notices of its bad layers at attach | D1 |
| mu layout prints layouts | D7 |
| EditLayout refuses what it cannot save | D7 |
| The client names itself to the server | D1 |

## Reuse

- `Quiet` and the shared match rule follow `Pattern` and `Selection` in `crates/mu-config/src/stream.rs`.
- `Line` follows `Step` and its `Display` in `crates/mu-config/src/layout/step.rs`.
- The parser of the `quiet` line follows the parser of `showing` in `crates/mu-config/src/layout/parse.rs`.
- The plan edits stay in `crates/mu-config/src/layout/change.rs`, and the check of the plan stays in `crates/mu-config/src/layout/mod.rs`.
- The tests of `mu layout show` use the helpers `bad_layout` and `shown_line` of `crates/mu-cli/tests/layout.rs`.
- The tests of the screen use the model helpers of `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs`, and the client helpers of `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: A checked layout holds at most one `quiet` line, and only as its last line after at least one block line. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: `a_quiet_line_that_is_not_the_last_line`, `two_quiet_lines` and `a_quiet_line_alone` in `crates/mu-config/tests/layout.rs`.
- I2: The plan that mu writes from a layout reads back to an equal layout, with the same quiet streams. Enforced: `crates/mu-config/src/layout/mod.rs`. Test: the property `any_layout_reads_back` in `crates/mu-config/tests/layout.rs`, with a `quiet` line in some layouts.
- I3: Each line of a plan reads back from the text that mu writes for it, a `quiet` line too. Enforced: `crates/mu-config/src/layout/parse.rs`. Test: the property `a_line_reads_back` in `crates/mu-config/tests/layout.rs`, over block lines and `quiet` lines.
- I4: A change of the screen keeps the `quiet` line of the layout as its last line. Enforced: `crates/mu-config/src/layout/change.rs`. Test: the property `a_change_of_the_screen_keeps_the_quiet_line` in `crates/mu-config/tests/layout.rs`, over hides, resizes, fills, moves and places of new blocks.
- I7: A `quiet` line and a `showing` list with the same patterns agree on each stream name. Enforced: `crates/mu-config/src/stream.rs`. Test: the property `quiet_and_showing_agree` in `crates/mu-config/tests/stream.rs`.
- I5: The echo of a player event goes only to the outputs that show `sent`, whatever streams its event carries. Enforced: `crates/mu-tui/src/update.rs`. Test: `an_output_for_the_echo` and `the_default_layout_shows_no_echo` in `crates/mu-tui/tests/app.rs`.
- I6: A quiet stream never gives the notice of a stream with no output, and never enters the memory of those notices. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_quiet_stream_by_a_glob`, `a_quiet_stream_does_not_fill_the_memory_of_the_notices` and `the_quiet_streams_of_the_layout_of_the_world_of_the_line` in `crates/mu-tui/tests/update.rs`.

## What enforces each rule

- The rules of the `quiet` line, its patterns and its place: the tests of `crates/mu-config/tests/layout.rs` and the binary tests of `crates/mu-cli/tests/layout.rs`.
- The stream of the echo and the notice of a quiet stream: the model tests of `crates/mu-tui/tests/app.rs` and the binary tests of `crates/mu-cli/tests/client.rs`.
- The plan commands and the changes of the screen: the tests of `crates/mu-config/tests/layout.rs` and of `crates/mu-tui/tests/update.rs`, and the binary tests of `crates/mu-cli/tests/layout.rs` for `mu layout insert`, `edit` and `delete`.
- The guides of the client and of the layouts, and the requirements "The guide of the layouts describes the quiet line" and "The guide of the client names the stream of the echo": review alone, because no test reads the prose of a page.
- No new third-party crate: review alone. The facts about `wildmatch` above come from its current documentation, which Context7 served on 2026-12-11, so no task reads it again.

## Not covered

- A layout file that a user wrote before this change has no `quiet` line. Its first send in each world gives one notice about `sent`. No migration adds the line, because the project keeps no backward compatibility before its first release.
- A rule of the line rules can also send lines of the game to the stream `sent`. Then a pane of `sent` shows them beside the echo, and the client cannot tell them apart. The change does not refuse such a rule.
- The journal still holds the stream `main` for a player event. A future client that shows the journal another way chooses its own stream for the echo.
