---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T14:55:52+00:00
head: 9a03b261771a4bdfd4cd148a265d28491f60e0e0
round: 3
next_id: 15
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
| R-13 | verify | blocker | in-change | Task 5.2 is not done: apply.json lists it with done false, and its step is the suite review, not this review or the archive. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch after this review passes, fix or triage each blocker and major finding, and tick 5.2. |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | Task 5.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0, but the box stays open. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none" | Run mise run check on the branch after the fixes of 5.2, and tick 5.3 when it exits 0. |  | severity? should-fix 0.66 | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8b682e72c74726b69cbb2ced88e5f3d6785bba3e | f9f38aab317b403b9489eddaf414840ee7a8e3ed8ca0e97b61cbcbcd457e7e77 | b6ca24d8d825 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 362c737f31a5fa6eb9b6863526620d7c6cf164a4 | 6e9a63ef95fec1d3ca7a321195ab55460e3bd13f1374f73ed129bcb77362c509 | fe286d49a419 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 9a03b261771a4bdfd4cd148a265d28491f60e0e0 | 8c78532699fc10700fc1fdba70c7dc4008fafb096df7af0118cac0f832a402f8 | 1695c5aeb369 | changes-requested | 2 | 0 | 0 | 12 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rule sees the start of a long line | MET | crates/mu-core/src/rules.rs:550 — "&text[..text.floor_char_boundary(match_kib.bytes())]"; crates/mu-core/src/rules.rs:418 — "let plain = cut(&plain, match_kib);"; crates/mu-core/src/session.rs:1233 — ".route(&self.settings.rules, &masked, self.settings.match_kib);"; crates/mu-cli/src/world.rs:275 — "let route = state.route(&world.rules, &line, world.match_kib);"; crates/mu-cli/tests/world_config.rs:1691 — "assert_eq!(out, format!("main\\t{line}\\n"));"; crates/mu-core/tests/scripts.rs:636 — "assert_eq!(event.streams, streams(&["x"]));"; crates/mu-core/src/rules.rs:1426 — "prop_assert!(seen.len() + next.len_utf8() > limit);" |  | 3 |
| A slow rule is off until the world connects again | MET | crates/mu-core/src/rules.rs:497 — "if timed.took > SLOW_MATCH {"; crates/mu-core/src/rules.rs:437 — "if self.off.contains(&rule.id) {"; crates/mu-core/src/rules.rs:534 — "self.off.clear();"; crates/mu-core/src/session.rs:1011 — "self.route.reset();"; crates/mu-core/src/rules.rs:1214 — "line("rest", &[ErrorKind::SlowMatch, ErrorKind::SlowRule]),"; crates/mu-core/src/rules.rs:1257 — "line("exact", &[]),"; crates/mu-core/src/rules.rs:1323 — "assert_eq!(guard.calls("slow"), 1);" |  | 3 |
| An error of the engine counts as no match | MET | crates/mu-core/src/rules.rs:565 — "format!("rule {rule}: the engine failed, so the match counts as no match: {error}"),"; crates/mu-core/src/rules.rs:483 — "Ran::Failed(error) => {"; crates/mu-core/src/rules.rs:1346 — "text.contains("deep")"; crates/mu-core/src/rules.rs:908 — "vec![ErrorKind::EngineError]," |  | 3 |
| A panic in a match turns the rule off | MET | crates/mu-core/src/rules.rs:372 — "let ran = match panic::catch_unwind(AssertUnwindSafe(f)) {"; crates/mu-core/src/rules.rs:489 — "self.off.insert(rule.to_owned());"; crates/mu-core/src/rules.rs:431 — "if !(ended \|\| capture.full() \|\| self.off.contains(&capture.rule)) {"; crates/mu-core/src/rules.rs:1029 — "assert!(matches!(timed.ran, Ran::Panicked(text) if text == "boom"));"; crates/mu-core/src/rules.rs:1381 — "text.contains("boom") && text.contains("panicked")"; crates/mu-core/src/rules.rs:1407 — "line("who", &[ErrorKind::Panicked])," |  | 3 |
| Each value is in its range | MET | crates/mu-core/src/world/check.rs:124 — "if (MatchKib::MIN..=MatchKib::MAX).contains(&kib) {"; crates/mu-core/src/world/check.rs:197 — "if let Some(kib) = fields.match_kib {"; crates/mu-core/src/world/mod.rs:191 — "check::check_match_kib(kib)?;"; crates/mu-cli/tests/world_config.rs:1031 — "fails_naming(&config.list(), &["games/alpha.toml", "match_kib"]);"; crates/mu-cli/tests/world_config.rs:1027 — "assert_eq!(config.list().status.code(), Some(0), "match_kib = {value}");"; crates/mu-core/src/world/mod.rs:816 — "assert_eq!(taken, [false, true, true, false]);" |  | 3 |
| A line rule sees 8 KiB by default | MET | crates/mu-core/src/world/layer.rs:215 — "match_kib: Option<u16>,"; crates/mu-core/src/world/resolve.rs:237 — "match_kib: Some(defaults.match_kib.kib()),"; crates/mu-core/src/world/mod.rs:183 — "pub const DEFAULT: Self = Self(Self::MIN);"; crates/mu-cli/src/world.rs:337 — ""match_kib" => i64::from(world.match_kib.kib()).into(),"; crates/mu-cli/tests/world_config.rs:1006 — "lines_under(&text, "").contains(&"match_kib = 8 # default"),"; crates/mu-cli/tests/world_config.rs:1018 — "lines_under(&text, "").contains(&"match_kib = 24 # characters/alpha/aria.toml")," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A word after the cut | crates/mu-cli/tests/world_config.rs: a_word_after_the_cut | covered | pass | 3 |
| A word before the cut | crates/mu-cli/tests/world_config.rs: a_word_before_the_cut | covered | pass | 3 |
| A character across the cut | crates/mu-cli/tests/world_config.rs: a_character_across_the_cut | covered | pass | 3 |
| A world that sets a wider cut | crates/mu-cli/tests/world_config.rs: a_world_that_sets_a_wider_cut | covered | pass | 3 |
| A character that ends at the cut | crates/mu-cli/tests/world_config.rs: a_character_that_ends_at_the_cut | covered | pass | 3 |
| A wider cut in the session | crates/mu-core/tests/scripts.rs: a_wider_cut_in_the_session | covered | pass | 3 |
| Color codes do not count | crates/mu-cli/tests/world_config.rs: color_codes_do_not_count_in_the_cut | covered | pass | 3 |
| The cut applies to until | crates/mu-cli/tests/world_config.rs: the_cut_applies_to_until | covered | pass | 3 |
| A slow pattern | crates/mu-core/src/rules.rs: a_slow_pattern, the_text_of_a_slow_rule | covered | pass | 3 |
| A slow pattern with no match | crates/mu-core/src/rules.rs: a_slow_pattern_with_no_match_tries_the_next_rule | covered | pass | 3 |
| A slow match that ends at the backtrack limit | crates/mu-core/src/rules.rs: a_slow_backtrack_limit_turns_the_rule_off | covered | pass | 3 |
| A slow pattern with a bad name | crates/mu-core/src/rules.rs: a_slow_pattern_with_a_bad_name | covered | pass | 3 |
| A match of exactly 250 ms | crates/mu-core/src/rules.rs: the_slow_limit_is_above_250_ms | covered | pass | 3 |
| A connect turns the rule on again | crates/mu-core/src/rules.rs: a_connect_turns_the_rule_on_again | covered | pass | 3 |
| A slow pattern starts no capture | crates/mu-core/src/rules.rs: a_slow_pattern_starts_no_capture | covered | pass | 3 |
| A slow until ends the capture | crates/mu-core/src/rules.rs: a_slow_until_ends_the_capture | covered | pass | 3 |
| A stack overflow of the engine | crates/mu-core/src/rules.rs: a_stack_overflow_of_the_engine | covered | pass | 3 |
| A pattern that panics | crates/mu-core/src/rules.rs: a_pattern_that_panics, watch_catches_a_panic | covered | pass | 3 |
| An until that panics | crates/mu-core/src/rules.rs: an_until_that_panics | covered | pass | 3 |
| The edges of each range | crates/mu-cli/tests/world_config.rs: edges_of_each_range | covered | pass | 3 |
| The edges of the attempts | crates/mu-cli/tests/world_config.rs: edges_of_the_attempts | covered | pass | 3 |
| The edges of match_kib | crates/mu-cli/tests/world_config.rs: the_edges_of_match_kib | covered | pass | 3 |
| The default of match_kib | crates/mu-cli/tests/world_config.rs: the_default_of_match_kib | covered | pass | 3 |
| A character sets match_kib | crates/mu-cli/tests/world_config.rs: a_character_sets_match_kib | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_pattern_that_backtracks_too_much)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --lib --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/cut/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::tests::watch_/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/match_kib/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/slow_|turns_the_rule_on|is_off_runs|off_and_once/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/stack_overflow_of|that_panics|reports_each_kind_once/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_cut_is_a_prefix_on_a_boundary)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_wider_cut_in_the_session)'`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate rule-match-guards --strict`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_across_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_sets_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_that_ends_at_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_word_after_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_word_before_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_world_that_sets_a_wider_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=color_codes_do_not_count_in_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_each_range)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_attempts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_cut_applies_to_until)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_of_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_match_kib)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_connect_turns_the_rule_on_again)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_pattern_that_panics)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::watch_catches_a_panic)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_backtrack_limit_turns_the_rule_off)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_no_match_tries_the_next_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_text_of_a_slow_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_until_ends_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_stack_overflow_of_the_engine)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::an_until_that_panics)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_slow_limit_is_above_250_ms)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_wider_cut_in_the_session)'`

## Dropped

None.

## Lens notes

- verify: The requirement 'An error of the engine counts as no match' states that for until the capture goes on. rules.rs 424-433 does it, but no scenario and no test runs an engine error other than the backtrack limit on until.
- verify: an_until_that_panics and a_slow_until_ends_the_capture assert error kinds, not the text. The rule id reaches the text through the same id that judge puts in off, which the third line of each test checks, and the shared texts are asserted by a_pattern_that_panics and the_text_of_a_slow_rule.
- verify: Rows R-1, R-3, R-5, R-6, R-9, R-10 and R-11 of prior.json, which touch the requirements of this batch, are fixed at head: Timed carries took for each Ran, and the named tests exist and pass.
- verify: Tasks 5.2 and 5.3 are open in apply.json. They are change-wide, not tied to a requirement of this batch, so this batch leaves the open-task findings to batch 1. Task 5.1 is this review and stays open by rule.
- verify: The merge of match_kib needs no edit of merge.rs: merge_layers is generic over the serde fields of LayerFields, so the new Option<u16> field merges like columns.
- verify: The layer check runs check_match_kib per file before the merge (check.rs:197), so a value of 7 or 33 names the file that sets it; MatchKib::new in resolve.rs:353 re-checks the merged value through the same function, so the range has one copy as D1 says.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"IF one match of a rule takes more than 250 ms, THEN the server SHALL turn that rule off until the world connects again."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | pap-1: A match that runs more than 250 ms and then fails with the backtrack limit or another engine error keeps its rule on: Ran::Failed carries no Duration, and D4 keeps the rule on for each Failed. The requirement turns off a rule for any match that takes more than 250 ms, so a rule that hits the limit slowly stalls the world again on every line.; ped-1: A match that takes more than 250 ms and then ends at the backtrack limit or another engine error never turns its rule off: Ran::Failed carries no duration and D4 keeps the rule on, so the costliest match repeats on every line. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The comment of the backtrack limit in `rules.rs` says \\"backtracks\\", not \\"steps\\". The configuration guide says the same."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.61 | The What Changes item that renames the backtrack limit from steps to backtracks, in the comment and in the configuration guide, has no requirement in the delta specs. Only D5 and tasks 3.2 and 4.1 carry it. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: What each outcome does"],"The limit is the constant `SLOW_MATCH`, 250 ms. A `Done` that takes exactly 250 ms is not slow."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | D4 sets the slow limit on an equality (exactly 250 ms is not slow), but no planned test passes 250 ms or one tick past it, so a >= comparison passes every test of task 3.3. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A `MatchKib` holds a value from 8 to 32. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `match_kib_out_of_range_is_refused` in `crates/mu-core/src/world/check.rs`."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I1 places its enforcement in the MatchKib constructor, but its named test exercises check_fields only, and only at 7 and 33. A MatchKib::new that accepts 33 or refuses 32 passes every planned test. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The field match_kib"],"Make sure that the tests of a reload still pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: none"] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | No test passes a non-default match_kib through the session. Every cut scenario runs mu world match, and task 1.4 verifies only the existing reload tests, so a session that routes with MatchKib::DEFAULT or keeps the old value after a reload passes every planned test. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A rule sees the start of a long line"],"It SHALL cut the text at the last character boundary at or before that count of bytes, so no character is cut in two."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I2's proptest checks prefix, bound and boundary but not that the cut is the last boundary at or before the limit. A cut of text.get(..bytes).unwrap_or("") sees nothing when the limit splits a character, and it passes the proptest and the scenario A character across the cut. |
| R-7 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: `match_kib` is a field of the world, in a newtype"],"`FIELD_PATHS` gets `match_kib` after `line_break`, so `mu world show`, the configuration store and `mu config` list it."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.74 | D1 and the proposal say that the configuration store and mu config list the world FIELD_PATHS. They list the client FIELD_PATHS of mu-config, so match_kib does not reach them, and the task 1.3 check of config_store proves nothing about match_kib. |
| R-8 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: `match_kib` is a field of the world, in a newtype"],"A reload gives the new value to the next line."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.74 | D1 says a reload gives the new match_kib to the next line. A Replace waits in pending, and the session takes it only when the connection goes down or at the next connect, so a connected world keeps the old value until then. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"A rule that is off SHALL NOT run, SHALL start no capture, and SHALL record no other error."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.71 | A slow pattern that matches, with a template that expands to a bad name, gives a second error on that line (BadName after SlowRule). No scenario covers this, and Not covered does not list it, while the requirement says the rule records one error. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: What each outcome does"],"\| `Done` in more than 250 ms \| The result counts \| Off \|"] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? should-fix 0.60 | A slow pattern that does not match must let the next rule try the same line. Every slow-pattern test planned in task 3.3 uses a pattern that matches, so an early return after a slow no-match goes unseen. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: Each rule reports each kind of error at most once until `reset`."] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  |  | I4 and I5 hold over any sequence of lines, outcomes and resets, an unbounded domain, but their planned tests are fixed examples. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-cli/src/world.rs",335] | resolved | resolved in round 3 from fixed 9097e877ba142d92841fe78e1c3c07eae1b0b4dd | 1 |  | severity? blocker 0.63 | The per-field wiring of `mu world show` (`value_of`) is neither in the Reuse list nor in a task, though every FIELD_PATHS entry needs an arm there. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 76baf186cefc340622944df745f2ba1a802ec8b0 | 3 |  |  | Task 5.2 is not done: apply.json lists it with done false, and its step is the suite review, not this review or the archive. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | 76baf186cefc340622944df745f2ba1a802ec8b0 | 3 |  | severity? should-fix 0.66 | Task 5.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0, but the box stays open. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/world.rs | dc0674a0a2053d4e76cc036ba278b86793f99351 |
| crates/mu-cli/tests/source_rules.rs | 6355fd6fb3418f3241c149c1bcfb384e56a9f0e6 |
| crates/mu-cli/tests/world_config.rs | ebc62369875ce6d6f24554185720f6478827dcd4 |
| crates/mu-core/src/portal.rs | 7987f914cb8227b6c0c105a33e8c892032bdcd21 |
| crates/mu-core/src/rules.rs | b0f7547d2d4cecb2b7093859eccf3c6b327afdce |
| crates/mu-core/src/session.rs | 1f4343648ef2c2522cd99812988a7231de0e45cc |
| crates/mu-core/src/world/check.rs | 5006713ae39c04724c3f443735d3d1103c14fd01 |
| crates/mu-core/src/world/layer.rs | 1fbef8571c2200c38f0dccd20dd6c6fa35705758 |
| crates/mu-core/src/world/mod.rs | b9e8ea69f30722de6b7a9aeffd95856de665bca4 |
| crates/mu-core/src/world/resolve.rs | 029d0993db8dbb06c302a99f97f2052c091181d8 |
| crates/mu-core/tests/scripts.rs | 8facb5a632ccd62fd141c1fe8db83dd328fb052c |
| crates/mu-core/tests/support/mod.rs | fe476f1e5d8935cbfeeac9fdafdd16300ea785a5 |
| docs/src/content/docs/guides/configuration.md | e43bf3516947382ef1aba5effeb5c40f9adda2bb |
| openspec/changes/rule-match-guards/.openspec.yaml | c72a33be172a941b0632c8f8f269101f0134f2b4 |
| openspec/changes/rule-match-guards/clarify.md | 1d9baac3ed72725f059916d02796ba0a9cd2e032 |
| openspec/changes/rule-match-guards/design.md | e0a5c48abe5bb7da295ca921a079a46240df20c6 |
| openspec/changes/rule-match-guards/proposal.md | 8572eee15d03feb964de26321b71fccd7f3400c9 |
| openspec/changes/rule-match-guards/specs/line-rules/spec.md | 06cb09d116ee08a5f86e16cd25b447d29a049d92 |
| openspec/changes/rule-match-guards/specs/world-config/spec.md | 853fb655016938ef00ee989ab2f1684620ba343f |
| openspec/changes/rule-match-guards/tasks.md | sha256:4cddafa330849772b60ffc758f82aa202a57ce1752c3ad7b77d84d567c4c2398 |
| openspec/review.json | absent |

## Plan review (2026-12-08)

Verdict approve at head 362c737f31a5fa6eb9b6863526620d7c6cf164a4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
