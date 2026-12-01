---
verdict: approve
phase: plan
reviewed_at: 2026-12-01T22:56:20+00:00
head: 379ad78bae690a920044ebceeaea1cae6c9397c0
round: 2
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
| 2 | plan | check | 379ad78bae690a920044ebceeaea1cae6c9397c0 | a5205f01a60fdacae5b35b88f9c48d873a544ef4a979efd1089c1f9a372fca83 | 3bd64c9121d0 | approve | 0 | 0 | 0 | 0 |  |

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
