---
verdict: approve
phase: implementation
reviewed_at: 2026-12-11T23:23:48+00:00
head: eaa997977c17bf999039968d9db496f1e29f7bb1
round: 2
next_id: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9f843aa21481aaf8abb80ec71696636d050823f8 | 792da01b81a31df8c2eb56ea53c6012ca7f6165e471fc535d1087c1e787f69b4 | 311d6214ea50 | approve-with-notes | 1 | 0 | 0 | 0 |  |
| 2 | implementation | pass | eaa997977c17bf999039968d9db496f1e29f7bb1 | cac0278ecb85ea9defeb19b9ae405f49c58590eecb888e900ab1deffa73aea5d | bb2cbd422258 | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The fields of a rule are checked at the load | MET | crates/mu-core/src/rules.rs:25 — "const CLIENT_STREAMS: [&str; 2] = [NOTICES, SENT];"; crates/mu-core/src/rules.rs:136 — "game_stream(text).map(Template::Fixed).map_err(\|reason\| {"; crates/mu-core/src/rules.rs:163 — "if texts.is_empty() \|\| texts.len() > STREAMS_MAX {"; crates/mu-core/src/rules.rs:110 — ".filter(\|count\| (1..=LINES_MAX).contains(count))"; crates/mu-cli/tests/world_config.rs:1682 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "SENT"]);"; crates/mu-cli/tests/world_config.rs:1690 — ""sent-mail\\tMAIL: one\\n""; crates/mu-cli/tests/support/mod.rs:212 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 2 |
| A bad name is reported once | MET | crates/mu-core/src/rules.rs:238 — "names.push(game_stream(&lower).map_err(\|reason\| (lower, reason))?);"; crates/mu-core/src/rules.rs:582 — "if self.reported.insert((rule.to_owned(), kind)) {"; crates/mu-cli/tests/world_config.rs:2145 — "("main\\t[sent] hi\\nmain\\t[Sent] yo\\n".to_owned(), 1),"; crates/mu-cli/tests/journal.rs:396 — "assert_eq!(errors.len(), 1, "{errors:?}");" |  | 2 |
| A hook cannot name a stream of the client | MET | crates/mu-core/src/rules.rs:552 — ".find(\|name\| CLIENT_STREAMS.contains(&name.as_str()))"; crates/mu-core/src/rules.rs:556 — "if !self.hook_reported {"; crates/mu-core/src/session.rs:1447 — "let checked = self.route.hooked(streams);"; crates/mu-core/tests/scripts.rs:677 — "errors.len() == 1 && errors[0].text.contains(reserved),"; crates/mu-core/tests/scripts.rs:689 — "refuses_the_stream_of_a_hook(&["pages", "sent"], "sent").await;" |  | 2 |
| `mu world input` shows what the game gets | MET | crates/mu-cli/src/world.rs:389 — "let printed = crate::print_filtered("world", &text);"; crates/mu-cli/src/world.rs:316 — ".ok_or_else(\|\| fail(&format!("{id}: no configured world has this id")))"; crates/mu-cli/tests/world_input.rs:398 — "each_holds(&errors, 1, &["nowhere/nobody"]);"; crates/mu-cli/tests/world_input.rs:405 — ""one\\ntwo\\n""; crates/mu-cli/tests/world_input.rs:413 — "assert_eq!(clean(&input(&global("a", script), &["x", "x"])), "x1\\nx2\\n");"; crates/mu-cli/tests/world_input.rs:421 — "assert_eq!((status, text.as_str()), (Some(1), "hi!\\n"));"; crates/mu-cli/tests/world_input.rs:428 — "assert_eq!(clean(&output), "hi\\n");" |  | 2 |
| A dry run on a terminal shows no control character | MET | crates/mu-cli/src/lib.rs:65 — "if std::io::stdout().is_terminal() {"; crates/mu-cli/src/lib.rs:66 — "print(verb, &mu_config::filter(text, &mu_config::REPORT))"; crates/mu-cli/src/world.rs:421 — "let printed = crate::print_filtered("world", &text);"; crates/mu-cli/tests/world_input.rs:968 — "!shown.contains(['\\u{1b}', '\\u{9b}']),"; crates/mu-cli/tests/world_input.rs:979 — "shows(verb, LINE.1).await;"; crates/mu-cli/tests/world_input.rs:987 — "shows(verb, COMMAND.1).await;"; crates/mu-cli/tests/world_input.rs:992 — "assert_eq!(clean(&input(&escapes(), &["hi"])), format!("{}\\n", LINE.0));"; crates/mu-cli/tests/world_input.rs:997 — "assert_eq!(clean(&idle(&escapes())), format!("{}\\n", COMMAND.0));" |  | 2 |
| Keys move the focus | MET | crates/mu-tui/src/update.rs:1964 — "let unseen = model.focus != Some(index) && !is_anti_idle(event);"; crates/mu-tui/src/update.rs:1966 — "world.unseen \|= unseen;"; crates/mu-tui/src/update.rs:1949 — "&& event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT)"; crates/mu-tui/src/update.rs:1878 — "model.set_focus(shown[(place + step) % shown.len()]);"; crates/mu-tui/src/model.rs:1089 — "world.unseen = false;"; crates/mu-core/src/session.rs:1381 — "self.record(EventKind::Input, Origin::System, &text, 0)"; crates/mu-tui/tests/app.rs:441 — "assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:480 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2627 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2734 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2750 — "assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);"; crates/mu-tui/tests/app.rs:2759 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2767 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");" |  | 2 |
| A shared plugin layer cannot set the connection | MET | crates/mu-core/src/world/check.rs:40 — "&& let Some(field) = owner_field(&layer.fields)"; crates/mu-core/src/world/check.rs:65 — "("anti_idle.mode", anti_idle.mode.is_some()),"; crates/mu-core/src/world/check.rs:66 — "("anti_idle.command", anti_idle.command.is_some()),"; crates/mu-core/src/world/check.rs:67 — "("anti_idle.seconds", anti_idle.seconds.is_some()),"; crates/mu-core/src/world/resolve.rs:95 — "check_layer(layer)?;"; crates/mu-core/tests/world_config.rs:189 — "error.contains("colors") && error.contains(field),"; crates/mu-core/tests/world_config.rs:270 — "fn plugin_cannot_set_the_anti_idle_line() {"; crates/mu-core/tests/world_config.rs:312 — "assert_eq!(worlds[0].columns, 72);" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A pattern that does not compile | crates/mu-cli/tests/world_config.rs: a_pattern_that_does_not_compile | covered | pass | 2 |
| A fixed stream that is not a name | crates/mu-cli/tests/world_config.rs: a_fixed_stream_that_is_not_a_name | covered | pass | 2 |
| A fixed stream in upper case | crates/mu-cli/tests/world_config.rs: a_fixed_stream_in_upper_case | covered | pass | 2 |
| An empty list of streams | crates/mu-cli/tests/world_config.rs: an_empty_list_of_streams | covered | pass | 2 |
| Too many streams | crates/mu-cli/tests/world_config.rs: too_many_streams | covered | pass | 2 |
| Lines out of range | crates/mu-cli/tests/world_config.rs: lines_out_of_range | covered | pass | 2 |
| Lines of zero | crates/mu-cli/tests/world_config.rs: lines_of_zero | covered | pass | 2 |
| Lines without until | crates/mu-cli/tests/world_config.rs: lines_without_until | covered | pass | 2 |
| A fixed stream names the notices | crates/mu-cli/tests/world_config.rs: a_list_of_streams_names_the_notices | covered | pass | 2 |
| A fixed stream names sent | crates/mu-cli/tests/world_config.rs: a_fixed_stream_names_sent | covered | pass | 2 |
| A fixed stream that starts with sent | crates/mu-cli/tests/world_config.rs: a_fixed_stream_that_starts_with_sent | covered | pass | 2 |
| Two bad names | crates/mu-cli/tests/journal.rs: two_bad_names | covered | pass | 2 |
| A capture names the notices | crates/mu-cli/tests/world_config.rs: a_capture_names_the_notices | covered | pass | 2 |
| A capture names sent | crates/mu-cli/tests/world_config.rs: a_capture_names_sent | covered | pass | 2 |
| A hook names the notices | crates/mu-core/tests/scripts.rs: a_hook_cannot_name_the_notices | covered | pass | 2 |
| A hook names sent | crates/mu-core/tests/scripts.rs: a_hook_cannot_name_sent | covered | pass | 2 |
| An unknown world | crates/mu-cli/tests/world_input.rs: an_unknown_world | covered | pass | 2 |
| A world with no script | crates/mu-cli/tests/world_input.rs: a_world_with_no_script | covered | pass | 2 |
| A script that keeps a count | crates/mu-cli/tests/world_input.rs: a_script_that_keeps_a_count | covered | pass | 2 |
| A script that does not load | crates/mu-cli/tests/world_input.rs: a_script_that_does_not_load | covered | pass | 2 |
| A carriage return in a line | crates/mu-cli/tests/world_input.rs: a_carriage_return_in_a_line | covered | pass | 2 |
| A script puts an escape sequence in a line | crates/mu-cli/tests/world_input.rs: an_escape_sequence_on_a_terminal | covered | pass | 2 |
| An anti-idle command holds an escape sequence | crates/mu-cli/tests/world_input.rs: an_anti_idle_escape_sequence_on_a_terminal | covered | pass | 2 |
| A pipe gets the exact line of a script | crates/mu-cli/tests/world_input.rs: an_escape_sequence_in_a_pipe | covered | pass | 2 |
| A pipe gets the exact anti-idle command | crates/mu-cli/tests/world_input.rs: an_anti_idle_escape_sequence_in_a_pipe | covered | pass | 2 |
| Next world | crates/mu-tui/tests/app.rs: ctrl_n_moves_focus | covered | pass | 2 |
| Wrap around | crates/mu-tui/tests/app.rs: ctrl_p_wraps_around | covered | pass | 2 |
| Next world wraps at the end | crates/mu-tui/tests/app.rs: ctrl_n_wraps_at_the_end | covered | pass | 2 |
| Keys with no world | crates/mu-tui/tests/app.rs: keys_with_no_world | covered | pass | 2 |
| One world keeps the focus | crates/mu-tui/tests/app.rs: one_world_keeps_focus | covered | pass | 2 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 2 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 2 |
| An anti-idle line in a pane of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark | covered | pass | 2 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 2 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 2 |
| A hidden echo gives a mark | crates/mu-tui/tests/app.rs: a_hidden_echo_marks_a_world_out_of_focus | covered | pass | 2 |
| A plugin sets a field of the connection | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_connection | covered | pass | 2 |
| A plugin sets a preference | crates/mu-core/tests/world_config.rs: plugin_can_set_a_preference | covered | pass | 2 |
| A plugin sets a field of the anti-idle line | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_anti_idle_line | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_input --test source_rules --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=two_bad_names)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_names_sent)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_names_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_fixed_stream_in_upper_case)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_fixed_stream_names_sent)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_fixed_stream_that_is_not_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_fixed_stream_that_starts_with_sent)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_list_of_streams_names_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_pattern_that_does_not_compile)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_list_of_streams)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_of_zero)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_out_of_range)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=lines_without_until)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=too_many_streams)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_carriage_return_in_a_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_does_not_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_keeps_a_count)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_anti_idle_escape_sequence_in_a_pipe)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_anti_idle_escape_sequence_on_a_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_escape_sequence_in_a_pipe)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_escape_sequence_on_a_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_cannot_name_sent)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_cannot_name_the_notices)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_can_set_a_preference)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_cannot_set_the_anti_idle_line)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_cannot_set_the_connection)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_marks_a_world_out_of_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_worlds_gives_no_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_moves_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_n_wraps_at_the_end)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_p_wraps_around)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=keys_with_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_world_keeps_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'`

