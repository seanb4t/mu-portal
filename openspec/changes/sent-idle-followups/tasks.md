# Tasks

## 1. The streams of the client in mu-core

- [ ] 1.1 Load the `rust-best-practices` skill. In `crates/mu-core/src/rules.rs`, add `CLIENT_STREAMS` and use it in `game_stream`, as D1 says. Change the doc comments of `game_stream` and `Rule::streams`. Add these tests to `crates/mu-cli/tests/world_config.rs`: `a_fixed_stream_names_sent`, with `["main", "SENT"]`, `a_fixed_stream_that_starts_with_sent` and `a_capture_names_sent`, with the lines `[sent] hi` and `[Sent] yo`. If `CLIENT_STREAMS` holds only `NOTICES`, make sure that `a_fixed_stream_names_sent` and `a_capture_names_sent` fail. If `game_stream` refuses each name that starts with `sent`, make sure that `a_fixed_stream_that_starts_with_sent` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The fields of a rule are checked at the load; A bad name is reported once
- [ ] 1.2 In `RuleState::hooked` of `crates/mu-core/src/rules.rs`, refuse each stream of `CLIENT_STREAMS` and name it in the error, as D1 and D2 say. In `crates/mu-core/tests/scripts.rs`, add `a_hook_cannot_name_sent`, with the streams `pages` and `sent`. Make it and `a_hook_cannot_name_the_notices` read the streams of both game lines and the text of the one script error. If `hooked` checks only `NOTICES`, make sure that `a_hook_cannot_name_sent` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked`. Covers: A hook cannot name a stream of the client
- [ ] 1.3 In the part "Names from the match" of `docs/src/content/docs/guides/configuration.md`, say that only the client writes the streams `notices` and `sent`. Say that a fixed name of the two is an error, and that a name of the two from a template is bad. Make sure that the page names no GitHub issue. Review alone covers the page. Verify with `mise run docs:check`. Covers: none

## 2. The trust check of a layer

- [ ] 2.1 In `crates/mu-core/src/world/check.rs`, rename `connection_field` to `owner_field` and add the three fields of `anti_idle`, as D5 says. Change the text of the error, and the comment of `Trust::SharedPlugin` in `crates/mu-core/src/world/layer.rs`. In `crates/mu-core/tests/world_config.rs`, add the four cases of the scenario "A plugin sets a field of the anti-idle line" to `plugin_cannot_set_the_connection`. If `owner_field` does not list one of the three fields, make sure that the test fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-core --locked`. Covers: A shared plugin layer cannot set the connection
- [ ] 2.2 In `docs/src/content/docs/decisions/lua-scripting.md` and `docs/src/content/docs/decisions/world-type-profiles.md`, add the anti-idle line to what a shared plugin cannot set. Make sure that the pages name no GitHub issue. Review alone covers the pages. Verify with `mise run docs:check`. Covers: none

## 3. The mark in mu-tui

- [ ] 3.1 In `crates/mu-tui/src/update.rs`, add `is_anti_idle`, call it in `is_echo`, and do not set `world.unseen` for such an event in `on_event`, as D3 says. Add these tests to `crates/mu-tui/tests/app.rs`: `an_anti_idle_line_gives_no_mark`, `an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark`, `the_reply_to_an_anti_idle_line_gives_a_mark` and `an_anti_idle_line_keeps_a_mark`. The test `a_hidden_echo_marks_a_world_out_of_focus` covers the scenario "A hidden echo gives a mark". If `on_event` sets the mark for each event, make sure that the first two tests fail. If `is_anti_idle` reads only the kind of the event, make sure that `a_hidden_echo_marks_a_world_out_of_focus` fails. If an anti-idle line clears the mark, make sure that `an_anti_idle_line_keeps_a_mark` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: Keys move the focus
- [ ] 3.2 In the part on the anti-idle line of `docs/src/content/docs/guides/configuration.md`, say that an anti-idle line does not mark its world as unseen in the tabs, and that a reply of the game does. Make sure that the page names no GitHub issue. Review alone covers the page. Verify with `mise run docs:check`. Covers: none

## 4. The dry run on a terminal

- [ ] 4.1 In `crates/mu-cli/src/lib.rs`, add `print_filtered`, and call it in `run_input` and `run_idle_input` of `crates/mu-cli/src/world.rs`, as D4 says. Give `PtyVerb` in `crates/mu-cli/tests/support/process.rs` a method that writes bytes to the terminal. Add these tests to `crates/mu-cli/tests/world_input.rs`: `an_escape_sequence_on_a_terminal`, `an_anti_idle_escape_sequence_on_a_terminal`, `an_escape_sequence_in_a_pipe` and `an_anti_idle_escape_sequence_in_a_pipe`. The first one types `hi`, a line end and Ctrl+D. If `run_input` or `run_idle_input` calls `crate::print`, make sure that its test on a terminal fails. If `print_filtered` filters each output, make sure that the two tests in a pipe fail. Make sure that the tests use no sleep and pass. Verify with `cargo nextest run -p mu-cli --test world_input --test source_rules --locked`. Covers: A dry run on a terminal shows no control character
- [ ] 4.2 In the part "Try the scripts" of `docs/src/content/docs/guides/configuration.md`, say that the two commands show each control character but a tab as U+FFFD on a terminal, and write the exact text to a pipe or a file. Make sure that the page names no GitHub issue. Review alone covers the page. Verify with `mise run docs:check`. Covers: none

## 5. Reviews and the whole check

- [ ] 5.1 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none
- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 5.3 Run `/sb:openspec-review sent-idle-followups implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict: approve' openspec/changes/sent-idle-followups/review.md`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #441` and `Closes #445`, after the owner agrees to the push.
- After the merge, archive the change in its own pull request with `Part of #441` and `Part of #445`, and run the `tracking-audit` skill.
