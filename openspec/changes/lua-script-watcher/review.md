---
verdict: approve
phase: plan
reviewed_at: 2026-12-10T03:28:56+00:00
head: 1f5480664353bddc473abdfef08d995ccb641450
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f642a6409ed523866311f045e93446b40234598b | 1255a91b0ddba245e55c551758f71f99613034a2ed00ba502316b6e97bfc58f7 | ae878fb4f002 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 1f5480664353bddc473abdfef08d995ccb641450 | 24544f4e4ed2fc0a8eecd024ee064cb2377660ee044e4985375560b24d9edc40 | 41ae7efe9341 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Scenario: A saved script with no reconnect"],"**AND** stderr of the server holds the line `alpha/aria: scripts changed, applied`"] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.76 | D4 writes the log line of a pass with tracing::info!, but the stderr layer of mu server passes only WARN and above, so stderr never holds the line that the scenario asks for. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies changed scripts to the open session"],"WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua state."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.60 | D3 passes swap_scripts a map of only the worlds that resolve, and swap_scripts drops each served entry not in its map. A world whose files do not resolve at a pass loses its served scripts. A later reload then swaps none of its changed scripts, and a changed field gives it no hooks. |
| R-3 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","D3: A pass is a new function of the store that reuses the swap of a reload"],"It then calls `Store::swap_scripts` with that map"] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | A pass hands swap_scripts a map without the unresolved worlds, and its retain drops their Served entry, so no later reload or pass swaps their scripts again. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A swap asks the session to record the system line"],"The pass also writes `<world>: scripts changed, applied` to the log through `tracing::info!`"] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | D4 writes the pass log line with tracing::info!, and the stderr layer of mu server drops lines below WARN, so the stderr THEN cannot hold. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The system line of a swap"],"If the add of a world sets the flag, make sure that `a_reload_with_no_change_of_a_script_records_no_system_line` fails."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The check of task 2.1 for a flag on the add path cannot fail: a comment line in aria.toml makes no WorldEdit, so the Add edit never calls set_hooks. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-sessions/spec.md","Requirement: A saved script that does not load keeps the old scripts"],"The world SHALL record no echo event `scripts changed, applied` at that pass."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | I4 names the syntax-error scenario as its test of a failed load, and neither that THEN nor task 3.3 asserts that the journal holds no system line. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The pass and the watcher"],"If a pass calls `reload_from`, make sure that `a_new_world_waits_for_the_reload` fails."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The I2 check for reload_from targets a test it cannot fail: reload_from adds no world. The client part and world-file notices of I2 have no test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"FSEvents on macOS reports the real path, for example under `/private/var` for `/var`."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | notify 9 reports event paths under the root as requested, on FSEvents too. D2 strips a canonical root, and no test uses a symlinked or relative --config. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A path starts a pass if it is under `scripts/`"],"A pass that finds no changed script does nothing (D3)."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | D2 relies on a pass that finds no changed script doing nothing, and no test runs that pass or asserts exactly one system line per swap. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-cli/src/config_verb.rs",115] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? suggestion 0.77 | The text 'scripts changed, applied' is a literal in mu-cli already, and D4 adds two more literals (session echo, server log line) for the same words. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"It follows the background tasks of `crates/mu-server/src/serve.rs`, which end on the shutdown signal."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  |  | The reuse row says the watcher follows the background tasks of serve.rs that end on the shutdown signal, but serve.rs spawns no task, and its shutdown future is moved into the graceful shutdown of axum. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A server whose watcher cannot start runs on"],"`mu config reload` SHALL still apply a changed script."] | fixed | 1f5480664353bddc473abdfef08d995ccb641450 | 1 |  | severity? should-fix 0.72 | The requirement says mu config reload still applies a changed script when the watcher cannot start, and no scenario or task step tests it. |
