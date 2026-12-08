---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T18:08:36+00:00
head: 2a73e12d69e2f51f190cdf9125794fe1fbe2a6a0
round: 2
next_id: 6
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
| R-4 | verify | blocker | in-change | Task 2.2 is not done in apply.json: the suite review of the branch has not been run and ticked. | tasks.md > 2. Reviews and the whole check — "- [ ] 2.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, then tick task 2.2. |  |  | unmet-requirement |
| R-5 | verify | blocker | in-change | Task 2.3 is not done in apply.json, although the recorded run of mise run check exited 0. | tasks.md > 2. Reviews and the whole check — "- [ ] 2.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Tick task 2.3 once mise run check passes on the final branch head. |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | ea17e7160e31f87a582d086498978f77df47edb4 | 75923e057d17c3f6a1a44a58f0b16cfa1fe3d489fe9bda4b2cd16a68097d4b3a | 0f7c750d965e | approve | 3 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 2a73e12d69e2f51f190cdf9125794fe1fbe2a6a0 | 9b5cd9c6561ab2f6beb2da6850398402c4634b4d8c5405fcaea894398e40c33a | 0f7c750d965e | changes-requested | 2 | 0 | 0 | 1 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Where the configuration directory is | MET | crates/mu-cli/tests/world_config.rs:102 — "assert_eq!(succeeds(&output), "beta/bryn\\n");"; crates/mu-cli/tests/world_config.rs:188 — "error.starts_with("mu world: warning: ") && error.contains(none.to_str().unwrap()),"; crates/mu-cli/tests/client.rs:1120 — "assert!(log.contains(&missing.display().to_string()), "{log}");"; crates/mu-core/src/world/dir.rs:106 — "fn key_of(path: &str) -> Result<LayerKey, ConfigError> {" |  | 2 |
| What the configuration directory holds | MET | crates/mu-core/src/world/snapshot.rs:128 — ".filter(\|(path, _)\| !is_under_clients(path) && !self.top_files.contains(*path))"; crates/mu-core/src/world/dir.rs:117 — "[file] if *file == GLOBAL_FILE => Ok(LayerKey::Global),"; crates/mu-cli/tests/world_config.rs:281 — "has_line(&succeeds(&config.list()), "alpha/aria");"; crates/mu-cli/tests/world_config.rs:401 — "has_line(&succeeds(&config.list()), "alpha/server");"; crates/mu-cli/tests/world_config.rs:295 — "has_line(&succeeds(&config.list()), "clients/aria");" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The flag wins over the environment | crates/mu-cli/tests/world_config.rs: flag_wins_over_the_environment | covered | pass | 2 |
| The default directory | crates/mu-cli/tests/world_config.rs: default_directory | covered | pass | 2 |
| The directory under the home directory | crates/mu-cli/tests/world_config.rs: directory_under_home | covered | pass | 2 |
| An empty MU_CONFIG | crates/mu-cli/tests/world_config.rs: empty_mu_config | covered | pass | 2 |
| A relative XDG_CONFIG_HOME | crates/mu-cli/tests/world_config.rs: relative_xdg_config_home | covered | pass | 2 |
| No home directory | crates/mu-cli/tests/world_config.rs: no_home_directory | covered | pass | 2 |
| A missing directory | crates/mu-cli/tests/world_config.rs: missing_directory | covered | pass | 2 |
| A missing default directory | crates/mu-cli/tests/world_config.rs: missing_default_directory_is_quiet | covered | pass | 2 |
| The client warns of a missing directory | crates/mu-cli/tests/client.rs: the_client_warns_of_a_missing_directory | covered | pass | 2 |
| The file of the server | crates/mu-cli/tests/world_config.rs: server_file_makes_no_world | covered | pass | 2 |
| A character named server | crates/mu-cli/tests/world_config.rs: character_named_server_is_a_world | covered | pass | 2 |
| The file of the client | crates/mu-cli/tests/world_config.rs: the_file_of_the_client | covered | pass | 2 |
| An unreadable server file leaves world list | crates/mu-cli/tests/world_config.rs: an_unreadable_server_file_leaves_world_list | covered | pass | 2 |
| A game named clients | crates/mu-cli/tests/world_config.rs: a_game_named_clients | covered | pass | 2 |
| A bad client layer does not stop the worlds | crates/mu-cli/tests/world_config.rs: a_bad_client_layer_does_not_stop_the_worlds | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 216 --json milestone,projectItems`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --test world_config --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_warns_of_a_missing_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_client_layer_does_not_stop_the_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_named_clients)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unreadable_server_file_leaves_world_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=character_named_server_is_a_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=default_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=directory_under_home)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=empty_mu_config)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=flag_wins_over_the_environment)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=missing_default_directory_is_quiet)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=missing_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_home_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=relative_xdg_config_home)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=server_file_makes_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_file_of_the_client)'`

## Dropped

None.

## Lens notes

- verify: The two ADDED requirements match the removed main-spec requirements word for word, less the scenarios The client takes the flag and A leftover client.toml, as D3 says.
- verify: D1 holds: key_of in crates/mu-core/src/world/dir.rs has no client.toml arm, so a top client.toml reaches the generic error arm at line 127. A search of the repository outside openspec finds no OLD_CLIENT_FILE, no removed test name and no client.toml.
- verify: I1 holds: the generic arm of key_of names the path, and stray_file asserts exit 1 and the path for worlds.toml.
- verify: Prior row R-3 is gone: Not covered of design.md now lists the server start with a stray top file.
- verify: The hand check of task 1.2 (a top client.toml exits 1) has no record in verification-runs.txt. No graded scenario depends on it, and Not covered of design.md lists it.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | deviates-design | false-test | ["artifact",["tasks.md","1. The guards"],"Make sure that `mu world list --config <dir>` with a top `client.toml` exits 1 and names `client.toml`, and that the test `stray_file` still passes."] | refuted | After the change a top client.toml has no code path of its own. The generic arm takes it, and stray_file tests that arm. The owner asked for no client.toml special case, so a client.toml test would test the removed guard. Task 1.2 now checks it once by hand. |  |  |  | Task 1.2 says to make sure a top client.toml exits 1 and names the file, but its Verify command runs no test with client.toml or CLIENT.TOML once a_leftover_client_toml is deleted. The command passes even if a later arm accepts client.toml. |
| R-2 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["specs/world-config/spec.md","Requirement: The files of the configuration directory"],"A top `client.toml` is now a stray file, which the scenario \\"A stray file\\" covers."] | refuted | After the change a top client.toml has no code path of its own. The generic arm takes it, and stray_file tests that arm. The owner asked for no client.toml special case, so a client.toml test would test the removed guard. Task 1.2 now checks it once by hand. |  |  |  | The BREAKING world-config delta removes the only scenario about a top client.toml. The REMOVED reason says "A stray file" covers it, but that scenario's GIVEN is worlds.toml, so this is coverage by name only. After the archive, no scenario says what a top client.toml gives, although the goal asks to keep that behaviour. |
| R-3 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"`mu server` and `mu world` still stop with exit status 1, and stderr still names the file."] | resolved | resolved in round 2 from fixed 72d561d517c97a18dfb07fbcd17752ccaf7617c1 | 1 |  |  | The proposal says mu server still stops with exit 1 on a top client.toml. No scenario or test covers a server start with any stray top file, only reloads, and Not covered does not list it. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","2. Reviews and the whole check"],"- [ ] 2.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 2bb4c2484afd8748a62f68f1c6cb7824c2cc9d4c | 2 |  |  | Task 2.2 is not done in apply.json: the suite review of the branch has not been run and ticked. |
| R-5 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","2. Reviews and the whole check"],"- [ ] 2.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | 2bb4c2484afd8748a62f68f1c6cb7824c2cc9d4c | 2 |  |  | Task 2.3 is not done in apply.json, although the recorded run of mise run check exited 0. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | bc399cbe437b1ff9757160e29e389b84e34361a0 |
| crates/mu-cli/tests/world_config.rs | 6b597bfea2fa17201aeecaf4d887cb736ee7f1fe |
| crates/mu-core/src/world/dir.rs | a06ec47502e0885f12188a154744b80a64f72cfa |
| docs/src/content/docs/guides/configuration.md | 976d9c92b20181f970fd37472bea45f7e34226a0 |
| openspec/changes/remove-migration-guards/.openspec.yaml | 3468938d0f5fa6d05122b4d2f221ff5c66cd1385 |
| openspec/changes/remove-migration-guards/clarify.md | 29238e9ccaf5c571bff468d9d31a55989545f148 |
| openspec/changes/remove-migration-guards/design.md | 7987fc5add172fc0e40a13f3020f6613932a688b |
| openspec/changes/remove-migration-guards/proposal.md | 82343d96bb3ec4e79f75168285db0cd7ba1cb231 |
| openspec/changes/remove-migration-guards/specs/client-bootstrap/spec.md | e0fbf9fc0f2229bce20259b9f3dc8a2ab16229fa |
| openspec/changes/remove-migration-guards/specs/world-config/spec.md | 8b5ea7757ded9f7cee055b4158995d1c9b7a0892 |
| openspec/changes/remove-migration-guards/tasks.md | sha256:24bd82ae68bb175c0c462f57ed2215ab1dc7b42c182b879cc67ae0972a93609b |
| openspec/review.json | absent |

