# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach.

- `game_stream` in `crates/mu-core/src/rules.rs` checks each stream name that a rule gives. `template` calls it for a fixed name at the load, and `Rule::streams` calls it for a name from a capture. `RuleState::hooked` checks the streams of a hook apart, because a hook gives names that are already valid.
- `Hook::on_game_line` is a Rust trait method. No Lua function can set the streams of a game line today, so only a test hook reaches `RuleState::hooked`.
- The client gives the stream `sent` to an event itself, in `on_event` of `crates/mu-tui/src/update.rs`. The server gives a player event and an anti-idle line the stream `main`. So the server loses nothing if it refuses `sent` for a game line.
- `on_event` sets `world.unseen` before it reads the kind of the event. `is_echo` in the same file already tells an anti-idle line from each other event.
- `crate::print` in `crates/mu-cli/src/lib.rs` writes the stdout of each verb. `report_to` in the same file filters stderr through `mu_config::filter` with the map `REPORT`, which keeps the line break and the tab.
- `check_layer` in `crates/mu-core/src/world/check.rs` refuses a layer with `Trust::SharedPlugin` if `connection_field` finds a field.

## Goals / Non-Goals

**Goals:**

- One list in `crates/mu-core/src/rules.rs` names the streams that only the client writes, so the rules and the hooks cannot differ.
- One test decides what an anti-idle line is, for the stream and for the mark.

**Non-Goals:**

- No change to the crates `mu-config`, `mu-proto` and `mu-server`.
- No new test of `mu_config::filter`. The tests of `crates/mu-config/tests/filter.rs` cover it.

## Decisions

### D1: One list of the streams of the client

A constant `CLIENT_STREAMS` in `crates/mu-core/src/rules.rs` holds `NOTICES` and `SENT`. `game_stream` compares the name with each entry, with no regard to the letter case, and its reason says that only the client writes the stream. `RuleState::hooked` looks for the first name of the hook that is in the list. The text of its error names that stream.

Alternative: a second comparison with `SENT` beside each comparison with `NOTICES`. Rejected, because the next stream of the client can then miss one of the two places, as `sent` did.

Alternative: a method `is_of_the_client` of `StreamName` in `crates/mu-config`. Rejected: a layout can name both streams, so only the rules and the hooks of the server need the list.

### D2: The hook keeps its one flag

`RuleState` keeps the one flag `hook_reported`, so a world gets one such error for its hooks until the next connect. The rules follow the same form: one bad-name error for each rule, whatever the name. A flag for each name adds an error with no new information for the user.

### D3: An anti-idle line gives no mark

A new function `is_anti_idle` in `crates/mu-tui/src/update.rs` is true for an event of the kind `input` with the source `system`. `is_echo` calls it, and `on_event` does not set `world.unseen` for such an event. The line does not clear a mark either. The owner chose this rule in clarify.md, Q1.

Alternative: mark the world only if a pane of it shows `sent`. Rejected by the owner: a quiet world then gets its `*` back after each anti-idle line.

Alternative: the kind of the event alone, with no check of the source. Rejected: a player event also has the kind `input`, and a hidden echo must keep its mark.

### D4: The filter runs on the text of the dry run, only for a terminal

A new function `print_filtered` beside `crate::print` in `crates/mu-cli/src/lib.rs` reads `is_terminal` of stdout. For a terminal, it filters the text with `REPORT`, the map of stderr, and then prints it. Otherwise it prints the text as it is. `run_input` and `run_idle_input` of `crates/mu-cli/src/world.rs` call it in place of `crate::print`. The line end after each line is in the text, and `REPORT` keeps it. No line of the game holds another line break, because `run_player_hooks` and `run_idle_hooks` refuse it.

Alternative: filter in `crate::print`, for each verb. Rejected: the issue names two verbs, and the other verbs print configuration and lists that need their own decision.

Alternative: escape the character as `\x1b` in place of U+FFFD. Rejected: stderr and the client write U+FFFD for the same characters.

### D5: The trust check lists the fields of the anti-idle line

`connection_field` in `crates/mu-core/src/world/check.rs` gets the three fields of the table `anti_idle`, and the new name `owner_field`, because it no longer holds only the connection. The error says `a shared plugin cannot set the connection, the login or the anti-idle line`. The owner chose to refuse all three fields in clarify.md, Q2. The comment of `Trust::SharedPlugin` in `crates/mu-core/src/world/layer.rs` gets the same words.

The two decision pages that list what a shared plugin cannot set get the anti-idle line too: `docs/src/content/docs/decisions/lua-scripting.md` and `docs/src/content/docs/decisions/world-type-profiles.md`.

## What enforces each rule

