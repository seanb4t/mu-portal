---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-11T22:51:46+00:00
head: 9f843aa21481aaf8abb80ec71696636d050823f8
round: 1
next_id: 2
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
| Plan and implement the fix for issue #441 | goal | The fields of a rule are checked at the load; A bad name is reported once; A hook cannot name a stream of the client |
| Plan and implement the fix for issue #445 | goal | Keys move the focus; A dry run on a terminal shows no control character; A shared plugin layer cannot set the connection |
| The server refuses the stream `sent` for a line from the game, as it refuses `notices`. This holds for a fixed stream of a rule, for a stream template of a rule and for a hook. The guide of the rules says so. (#441) | what-changes | The fields of a rule are checked at the load; A bad name is reported once; A hook cannot name a stream of the client |
| An anti-idle line does not mark a world out of focus with `*`. A reply of the game to it still does. (#445) | what-changes | Keys move the focus |
| `mu world input` and `mu world input --idle` write each control character but a tab as U+FFFD, if stdout is a terminal. In a pipe or a file, the output keeps the exact text of the line. (#445) | what-changes | A dry run on a terminal shows no control character |
| A layer of a shared plugin cannot set `anti_idle.mode`, `anti_idle.command` or `anti_idle.seconds`. (#445) | what-changes | A shared plugin layer cannot set the connection |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | Each planned test of the filter gives stdin, stdout and stderr the same kind: all a terminal, or all a pipe. So a print_filtered that reads is_terminal of stdin or stderr passes all four tests, and then `printf ... \| mu world input` on a terminal, the form that the guide shows, writes the raw escape sequence (stdin), or `mu world input > file` gets filtered text (stdin or stderr). | specs/lua-scripts/spec.md > Requirement: A dry run on a terminal shows no control character — "WHERE stdout is not a terminal, it SHALL write the exact text of each line." | In task 4.1, add two cases to crates/mu-cli/tests/world_input.rs where the streams differ. One has stdin in a pipe and stdout on the pseudo-terminal, and expects U+FFFD. The other has stdin and stderr on the pseudo-terminal and stdout in a file or a pipe, and expects the exact ESC. A start of PtyVerb that runs `sh -c` with the pipe or the redirection gives both. Add the mutation: if print_filtered reads is_terminal of stdin or stderr, make sure that one of them fails. Verify with `cargo nextest run -p mu-cli --test world_input --locked`. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9f843aa21481aaf8abb80ec71696636d050823f8 | 792da01b81a31df8c2eb56ea53c6012ca7f6165e471fc535d1087c1e787f69b4 | 311d6214ea50 | approve-with-notes | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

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

- plan-approach: The text of the GitHub issues #441 and #445 is not in the repository, so the intent map takes their content from proposal.md and clarify.md.
- plan-approach: docs/src/content/docs/guides/first-run.md line 85 says that a world out of focus that gets a line shows `*`. After D3 an anti-idle line is an exception, and no task changes that page.
- plan-approach: The requirement `mu world input` shows what the game gets in openspec/specs/lua-scripts/spec.md says that the verb prints each line on stdout, with no exception for a terminal. The new requirement on the dry run narrows it and the delta does not modify it.
- plan-approach: In a layout with no output of `sent` and no `quiet sent`, the first anti-idle line of a world adds one warning line to its pane (on_event in crates/mu-tui/src/update.rs). After D3 that warning gives no `*` either, which agrees with the requirement text.
- plan-edges: I1: No line from the game has the stream `notices` or `sent` \| enforced at game_stream and RuleState::hooked in crates/mu-core/src/rules.rs (tasks 1.1, 1.2) \| boundary test a_fixed_stream_names_sent (upper case, second entry), a_capture_names_sent (both cases), a_fixed_stream_that_starts_with_sent, a_hook_cannot_name_sent. session.rs passes each stream of a game line through one of the two functions, and a prompt always has main.
- plan-edges: I2: An input event of the source system never changes the mark \| enforced at on_event in crates/mu-tui/src/update.rs (task 3.1) \| boundary test an_anti_idle_line_gives_no_mark (mark off), an_anti_idle_line_keeps_a_mark (mark on), a_hidden_echo_marks_a_world_out_of_focus (other source, same kind).
- plan-edges: I3: The dry run writes no control character but a tab and a line end to a terminal \| enforced at print_filtered in crates/mu-cli/src/lib.rs (task 4.1) \| boundary test the two tests on a terminal, with a C0 and a C1 character and a tab. See ped-1 for the stream that the check reads.
- plan-edges: I4: The dry run writes the exact text of each line to a pipe \| enforced at print_filtered (task 4.1) \| boundary test the two tests in a pipe. See ped-1.
- plan-edges: I5: No layer with Trust::SharedPlugin sets a field of anti_idle \| enforced at check_layer in crates/mu-core/src/world/check.rs (task 2.1), which runs on each layer before the merge \| boundary test plugin_cannot_set_the_connection with the four cases. The case mode = "off" resolves without the check, so it proves the mode field.
- plan-edges: I6: A world gets at most one bad-name error for its hooks until the next connect \| enforced at the flag hook_reported in crates/mu-core/src/rules.rs \| boundary test the two hook tests and the unit test reset_reports_a_hook_of_the_notices_again. Not covered lists the case of two hooks with two names.
- plan-edges: I7: A printed line holds no CR and no LF, so the line break that REPORT keeps is the end of a line \| enforced at has_line_break, through run_player_hooks and run_idle_hooks \| boundary test a_line_break_in_the_dry_run, which exists.
- plan-edges: The modified requirements drop no check of the specs in openspec/specs. The diff of each one only adds.
- plan-edges: No probe ran: the enforcement points are Rust code, not a script.
- plan-fit: Each Reuse row names the closest existing pattern: game_stream and RuleState::hooked are the only two places that check NOTICES in mu-core; print and report_to are the cited neighbours; PtyVerb has no write-without-wait method, so the new one is not a copy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Requirement: A dry run on a terminal shows no control character"],"WHERE stdout is not a terminal, it SHALL write the exact text of each line."] | fixed | 0664443f2d1566eeb169e344c6f8d79f48798ffd | 1 |  |  | Each planned test of the filter gives stdin, stdout and stderr the same kind: all a terminal, or all a pipe. So a print_filtered that reads is_terminal of stdin or stderr passes all four tests, and then `printf ... \| mu world input` on a terminal, the form that the guide shows, writes the raw escape sequence (stdin), or `mu world input > file` gets filtered text (stdin or stderr). |
