# Tasks

## 1. The field match_kib

- [ ] 1.1 Load the `rust-best-practices` skill. Read the documentation of `str::floor_char_boundary` for the pinned toolchain, and of `RegexBuilder::backtrack_limit` and `RuntimeError` for the pinned fancy-regex. If D2 or D3 of design.md differs from the documentation, correct the design. Make sure that design.md matches the documentation. Verify with `openspec validate rule-match-guards --strict`. Covers: none
- [ ] 1.2 Add the newtype `MatchKib` to `crates/mu-core/src/world/mod.rs`, with `DEFAULT`, `new` and `bytes`, as design D1 says. Add the field `match_kib` to the layer structs of `crates/mu-core/src/world/layer.rs`. Make `check_fields` in `crates/mu-core/src/world/check.rs` refuse a value outside 8 to 32. Add the unit test `match_kib_out_of_range_is_refused` for 7 and 33. Make sure that the test fails if `check_fields` accepts each value. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(=match_kib_out_of_range_is_refused)'`. Covers: Each value is in its range
- [ ] 1.3 Merge `match_kib` and give `ResolvedWorld` the field with the default 8, in `crates/mu-core/src/world/merge.rs` and `crates/mu-core/src/world/resolve.rs`. Add `match_kib` to `FIELD_PATHS` after `line_break`. Add the tests `the_default_of_match_kib`, `a_character_sets_match_kib` and `the_edges_of_match_kib` to `crates/mu-cli/tests/world_config.rs`. Make sure that the config store and `mu config` tests still pass with the new path. Verify with `cargo nextest run -p mu-cli --test world_config --test config_store --locked`. Covers: Each value is in its range; A line rule sees 8 KiB by default
- [ ] 1.4 Give the session `Settings` the field `match_kib` from the world in `crates/mu-core/src/portal.rs` and `crates/mu-core/src/session.rs`, as they get `line_break`. Make sure that the tests of a reload still pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: none

## 2. The cut of the text

- [ ] 2.1 Make `RuleState::route` take the `MatchKib` of the world, and cut the plain text with `floor_char_boundary` before each match, as design D2 says. Pass the value from the session and from `run_match` in `crates/mu-cli/src/world.rs`. Add the proptest `the_cut_is_a_prefix_on_a_boundary` to `crates/mu-core/src/rules.rs`. If the cut is at the byte count and ignores the boundary, make sure that the proptest fails. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(=the_cut_is_a_prefix_on_a_boundary)'`. Covers: A rule sees the start of a long line
- [ ] 2.2 Add the tests `a_word_after_the_cut`, `a_word_before_the_cut`, `a_character_across_the_cut`, `a_world_that_sets_a_wider_cut`, `color_codes_do_not_count_in_the_cut` and `the_cut_applies_to_until` to `crates/mu-cli/tests/world_config.rs`. Each runs `mu world match`. `a_word_after_the_cut` also asserts that stdout holds the whole line. Make sure that `a_word_after_the_cut` fails without the cut. Verify with `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/cut/)'`. Covers: A rule sees the start of a long line

## 3. The guard of each match

- [ ] 3.1 Add the private trait `Guard`, the enum `Ran` and the guard `Watch` to `crates/mu-core/src/rules.rs`, as design D3 says. Add the tests `watch_catches_a_panic`, `watch_returns_an_error` and `watch_measures_a_match`. With the `catch_unwind` removed, make sure that `watch_catches_a_panic` fails. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::tests::watch_/)'`. Covers: A panic in a match turns the rule off
- [ ] 3.2 Move the logic of `route` into `route_with`, which takes a `Guard`. Add the set `off`, the kinds `SlowRule`, `EngineError` and `Panicked`, and the outcomes of the table of design D4. Make `reset` clear `off`. Correct the comment of `BACKTRACK_LIMIT` to say "backtracks". Make sure that each existing test of `rules.rs` still passes. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/^rules::/)'`. Covers: A slow rule is off until the world connects again; An error of the engine counts as no match; A panic in a match turns the rule off
- [ ] 3.3 Add a test guard to the tests of `rules.rs`. It reports chosen rules as slow, failed with a stack overflow, or panicked, and counts its calls. Add the tests `a_slow_pattern`, `a_connect_turns_the_rule_on_again`, `a_slow_pattern_starts_no_capture`, `a_slow_until_ends_the_capture` and `a_rule_that_is_off_runs_no_match`. With the set `off` ignored, make sure that `a_slow_pattern` and `a_rule_that_is_off_runs_no_match` fail. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/slow_pattern|turns_the_rule_on|slow_until|is_off_runs/)'`. Covers: A slow rule is off until the world connects again
- [ ] 3.4 Add the tests `a_stack_overflow_of_the_engine`, `a_pattern_that_panics` and `an_until_that_panics` to `crates/mu-core/src/rules.rs`. Extend `a_rule_reports_each_kind_once` with the new kinds. If an error of the engine is reported as the backtrack limit, make sure that `a_stack_overflow_of_the_engine` fails. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/stack_overflow_of|that_panics|reports_each_kind_once/)'`. Covers: An error of the engine counts as no match; A panic in a match turns the rule off
- [ ] 3.5 Make sure that the scenario "A pattern that backtracks too much" still passes on the built binary. Verify with `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_pattern_that_backtracks_too_much)'`. Covers: none

## 4. The guide

- [ ] 4.1 Edit `docs/src/content/docs/guides/configuration.md`. Add `match_kib` to the table of fields. In the part "Line rules", replace "too many steps" with the backtrack limit. Describe the cut, a slow rule, an error of the engine and a panic, as design D4 says. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 5. Reviews and the whole check

- [ ] 5.1 Run `/sb:openspec-review rule-match-guards implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/rule-match-guards/review.md`. Covers: none
- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #339` in its body.
- After the merge, archive the change and run the tracking-audit skill.