- The streams of a rule: the binary tests of `crates/mu-cli/tests/world_config.rs`.
- The streams of a hook: the tests of `crates/mu-core/tests/scripts.rs`, through a test hook, because no Lua function reaches this path.
- The mark: the model tests of `crates/mu-tui/tests/app.rs`, which read the rows of the screen.
- The filter: the binary tests of `crates/mu-cli/tests/world_input.rs`, through a pseudo-terminal and through a pipe.
- The trust check: the test `plugin_cannot_set_the_anti_idle_line` of `crates/mu-core/tests/world_config.rs`, because no file makes a layer of a shared plugin.
- The guide of the configuration and the two decision pages: review alone, because no test reads the prose of a page.

The change uses no new fact about a third-party tool.

## Risks / Trade-offs

- [A user has a rule with `stream = "sent"`, and the configuration no longer loads] → The error names the file, the rule and the stream. The project keeps no backward compatibility before its first release.
- [A test on a pseudo-terminal can read the output before the verb wrote it] → The tests wait for the expected text with `PtyVerb::wait_text`, and use no sleep.
- [Another session can start a change in `crates/mu-tui`] → The edit there is one function and one condition.

## Requirement map

| Requirement | Decision |
|---|---|
| The fields of a rule are checked at the load | D1 |
| A bad name is reported once | D1 |
| A hook cannot name a stream of the client | D1, D2 |
| Keys move the focus | D3 |
| `mu world input` shows what the game gets | D4 |
| A dry run on a terminal shows no control character | D4 |
| A shared plugin layer cannot set the connection | D5 |

## Reuse

- `CLIENT_STREAMS` uses the constants `NOTICES` and `SENT` of `crates/mu-config/src/stream.rs`.
- `is_anti_idle` comes out of `is_echo` in `crates/mu-tui/src/update.rs`.
- `print_filtered` follows `print` and `report_to` in `crates/mu-cli/src/lib.rs`, and uses `filter` and `REPORT` of `crates/mu-config/src/filter.rs`.
- The tests on a terminal use `PtyVerb` of `crates/mu-cli/tests/support/process.rs`. It gets one new method that writes bytes to the terminal with no wait for a prompt. It also gets a start that runs a shell script, for a test whose streams are not all the terminal.
- The tests of the rules follow `a_list_of_streams_names_the_notices` and `a_capture_names_the_notices` in `crates/mu-cli/tests/world_config.rs`.
- The test of the hook follows `a_hook_cannot_name_the_notices` in `crates/mu-core/tests/scripts.rs`.
- The tests of the mark use the helpers `anti_idle`, `two_worlds` and `top` of `crates/mu-tui/tests/app.rs`.

## Invariants

- I1: No line from the game has the stream `notices` or `sent`, whatever rule or hook names it. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_fixed_stream_names_sent` and `a_capture_names_sent` in `crates/mu-cli/tests/world_config.rs`, and `a_hook_cannot_name_sent` in `crates/mu-core/tests/scripts.rs`.
- I2: An event of the kind `input` with the source `system` never changes the mark of a world. Enforced: `crates/mu-tui/src/update.rs`. Test: `an_anti_idle_line_gives_no_mark` and `an_anti_idle_line_keeps_a_mark` in `crates/mu-tui/tests/app.rs`.
- I3: The dry run writes no control character but a tab and a line end to a terminal. Enforced: `crates/mu-cli/src/lib.rs`. Test: `an_escape_sequence_on_a_terminal`, `an_anti_idle_escape_sequence_on_a_terminal` and `a_pipe_on_stdin_and_a_terminal_on_stdout` in `crates/mu-cli/tests/world_input.rs`.
- I4: The dry run writes the exact text of each line to a pipe and to a file, whatever stdin and stderr are. Enforced: `crates/mu-cli/src/lib.rs`. Test: `an_escape_sequence_in_a_pipe`, `an_anti_idle_escape_sequence_in_a_pipe` and `a_file_on_stdout_and_a_terminal_on_the_other_streams` in `crates/mu-cli/tests/world_input.rs`.
- I5: No layer with `Trust::SharedPlugin` sets a field of the table `anti_idle`. Enforced: `crates/mu-core/src/world/check.rs`. Test: `plugin_cannot_set_the_anti_idle_line` in `crates/mu-core/tests/world_config.rs`.

## Not covered

- A script of a shared plugin that registers `mu.on_idle`. If the user turned anti-idle on, such a script can replace the line. The decision on Lua lets a script send to its own world, and no source of shared plugins exists yet.
- An empty table `[anti_idle]` in a layer of a shared plugin. It sets no field, so it is no error.
- A character that changes the order or the width of the text but is no control character, such as U+202E. `REPORT` keeps it on stderr too.
- The stdout of the other verbs on a terminal, such as `mu world match`. The issue names only the dry run of a line of input.
- A journal from before this change that holds a game line in the stream `sent`. The client still shows it in a pane of `sent`.
- A second hook that names the other reserved stream after the first error. Its line goes to `main`, but the server records no second error, by D2.
