---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-01T22:54:01+00:00
head: 39c397e8dd88cba3b21ec271fa10c23d982d0714
round: 1
next_id: 17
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

- osr-plan-edges: A new game file must name its type with extends. When mu world add makes a new game and --type is not given, should the add refuse and ask for --type, or write a default type such as tinymux?

## Intent

| item | source | requirements |
|---|---|---|
| A command makes a new world: `mu world add <game>/<character>` with --host, --port, --tls, --type, --login-name and --secret env:<NAME>. | goal | mu world add writes a new world; An add takes no password |
| If the game already exists, the command adds only the character file and reuses the game, without repeating its fields. | goal | An add reuses an existing game |
| The server checks the new world with the same checks as a file; a bad value names the field and writes nothing. | goal | An add checks the world before it writes; An add refuses a world that exists; An add writes both files or neither |
| The running server applies the new world with the reload of world-reload, with no restart. | goal | An add or a remove applies only its own world; Only a reload or a world write applies the worlds |
| The client shows the world with no restart. | goal | An attached client follows an add and a remove |
| No password goes into a file or an argument; login.secret stays an env: reference. | goal | An add takes no password |
| Owner: the write happens in a new API call. | goal | mu world add writes a new world; mu world remove deletes the character file; A world call needs a configuration directory |
| Owner: the scope is add and remove. | goal | mu world add writes a new world; mu world remove deletes the character file; A remove refuses a world that it cannot remove |
| Owner: with no running server, start the server. | goal | The world verbs start a server; The world verbs reach only a private socket |
| Owner: a game flag for an existing game is refused on a different value. | goal | An add reuses an existing game |
| New verb `mu world add <game>/<character>`, with the flags `--host`, `--port`, `--tls`, `--type`, `--login-name` and `--secret env:<NAME>`. | what-changes | mu world add writes a new world; An add takes no password; An add checks the world before it writes; An add refuses a world that exists |
| New verb `mu world remove <game>/<character>`. | what-changes | mu world remove deletes the character file; A remove refuses a world that it cannot remove |
| Two new API calls, `AddWorld` and `RemoveWorld`. The server checks each call, writes or deletes the files in its configuration directory, and applies the world with the per-world apply of `world-reload`. | what-changes | mu world add writes a new world; mu world remove deletes the character file; An add checks the world before it writes; An add writes both files or neither; An add or a remove applies only its own world; Only a reload or a world write applies the worlds; A world call needs a configuration directory |
| If no server listens on the socket, both verbs start one, as `mu client` does. | what-changes | The world verbs start a server; The world verbs reach only a private socket |
| If the game file does not exist, `AddWorld` writes `games/<game>.toml`. It always writes `characters/<game>/<character>.toml`. | what-changes | mu world add writes a new world; An add reuses an existing game |
| `RemoveWorld` deletes only the character file. | what-changes | mu world remove deletes the character file |
| An attached terminal client shows a new world and hides a removed one, with the list counter of `world-reload`. | what-changes | An attached client follows an add and a remove |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | A new game file written without --type has no extends. The file check that D1 runs refuses a game with no extends, and the world also lacks the charset and login template a type gives. So every add of a new game without --type fails, while most scenarios expect success. | specs/world-editing/spec.md > Scenario: A world with no login — "**THEN** the exit status is 0, and `mu world show alpha/aria --config <dir>/conf` shows no login" | State in D2 and the requirement the extends that a new game file gets without --type (a named built-in type), or make --type required for a new game and add it to every scenario that omits it. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D7 makes the pair one-way: --login-name requires --secret, but nothing refuses --secret without --login-name. The file check refuses it only when no layer sets login.name, so with global.toml or a type that sets it, the add writes a lone secret. | specs/world-editing/spec.md > Requirement: An add takes no password — "`--login-name` and `--secret` SHALL go together." | In D7, make each of the two flags require the other, so either one alone exits with status 2. |  | severity? should-fix 0.68 | unmet-requirement |
| R-3 | plan-edges | blocker | deviates-design | A new game file written without --type has no extends, and the file check refuses a game with no extends, so every new-game add without --type fails the D1 check. | specs/world-editing/spec.md > Requirement: mu world add writes a new world — "the server SHALL write it with `host`, `port`, and `tls` and `extends` if given."; scope basis: proposal.md > Choices the owner will notice — "A new game needs `--host` and `--port`. `--tls` and `--type` are optional." | Decide how a new game gets extends: require --type for a new game (refuse with an error that names --type), or have D2 write a default type. Update the requirement, the proposal line and every new-game scenario (A world with no login, The new world joins the list, A bad port, No server listens, A missing directory, A world write leaves the other worlds and others), and add the scenario and test a_new_game_with_no_type in crates/mu-cli/tests/world_edit.rs. |  | scope? in-change 0.91 | unmet-requirement |
| R-4 | plan-approach | should-fix | in-change | D5 takes the edits of world_edits for its own id only, but world_edits updates the applied set for every world it sees. A hand-added beta/bryn then counts as applied, so the later mu config reload makes no Add edit for it, and a hand-removed world is dropped from the set without a retire. | design.md > D5: Apply one world — "It then gets the edits of `world_edits` for its own id only, and makes them in the `Portal`. The applied set changes onl" | Say in D5 that world_edits takes the id and changes the applied set only for it, or that the call runs it on a copy and writes back only the entry of its id. |  |  | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | D7 has clap parse --secret as a SecretRef, but the parse error of SecretRef quotes the value, and clap's invalid-value error also prints the value. So the refused password reaches stderr. | design.md > D7: The verbs — "and `--secret` as a `SecretRef`, and `--login-name` requires `--secret`." | In D7, take --secret as a string and check its form in the verb, printing a fixed error that names --secret and exiting with status 2, so neither clap nor BadSecretRef formats the value. |  | scope? deviates-design 0.70 | unmet-requirement |
| R-6 | plan-edges | should-fix | deviates-design | I2 names clap parsing --secret as a SecretRef as the guard, but clap and BadSecretRef both print the refused value, so no planned enforcement point keeps hunter2 out of stderr. | design.md > Invariants — "I2: No secret value leaves the call in an error or an output. Enforced: `crates/mu-server/src/service.rs` and `crates/mu"; scope basis: design.md > D7: The verbs — "Clap parses the id as a `WorldId`, `--port` as a `u16`, and `--secret` as a `SecretRef`" | In D7 and task 3.2, take --secret as a String and check it in crates/mu-cli/src/world.rs with an error of its own that names --secret and not the value, then exit 2. In task 2.1, have the server map a BadSecretRef to a fixed text and never format it. Keep the tests a_password_as_the_secret_is_not_printed and the_api_refuses_a_password_without_its_value. |  | scope? in-change 0.65 | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | The proposal refuses --secret without --login-name, but D7 only makes --login-name require --secret, so a lone --secret writes login.secret with no name. | proposal.md > Choices the owner will notice — "`--login-name` and `--secret` go together. One without the other is refused." | Make each flag require the other in clap (requires on both, or an ArgGroup with multiple and requires_all), check the pair again in the AddWorld handler, and add the scenario and test a_secret_with_no_name_is_a_usage_error in crates/mu-cli/tests/world_edit.rs (exit 2, stderr names --login-name). |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | D3 compares --type with extends and --tls and --port with values resolved from a type or global.toml, but planned tests cover only host and port read from the game file itself. | specs/world-editing/spec.md > Requirement: An add reuses an existing game — "For `--type`, that value is the `extends` of the game file." | Add to crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_type_is_refused (game extends tinymux, --type pennmush, exit 1, stderr names games/alpha.toml and extends), a_type_flag_with_the_same_type, a_tls_flag_on_a_game_without_tls_is_refused, and a_port_from_a_user_type_is_accepted (types/rp.toml sets port 4201, the game omits it, --port 4201 exits 0). Name them in task 3.2. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | I1 forbids a refused add from making any directory, and D4 makes a missing root, but no test runs a refused add against a missing root. | design.md > Invariants — "I1: A refused add writes no file and makes no directory." | Add a_refused_add_makes_no_root to crates/mu-cli/tests/world_edit.rs: a server serves a missing <dir>/conf, mu world add with --port 0, exit 1 and <dir>/conf does not exist. Name it in task 3.2 and in I1. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | I3 and its requirement cover a remove too, but both named tests run only an add, so a remove that applies another hand-written world passes. | specs/world-editing/spec.md > Requirement: An add or a remove applies only its own world — "WHEN an add or a remove succeeds, the server SHALL apply the change of its own world at once" | Add a_remove_leaves_the_other_new_files to crates/mu-cli/tests/world_edit.rs: with alpha/aria and alpha/ann served, hand-write beta/bryn, run mu world remove alpha/ann, assert ListWorlds holds alpha/aria and not beta/bryn or alpha/ann. Name it in task 3.2 and I3. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | in-change | On a case-insensitive file system, an existing characters/alpha/Aria.toml or aria.TOML is not the snapshot path of alpha/aria, so the add can replace it, against I4. | design.md > Invariants — "I4: The add never writes over an existing character file. Enforced: `crates/mu-server/src/store.rs`. Test: `a_character_" | In Store::add_world, refuse when fs::symlink_metadata of the character path finds an entry (this also catches a dangling link), not only when the snapshot holds the exact path. Add a_character_file_in_another_case_is_refused to crates/mu-cli/tests/world_edit.rs, skipped when the temp directory is case-sensitive. |  |  | wrong-behaviour |
| R-12 | plan-edges | should-fix | in-change | Task 4.1 plans a mu-tui test with a server that calls AddWorld, but mu-tui has no server dev-dependency, and no task proves the list counter moves on a remove. | specs/world-editing/spec.md > Requirement: An attached client follows an add and a remove — "each attached terminal client SHALL show the added world and hide the removed world, with no restart." | Add a_world_call_moves_the_list_counter to crates/mu-cli/tests/world_edit.rs, as the_watch_tells_each_change_of_the_list in crates/mu-cli/tests/world_reload.rs does: watch_config, then assert list_changes grows after AddWorld and again after RemoveWorld. Keep the mu-tui test for the top row only. |  |  | unmet-requirement |
| R-13 | plan-approach | suggestion | in-change | Task 3.3 keeps the test a_saved_layout_leaves_the_worlds, which does not exist at head. The test of that scenario is a_write_applies_no_world. | tasks.md > 3. Verbs — "and keep `a_saved_layout_leaves_the_worlds` as it is" | Name a_write_applies_no_world in task 3.3, or rename that test to match the scenario. |  |  |  |
| R-14 | plan-edges | suggestion | in-change | The new-file text of D2 must round trip through the file check for any host and login name string, an unbounded domain that four fixed examples sample thinly. | tasks.md > 1. Core — "Add the tests `a_game_file_round_trips` (host, port, tls and extends resolve to the same values)" | Add a proptest in crates/mu-core/tests/world_config.rs, as in crates/mu-server/tests/store.rs: for any host without control characters, port 1..=65535, tls and a login name without CR or LF, the game and character text resolve through WorldLoad::of to the same values. |  |  |  |
| R-15 | plan-edges | suggestion | in-change | If games/Alpha.toml exists on a case-insensitive file system, the add sees no game file, writes games/alpha.toml over it, and on a failed character write deletes it. | design.md > D4: Store::add_world and Store::remove_world — "If the game is new, it writes the game file. Then it writes the character file. If the character write fails, it deletes" | Decide the game is new only when fs::symlink_metadata of games/<game>.toml finds nothing, or list the case in Not covered of design.md. |  |  |  |
| R-16 | plan-fit | suggestion | in-change | D2 puts toml_edit text builders in mu-core, but only mu-server and mu-cli use toml_edit; mu-core's allowed dependencies exclude it, and the design names no boundary change. | design.md > D2: mu-core makes the text of the new files — "It uses `toml_edit`, as `write.rs` does" | Add a task to allow toml_edit for mu-core in workspace_boundary.rs and its Cargo.toml, or name in D2 why the text functions live elsewhere, for example beside layout_text in mu-server. |  | severity? should-fix 0.72 |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-14 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/286 |
| R-15 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/286 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 39c397e8dd88cba3b21ec271fa10c23d982d0714 | eb20feb9bb3879c1fc9d9fee8f82ef1a1762495ecab5f6f8c609094078508d82 | 11794fa86875 | changes-requested | 16 | 0 | 0 | 0 |  |