## Plan review (2026-12-08)

Verdict approve at head ea17e7160e31f87a582d086498978f77df47edb4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | deviates-design | Task 1.2 says to make sure a top client.toml exits 1 and names the file, but its Verify command runs no test with client.toml or CLIENT.TOML once a_leftover_client_toml is deleted. The command passes even if a later arm accepts client.toml. | tasks.md > 1. The guards — "Make sure that `mu world list --config <dir>` with a top `client.toml` exits 1 and names `client.toml`, and that the tes"; scope basis: design.md > Goals / Non-Goals — "No new error text and no new test for `client.toml`." | In task 1.2, add "client.toml" and "CLIENT.TOML" to the path array of the existing stray_file test in crates/mu-cli/tests/world_config.rs. This adds no test function and no error text. Keep the Verify command `cargo nextest run -p mu-cli --test world_config --locked`. If the owner keeps the non-goal, drop the unprovable Make-sure clause and list client.toml under Not covered of design.md. |  |  | false-test |
| R-2 | plan-edges | should-fix | deviates-design | The BREAKING world-config delta removes the only scenario about a top client.toml. The REMOVED reason says "A stray file" covers it, but that scenario's GIVEN is worlds.toml, so this is coverage by name only. After the archive, no scenario says what a top client.toml gives, although the goal asks to keep that behaviour. | specs/world-config/spec.md > Requirement: The files of the configuration directory — "A top `client.toml` is now a stray file, which the scenario "A stray file" covers."; scope basis: design.md > Goals / Non-Goals — "No new error text and no new test for `client.toml`." | Add a scenario "A top client.toml" to the ADDED requirement "What the configuration directory holds". Its GIVEN is a top client.toml, its THEN is that stderr names client.toml and the exit status is 1. The removed scenario's THEN still holds after D1, and the stray_file array case from ped-1 proves it. As an alternative, list client.toml under Not covered of design.md. |  |  | next-change |
| R-3 | plan-edges | suggestion | in-change | The proposal says mu server still stops with exit 1 on a top client.toml. No scenario or test covers a server start with any stray top file, only reloads, and Not covered does not list it. | proposal.md > What Changes — "`mu server` and `mu world` still stop with exit status 1, and stderr still names the file." | List "mu server start with a stray top file" under Not covered of design.md. Or name an existing server-start test that passes a stray top file, and run it in task 1.2's Verify command. |  |  |  |

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