## Dropped

None.

## Lens notes

- verify: Task 5.3 is open, and its only step is this review, so it gives no finding.
- verify: The code of D2 to D5 and its tests were also read for coherence, and no drift was found. The grades of their requirements belong to the other batches.
- verify: The defect of R-1 is gone: a_pipe_on_stdin_and_a_terminal_on_stdout and a_file_on_stdout_and_a_terminal_on_the_other_streams give the three streams different kinds.
- verify: Task 5.3 is open. Its only step is this review, so it is no open-task finding.
- verify: This batch graded the two lua-scripts requirements only. It read the code of D1, D2, D3 and D5 for drift and found none, but it graded none of their requirements.
- verify: Batch 3 read decision D3 and invariant I2 in the code and the tests. Both hold. The other decisions, invariants and the row R-1 belong to requirements of the other batches.
- verify: The one open task, 5.3, is this review, so it gets no open-task finding.
- verify: D5 and I5 hold: owner_field lists the three fields of anti_idle, the error has the text that D5 gives, and the comment of Trust::SharedPlugin and both decision pages name the anti-idle line.
- verify: The one open task is 5.3, which is this review, so it gives no finding.
- verify: The row R-1 of prior.json is about the filter of the dry run, which is outside the requirement of this batch. This batch did not check it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Requirement: A dry run on a terminal shows no control character"],"WHERE stdout is not a terminal, it SHALL write the exact text of each line."] | resolved | resolved in round 2 from fixed 0664443f2d1566eeb169e344c6f8d79f48798ffd | 1 |  |  | Each planned test of the filter gives stdin, stdout and stderr the same kind: all a terminal, or all a pipe. So a print_filtered that reads is_terminal of stdin or stderr passes all four tests, and then `printf ... \| mu world input` on a terminal, the form that the guide shows, writes the raw escape sequence (stdin), or `mu world input > file` gets filtered text (stdin or stderr). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/lib.rs | 33ae9e08d8f367c57e079a6f1a4fc9e50fae751f |
| crates/mu-cli/src/world.rs | 9845d5dc6f2e38c43d28a8d4ae8bb8de8f35eee3 |
| crates/mu-cli/tests/support/process.rs | 20c2bcebe31530c2668d6894770bc0c124b77bb3 |
| crates/mu-cli/tests/world_config.rs | e44bb575d33be8c18f40ce5fe2047017580bd6d5 |
| crates/mu-cli/tests/world_input.rs | 3492cc8752801d1224de410525e7cb61c0d8c932 |
| crates/mu-core/src/rules.rs | 2d12da2a190200aadd44aa8afa1c55453d4e20eb |
| crates/mu-core/src/world/check.rs | 2005e3d7a0a8382e01045e9c9ff2b42cfe7354bd |
| crates/mu-core/src/world/layer.rs | 9e00b84b216a41a501caf581b7a8e7e0bb244303 |
| crates/mu-core/tests/scripts.rs | b061c05d5220d83aae6329251c5c23253bf161ca |
| crates/mu-core/tests/world_config.rs | 42af6f3ee24d236b083c93211c42b337156d6793 |
| crates/mu-tui/src/update.rs | 84f2baf4066ba06c8aca1ff6a876661fbe17c8e4 |
| crates/mu-tui/tests/app.rs | 4a960a2052eff492fa3854c9d02a62c2398dec53 |
| docs/src/content/docs/decisions/lua-scripting.md | 435e3949cd9381e94a622fb1725e2860ffcb171d |
| docs/src/content/docs/decisions/world-type-profiles.md | 34c000504cc72403dbbe9d4d455ff003ff9fd8e8 |
| docs/src/content/docs/guides/configuration.md | bb9d88d88d6cbf5e17a3b73a4ec4487600ebb1a1 |
| docs/src/content/docs/guides/first-run.md | 26470b82b8e678c1c57770c93b76b3b7d0d85e89 |
| openspec/changes/sent-idle-followups/.openspec.yaml | 5e8de660625c6a9aef485f5a4eaa4c2d2900851e |
| openspec/changes/sent-idle-followups/clarify.md | 55865e6a1d8a4ff4de04e233d7477e42fb66db5f |
| openspec/changes/sent-idle-followups/design.md | 31d1daa4ca24e1021f147216c0b255883b4f6841 |
| openspec/changes/sent-idle-followups/proposal.md | 9b1d653db2c9a1042a38705130801a7334c523b6 |
| openspec/changes/sent-idle-followups/specs/line-rules/spec.md | a2613678c97a0a55e898a2953cce9576cc4b5a20 |
| openspec/changes/sent-idle-followups/specs/lua-scripts/spec.md | 586557528d88da8123b2343be9900795cfecb1e3 |
| openspec/changes/sent-idle-followups/specs/terminal-client/spec.md | 299060fc48ee3f3b355ecbaecc9f70b21459cfad |
| openspec/changes/sent-idle-followups/specs/world-config/spec.md | c6d813ca15fc99b29bb5d91c0002036ea735835c |
| openspec/changes/sent-idle-followups/tasks.md | sha256:f54c3875d02b20f9eb3b05bf8542ec9ba2794c04fa616496eb00f09b2bb6f013 |
| openspec/review.json | absent |

## Plan review (2026-12-11)

Verdict approve-with-notes at head 9f843aa21481aaf8abb80ec71696636d050823f8.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | Each planned test of the filter gives stdin, stdout and stderr the same kind: all a terminal, or all a pipe. So a print_filtered that reads is_terminal of stdin or stderr passes all four tests, and then `printf ... \| mu world input` on a terminal, the form that the guide shows, writes the raw escape sequence (stdin), or `mu world input > file` gets filtered text (stdin or stderr). | specs/lua-scripts/spec.md > Requirement: A dry run on a terminal shows no control character — "WHERE stdout is not a terminal, it SHALL write the exact text of each line." | In task 4.1, add two cases to crates/mu-cli/tests/world_input.rs where the streams differ. One has stdin in a pipe and stdout on the pseudo-terminal, and expects U+FFFD. The other has stdin and stderr on the pseudo-terminal and stdout in a file or a pipe, and expects the exact ESC. A start of PtyVerb that runs `sh -c` with the pipe or the redirection gives both. Add the mutation: if print_filtered reads is_terminal of stdin or stderr, make sure that one of them fails. Verify with `cargo nextest run -p mu-cli --test world_input --locked`. |  |  | false-test |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
