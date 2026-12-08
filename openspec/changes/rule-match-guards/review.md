---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-08T14:28:25+00:00
head: 8b682e72c74726b69cbb2ced88e5f3d6785bba3e
round: 1
next_id: 13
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
| Start #339 with /opsx:propose (the owner answered go ahead) | goal | A rule sees the start of a long line; A slow rule is off until the world connects again; An error of the engine counts as no match; A panic in a match turns the rule off; Each value is in its range; A line rule sees 8 KiB by default |
| A rule sees only the first `match_kib` KiB of the text of a line, cut at a character boundary. `match_kib` is a new field of a world, from 8 to 32, and the default is 8. `pattern` and `until` both see the cut text. The line itself is not cut: the journal and the client get all of it. | what-changes | A rule sees the start of a long line; Each value is in its range; A line rule sees 8 KiB by default |
| The server measures each match of a rule. If one match takes more than 250 ms, the server turns that rule off until the world connects again. It records one script error that names the rule. The result of the slow match stands for its line. | what-changes | A slow rule is off until the world connects again |
| A runtime error of the engine other than the backtrack limit counts as no match, as a slow match does. The server records one script error that names the rule and the error of the engine. The text no longer calls it the backtrack limit. | what-changes | An error of the engine counts as no match |
| If the engine panics during a match, the server catches the panic. The match counts as no match. The server turns that rule off until the world connects again, and records one script error that names the rule. The session goes on. | what-changes | A panic in a match turns the rule off |
| A capture whose `until` is slow or panics ends at that line. The line keeps the streams of the capture. | what-changes | A slow rule is off until the world connects again; A panic in a match turns the rule off |
| `mu world match` applies the same cap, limit and guards, and prints each error on stderr. | what-changes | A rule sees the start of a long line; A slow rule is off until the world connects again; An error of the engine counts as no match; A panic in a match turns the rule off |
| The comment of the backtrack limit in `rules.rs` says "backtracks", not "steps". The configuration guide says the same. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: A match that runs more than 250 ms and then fails with the backtrack limit or another engine error keeps its rule on: Ran::Failed carries no Duration, and D4 keeps the rule on for each Failed. The requirement turns off a rule for any match that takes more than 250 ms, so a rule that hits the limit slowly stalls the world again on every line.; ped-1: A match that takes more than 250 ms and then ends at the backtrack limit or another engine error never turns its rule off: Ran::Failed carries no duration and D4 keeps the rule on, so the costliest match repeats on every line. | specs/line-rules/spec.md > Requirement: A slow rule is off until the world connects again — "IF one match of a rule takes more than 250 ms, THEN the server SHALL turn that rule off until the world connects again." | pap-1: Give Ran::Failed the Duration of the match too (or time every outcome in route_with), and in D4 turn the rule off with SlowRule when a Failed match took more than 250 ms. Add a scenario for a slow match that passes the backtrack limit.; ped-1: Make Watch return the elapsed time with every outcome (Failed and Panicked too), and in route_with turn a rule off with SlowRule whenever the elapsed time passes SLOW_MATCH, whatever the outcome. Add a row to the D4 table, and add the test a_slow_backtrack_limit_turns_the_rule_off to task 3.3: the test guard returns Failed(BacktrackLimitExceeded) after 251 ms on line a1, and the test asserts that line a2 runs no match of that rule (call count) and gives no error. |  |  | wrong-behaviour |
| R-2 | plan-approach | blocker | in-change | The What Changes item that renames the backtrack limit from steps to backtracks, in the comment and in the configuration guide, has no requirement in the delta specs. Only D5 and tasks 3.2 and 4.1 carry it. | proposal.md > What Changes — "The comment of the backtrack limit in `rules.rs` says "backtracks", not "steps". The configuration guide says the same." | Add an ADDED requirement to line-rules, with a scenario that a file of the repository decides: the configuration guide names the limit in backtracks and not in steps. Or take the item out of What Changes and leave it to D5 as a non-behaviour edit. |  | severity? should-fix 0.61 | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | D4 sets the slow limit on an equality (exactly 250 ms is not slow), but no planned test passes 250 ms or one tick past it, so a >= comparison passes every test of task 3.3. | design.md > D4: What each outcome does — "The limit is the constant `SLOW_MATCH`, 250 ms. A `Done` that takes exactly 250 ms is not slow." | Add the test the_slow_limit_is_above_250_ms to task 3.3 in crates/mu-core/src/rules.rs: the test guard returns Done after exactly Duration::from_millis(250) for one rule and after 250 ms plus 1 ns for another. Assert that the first stays on with no error and the second is off with one SlowRule error. Include it in the task 3.3 filter, for example test(/slow_limit/). |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | I1 places its enforcement in the MatchKib constructor, but its named test exercises check_fields only, and only at 7 and 33. A MatchKib::new that accepts 33 or refuses 32 passes every planned test. | design.md > Invariants — "I1: A `MatchKib` holds a value from 8 to 32. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `match_kib_out_of_range_" | In task 1.2, make MatchKib::new call one range check of check.rs, as LineBreak::new calls check_line_break, so the range has one copy. Add the unit test match_kib_new_takes_8_to_32 in crates/mu-core/src/world/mod.rs for 7, 8, 32 and 33, and point I1 at it. Verify with cargo nextest run -p mu-core --lib --locked -E 'test(/match_kib/)'. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | No test passes a non-default match_kib through the session. Every cut scenario runs mu world match, and task 1.4 verifies only the existing reload tests, so a session that routes with MatchKib::DEFAULT or keeps the old value after a reload passes every planned test. | tasks.md > 1. The field match_kib — "Make sure that the tests of a reload still pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`." | Add the test a_world_that_sets_a_wider_cut_in_the_session to crates/mu-cli/tests/journal.rs. Use the pattern of a_pattern_that_backtracks_too_much: a character sets match_kib = 32, and a rule matches a word after 8 KiB of a sent line. Assert the stream and that the journal line holds the whole text. Add it to task 1.4 or 2.2 with cargo nextest run -p mu-cli --test journal --locked -E 'test(/wider_cut/)'. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | I2's proptest checks prefix, bound and boundary but not that the cut is the last boundary at or before the limit. A cut of text.get(..bytes).unwrap_or("") sees nothing when the limit splits a character, and it passes the proptest and the scenario A character across the cut. | specs/line-rules/spec.md > Requirement: A rule sees the start of a long line — "It SHALL cut the text at the last character boundary at or before that count of bytes, so no character is cut in two." | In the_cut_is_a_prefix_on_a_boundary, also assert that when the cut is shorter than the text, its length plus the length of the next character is above the limit, and generate texts with multibyte characters around 8192 bytes. In task 2.2, add a_character_that_ends_at_the_cut: 8190 a characters and then é (8192 bytes) with pattern 'é' gives x. |  |  | false-test |
| R-7 | plan-approach | suggestion | in-change | D1 and the proposal say that the configuration store and mu config list the world FIELD_PATHS. They list the client FIELD_PATHS of mu-config, so match_kib does not reach them, and the task 1.3 check of config_store proves nothing about match_kib. | design.md > D1: `match_kib` is a field of the world, in a newtype — "`FIELD_PATHS` gets `match_kib` after `line_break`, so `mu world show`, the configuration store and `mu config` list it." | In D1 say that only mu world show lists the world FIELD_PATHS, and drop the configuration store and mu config from the Impact of proposal.md and from the check of task 1.3. |  | severity? should-fix 0.74 |  |
| R-8 | plan-approach | suggestion | in-change | D1 says a reload gives the new match_kib to the next line. A Replace waits in pending, and the session takes it only when the connection goes down or at the next connect, so a connected world keeps the old value until then. | design.md > D1: `match_kib` is a field of the world, in a newtype — "A reload gives the new value to the next line." | Write in D1 that a reload gives the new value at the next connect, as it does for the rules, and keep the guide to that. |  | severity? should-fix 0.74 |  |
| R-9 | plan-edges | suggestion | in-change | A slow pattern that matches, with a template that expands to a bad name, gives a second error on that line (BadName after SlowRule). No scenario covers this, and Not covered does not list it, while the requirement says the rule records one error. | specs/line-rules/spec.md > Requirement: A slow rule is off until the world connects again — "A rule that is off SHALL NOT run, SHALL start no capture, and SHALL record no other error." | State in D4 whether a slow match with a bad name reports both errors. Then add the test a_slow_pattern_with_a_bad_name to task 3.3 in crates/mu-core/src/rules.rs, or list the input under Not covered. |  | severity? should-fix 0.71 |  |
| R-10 | plan-edges | suggestion | in-change | A slow pattern that does not match must let the next rule try the same line. Every slow-pattern test planned in task 3.3 uses a pattern that matches, so an early return after a slow no-match goes unseen. | design.md > D4: What each outcome does — "\| `Done` in more than 250 ms \| The result counts \| Off \|" | Add the test a_slow_pattern_with_no_match_tries_the_next_rule to task 3.3 in crates/mu-core/src/rules.rs: the guard reports `slow` (pattern '^b') as slow on the line a1, and the test asserts the stream rest and one SlowRule error. |  | severity? should-fix 0.60 |  |
| R-11 | plan-edges | suggestion | in-change | I4 and I5 hold over any sequence of lines, outcomes and resets, an unbounded domain, but their planned tests are fixed examples. | design.md > Invariants — "I5: Each rule reports each kind of error at most once until `reset`." | Add a proptest to crates/mu-core/src/rules.rs that uses the proptest crate, following a_capture_never_holds_more_than_its_lines. It drives the counting test guard with a generated sequence of outcomes and resets, and asserts that a rule that is off gets no call before a reset and that each (rule, kind) error appears at most once between resets. |  |  |  |
| R-12 | plan-fit | suggestion | in-change | The per-field wiring of `mu world show` (`value_of`) is neither in the Reuse list nor in a task, though every FIELD_PATHS entry needs an arm there. | crates/mu-cli/src/world.rs:335 — ""columns" => i64::from(world.columns).into()," | Name `value_of` in crates/mu-cli/src/world.rs in task 1.3 and in Reuse, with a `match_kib` arm that follows the `columns` arm. The test at world.rs:393 asserts a value for each path. |  | severity? blocker 0.63 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8b682e72c74726b69cbb2ced88e5f3d6785bba3e | f9f38aab317b403b9489eddaf414840ee7a8e3ed8ca0e97b61cbcbcd457e7e77 | b6ca24d8d825 | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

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

