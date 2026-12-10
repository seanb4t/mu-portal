---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-10T14:09:14+00:00
head: 17f157a7bb3898d6e7f783d963b49805422d24f7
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
| R-13 | verify | blocker | in-change | Task 4.2 is not done: apply.json lists it with done false, and its step is the suite review of the branch, not this review. | tasks.md > 4. Reviews and the whole check — "- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch after this review, fix or triage each blocker and major finding, and tick 4.2 once mise run check exits 0. |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | Task 4.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0 at head, but the box stays open. | tasks.md > 4. Reviews and the whole check — "- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Run mise run check on the branch after the fixes of 4.1 and 4.2, and tick 4.3 when it exits 0. |  | severity? should-fix 0.70 | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f642a6409ed523866311f045e93446b40234598b | 1255a91b0ddba245e55c551758f71f99613034a2ed00ba502316b6e97bfc58f7 | ae878fb4f002 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 1f5480664353bddc473abdfef08d995ccb641450 | 24544f4e4ed2fc0a8eecd024ee064cb2377660ee044e4985375560b24d9edc40 | 41ae7efe9341 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 17f157a7bb3898d6e7f783d963b49805422d24f7 | 075975c3f9ae72b5339644b0293937b47bf6972d97c0a8ad8ef5f3fb43252096 | 35d66153ad3e | changes-requested | 2 | 0 | 0 | 12 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A reload applies changed scripts to the open session | MET | crates/mu-server/src/store.rs:830 — "let _ = portal.set_hooks(&world.id, Some(load.hooks.clone()), load.notes, true);"; crates/mu-server/src/store.rs:947 — "let _ = portal.set_hooks(&id, Some(hooks), Vec::new(), false);"; crates/mu-core/src/session.rs:875 — "if applied && swapped {"; crates/mu-cli/tests/world_reload.rs:834 — "assert_eq!(system_lines(&events, WORLD).len(), 1, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:860 — "assert_eq!(system_lines(&events, "beta/ben").len(), 0, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:554 — "assert_eq!(game_gets(&server, &game, "x").await, "x2");" |  | 3 |
| A saved script applies with no reload | MET | crates/mu-server/src/watch.rs:48 — "() = wake.notified() => store.apply_scripts(&portal).await,"; crates/mu-server/src/store.rs:1163 — ".flat_map(\|world\| self.swap_scripts_of(world, portal))"; crates/mu-server/src/store.rs:824 — "if self.world.same_scripts(world) {"; crates/mu-cli/tests/script_watch.rs:206 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");"; crates/mu-cli/tests/script_watch.rs:209 — "assert_eq!(system_lines(&session, ARIA), 1);"; crates/mu-cli/tests/script_watch.rs:290 — "assert_eq!(system_lines(&session, ARIA), 0);" |  | 3 |
| A saved script that does not load keeps the old scripts | MET | crates/mu-server/src/store.rs:836 — "let _ = portal.set_hooks(&world.id, None, load.notes, false);"; crates/mu-server/src/store.rs:1166 — "(self.report)(notice);"; crates/mu-cli/tests/script_watch.rs:333 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi!");"; crates/mu-cli/tests/script_watch.rs:341 — ".all(\|error\| error.starts_with("scripts/global/a.lua:2: ")),"; crates/mu-cli/tests/script_watch.rs:344 — "assert_eq!(system_lines(&session, ARIA), 0);"; crates/mu-cli/tests/script_watch.rs:356 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 3 |
| A pass changes only the scripts | MET | crates/mu-server/src/store.rs:1158 — "let load = WorldLoad::of(&snapshot);"; crates/mu-server/src/store.rs:1162 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-cli/tests/script_watch.rs:368 — "assert_eq!(lines, ["alpha/aria: changed, applies at the next connect"]);"; crates/mu-cli/tests/script_watch.rs:381 — "assert_eq!(ids, [ARIA]);"; crates/mu-cli/tests/script_watch.rs:399 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 3 |
| A change of a TOML file starts no pass | MET | crates/mu-server/src/watch.rs:85 — ".is_some_and(\|first\| first == Component::Normal(SCRIPTS.as_ref()))"; crates/mu-server/src/watch.rs:115 — "assert_eq!("; crates/mu-server/src/watch.rs:155 — "prop_assert!(!starts_pass(&root(), &path));" |  | 3 |
| A world that does not resolve at a pass keeps its scripts | MET | crates/mu-server/src/store.rs:1123 — "fn swap_scripts_of(&self, world: &ResolvedWorld, portal: &Portal) -> Vec<Notice> {"; crates/mu-core/src/world/dir.rs:398 — "Err(error) => add(error),"; crates/mu-cli/tests/script_watch.rs:423 — "assert_eq!(game_gets(&session, &game_a, ARIA, "hi").await, "hi!");"; crates/mu-cli/tests/script_watch.rs:438 — "assert!(named.is_empty(), "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:446 — "assert_eq!(game_gets(&session, &game_a, ARIA, "hi").await, "hi?");" |  | 3 |
| A pass leaves a fake world alone | MET | crates/mu-server/src/store.rs:1162 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-cli/tests/script_watch.rs:464 — "session.line(fake, "You say, \\"hi!\\"").await;" |  | 3 |
| A server whose watcher cannot start runs on | MET | crates/mu-server/src/watch.rs:33 — "tracing::warn!("; crates/mu-server/src/watch.rs:34 — ""{}: the watcher of the scripts cannot start: {error}","; crates/mu-cli/tests/script_watch.rs:485 — "assert_eq!(warnings.len(), 1, "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:498 — "assert_eq!(lines, ["alpha/aria: scripts changed, applied"]);" |  | 3 |
| The watcher of the scripts has a setting | MET | crates/mu-cli/src/server.rs:48 — "#[arg(long, env = SCRIPT_WATCH_ENV, value_enum, default_value_t)]"; crates/mu-server/src/serve.rs:161 — "if script_watch {"; crates/mu-cli/tests/script_watch.rs:523 — "!stderr.iter().any(\|line\| names_the_watcher(line)),"; crates/mu-cli/tests/script_watch.rs:547 — "assert_eq!(warnings, 1, "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:557 — "assert_eq!(output.status.code(), Some(2));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A changed script with no reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_with_no_reconnect | covered | pass | 3 |
| A new script and a removed script | crates/mu-cli/tests/world_reload.rs: a_new_script_and_a_removed_script | covered | pass | 3 |
| A reload with no change of a script keeps the state | crates/mu-cli/tests/world_reload.rs: a_reload_with_no_change_of_a_script_keeps_the_state | covered | pass | 3 |
| A changed script starts with a new state | crates/mu-cli/tests/world_reload.rs: a_changed_script_starts_with_a_new_state | covered | pass | 3 |
| A world that is not connected | crates/mu-cli/tests/world_reload.rs: a_world_that_is_not_connected | covered | pass | 3 |
| A changed script beside a changed field, after a reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_beside_a_changed_field_after_a_reconnect | covered | pass | 3 |
| A reload that swaps the scripts records a system line | crates/mu-cli/tests/world_reload.rs: a_reload_that_swaps_the_scripts_records_a_system_line | covered | pass | 3 |
| A reload with no change of a script records no system line | crates/mu-cli/tests/world_reload.rs: a_reload_with_no_change_of_a_script_records_no_system_line | covered | pass | 3 |
| A reload that adds a world records no system line | crates/mu-cli/tests/world_reload.rs: a_reload_that_adds_a_world_records_no_system_line | covered | pass | 3 |
| A saved script with no reconnect | crates/mu-cli/tests/script_watch.rs: a_saved_script_with_no_reconnect | covered | pass | 3 |
| A new script and a removed script | crates/mu-cli/tests/script_watch.rs: a_new_script_and_a_removed_script | covered | pass | 3 |
| A saved script starts with a new state | crates/mu-cli/tests/script_watch.rs: a_saved_script_starts_with_a_new_state | covered | pass | 3 |
| A script of one character | crates/mu-cli/tests/script_watch.rs: a_script_of_one_character | covered | pass | 3 |
| A world that is not connected | crates/mu-cli/tests/script_watch.rs: a_world_that_is_not_connected | covered | pass | 3 |
| A world whose scripts did not change keeps its state | crates/mu-cli/tests/script_watch.rs: a_world_whose_scripts_did_not_change_keeps_its_state | covered | pass | 3 |
| A configuration directory behind a link | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_behind_a_link | covered | pass | 3 |
| A reload after a pass finds no change of a script | crates/mu-cli/tests/script_watch.rs: a_reload_after_a_pass_finds_no_change_of_a_script | covered | pass | 3 |
| A syntax error in a saved script | crates/mu-cli/tests/script_watch.rs: a_syntax_error_in_a_saved_script | covered | pass | 3 |
| The script loads after a fix | crates/mu-cli/tests/script_watch.rs: the_script_loads_after_a_fix | covered | pass | 3 |
| A changed field waits for the reload | crates/mu-cli/tests/script_watch.rs: a_changed_field_waits_for_the_reload | covered | pass | 3 |
| A new world waits for the reload | crates/mu-cli/tests/script_watch.rs: a_new_world_waits_for_the_reload | covered | pass | 3 |
| A disable of the TOML file applies with the saved script | crates/mu-cli/tests/script_watch.rs: a_disable_of_the_toml_file_applies_with_the_saved_script | covered | pass | 3 |
| The paths that start a pass | crates/mu-server/src/watch.rs: the_paths_that_start_a_pass | covered | pass | 3 |
| A bad character file beside a saved global script | crates/mu-cli/tests/script_watch.rs: a_bad_character_file_beside_a_saved_global_script | covered | pass | 3 |
| A world that did not resolve takes its scripts at the next reload | crates/mu-cli/tests/script_watch.rs: a_world_that_did_not_resolve_takes_its_scripts_at_the_next_reload | covered | pass | 3 |
| A fake world beside a configured world | crates/mu-cli/tests/script_watch.rs: a_fake_world_beside_a_configured_world | covered | pass | 3 |
| A configuration directory that does not exist | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_that_does_not_exist | covered | pass | 3 |
| A reload still applies a script with no watcher | crates/mu-cli/tests/script_watch.rs: a_reload_still_applies_a_script_with_no_watcher | covered | pass | 3 |
| The setting off starts no watcher | crates/mu-cli/tests/script_watch.rs: the_setting_off_starts_no_watcher | covered | pass | 3 |
| The variable turns the watcher off | crates/mu-cli/tests/script_watch.rs: the_variable_turns_the_watcher_off | covered | pass | 3 |
| The flag wins over the variable | crates/mu-cli/tests/script_watch.rs: the_flag_wins_over_the_variable | covered | pass | 3 |
| A bad value of the setting | crates/mu-cli/tests/script_watch.rs: a_bad_value_of_the_setting | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate lua-script-watcher --strict`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `mise run deny`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/watch::/)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(/setting|variable|flag_wins/)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked`
- exit 0: `mise run docs:check`
- exit 0: `rg -n '^verdict:' openspec/changes/lua-script-watcher/review.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_bad_character_file_beside_a_saved_global_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_bad_value_of_the_setting)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_changed_field_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_configuration_directory_behind_a_link)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_configuration_directory_that_does_not_exist)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_disable_of_the_toml_file_applies_with_the_saved_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_fake_world_beside_a_configured_world)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_script_and_a_removed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_world_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_after_a_pass_finds_no_change_of_a_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_still_applies_a_script_with_no_watcher)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_saved_script_starts_with_a_new_state)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_saved_script_with_no_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_script_of_one_character)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_syntax_error_in_a_saved_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_world_that_did_not_resolve_takes_its_scripts_at_the_next_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_world_that_is_not_connected)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_world_whose_scripts_did_not_change_keeps_its_state)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_flag_wins_over_the_variable)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_script_loads_after_a_fix)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_setting_off_starts_no_watcher)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_variable_turns_the_watcher_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_adds_a_world_records_no_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_swaps_the_scripts_records_a_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_records_no_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=watch::tests::the_paths_that_start_a_pass)'`

## Dropped

None.

## Lens notes

- verify: No row of prior.json is raised again: R-1 to R-12 were plan-artifact rows, and the artifacts and code at head no longer hold their defects (no info log line in D4, apply_scripts uses swap_scripts_of, tests assert the system line and no script error line).
- verify: The verification run of mise run check exited 0 at head, so ver-2 is only the open box of task 4.3.
- verify: a_reload_after_a_pass_finds_no_change_of_a_script asserts only the absence of a stdout line, and the reload helper does not check the exit status. A failed reload would also pass it. It still fails if a pass leaves the Served entry unchanged, so no finding.
- verify: a_syntax_error_in_a_saved_script accepts more than one script error, because one save can give two batches and each pass loads the bad script again. The requirement asks for one script error per pass, and the proposal states one more error at each pass, so this matches the spec.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Scenario: A saved script with no reconnect"],"**AND** stderr of the server holds the line `alpha/aria: scripts changed, applied`"] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.76 | D4 writes the log line of a pass with tracing::info!, but the stderr layer of mu server passes only WARN and above, so stderr never holds the line that the scenario asks for. |
| R-2 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies changed scripts to the open session"],"WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua state."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.60 | D3 passes swap_scripts a map of only the worlds that resolve, and swap_scripts drops each served entry not in its map. A world whose files do not resolve at a pass loses its served scripts. A later reload then swaps none of its changed scripts, and a changed field gives it no hooks. |
| R-3 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","D3: A pass is a new function of the store that reuses the swap of a reload"],"It then calls `Store::swap_scripts` with that map"] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | A pass hands swap_scripts a map without the unresolved worlds, and its retain drops their Served entry, so no later reload or pass swaps their scripts again. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A swap asks the session to record the system line"],"The pass also writes `<world>: scripts changed, applied` to the log through `tracing::info!`"] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | D4 writes the pass log line with tracing::info!, and the stderr layer of mu server drops lines below WARN, so the stderr THEN cannot hold. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The system line of a swap"],"If the add of a world sets the flag, make sure that `a_reload_with_no_change_of_a_script_records_no_system_line` fails."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The check of task 2.1 for a flag on the add path cannot fail: a comment line in aria.toml makes no WorldEdit, so the Add edit never calls set_hooks. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-sessions/spec.md","Requirement: A saved script that does not load keeps the old scripts"],"The world SHALL record no echo event `scripts changed, applied` at that pass."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | I4 names the syntax-error scenario as its test of a failed load, and neither that THEN nor task 3.3 asserts that the journal holds no system line. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The pass and the watcher"],"If a pass calls `reload_from`, make sure that `a_new_world_waits_for_the_reload` fails."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The I2 check for reload_from targets a test it cannot fail: reload_from adds no world. The client part and world-file notices of I2 have no test. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"FSEvents on macOS reports the real path, for example under `/private/var` for `/var`."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | notify 9 reports event paths under the root as requested, on FSEvents too. D2 strips a canonical root, and no test uses a symlinked or relative --config. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"A pass that finds no changed script does nothing (D3)."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | D2 relies on a pass that finds no changed script doing nothing, and no test runs that pass or asserts exactly one system line per swap. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["path","crates/mu-cli/src/config_verb.rs",115] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? suggestion 0.77 | The text 'scripts changed, applied' is a literal in mu-cli already, and D4 adds two more literals (session echo, server log line) for the same words. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"It follows the background tasks of `crates/mu-server/src/serve.rs`, which end on the shutdown signal."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The reuse row says the watcher follows the background tasks of serve.rs that end on the shutdown signal, but serve.rs spawns no task, and its shutdown future is moved into the graceful shutdown of axum. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A server whose watcher cannot start runs on"],"`mu config reload` SHALL still apply a changed script."] | resolved | resolved in round 3 from fixed 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.72 | The requirement says mu config reload still applies a changed script when the watcher cannot start, and no scenario or task step tests it. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | e4680baae93d0a708527845bfab7e523d6c61eef | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false, and its step is the suite review of the branch, not this review. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | e4680baae93d0a708527845bfab7e523d6c61eef | 3 |  | severity? should-fix 0.70 | Task 4.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0 at head, but the box stays open. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 6ac4c7972d9d1772d0de73ed651961fa4df85149 |
| Cargo.toml | 43cc72c8b00028c9344d1da762ddb7205d7e2e75 |
| crates/mu-cli/src/config_verb.rs | 20c3568a4fa99a73c5af280a52961e9504ae9727 |
| crates/mu-cli/src/server.rs | f55887fe1a73e52c7054cfa640e5ec03c38394da |
| crates/mu-cli/tests/script_watch.rs | b9e749226d0f02777bc1b741318e494b334824ec |
| crates/mu-cli/tests/support/mod.rs | df1c5240fcdd2f584c7c05bd2d9c94c27efb1bdd |
| crates/mu-cli/tests/workspace_boundary.rs | 71e9616cf58f0037c44efda8ebddccded5f2cf98 |
| crates/mu-cli/tests/world_reload.rs | 79b134cfa9f9f86443e1fe21404dced1caf385eb |
| crates/mu-core/src/lib.rs | 6c44156ab34316d5e12f514372d3bdc8b22fc11c |
| crates/mu-core/src/portal.rs | a0e9862461093b0cee8dbdcce89f39f657877f66 |
| crates/mu-core/src/registry.rs | bb41d1f5a27c1e4e830ea0873d824f2c932b9b7e |
| crates/mu-core/src/session.rs | eb50badcf77901ea5d75c173bb0d4e6fe1b025ae |
| crates/mu-server/Cargo.toml | 39565913ce4e1108ce0448c78081b1fbab52c414 |
| crates/mu-server/proptest-regressions/watch.txt | adf8627dfaaf0a3bb0ee65ace116209ac324d57d |
| crates/mu-server/src/host.rs | 6dc598076607ce30be63b45e8235473262add27b |
| crates/mu-server/src/lib.rs | 3786c55910b8b1d3893604c4eecd54d3ad2d5523 |
| crates/mu-server/src/serve.rs | aac195dca5bf330d55adc9e482cd4921f0f2d679 |
| crates/mu-server/src/store.rs | cb3e6f479acbbad206575a5ed8bdd7f814f4c626 |
| crates/mu-server/src/watch.rs | 321af3689f128dbfc68bde1b476010152456a3e8 |
| deny.toml | bd490802e6466c69db055d0fbfec4609136b92ec |
| docs/src/content/docs/decisions/lua-scripting.md | f49b58bf4f4bee9b705f5849f6a56d0c359a6432 |
| docs/src/content/docs/guides/configuration.md | cfc7e0b066176536de622239e0c793b65ff2785b |
| docs/src/content/docs/guides/server.md | 9b5d2f0bf17114c8c2b1475b24102c7c249dc181 |
| openspec/changes/lua-script-watcher/.openspec.yaml | 54c3178e9265ea9610ae88cfe4f4570133bcc04c |
| openspec/changes/lua-script-watcher/clarify.md | 05a06a5a4b0879ba42f8628a36d86124cabd54cf |
| openspec/changes/lua-script-watcher/design.md | f295f2044d89eadbd21962aaeb9aad61ef8ab3d5 |
| openspec/changes/lua-script-watcher/proposal.md | 80ad190bc0de441abfa3c50a3c7481d859809a25 |
| openspec/changes/lua-script-watcher/specs/world-sessions/spec.md | 4d22429f90fc2f9ef393bf7102df3c4db4ffe2f2 |
| openspec/changes/lua-script-watcher/tasks.md | sha256:87cce58c4af4f971842c51869b73819350e097d78438128cfa0b0995817d7741 |
| openspec/review.json | absent |

## Plan review (2026-12-10)

Verdict approve at head 1f5480664353bddc473abdfef08d995ccb641450.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