## Judge

judge: 32 questions, 0.001 USD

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

- plan-approach: D2 puts toml_edit text functions in mu-core, whose Cargo.toml has no toml_edit dependency at head; the change adds one.
- plan-approach: world_lines in crates/mu-cli/src/config_verb.rs is private at head; D7 reuses it, so its visibility changes.
- plan-edges: I1: A refused add writes no file and makes no directory \| enforced at crates/mu-server/src/store.rs (Store::add_world, planned) \| boundary test a_bad_port_writes_nothing (port 0), a_new_game_with_no_host_writes_nothing, a_bad_global_file_writes_nothing; none for a missing root (ped-5)
- plan-edges: I2: No secret value leaves the call in an error or an output \| enforced at clap value parser of --secret (D7) and service.rs; the clap path prints the value (ped-2) \| boundary test a_password_as_the_secret_is_not_printed, the_api_refuses_a_password_without_its_value
- plan-edges: I3: An add or a remove applies no other world \| enforced at crates/mu-server/src/store.rs (D5) \| boundary test another_new_file_waits_for_the_reload, a_world_write_leaves_the_other_worlds; none for remove (ped-6)
- plan-edges: I4: The add never writes over an existing character file \| enforced at crates/mu-server/src/store.rs \| boundary test a_character_file_that_exists_is_refused; none for a case variant (ped-7)
- plan-edges: I5: A remove never deletes the target of a link or a game file \| enforced at crates/mu-server/src/store.rs (remove_file) \| boundary test remove_a_linked_character_file, remove_the_last_character_of_a_game
- plan-edges: I6: A port is 1 to 65535 \| enforced at crates/mu-core/src/world/check.rs check_fields and the u16 parse of clap \| boundary test a_bad_port_writes_nothing (0); 65536 fails in clap as a usage error, no scenario
- plan-edges: I7: login.name holds no CR and no LF \| enforced at crates/mu-core/src/world/check.rs check_login \| boundary test a_line_break_in_the_login_name (LF only; CR untested)
- plan-edges: I8: A game file names its type with extends \| enforced at crates/mu-core/src/world/dir.rs layer() \| the change plans no new game with extends unless --type is given (ped-1)
- plan-edges: I9: --login-name and --secret go together \| enforced at clap requires, one direction only (ped-3) \| boundary test a_name_with_no_secret_is_a_usage_error
- plan-edges: Task 3.3 says to keep a_saved_layout_leaves_the_worlds, but no test of that name exists; the scenario is proven by a_write_applies_no_world at crates/mu-cli/tests/world_reload.rs:145. Name that test in task 3.3.
- plan-edges: write_whole refuses a link to nothing (crates/mu-server/src/write.rs resolved), so a dangling link at a new game or character path fails the write instead of writing outside the directory.
- plan-edges: layer() in crates/mu-core/src/world/dir.rs refuses a game with no extends before resolve runs check_layer, so in the scenario A bad port (no --type) stderr would name extends, not port (ped-1).
- plan-edges: No probe was run: the enforcement points are Rust functions with no standalone script.
- plan-fit: Other Reuse rows (write_whole, ensure_dir, Store::write, start_server, answers, WorldLoad) exist and fit. world_lines in config_verb.rs is a private fn, so the verbs need it made pub(crate); not a copy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Scenario: A world with no login"],"**THEN** the exit status is 0, and `mu world show alpha/aria --config <dir>/conf` shows no login"] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | A new game file written without --type has no extends. The file check that D1 runs refuses a game with no extends, and the world also lacks the charset and login template a type gives. So every add of a new game without --type fails, while most scenarios expect success. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add takes no password"],"`--login-name` and `--secret` SHALL go together."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | severity? should-fix 0.68 | D7 makes the pair one-way: --login-name requires --secret, but nothing refuses --secret without --login-name. The file check refuses it only when no layer sets login.name, so with global.toml or a type that sets it, the add writes a lone secret. |
| R-3 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: mu world add writes a new world"],"the server SHALL write it with `host`, `port`, and `tls` and `extends` if given."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? in-change 0.91 | A new game file written without --type has no extends, and the file check refuses a game with no extends, so every new-game add without --type fails the D1 check. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Apply one world"],"It then gets the edits of `world_edits` for its own id only, and makes them in the `Portal`. The applied set changes only for that id."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | D5 takes the edits of world_edits for its own id only, but world_edits updates the applied set for every world it sees. A hand-added beta/bryn then counts as applied, so the later mu config reload makes no Add edit for it, and a hand-removed world is dropped from the set without a retire. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The verbs"],"and `--secret` as a `SecretRef`, and `--login-name` requires `--secret`."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? deviates-design 0.70 | D7 has clap parse --secret as a SecretRef, but the parse error of SecretRef quotes the value, and clap's invalid-value error also prints the value. So the refused password reaches stderr. |
| R-6 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","Invariants"],"I2: No secret value leaves the call in an error or an output. Enforced: `crates/mu-server/src/service.rs` and `crates/mu-cli/src/world.rs`."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | scope? in-change 0.65 | I2 names clap parsing --secret as a SecretRef as the guard, but clap and BadSecretRef both print the refused value, so no planned enforcement point keeps hunter2 out of stderr. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"`--login-name` and `--secret` go together. One without the other is refused."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | The proposal refuses --secret without --login-name, but D7 only makes --login-name require --secret, so a lone --secret writes login.secret with no name. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add reuses an existing game"],"For `--type`, that value is the `extends` of the game file."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | D3 compares --type with extends and --tls and --port with values resolved from a type or global.toml, but planned tests cover only host and port read from the game file itself. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I1: A refused add writes no file and makes no directory."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | I1 forbids a refused add from making any directory, and D4 makes a missing root, but no test runs a refused add against a missing root. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An add or a remove applies only its own world"],"WHEN an add or a remove succeeds, the server SHALL apply the change of its own world at once"] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | I3 and its requirement cover a remove too, but both named tests run only an add, so a remove that applies another hand-written world passes. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: The add never writes over an existing character file. Enforced: `crates/mu-server/src/store.rs`. Test: `a_character_file_that_exists_is_refused`."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | On a case-insensitive file system, an existing characters/alpha/Aria.toml or aria.TOML is not the snapshot path of alpha/aria, so the add can replace it, against I4. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-editing/spec.md","Requirement: An attached client follows an add and a remove"],"each attached terminal client SHALL show the added world and hide the removed world, with no restart."] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | Task 4.1 plans a mu-tui test with a server that calls AddWorld, but mu-tui has no server dev-dependency, and no task proves the list counter moves on a remove. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","3. Verbs"],"and keep `a_saved_layout_leaves_the_worlds` as it is"] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  |  | Task 3.3 keeps the test a_saved_layout_leaves_the_worlds, which does not exist at head. The test of that scenario is a_write_applies_no_world. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","1. Core"],"Add the tests `a_game_file_round_trips` (host, port, tls and extends resolve to the same values)"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/286; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The new-file text of D2 must round trip through the file check for any host and login name string, an unbounded domain that four fixed examples sample thinly. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: Store::add_world and Store::remove_world"],"If the game is new, it writes the game file. Then it writes the character file. If the character write fails, it deletes the new game file."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/286; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | If games/Alpha.toml exists on a case-insensitive file system, the add sees no game file, writes games/alpha.toml over it, and on a failed character write deletes it. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: mu-core makes the text of the new files"],"It uses `toml_edit`, as `write.rs` does"] | fixed | 950e4065185b8b0a25f2fd4d77288286ed8143f9 | 1 |  | severity? should-fix 0.72 | D2 puts toml_edit text builders in mu-core, but only mu-server and mu-cli use toml_edit; mu-core's allowed dependencies exclude it, and the design names no boundary change. |
