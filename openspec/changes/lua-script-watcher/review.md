---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-10T03:24:06+00:00
head: f642a6409ed523866311f045e93446b40234598b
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
| Run /opsx:propose for #380 (the owner answered go ahead) | goal | A saved script applies with no reload; A saved script that does not load keeps the old scripts; A change of a TOML file starts no pass |
| The server watches the configuration directory for changes under `scripts/`. A file watcher is a library that the operating system tells of each change to a file. The server waits 300 ms after the last change, and then makes one pass. | what-changes | A saved script applies with no reload; A server whose watcher cannot start runs on |
| A pass reads the configuration directory and resolves each world that the server applied from the files. It swaps the scripts of each world whose scripts changed. The swap is the swap of `mu config reload`: a new Lua state, the connection stays open, and a script that does not load keeps the old scripts and records one script error. | what-changes | A saved script applies with no reload; A saved script that does not load keeps the old scripts; A world that does not resolve at a pass keeps its scripts; A pass leaves a fake world alone |
| A pass changes only the scripts. It does not add or remove a world, apply another value of a world, change the client part, or report a change to `server.toml`. Those still need `mu config reload`. | what-changes | A pass changes only the scripts |
| A change of a TOML file alone starts no pass. | what-changes | A change of a TOML file starts no pass |
| Each swap of the scripts of a world records one system line in the journal of that world: `scripts changed, applied`. This holds for a swap from a pass and for a swap from `mu config reload`. Each client shows the line in the panes of the world. | what-changes | A reload applies changed scripts to the open session; A saved script applies with no reload |
| The server also writes the line `<world>: scripts changed, applied` to its log for a swap from a pass. A script that does not load goes to the log as at a reload. | what-changes | A saved script applies with no reload; A saved script that does not load keeps the old scripts |
| `notify` and `notify-debouncer-mini` become dependencies of `mu-server`. `deny.toml` gets an exception for the license of `notify`. | what-changes | A saved script applies with no reload |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | D4 writes the log line of a pass with tracing::info!, but the stderr layer of mu server passes only WARN and above, so stderr never holds the line that the scenario asks for. | specs/world-sessions/spec.md > Scenario: A saved script with no reconnect — "**AND** stderr of the server holds the line `alpha/aria: scripts changed, applied`" | Name in D4 a path that reaches stderr at the default level, such as the NoticeSink of the store or a plain stderr write, or change the THEN step to a place that the info line reaches. |  | severity? should-fix 0.76 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D3 passes swap_scripts a map of only the worlds that resolve, and swap_scripts drops each served entry not in its map. A world whose files do not resolve at a pass loses its served scripts. A later reload then swaps none of its changed scripts, and a changed field gives it no hooks. | specs/world-sessions/spec.md > Requirement: A reload applies changed scripts to the open session — "WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua " | In D3, make the pass keep the served entries of worlds outside its map: give swap_scripts a flag that skips the retain, or merge the applied values into the map for each applied id that does not resolve. Add a reload after the fix to the scenario of a bad character file. |  | severity? should-fix 0.60 | wrong-behaviour |
| R-3 | plan-edges | blocker | in-change | A pass hands swap_scripts a map without the unresolved worlds, and its retain drops their Served entry, so no later reload or pass swaps their scripts again. | design.md > D3: A pass is a new function of the store that reuses the swap of a reload — "It then calls `Store::swap_scripts` with that map" | Have Store::apply_scripts call swap_scripts_of for each resolved world of the applied set, never the retain of swap_scripts. Extend a_bad_character_file_beside_a_saved_global_script: fix aria.toml, run mu config reload, assert the game of alpha/aria gets hi?. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | D4 writes the pass log line with tracing::info!, and the stderr layer of mu server drops lines below WARN, so the stderr THEN cannot hold. | design.md > D4: A swap asks the session to record the system line — "The pass also writes `<world>: scripts changed, applied` to the log through `tracing::info!`" | In D4 and task 3.3, pick a level that reaches stderr (tracing::warn!) or change the scenario to name the export log, and keep the stderr assertion in a_saved_script_with_no_reconnect. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The check of task 2.1 for a flag on the add path cannot fail: a comment line in aria.toml makes no WorldEdit, so the Add edit never calls set_hooks. | tasks.md > 2. The system line of a swap — "If the add of a world sets the flag, make sure that `a_reload_with_no_change_of_a_script_records_no_system_line` fails." | Add a_reload_that_adds_a_world_records_no_system_line to crates/mu-cli/tests/world_reload.rs: with a global script, add the files of beta/ben, run mu config reload, connect it, and assert its journal holds no scripts changed, applied. Point the mutation check of task 2.1 at it. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | I4 names the syntax-error scenario as its test of a failed load, and neither that THEN nor task 3.3 asserts that the journal holds no system line. | specs/world-sessions/spec.md > Requirement: A saved script that does not load keeps the old scripts — "The world SHALL record no echo event `scripts changed, applied` at that pass." | In a_syntax_error_in_a_saved_script of crates/mu-cli/tests/script_watch.rs, after the script error arrives, assert the journal of alpha/aria holds no event with the text scripts changed, applied. Name the assertion in task 3.3. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The I2 check for reload_from targets a test it cannot fail: reload_from adds no world. The client part and world-file notices of I2 have no test. | tasks.md > 3. The pass and the watcher — "If a pass calls `reload_from`, make sure that `a_new_world_waits_for_the_reload` fails." | In a_bad_character_file_beside_a_saved_global_script, after the line of alpha/bea, assert stderr holds no notice of characters/alpha/aria.toml and the client part world notices are unchanged. Point the reload_from check of task 3.3 at that test. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | notify 9 reports event paths under the root as requested, on FSEvents too. D2 strips a canonical root, and no test uses a symlinked or relative --config. | design.md > D2: A path starts a pass if it is under `scripts/` — "FSEvents on macOS reports the real path, for example under `/private/var` for `/var`." | State in D1 and D2 that the watch root is the same canonical path the rule strips. Add a test to crates/mu-cli/tests/script_watch.rs that starts the server with --config as a symlink to the directory and waits for the system line. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | D2 relies on a pass that finds no changed script doing nothing, and no test runs that pass or asserts exactly one system line per swap. | design.md > D2: A path starts a pass if it is under `scripts/` — "A pass that finds no changed script does nothing (D3)." | Add a test to script_watch.rs: give alpha/aria the counting script and send x, add scripts/characters/alpha/bea/a.lua, wait for the line of alpha/bea, then send x to alpha/aria and assert x2 and no system line for alpha/aria. In a_saved_script_with_no_reconnect assert exactly one system line. |  |  | wrong-behaviour |
| R-10 | plan-fit | should-fix | in-change | The text 'scripts changed, applied' is a literal in mu-cli already, and D4 adds two more literals (session echo, server log line) for the same words. | crates/mu-cli/src/config_verb.rs:115 — ""scripts changed, applied"" | Name the text once as a const in mu-core (which mu-server and mu-cli both use) and use it in the session echo, the server log line and world_lines. Say so in Reuse. |  | severity? suggestion 0.77 | drift |
| R-11 | plan-approach | suggestion | in-change | The reuse row says the watcher follows the background tasks of serve.rs that end on the shutdown signal, but serve.rs spawns no task, and its shutdown future is moved into the graceful shutdown of axum. | design.md > Reuse — "It follows the background tasks of `crates/mu-server/src/serve.rs`, which end on the shutdown signal." | Name in D5 and in the reuse row the signal that the pass task ends on, such as a receiver of the `stopping` channel of serve. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | The requirement says mu config reload still applies a changed script when the watcher cannot start, and no scenario or task step tests it. | specs/world-sessions/spec.md > Requirement: A server whose watcher cannot start runs on — "`mu config reload` SHALL still apply a changed script." | Extend a_configuration_directory_that_does_not_exist: create the directory with alpha/aria and a script, run mu config reload, change the script, run mu config reload again, and assert its stdout line alpha/aria: scripts changed, applied. |  | severity? should-fix 0.72 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f642a6409ed523866311f045e93446b40234598b | 1255a91b0ddba245e55c551758f71f99613034a2ed00ba502316b6e97bfc58f7 | ae878fb4f002 | changes-requested | 12 | 0 | 0 | 0 |  |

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