- plan-approach: proposal.md, Choices the owner will notice, says the tests set the limit to zero so that each match is slow. D3 rejects that and uses a test guard. The proposal line is stale and the owner reads it.
- plan-approach: proposal.md, Impact, says session.rs and world.rs need no change to the calls. D2 and task 2.1 add a MatchKib argument to route, so both calls change.
- plan-approach: The goal names issue #339. This agent has no tool to read the issue, so the goal entry maps to the requirements by the proposal, which says the change closes #339.
- plan-approach: The Display of a stack overflow in fancy-regex 0.21.0 is 'Error executing regex: Max stack size exceeded for backtracking'. It contains 'stack' and not 'backtrack limit', so the scenario 'A stack overflow of the engine' holds with the D4 text.
- plan-edges: I1: A MatchKib holds 8 to 32 \| enforced at MatchKib::new in crates/mu-core/src/world/mod.rs and check_fields in check.rs (planned) \| boundary test match_kib_out_of_range_is_refused (check_fields, 7 and 33 only) and the_edges_of_match_kib (CLI, 7/8/32/33); none for MatchKib::new (ped-3)
- plan-edges: I2: The text a rule sees is a prefix of the plain text, at most match_kib KiB, ending at a char boundary \| enforced at route in rules.rs (planned) \| boundary test proptest the_cut_is_a_prefix_on_a_boundary, without maximality (ped-5)
- plan-edges: I3: A panic of a match never leaves route \| enforced at Watch catch_unwind in rules.rs (planned) \| boundary test watch_catches_a_panic, a_pattern_that_panics, an_until_that_panics
- plan-edges: I4: A rule that is off runs no match until reset \| enforced at the set off in route_with (planned) \| boundary test a_rule_that_is_off_runs_no_match with a counting guard
- plan-edges: I5: Each rule reports each kind of error at most once until reset \| enforced at RuleState::report \| boundary test a_rule_reports_each_kind_once, extended
- plan-edges: I6: One match of more than 250 ms turns its rule off (spec) \| enforced at route_with for Done only \| boundary test none for Failed after 250 ms (ped-1)
- plan-edges: I7: A Done of exactly 250 ms is not slow (D4) \| enforced at the SLOW_MATCH comparison in route_with (planned) \| boundary test none (ped-2)
- plan-edges: I8: The session routes with the world's match_kib and takes a reload's value (D1) \| enforced at portal.rs and session.rs Settings (planned) \| boundary test none (ped-4)
- plan-edges: I9: reset clears off at each connect and disconnect \| enforced at session.rs down() line 830 and the connect at line 1009, which already call route.reset() \| boundary test a_connect_turns_the_rule_on_again (unit)
- plan-edges: No enforcement point exists yet as a script. Every guard is new Rust code, so no probe was run.
- plan-edges: fancy-regex 0.21.0 RuntimeError is #[non_exhaustive] with unit variants StackOverflow and BacktrackLimitExceeded, so the test guard can construct Failed(StackOverflow). Its Display contains 'stack' and not 'backtrack limit', as the scenario needs.
- plan-edges: No weakened check found: the existing requirement 'A slow match counts as no match' keeps its behaviour under D4, and no existing test matches a rule past 8 KiB (match_cuts_a_long_line_as_the_session_does uses ^a).
- plan-edges: The FIELD_PATHS of mu-config, which the config store and mu config list, is a separate list of client fields from the world FIELD_PATHS in crates/mu-core/src/world/resolve.rs. For information only: the plan's other lenses judge it.
- plan-fit: The Reuse rows of design.md name the closest patterns (LineBreak, columns, line_break session wiring, pipeline.rs catch_unwind, RuleState::report). The repository has no helper for the text of a panic payload, so Watch has nothing to reuse there.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"IF one match of a rule takes more than 250 ms, THEN the server SHALL turn that rule off until the world connects again."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | pap-1: A match that runs more than 250 ms and then fails with the backtrack limit or another engine error keeps its rule on: Ran::Failed carries no Duration, and D4 keeps the rule on for each Failed. The requirement turns off a rule for any match that takes more than 250 ms, so a rule that hits the limit slowly stalls the world again on every line.; ped-1: A match that takes more than 250 ms and then ends at the backtrack limit or another engine error never turns its rule off: Ran::Failed carries no duration and D4 keeps the rule on, so the costliest match repeats on every line. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The comment of the backtrack limit in `rules.rs` says \\"backtracks\\", not \\"steps\\". The configuration guide says the same."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.61 | The What Changes item that renames the backtrack limit from steps to backtracks, in the comment and in the configuration guide, has no requirement in the delta specs. Only D5 and tasks 3.2 and 4.1 carry it. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: What each outcome does"],"The limit is the constant `SLOW_MATCH`, 250 ms. A `Done` that takes exactly 250 ms is not slow."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | D4 sets the slow limit on an equality (exactly 250 ms is not slow), but no planned test passes 250 ms or one tick past it, so a >= comparison passes every test of task 3.3. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A `MatchKib` holds a value from 8 to 32. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `match_kib_out_of_range_is_refused` in `crates/mu-core/src/world/check.rs`."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I1 places its enforcement in the MatchKib constructor, but its named test exercises check_fields only, and only at 7 and 33. A MatchKib::new that accepts 33 or refuses 32 passes every planned test. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The field match_kib"],"Make sure that the tests of a reload still pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: none"] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | No test passes a non-default match_kib through the session. Every cut scenario runs mu world match, and task 1.4 verifies only the existing reload tests, so a session that routes with MatchKib::DEFAULT or keeps the old value after a reload passes every planned test. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A rule sees the start of a long line"],"It SHALL cut the text at the last character boundary at or before that count of bytes, so no character is cut in two."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I2's proptest checks prefix, bound and boundary but not that the cut is the last boundary at or before the limit. A cut of text.get(..bytes).unwrap_or("") sees nothing when the limit splits a character, and it passes the proptest and the scenario A character across the cut. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: `match_kib` is a field of the world, in a newtype"],"`FIELD_PATHS` gets `match_kib` after `line_break`, so `mu world show`, the configuration store and `mu config` list it."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.74 | D1 and the proposal say that the configuration store and mu config list the world FIELD_PATHS. They list the client FIELD_PATHS of mu-config, so match_kib does not reach them, and the task 1.3 check of config_store proves nothing about match_kib. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: `match_kib` is a field of the world, in a newtype"],"A reload gives the new value to the next line."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.74 | D1 says a reload gives the new match_kib to the next line. A Replace waits in pending, and the session takes it only when the connection goes down or at the next connect, so a connected world keeps the old value until then. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"A rule that is off SHALL NOT run, SHALL start no capture, and SHALL record no other error."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.71 | A slow pattern that matches, with a template that expands to a bad name, gives a second error on that line (BadName after SlowRule). No scenario covers this, and Not covered does not list it, while the requirement says the rule records one error. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: What each outcome does"],"\| `Done` in more than 250 ms \| The result counts \| Off \|"] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.60 | A slow pattern that does not match must let the next rule try the same line. Every slow-pattern test planned in task 3.3 uses a pattern that matches, so an early return after a slow no-match goes unseen. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: Each rule reports each kind of error at most once until `reset`."] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I4 and I5 hold over any sequence of lines, outcomes and resets, an unbounded domain, but their planned tests are fixed examples. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-cli/src/world.rs",335] | fixed | 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? blocker 0.63 | The per-field wiring of `mu world show` (`value_of`) is neither in the Reuse list nor in a task, though every FIELD_PATHS entry needs an arm there. |
