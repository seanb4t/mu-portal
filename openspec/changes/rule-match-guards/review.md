---
verdict: approve
phase: plan
reviewed_at: 2026-12-08T14:38:50+00:00
head: 362c737f31a5fa6eb9b6863526620d7c6cf164a4
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8b682e72c74726b69cbb2ced88e5f3d6785bba3e | f9f38aab317b403b9489eddaf414840ee7a8e3ed8ca0e97b61cbcbcd457e7e77 | b6ca24d8d825 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 362c737f31a5fa6eb9b6863526620d7c6cf164a4 | 6e9a63ef95fec1d3ca7a321195ab55460e3bd13f1374f73ed129bcb77362c509 | fe286d49a419 | approve | 0 | 0 | 0 | 0 |  |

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