- plan-approach: The goal names only the run of /opsx:propose for #380. clarify.md gives the shape of #380, so the goal entry maps the requirements that carry the watcher, the pass and the TOML rule.
- plan-approach: D4 citations hold at head: Portal::set_hooks has three callers, all in store.rs, and Session::on_hooks records the notes of a load.
- plan-approach: The snapshot keeps only Lua names under scripts/, so an editor swap file under scripts/ starts a pass that finds no changed script, as D2 says.
- plan-edges: I1: A pass and a reload never run at the same time \| enforced at crates/mu-server/src/store.rs, the lock reload \| boundary test none (design accepts review)
- plan-edges: I2: A pass never changes the applied set, the client part or the connection \| enforced at Store::apply_scripts (planned) \| boundary test a_changed_field_waits_for_the_reload and a_new_world_waits_for_the_reload; client part none (ped-5)
- plan-edges: I3: Only a path under scripts/ starts a pass \| enforced at crates/mu-server/src/watch.rs (planned) \| boundary test the_paths_that_start_a_pass plus a proptest; watch-root form none (ped-6)
- plan-edges: I4: The system line comes only from a load that succeeded \| enforced at Served::swap and Session::on_hooks (planned) \| boundary test the two reload tests; add path none (ped-3), failed load none (ped-4)
- plan-edges: I5: A pass with no changed script swaps and records nothing \| enforced at crates/mu-server/src/store.rs:824 same_scripts \| boundary test none (ped-7)
- plan-edges: I6: An applied world left out of a pass keeps its Served entry \| enforced at none, swap_scripts retains only the map it gets (store.rs:1108) \| boundary test none (ped-1)
- plan-edges: I7: The pass log line reaches stderr \| enforced at none, the stderr layer is WARN (pipeline.rs:451) \| boundary test a_saved_script_with_no_reconnect (ped-2)
- plan-edges: I8: A rescan batch starts a pass \| enforced at watch.rs handler (planned); notify-debouncer-mini 0.8 sends DebouncedEventBatch::Rescan without the timeout \| boundary test none; a test cannot make the backend miss events
- plan-edges: I9: A watcher that cannot start gives one warning and the server serves \| enforced at serve::serve (planned) \| boundary test a_configuration_directory_that_does_not_exist
- plan-edges: ped-1 has two more triggers with the same cause: a bad .lua name or an unreadable entry under scripts/global/ makes WorldLoad give no world, so a pass drops the Served entry of every world; a bad name under scripts/games/<game>/ drops each world of that game. D3 does not say what a pass does when DirSnapshot::take fails.
- plan-edges: In 'A script of one character', alpha/bea's set_hooks comes after alpha/aria's in the id order. Waiting for the line of alpha/aria does not strictly order a wrong line of alpha/bea before the absence check; check after the game of alpha/bea gets hi.
- plan-edges: No enforcement point is an existing script, so no probe ran. The modified requirement only adds a sentence and two scenarios, so nothing is weakened. No BREAKING requirement.
- plan-edges: The property-test library is proptest, already a dev dependency of crates/mu-server, so the planned property test of I3 needs no new crate.
- plan-fit: notify and notify-debouncer-mini are not yet in Cargo.toml; no existing watcher in the repo; the debouncer choice is justified in D1.
- plan-fit: Reuse of swap_scripts, WorldLoad, set_hooks and the nucleo-matcher deny exception fits.
- plan-fit gap: specs and tasks.md not read; Reuse rows otherwise checked against store.rs, deny.toml, Cargo.toml

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Scenario: A saved script with no reconnect"],"**AND** stderr of the server holds the line `alpha/aria: scripts changed, applied`"] |  |  |  |  | severity? should-fix 0.76 | D4 writes the log line of a pass with tracing::info!, but the stderr layer of mu server passes only WARN and above, so stderr never holds the line that the scenario asks for. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies changed scripts to the open session"],"WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua state."] |  |  |  |  | severity? should-fix 0.60 | D3 passes swap_scripts a map of only the worlds that resolve, and swap_scripts drops each served entry not in its map. A world whose files do not resolve at a pass loses its served scripts. A later reload then swaps none of its changed scripts, and a changed field gives it no hooks. |
| R-3 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","D3: A pass is a new function of the store that reuses the swap of a reload"],"It then calls `Store::swap_scripts` with that map"] |  |  |  |  |  | A pass hands swap_scripts a map without the unresolved worlds, and its retain drops their Served entry, so no later reload or pass swaps their scripts again. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A swap asks the session to record the system line"],"The pass also writes `<world>: scripts changed, applied` to the log through `tracing::info!`"] |  |  |  |  |  | D4 writes the pass log line with tracing::info!, and the stderr layer of mu server drops lines below WARN, so the stderr THEN cannot hold. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The system line of a swap"],"If the add of a world sets the flag, make sure that `a_reload_with_no_change_of_a_script_records_no_system_line` fails."] |  |  |  |  |  | The check of task 2.1 for a flag on the add path cannot fail: a comment line in aria.toml makes no WorldEdit, so the Add edit never calls set_hooks. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-sessions/spec.md","Requirement: A saved script that does not load keeps the old scripts"],"The world SHALL record no echo event `scripts changed, applied` at that pass."] |  |  |  |  |  | I4 names the syntax-error scenario as its test of a failed load, and neither that THEN nor task 3.3 asserts that the journal holds no system line. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The pass and the watcher"],"If a pass calls `reload_from`, make sure that `a_new_world_waits_for_the_reload` fails."] |  |  |  |  |  | The I2 check for reload_from targets a test it cannot fail: reload_from adds no world. The client part and world-file notices of I2 have no test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"FSEvents on macOS reports the real path, for example under `/private/var` for `/var`."] |  |  |  |  |  | notify 9 reports event paths under the root as requested, on FSEvents too. D2 strips a canonical root, and no test uses a symlinked or relative --config. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"A pass that finds no changed script does nothing (D3)."] |  |  |  |  |  | D2 relies on a pass that finds no changed script doing nothing, and no test runs that pass or asserts exactly one system line per swap. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-cli/src/config_verb.rs",115] |  |  |  |  | severity? suggestion 0.77 | The text 'scripts changed, applied' is a literal in mu-cli already, and D4 adds two more literals (session echo, server log line) for the same words. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"It follows the background tasks of `crates/mu-server/src/serve.rs`, which end on the shutdown signal."] |  |  |  |  |  | The reuse row says the watcher follows the background tasks of serve.rs that end on the shutdown signal, but serve.rs spawns no task, and its shutdown future is moved into the graceful shutdown of axum. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A server whose watcher cannot start runs on"],"`mu config reload` SHALL still apply a changed script."] |  |  |  |  | severity? should-fix 0.72 | The requirement says mu config reload still applies a changed script when the watcher cannot start, and no scenario or task step tests it. |
