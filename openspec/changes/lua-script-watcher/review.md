---
verdict: approve
phase: implementation
reviewed_at: 2026-12-10T14:47:37+00:00
head: 29225d6d32555a65916df3121236c36161c40b1f
round: 4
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
| 1 | plan | pass | f642a6409ed523866311f045e93446b40234598b | 1255a91b0ddba245e55c551758f71f99613034a2ed00ba502316b6e97bfc58f7 | ae878fb4f002 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 1f5480664353bddc473abdfef08d995ccb641450 | 24544f4e4ed2fc0a8eecd024ee064cb2377660ee044e4985375560b24d9edc40 | 41ae7efe9341 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 17f157a7bb3898d6e7f783d963b49805422d24f7 | 075975c3f9ae72b5339644b0293937b47bf6972d97c0a8ad8ef5f3fb43252096 | 35d66153ad3e | changes-requested | 2 | 0 | 0 | 12 |  |
| 4 | implementation | pass | 29225d6d32555a65916df3121236c36161c40b1f | f7d2c777b825cc296a8253b0bd3dbe5143e24e361834607c0d862bb222751d1f | 1643fefd74cf | approve | 0 | 0 | 0 | 2 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A reload prints each change of a world | MET | crates/mu-cli/src/config_verb.rs:114 — "Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_SCRIPTS_APPLIED) => {"; crates/mu-cli/src/config_verb.rs:115 — "mu_core::SCRIPTS_APPLIED"; crates/mu-server/src/store.rs:1277 — ".extend(swapped.map(\|id\| (id, WorldChange::ScriptsApplied)));"; crates/mu-server/src/store.rs:850 — "if self.world.same_scripts(world) {"; crates/mu-cli/tests/world_reload.rs:667 — "assert_eq!(reload_lines(&server).await, [SCRIPTS_APPLIED]);"; crates/mu-cli/tests/world_reload.rs:679 — "assert_eq!(reload_lines(&server).await, [SCRIPTS_APPLIED, changed]);"; crates/mu-cli/tests/world_reload.rs:316 — "assert_eq!(reload_lines(&server).await, Vec::<String>::new());"; crates/mu-cli/tests/script_watch.rs:315 — "!lines.contains(&"alpha/aria: scripts changed, applied".to_owned())," |  | 4 |
| A reload applies changed scripts to the open session | MET | crates/mu-server/src/store.rs:865 — "let _ = portal.set_hooks(&world.id, Some(load.hooks.clone()), load.notes, true);"; crates/mu-core/src/session.rs:877 — "if applied && swapped && self.halted.is_none() {"; crates/mu-server/src/store.rs:980 — "let _ = portal.set_hooks(&id, Some(hooks), Vec::new(), false);"; crates/mu-cli/tests/world_reload.rs:834 — "assert_eq!(system_lines(&events, WORLD).len(), 1, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:845 — "assert_eq!(system_lines(&events, WORLD).len(), 0, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:860 — "assert_eq!(system_lines(&events, "beta/ben").len(), 0, "{events:?}");"; crates/mu-cli/tests/world_reload.rs:533 — "assert_eq!(game_gets(&server, &game, "hi").await, "hi?");" |  | 4 |
| A saved script applies with no reload | MET | crates/mu-server/src/watch.rs:53 — "let pass = tokio::spawn(async move { store.apply_scripts(&portal).await });"; crates/mu-server/src/store.rs:1220 — ".flat_map(\|world\| self.swap_scripts_of(world, portal, Retry::Skip))"; crates/mu-server/src/store.rs:850 — "if self.world.same_scripts(world) {"; crates/mu-cli/tests/script_watch.rs:206 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");"; crates/mu-cli/tests/script_watch.rs:209 — "assert_eq!(system_lines(&session, ARIA), 1);"; crates/mu-cli/tests/script_watch.rs:290 — "assert_eq!(system_lines(&session, ARIA), 0);"; crates/mu-cli/tests/script_watch.rs:315 — "!lines.contains(&"alpha/aria: scripts changed, applied".to_owned())," |  | 4 |
| A saved script that does not load keeps the old scripts | MET | crates/mu-server/src/store.rs:868 — "let _ = portal.set_hooks(&world.id, None, load.notes, false);"; crates/mu-server/src/store.rs:905 — "Notice::whole(&path, &format!("{}: {text}", world.id))"; crates/mu-cli/tests/script_watch.rs:333 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi!");"; crates/mu-cli/tests/script_watch.rs:338 — "errors[0].starts_with("scripts/global/a.lua:2: "),"; crates/mu-cli/tests/script_watch.rs:341 — "assert_eq!(system_lines(&session, ARIA), 0);"; crates/mu-cli/tests/script_watch.rs:353 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 4 |
| A pass reports each error once | MET | crates/mu-server/src/store.rs:854 — "if retry == Retry::Skip"; crates/mu-server/src/store.rs:1211 — "for notice in file_errors.iter().filter(\|n\| !reported.contains(&n.text)) {"; crates/mu-cli/tests/script_watch.rs:368 — "assert_eq!(errors.len(), 1, "{errors:?}");"; crates/mu-cli/tests/script_watch.rs:386 — "assert_eq!(named.len(), 1, "{stderr:?}");" |  | 4 |
| A pass changes only the scripts | MET | crates/mu-server/src/store.rs:1219 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-server/src/store.rs:1199 — "let load = WorldLoad::of(&snapshot);"; crates/mu-cli/tests/script_watch.rs:398 — "assert_eq!(lines, ["alpha/aria: changed, applies at the next connect"]);"; crates/mu-cli/tests/script_watch.rs:411 — "assert_eq!(ids, [ARIA]);"; crates/mu-cli/tests/script_watch.rs:429 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 4 |
| A change of a TOML file starts no pass | MET | crates/mu-server/src/watch.rs:111 — ".is_some_and(\|first\| first == Component::Normal(SCRIPTS.as_ref()))"; crates/mu-server/src/watch.rs:83 — ".any(\|event\| starts_pass(&watched, &event.path))"; crates/mu-server/src/watch.rs:146 — ""scripts/global/.a.lua.swp","; crates/mu-server/src/watch.rs:181 — "prop_assert!(!starts_pass(&root(), &path));" |  | 4 |
| A world that does not resolve at a pass keeps its scripts | MET | crates/mu-server/src/store.rs:1203 — ".filter(\|error\| Path::new(error.path()).starts_with(SCRIPTS_DIR))"; crates/mu-server/src/store.rs:1147 — "for (id, world) in applied.iter().filter(\|(id, _)\| !load.keeps(id)) {"; crates/mu-cli/tests/script_watch.rs:453 — "assert_eq!(game_gets(&session, &game_a, ARIA, "hi").await, "hi!");"; crates/mu-cli/tests/script_watch.rs:468 — "assert!(named.is_empty(), "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:476 — "assert_eq!(game_gets(&session, &game_a, ARIA, "hi").await, "hi?");"; crates/mu-cli/tests/script_watch.rs:490 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 4 |
| A pass leaves a fake world alone | MET | crates/mu-server/src/store.rs:1219 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-cli/tests/script_watch.rs:508 — "session.line(fake, "You say, \\"hi!\\"").await;" |  | 4 |
| A server whose watcher cannot start runs on | MET | crates/mu-server/src/watch.rs:37 — ""{}: the watcher of the scripts cannot start: {error}","; crates/mu-server/src/serve.rs:162 — "if script_watch {"; crates/mu-cli/tests/script_watch.rs:529 — "assert_eq!(warnings.len(), 1, "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:542 — "assert_eq!(lines, ["alpha/aria: scripts changed, applied"]);" |  | 4 |
| The watcher of the scripts has a setting | MET | crates/mu-cli/src/server.rs:48 — "#[arg(long, env = SCRIPT_WATCH_ENV, value_enum, default_value_t)]"; crates/mu-cli/src/server.rs:271 — ".script_watch(args.script_watch == ScriptWatch::On);"; crates/mu-cli/tests/script_watch.rs:567 — "!stderr.iter().any(\|line\| names_the_watcher(line)),"; crates/mu-cli/tests/script_watch.rs:591 — "assert_eq!(warnings, 1, "{stderr:?}");"; crates/mu-cli/tests/script_watch.rs:601 — "assert_eq!(output.status.code(), Some(2));" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 4 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 4 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 4 |
| A changed script | crates/mu-cli/tests/world_reload.rs: a_changed_script | covered | pass | 4 |
| A script and a field | crates/mu-cli/tests/world_reload.rs: a_script_and_a_field | covered | pass | 4 |
| A changed script with no reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_with_no_reconnect | covered | pass | 4 |
| A new script and a removed script | crates/mu-cli/tests/world_reload.rs: a_new_script_and_a_removed_script; crates/mu-cli/tests/script_watch.rs: a_new_script_and_a_removed_script | covered | pass | 4 |
| A reload with no change of a script keeps the state | crates/mu-cli/tests/world_reload.rs: a_reload_with_no_change_of_a_script_keeps_the_state | covered | pass | 4 |
| A changed script starts with a new state | crates/mu-cli/tests/world_reload.rs: a_changed_script_starts_with_a_new_state | covered | pass | 4 |
| A world that is not connected | crates/mu-cli/tests/world_reload.rs: a_world_that_is_not_connected; crates/mu-cli/tests/script_watch.rs: a_world_that_is_not_connected | covered | pass | 4 |
| A changed script beside a changed field, after a reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_beside_a_changed_field_after_a_reconnect | covered | pass | 4 |
| A reload that swaps the scripts records a system line | crates/mu-cli/tests/world_reload.rs: a_reload_that_swaps_the_scripts_records_a_system_line | covered | pass | 4 |
| A reload with no change of a script records no system line | crates/mu-cli/tests/world_reload.rs: a_reload_with_no_change_of_a_script_records_no_system_line | covered | pass | 4 |
| A reload that adds a world records no system line | crates/mu-cli/tests/world_reload.rs: a_reload_that_adds_a_world_records_no_system_line | covered | pass | 4 |
| A saved script with no reconnect | crates/mu-cli/tests/script_watch.rs: a_saved_script_with_no_reconnect | covered | pass | 4 |
| A saved script starts with a new state | crates/mu-cli/tests/script_watch.rs: a_saved_script_starts_with_a_new_state | covered | pass | 4 |
| A script of one character | crates/mu-cli/tests/script_watch.rs: a_script_of_one_character | covered | pass | 4 |
| A world whose scripts did not change keeps its state | crates/mu-cli/tests/script_watch.rs: a_world_whose_scripts_did_not_change_keeps_its_state | covered | pass | 4 |
| A configuration directory behind a link | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_behind_a_link | covered | pass | 4 |
| A reload after a pass finds no change of a script | crates/mu-cli/tests/script_watch.rs: a_reload_after_a_pass_finds_no_change_of_a_script | covered | pass | 4 |
| A syntax error in a saved script | crates/mu-cli/tests/script_watch.rs: a_syntax_error_in_a_saved_script | covered | pass | 4 |
| The script loads after a fix | crates/mu-cli/tests/script_watch.rs: the_script_loads_after_a_fix | covered | pass | 4 |
| A save of the script of another world records no error again | crates/mu-cli/tests/script_watch.rs: a_save_of_the_script_of_another_world_records_no_error_again | covered | pass | 4 |
| A script with a name that is not valid | crates/mu-cli/tests/script_watch.rs: a_script_with_a_name_that_is_not_valid | covered | pass | 4 |
| A changed field waits for the reload | crates/mu-cli/tests/script_watch.rs: a_changed_field_waits_for_the_reload | covered | pass | 4 |
| A new world waits for the reload | crates/mu-cli/tests/script_watch.rs: a_new_world_waits_for_the_reload | covered | pass | 4 |
| A disable of the TOML file applies with the saved script | crates/mu-cli/tests/script_watch.rs: a_disable_of_the_toml_file_applies_with_the_saved_script | covered | pass | 4 |
| The paths that start a pass | crates/mu-server/src/watch.rs: the_paths_that_start_a_pass | covered | pass | 4 |
| A bad character file beside a saved global script | crates/mu-cli/tests/script_watch.rs: a_bad_character_file_beside_a_saved_global_script | covered | pass | 4 |
| A world that did not resolve takes its scripts at the next reload | crates/mu-cli/tests/script_watch.rs: a_world_that_did_not_resolve_takes_its_scripts_at_the_next_reload | covered | pass | 4 |
| A reload that keeps a world after a pass | crates/mu-cli/tests/script_watch.rs: a_reload_that_keeps_a_world_after_a_pass | covered | pass | 4 |
| A fake world beside a configured world | crates/mu-cli/tests/script_watch.rs: a_fake_world_beside_a_configured_world | covered | pass | 4 |
| A configuration directory that does not exist | crates/mu-cli/tests/script_watch.rs: a_configuration_directory_that_does_not_exist | covered | pass | 4 |
| A reload still applies a script with no watcher | crates/mu-cli/tests/script_watch.rs: a_reload_still_applies_a_script_with_no_watcher | covered | pass | 4 |
| The setting off starts no watcher | crates/mu-cli/tests/script_watch.rs: the_setting_off_starts_no_watcher | covered | pass | 4 |
| The variable turns the watcher off | crates/mu-cli/tests/script_watch.rs: the_variable_turns_the_watcher_off | covered | pass | 4 |
| The flag wins over the variable | crates/mu-cli/tests/script_watch.rs: the_flag_wins_over_the_variable | covered | pass | 4 |
| A bad value of the setting | crates/mu-cli/tests/script_watch.rs: a_bad_value_of_the_setting | covered | pass | 4 |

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
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_world_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_after_a_pass_finds_no_change_of_a_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_still_applies_a_script_with_no_watcher)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_reload_that_keeps_a_world_after_a_pass)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_save_of_the_script_of_another_world_records_no_error_again)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_saved_script_starts_with_a_new_state)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_saved_script_with_no_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_script_of_one_character)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_script_with_a_name_that_is_not_valid)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_syntax_error_in_a_saved_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_world_that_did_not_resolve_takes_its_scripts_at_the_next_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_world_whose_scripts_did_not_change_keeps_its_state)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_flag_wins_over_the_variable)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_script_loads_after_a_fix)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_setting_off_starts_no_watcher)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=the_variable_turns_the_watcher_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_comment_is_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_adds_a_world_records_no_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_that_swaps_the_scripts_records_a_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_records_no_system_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_script_and_a_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_kind_of_change_prints_once)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=watch::tests::the_paths_that_start_a_pass)'`

