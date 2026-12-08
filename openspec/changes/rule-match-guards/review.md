---
verdict: approve
phase: implementation
reviewed_at: 2026-12-08T15:26:48+00:00
head: fa6647f99f631e073188b7c381afa5a7e1743f32
round: 5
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
| 4 | implementation | pass | 35c18df611887c48a0e2dc98fa2ed8c7291a3ae2 | dea2135ba79f1f1106e7e7f6ebc962712a175de6ca8c12866c5873d976592cfb | 8211551a1d57 | approve | 0 | 0 | 0 | 2 |  |
| 5 | implementation | pass | fa6647f99f631e073188b7c381afa5a7e1743f32 | a87a7fc5d7171138a0fc218134560490f40257f04c1c6c1e5c56db033aece07c | 17b362714944 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rule sees the start of a long line | MET | crates/mu-core/src/rules.rs:442 — "let plain = cut(&plain, match_kib);"; crates/mu-core/src/rules.rs:577 — "&text[..text.floor_char_boundary(match_kib.bytes())]"; crates/mu-core/src/session.rs:1240 — ".route(&self.settings.rules, &masked, self.settings.match_kib);"; crates/mu-cli/src/world.rs:275 — "let route = state.route(&world.rules, &line, world.match_kib);"; crates/mu-cli/tests/world_config.rs:1691 — "assert_eq!(out, format!("main\\t{line}\\n"));"; crates/mu-core/src/rules.rs:1592 — "prop_assert!(seen.len() + next.len_utf8() > limit);"; crates/mu-core/tests/scripts.rs:636 — "assert_eq!(event.streams, streams(&["x"]));" |  | 5 |
| A slow rule is off until the world connects again | MET | crates/mu-core/src/rules.rs:522 — "if timed.took > SLOW_MATCH {"; crates/mu-core/src/rules.rs:461 — "if self.off.contains(&rule.id) {"; crates/mu-core/src/rules.rs:484 — "if rule.matcher.until.is_some() && !self.off.contains(&rule.id) {"; crates/mu-core/src/rules.rs:560 — "self.off.clear();"; crates/mu-core/src/rules.rs:1274 — "[line("slow", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1288 — "assert!(text.contains("slow") && text.contains("250 ms"), "{text}");"; crates/mu-core/src/rules.rs:1316 — "line("rest", &[ErrorKind::SlowMatch, ErrorKind::SlowRule])," |  | 5 |
| An error of the engine counts as no match | MET | crates/mu-core/src/rules.rs:592 — "format!("rule {rule}: the engine failed, so the match counts as no match: {error}"),"; crates/mu-core/src/rules.rs:450 — ".unwrap_or(false)"; crates/mu-core/src/rules.rs:1508 — "&& !text.contains("backtrack limit")"; crates/mu-core/src/rules.rs:1477 — "line("who", &[ErrorKind::EngineError])," |  | 5 |
| A panic in a match turns the rule off | MET | crates/mu-core/src/rules.rs:392 — "let ran = match panic::catch_unwind(f) {"; crates/mu-core/src/rules.rs:514 — "self.off.insert(rule.to_owned());"; crates/mu-core/src/rules.rs:455 — "if !(ended \|\| capture.full() \|\| self.off.contains(&capture.rule)) {"; crates/mu-core/src/rules.rs:1092 — "assert!(matches!(timed.ran, Ran::Panicked(text) if text == "boom"));"; crates/mu-core/src/rules.rs:1544 — "text.contains("boom") && text.contains("panicked") && text.contains(PANIC)"; crates/mu-core/src/rules.rs:1573 — "line("who", &[ErrorKind::Panicked])," |  | 5 |
| A pattern has the full syntax of fancy-regex | MET | crates/mu-core/src/rules.rs:464 — "let timed = guard.run(&rule.id, \|\| rule.matcher.pattern.captures(plain));"; crates/mu-cli/tests/world_config.rs:1499 — "assert_eq!(match_lines(&config, &["[Ooc] hi"]), "chan-ooc\\t[Ooc] hi\\n");"; crates/mu-cli/tests/world_config.rs:1533 — "assert_eq!(match_lines(&config, &[line]), format!("public\\t{line}\\n"));"; crates/mu-cli/tests/world_config.rs:1727 — "assert_eq!(first_fields(&match_lines(&end_rule("b"), &[&line])), ["x"]);" |  | 5 |
| A slow match counts as no match | MET | crates/mu-core/src/rules.rs:587 — "fancy_regex::Error::RuntimeError(fancy_regex::RuntimeError::BacktrackLimitExceeded) => {"; crates/mu-core/src/rules.rs:564 — "if self.reported.insert((rule.to_owned(), kind)) {"; crates/mu-cli/tests/journal.rs:458 — "error.text.contains("slow") && error.text.contains("backtrack limit")"; crates/mu-core/src/rules.rs:946 — "vec![ErrorKind::SlowMatch]," |  | 5 |
| A script error names its kind | MET | crates/mu-core/src/rules.rs:302 — "Self::BadName => "bad-name","; crates/mu-core/src/session.rs:1247 — "self.script_error(error.kind.name(), &error.text, 0).await?;"; crates/mu-core/src/session.rs:1322 — ""line-break","; crates/mu-core/src/session.rs:789 — "mu.script.error.kind = kind,"; crates/mu-cli/tests/telemetry_engine.rs:551 — "("mu.script.error.kind", "bad-name")"; crates/mu-cli/tests/telemetry_engine.rs:527 — "("mu.script.error.kind", "line-break")"; crates/mu-core/src/rules.rs:1066 — "fn each_kind_has_its_name() {" |  | 5 |
| Metrics of the worlds | MET | crates/mu-core/src/session.rs:790 — ""monotonic_counter.mu.script.errors" = 1_u64,"; crates/mu-core/src/session.rs:1300 — "self.script_error("depth", &text, depth).await?;"; crates/mu-core/src/session.rs:808 — "self.script_error("rate", &text, depth).await?;"; crates/mu-cli/tests/telemetry_engine.rs:469 — "&[world, ("mu.script.error.kind", "depth")]"; crates/mu-cli/tests/telemetry_engine.rs:495 — "&[("mu.world", "alpha/aria"), ("mu.script.error.kind", "rate")]"; crates/mu-cli/tests/telemetry_engine.rs:573 — "memory.value("mu.commands.dropped", &[("mu.world", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:627 — "memory.value("mu.keepalive.sent", &[("mu.world", "alpha/aria")])," |  | 5 |
| Each value is in its range | MET | crates/mu-core/src/world/check.rs:124 — "if (MatchKib::MIN..=MatchKib::MAX).contains(&kib) {"; crates/mu-core/src/world/check.rs:197 — "if let Some(kib) = fields.match_kib {"; crates/mu-core/src/world/check.rs:33 — "check_fields(&layer.fields).map_err(\|error\| ConfigError::of_field(&layer.origin, &error))?;"; crates/mu-cli/tests/world_config.rs:1031 — "fails_naming(&config.list(), &["games/alpha.toml", "match_kib"]);"; crates/mu-cli/tests/world_config.rs:1027 — "assert_eq!(config.list().status.code(), Some(0), "match_kib = {value}");"; crates/mu-cli/tests/world_config.rs:536 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:594 — "fails_naming(&config.list(), &["games/alpha.toml", "reconnect.attempts"]);" |  | 5 |
| A line rule sees 8 KiB by default | MET | crates/mu-core/src/world/layer.rs:215 — "match_kib: Option<u16>,"; crates/mu-core/src/world/resolve.rs:237 — "match_kib: Some(defaults.match_kib.kib()),"; crates/mu-core/src/world/resolve.rs:35 — ""match_kib","; crates/mu-cli/src/world.rs:337 — ""match_kib" => i64::from(world.match_kib.kib()).into(),"; crates/mu-cli/tests/world_config.rs:1006 — "lines_under(&text, "").contains(&"match_kib = 8 # default"),"; crates/mu-cli/tests/world_config.rs:1018 — "lines_under(&text, "").contains(&"match_kib = 24 # characters/alpha/aria.toml")," |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A word after the cut | crates/mu-cli/tests/world_config.rs: a_word_after_the_cut | covered | pass | 5 |
| A word before the cut | crates/mu-cli/tests/world_config.rs: a_word_before_the_cut | covered | pass | 5 |
| A character across the cut | crates/mu-cli/tests/world_config.rs: a_character_across_the_cut | covered | pass | 5 |
| A world that sets a wider cut | crates/mu-cli/tests/world_config.rs: a_world_that_sets_a_wider_cut | covered | pass | 5 |
| A character that ends at the cut | crates/mu-cli/tests/world_config.rs: a_character_that_ends_at_the_cut | covered | pass | 5 |
| A wider cut in the session | crates/mu-core/tests/scripts.rs: a_wider_cut_in_the_session | covered | pass | 5 |
| Color codes do not count | crates/mu-cli/tests/world_config.rs: color_codes_do_not_count_in_the_cut | covered | pass | 5 |
| The cut applies to until | crates/mu-cli/tests/world_config.rs: the_cut_applies_to_until | covered | pass | 5 |
| A slow pattern | crates/mu-core/src/rules.rs: a_slow_pattern, the_text_of_a_slow_rule | covered | pass | 5 |
| A slow pattern with no match | crates/mu-core/src/rules.rs: a_slow_pattern_with_no_match_tries_the_next_rule | covered | pass | 5 |
| A slow match that ends at the backtrack limit | crates/mu-core/src/rules.rs: a_slow_backtrack_limit_turns_the_rule_off | covered | pass | 5 |
| A slow pattern with a bad name | crates/mu-core/src/rules.rs: a_slow_pattern_with_a_bad_name | covered | pass | 5 |
| A match of exactly 250 ms | crates/mu-core/src/rules.rs: the_slow_limit_is_above_250_ms | covered | pass | 5 |
| A connect turns the rule on again | crates/mu-core/src/rules.rs: a_connect_turns_the_rule_on_again | covered | pass | 5 |
| A slow pattern starts no capture | crates/mu-core/src/rules.rs: a_slow_pattern_starts_no_capture | covered | pass | 5 |
| A slow until ends the capture | crates/mu-core/src/rules.rs: a_slow_until_ends_the_capture | covered | pass | 5 |
| A stack overflow of the engine | crates/mu-core/src/rules.rs: a_stack_overflow_of_the_engine | covered | pass | 5 |
| A pattern that panics | crates/mu-core/src/rules.rs: a_pattern_that_panics, watch_catches_a_panic | covered | pass | 5 |
| An until that panics | crates/mu-core/src/rules.rs: an_until_that_panics | covered | pass | 5 |
| A lookbehind and a named group | crates/mu-cli/tests/world_config.rs: a_lookbehind_and_a_named_group | covered | pass | 5 |
| A back-reference | crates/mu-cli/tests/world_config.rs: a_back_reference | covered | pass | 5 |
| Case counts | crates/mu-cli/tests/world_config.rs: case_counts | covered | pass | 5 |
| A colored line | crates/mu-cli/tests/world_config.rs: a_colored_line | covered | pass | 5 |
| A pattern that backtracks too much | crates/mu-cli/tests/journal.rs: a_pattern_that_backtracks_too_much | covered | pass | 5 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | pass | 5 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | pass | 5 |
| A command past the depth limit | crates/mu-cli/tests/telemetry_engine.rs: command_past_the_depth_limit | covered | pass | 5 |
| A command over the rate | crates/mu-cli/tests/telemetry_engine.rs: command_over_the_rate | covered | pass | 5 |
| Commands at the rate | crates/mu-cli/tests/telemetry_engine.rs: commands_at_the_rate | covered | pass | 5 |
| The keepalive lines | crates/mu-cli/tests/telemetry_engine.rs: keepalive_lines_are_counted | covered | pass | 5 |
| The edges of each range | crates/mu-cli/tests/world_config.rs: edges_of_each_range | covered | pass | 5 |
| The edges of the attempts | crates/mu-cli/tests/world_config.rs: edges_of_the_attempts | covered | pass | 5 |
| The edges of match_kib | crates/mu-cli/tests/world_config.rs: the_edges_of_match_kib | covered | pass | 5 |
| The default of match_kib | crates/mu-cli/tests/world_config.rs: the_default_of_match_kib | covered | pass | 5 |
| A character sets match_kib | crates/mu-cli/tests/world_config.rs: a_character_sets_match_kib | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_pattern_that_backtracks_too_much)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_over_the_rate)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_past_the_depth_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=commands_at_the_rate)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=hook_line_break_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=rule_error_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --lib --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/cut/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_back_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_across_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_sets_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_that_ends_at_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_colored_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_lookbehind_and_a_named_group)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_word_after_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_word_before_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_world_that_sets_a_wider_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=case_counts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=color_codes_do_not_count_in_the_cut)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_each_range)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_attempts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_cut_applies_to_until)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_of_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::tests::watch_/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/match_kib/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/slow_|turns_the_rule_on|is_off_runs|off_and_once/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/stack_overflow_of|that_panics|reports_each_kind_once/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_connect_turns_the_rule_on_again)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_pattern_that_panics)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_backtrack_limit_turns_the_rule_off)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_engine_error_turns_the_rule_off)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_match_counts_as_no_match)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_panic_gets_no_slow_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_no_match_tries_the_next_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_until_ends_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_stack_overflow_of_the_engine)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::an_engine_error_in_until_keeps_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::an_until_at_the_backtrack_limit_keeps_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::an_until_that_panics)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::each_kind_has_its_name)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::off_and_once_hold_for_any_sequence)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_cut_is_a_prefix_on_a_boundary)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_slow_limit_is_above_250_ms)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_text_of_a_slow_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::watch_catches_a_panic)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::watch_keeps_the_text_of_a_formatted_panic)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::watch_measures_a_match)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::watch_names_a_panic_with_no_text)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_wider_cut_in_the_session)'`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate rule-match-guards --strict`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=keepalive_lines_are_counted)'`

## Dropped

None.

## Lens notes

- verify: Every task of apply.json is done, and each of the 60 verification runs exited 0.
- verify: a_slow_until_ends_the_capture and an_until_that_panics assert the error kinds, not the texts. The texts come from the same format calls in judge that the_text_of_a_slow_rule and a_pattern_that_panics assert, with the rule id of the capture, so this is no defect.
- verify: a_slow_match_counts_as_no_match asserts a count of one error, not its text. The journal test a_pattern_that_backtracks_too_much asserts the text slow and backtrack limit on the built binary.
- verify: Invariants I2 to I7 of design.md each have their enforcement at the named path and their named tests in rules.rs and scripts.rs. No decision of D1 to D6 departs from the code read.
- verify: Every producer of a ScriptError event in crates/ outside the tests goes through script_error in crates/mu-core/src/session.rs, so I8 holds: each point of mu.script.errors carries mu.script.error.kind.
- verify: The hook check of RuleState::hooked reports ErrorKind::BadName, so its telemetry kind is bad-name, a value of the requirement.
- verify: The values slow-match, slow-rule, engine-error and panicked reach the counter through the generic error.kind.name() call of on_bytes. Their names are asserted by each_kind_has_its_name, and no scenario of this batch names them end to end.
- verify: All 17 tasks of apply.json are done, so this batch raises no open-task finding.
- verify: Invariant I1 holds: MatchKib::new in crates/mu-core/src/world/mod.rs calls check_match_kib, and match_kib_new_takes_8_to_32 asserts [false, true, true, false] for 7, 8, 32 and 33; the run of test(/match_kib/) exited 0.
- verify: merge.rs has no change: merge_layers is generic over the serialized LayerFields, so the new field merges by the highest layer with no per-field code, which a_character_sets_match_kib confirms.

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
| R-13 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 76baf186cefc340622944df745f2ba1a802ec8b0 | 3 |  |  | Task 5.2 is not done: apply.json lists it with done false, and its step is the suite review, not this review or the archive. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed 76baf186cefc340622944df745f2ba1a802ec8b0 | 3 |  | severity? should-fix 0.66 | Task 5.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0, but the box stays open. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/world.rs | dc0674a0a2053d4e76cc036ba278b86793f99351 |
| crates/mu-cli/tests/journal.rs | 91757915eb89a21e34a76c1f83949405daca64dd |
| crates/mu-cli/tests/source_rules.rs | 10f4996391fa3eedca155b99e80ba5587bbb5713 |
| crates/mu-cli/tests/telemetry_engine.rs | 5c91bd5bc729f67f2c70d4478fe62b3a2ff3f885 |
| crates/mu-cli/tests/world_config.rs | ebc62369875ce6d6f24554185720f6478827dcd4 |
| crates/mu-core/src/lib.rs | bc40a5e7e5ad6295d46194733db30842aa58226a |
| crates/mu-core/src/portal.rs | 7987f914cb8227b6c0c105a33e8c892032bdcd21 |
| crates/mu-core/src/rules.rs | 0287806989cf13e5e14638dc1a86f2f296db1715 |
| crates/mu-core/src/session.rs | 47ae6a3ec7e922f5586e2f614eaa905c71e5ad03 |
| crates/mu-core/src/world/check.rs | f5260aff43ca20782d1703fd4989e3200edf01e2 |
| crates/mu-core/src/world/layer.rs | 1fbef8571c2200c38f0dccd20dd6c6fa35705758 |
| crates/mu-core/src/world/mod.rs | 9b3700c9097dbca064b478c3b015bcdf6a3bc05b |
| crates/mu-core/src/world/resolve.rs | 611e3ef4a1dace5fc6c72d44228f9482800b784a |
| crates/mu-core/tests/scripts.rs | 8facb5a632ccd62fd141c1fe8db83dd328fb052c |
| crates/mu-core/tests/support/mod.rs | a4a1df4cc54f57050095b1811072264d46661831 |
| docs/src/content/docs/decisions/telemetry.md | 79e26a03fdf6043745e24d66577606cd5b394e58 |
| docs/src/content/docs/guides/configuration.md | 0820af0cd54689c4cf9933c50315c3dc461c75cd |
| openspec/changes/rule-match-guards/.openspec.yaml | c72a33be172a941b0632c8f8f269101f0134f2b4 |
| openspec/changes/rule-match-guards/clarify.md | 1d9baac3ed72725f059916d02796ba0a9cd2e032 |
| openspec/changes/rule-match-guards/design.md | 7d1356163d14e7530950dc16c2a8ff602e40ac52 |
| openspec/changes/rule-match-guards/proposal.md | 47471297671e1e596a1f8941a7cf871b3fddd755 |
| openspec/changes/rule-match-guards/specs/line-rules/spec.md | a92458b8f1c194e0a58126ba2559d55c07cecda2 |
| openspec/changes/rule-match-guards/specs/telemetry/spec.md | b92033144107b6aaa51d6c3565aced1591228d40 |
| openspec/changes/rule-match-guards/specs/world-config/spec.md | 853fb655016938ef00ee989ab2f1684620ba343f |
| openspec/changes/rule-match-guards/tasks.md | sha256:ad5282c484795026c4a9280b338a7d82f131d9877a65ef1d285690532fe64d79 |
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