## Dropped

None.

## Lens notes

- verify: The requirement sentence that a script a pass already applied gets no reload line is produced by Served::swap (store.rs:866, the pass makes the pass's world the served one) and asserted by script_watch.rs a_reload_after_a_pass_finds_no_change_of_a_script; it has no scenario of its own in config-store.
- verify: The scenarios A changed script and A script and a field run with the watcher off through test_env (support/mod.rs:42, MU_SCRIPT_WATCH=off), which ServerBuilder::new applies (support/process.rs:135).
- verify: Prior rows R-13 and R-14 (tasks 4.2 and 4.3 open) are fixed: tasks.md lines 22 and 23 are ticked at head, and apply.json lists both as done. Task 4.1 stays open as the step of this review, so it is no finding.
- verify: Two scenario headings recur in world-sessions: 'A new script and a removed script' and 'A world that is not connected' appear under both the reload requirement and the pass requirement. Each of those matrix rows names the test of both, world_reload.rs for the reload and script_watch.rs for the pass, and each test asserts hi? at the game.
- verify: The requirement text 'The default SHALL be on' has no scenario, and no test starts mu server with neither the flag nor the variable: each test of the watcher passes --script-watch on. The code sets the default with #[default] On in crates/mu-cli/src/server.rs:67-68. No finding, because no scenario states the default.
- verify: Task 4.1 is open, and its only step is this review, so it gets no open-task finding. The tasks of the fixed rows R-13 and R-14 (4.2 and 4.3) are done at head: apply.json lists both with done true.
- verify: The assertions of world_reload.rs that count zero system lines read the stream from the first event: Session::on in crates/mu-cli/tests/support/process.rs:507 gives 'A new stream from the first event'. So they fail if a reload or an add records the line.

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
| R-13 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed e4680baae93d0a708527845bfab7e523d6c61eef | 3 |  |  | Task 4.2 is not done: apply.json lists it with done false, and its step is the suite review of the branch, not this review. |
| R-14 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and the whole check"],"- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed e4680baae93d0a708527845bfab7e523d6c61eef | 3 |  | severity? should-fix 0.70 | Task 4.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0 at head, but the box stays open. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 6ac4c7972d9d1772d0de73ed651961fa4df85149 |
| Cargo.toml | 43cc72c8b00028c9344d1da762ddb7205d7e2e75 |
| crates/mu-cli/src/config_verb.rs | 20c3568a4fa99a73c5af280a52961e9504ae9727 |
| crates/mu-cli/src/server.rs | 854d1de1a2539473af92a47a7b493a93af018935 |
| crates/mu-cli/tests/script_watch.rs | 86d9c339af4c7dc691e0228e686fa39976df4906 |
| crates/mu-cli/tests/support/mod.rs | df1c5240fcdd2f584c7c05bd2d9c94c27efb1bdd |
| crates/mu-cli/tests/workspace_boundary.rs | 71e9616cf58f0037c44efda8ebddccded5f2cf98 |
| crates/mu-cli/tests/world_reload.rs | 79b134cfa9f9f86443e1fe21404dced1caf385eb |
| crates/mu-core/src/lib.rs | 6c44156ab34316d5e12f514372d3bdc8b22fc11c |
| crates/mu-core/src/portal.rs | a0e9862461093b0cee8dbdcce89f39f657877f66 |
| crates/mu-core/src/registry.rs | 8300a0bf62f05012bc58914306128a124a0a9ad8 |
| crates/mu-core/src/session.rs | ed34783f0cd97caac7dbbbf93be40ae016c109d1 |
| crates/mu-server/Cargo.toml | 39565913ce4e1108ce0448c78081b1fbab52c414 |
| crates/mu-server/proptest-regressions/watch.txt | adf8627dfaaf0a3bb0ee65ace116209ac324d57d |
| crates/mu-server/src/host.rs | 6dc598076607ce30be63b45e8235473262add27b |
| crates/mu-server/src/lib.rs | 3786c55910b8b1d3893604c4eecd54d3ad2d5523 |
| crates/mu-server/src/serve.rs | 6c561b515f36756dec9e1bfef994ce45465ba9fe |
| crates/mu-server/src/store.rs | 64d02e5d446200242e877775725634ee93df42d3 |
| crates/mu-server/src/store/worlds.rs | e0b8ed3926ff797d287ee8e00cc0417a931dd2aa |
| crates/mu-server/src/watch.rs | 4e5314e1bbcb4c881b6320f2a2bf33d6504b1d62 |
| deny.toml | bd490802e6466c69db055d0fbfec4609136b92ec |
| docs/src/content/docs/decisions/lua-scripting.md | 7843598e3476be53c0bd0d2484865c6d0385ef47 |
| docs/src/content/docs/guides/configuration.md | 3383b66fd0107c55809604c71f16bad3e5c3d767 |
| docs/src/content/docs/guides/server.md | 9b5d2f0bf17114c8c2b1475b24102c7c249dc181 |
| openspec/changes/lua-script-watcher/.openspec.yaml | 54c3178e9265ea9610ae88cfe4f4570133bcc04c |
| openspec/changes/lua-script-watcher/clarify.md | 05a06a5a4b0879ba42f8628a36d86124cabd54cf |
| openspec/changes/lua-script-watcher/design.md | 49757a162e063cd29eb342daed8f1619da6a43b9 |
| openspec/changes/lua-script-watcher/proposal.md | a3d79dc01c665ce21875ef3c2f23a40bce024004 |
| openspec/changes/lua-script-watcher/specs/config-store/spec.md | 0c9c42446b0a720516e5805baaa901e4dc4dfca8 |
| openspec/changes/lua-script-watcher/specs/world-sessions/spec.md | 8dc4f53185e46d5ce5ddce33df0bebd9c22cf8ec |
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
