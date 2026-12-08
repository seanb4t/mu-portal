---
verdict: approve
phase: plan
reviewed_at: 2026-12-08T17:57:46+00:00
head: ea17e7160e31f87a582d086498978f77df47edb4
round: 1
next_id: 4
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
| Remove the migration guards for client.toml and the old client flags (GitHub issue #216). | goal | What the configuration directory holds; Where the configuration directory is |
| A top-level client.toml falls to the generic arm and still fails with the generic message. Keep that behavior. Do not add a new special case. | goal | What the configuration directory holds |
| Clap still refuses --socket and --config on mu client. Drop only the tests and scenarios that exist for the migration. | goal | Where the configuration directory is; What the configuration directory holds |
| Check whether a --config refusal test exists too. | goal | Where the configuration directory is |
| The change closes #216. | what-changes | What the configuration directory holds; Where the configuration directory is |
| A file client.toml at the top of the configuration directory is now a stray file, like any other .toml file there. mu server and mu world still stop with exit status 1, and stderr still names the file. | what-changes | What the configuration directory holds |
| The same holds for client.toml in another case, such as CLIENT.TOML. | what-changes | What the configuration directory holds |
| The test a_leftover_client_toml and the scenario "A leftover client.toml" of world-config. | what-changes | What the configuration directory holds |
| The test the_socket_flag and the requirement "mu client refuses the old socket flag" of client-bootstrap. | what-changes | Where the configuration directory is |
| The test the_client_takes_the_flag and the scenario "The client takes the flag" of world-config. | what-changes | Where the configuration directory is |
| No change to the flags of mu client. It still does not define --socket or --config, so the command parser still refuses them with exit status 2. | what-changes | Where the configuration directory is |
| No new error text and no new special case for client.toml. | what-changes | What the configuration directory holds |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | deviates-design | Task 1.2 says to make sure a top client.toml exits 1 and names the file, but its Verify command runs no test with client.toml or CLIENT.TOML once a_leftover_client_toml is deleted. The command passes even if a later arm accepts client.toml. | tasks.md > 1. The guards — "Make sure that `mu world list --config <dir>` with a top `client.toml` exits 1 and names `client.toml`, and that the tes"; scope basis: design.md > Goals / Non-Goals — "No new error text and no new test for `client.toml`." | In task 1.2, add "client.toml" and "CLIENT.TOML" to the path array of the existing stray_file test in crates/mu-cli/tests/world_config.rs. This adds no test function and no error text. Keep the Verify command `cargo nextest run -p mu-cli --test world_config --locked`. If the owner keeps the non-goal, drop the unprovable Make-sure clause and list client.toml under Not covered of design.md. |  |  | false-test |
| R-2 | plan-edges | should-fix | deviates-design | The BREAKING world-config delta removes the only scenario about a top client.toml. The REMOVED reason says "A stray file" covers it, but that scenario's GIVEN is worlds.toml, so this is coverage by name only. After the archive, no scenario says what a top client.toml gives, although the goal asks to keep that behaviour. | specs/world-config/spec.md > Requirement: The files of the configuration directory — "A top `client.toml` is now a stray file, which the scenario "A stray file" covers."; scope basis: design.md > Goals / Non-Goals — "No new error text and no new test for `client.toml`." | Add a scenario "A top client.toml" to the ADDED requirement "What the configuration directory holds". Its GIVEN is a top client.toml, its THEN is that stderr names client.toml and the exit status is 1. The removed scenario's THEN still holds after D1, and the stray_file array case from ped-1 proves it. As an alternative, list client.toml under Not covered of design.md. |  |  | next-change |
| R-3 | plan-edges | suggestion | in-change | The proposal says mu server still stops with exit 1 on a top client.toml. No scenario or test covers a server start with any stray top file, only reloads, and Not covered does not list it. | proposal.md > What Changes — "`mu server` and `mu world` still stop with exit status 1, and stderr still names the file." | List "mu server start with a stray top file" under Not covered of design.md. Or name an existing server-start test that passes a stray top file, and run it in task 1.2's Verify command. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | ea17e7160e31f87a582d086498978f77df47edb4 | 75923e057d17c3f6a1a44a58f0b16cfa1fe3d489fe9bda4b2cd16a68097d4b3a | 0f7c750d965e | approve | 3 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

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

- plan-approach: D1 holds at head: crates/mu-core/src/world/dir.rs line 121 is the only client.toml arm of key_of, and the last arm (line 135) gives the generic error with the path, so a top client.toml in any case reaches it.
- plan-approach: The exit status 1 of mu server in D1 holds: Store::open in crates/mu-server/src/store.rs returns the first ConfigError of the worlds, and load_worlds in crates/mu-cli/src/server.rs stops the start on it.
- plan-approach: D3's facts about OpenSpec hold in the installed @fission-ai/openspec 2.3.0: dist/core/specs-apply.js throws on a MODIFIED block that drops a scenario (line 409) and records an ADDED/REMOVED conflict of one name (line 217). The repository pins no OpenSpec version.
- plan-approach: The ADDED requirements of the world-config delta repeat the text and the remaining scenarios of openspec/specs/world-config/spec.md word for word; only 'The client takes the flag' and 'A leftover client.toml' go.
- plan-approach: The removed tests leave no helper unused: fails_naming, mu_with and mu_on_pty each have other callers in crates/mu-cli/tests.
- plan-approach: The What Changes item on the_socket_flag maps to 'Where the configuration directory is', as the plan maps it: the Requirement map of design.md gives that requirement D2, which deletes the_socket_flag, and task 1.3 deletes the test with 'Covers: Where the configuration directory is'. The removal of the requirement itself is carried by the REMOVED block 'mu client refuses the old socket flag' of the client-bootstrap delta, which the gate does not admit as an intent name. The item is addressed and gets no unaddressed blocker.
- plan-approach: Context of design.md cites crates/mu-cli/src/lib.rs for the flags of mu client; the flags themselves are in ClientArgs of crates/mu-cli/src/client.rs and BootstrapArgs of crates/mu-cli/src/bootstrap.rs. The statement is still true, so no finding.
- plan-edges: I1: A top .toml file other than global.toml and server.toml (server.toml in any case where the file system folds case) is an error that names the file \| enforced at key_of last arm, crates/mu-core/src/world/dir.rs:135 \| boundary test stray_file (worlds.toml) and server_file_in_another_case; none for client.toml or CLIENT.TOML after a_leftover_client_toml goes (ped-1)
- plan-edges: I2: Every file outside clients/ whose name ends in .toml in any case is kept by the snapshot and reaches key_of \| enforced at kept(), crates/mu-core/src/world/snapshot.rs:280 \| boundary test stray_file (games/beta.TOML)
- plan-edges: I3: An unreadable entry is reported before key_of runs, so an unreadable client.toml gives its read error before and after the change \| enforced at DirSnapshot::layers, dir.rs:45 \| boundary test none for client.toml; behaviour unchanged by the change
- plan-edges: I4: mu client defines no --socket and no --config, so the parser refuses both with exit 2 \| enforced at clap through BootstrapArgs, crates/mu-cli/src/bootstrap.rs:25 (server and device only) \| boundary test none; Not covered of design.md lists it
- plan-edges: I5: A stray top file stops the start of mu server \| enforced at Store::open through resolve_with_global, crates/mu-server/src/store.rs:906 \| boundary test none at start, reload tests only (ped-3)
- plan-edges: I6: The ADDED requirements keep the text and the other scenarios word for word (D3) \| enforced at review alone \| checked: diff of main spec lines 11-63 and 122-159 against the delta is empty
- plan-edges: No probe run: the enforcement point is Rust code. The binary at head still has the client.toml arm, so a probe would test the behaviour before the change.
- plan-edges: Each remaining scenario of both ADDED requirements has an existing test with a matching name in crates/mu-cli/tests/world_config.rs or client.rs. These tests are run by the Verify commands of tasks 1.2 and 1.3. The match is by name only, and the tasks do not name these tests, as the tasks rule 'Name the test for each spec scenario' asks.
- plan-edges: Deleting the_client_takes_the_flag leaves support::mu_with unused in client.rs. support/mod.rs allows dead_code, so this causes no clippy failure.
- plan-fit: The change deletes code and reuses the generic arm of key_of and the stray_file test. It adds no component, so no copy and no bespoke code arises.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | deviates-design | false-test | ["artifact",["tasks.md","1. The guards"],"Make sure that `mu world list --config <dir>` with a top `client.toml` exits 1 and names `client.toml`, and that the test `stray_file` still passes."] | refuted | After the change a top client.toml has no code path of its own. The generic arm takes it, and stray_file tests that arm. The owner asked for no client.toml special case, so a client.toml test would test the removed guard. Task 1.2 now checks it once by hand. |  |  |  | Task 1.2 says to make sure a top client.toml exits 1 and names the file, but its Verify command runs no test with client.toml or CLIENT.TOML once a_leftover_client_toml is deleted. The command passes even if a later arm accepts client.toml. |
| R-2 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["specs/world-config/spec.md","Requirement: The files of the configuration directory"],"A top `client.toml` is now a stray file, which the scenario \\"A stray file\\" covers."] | refuted | After the change a top client.toml has no code path of its own. The generic arm takes it, and stray_file tests that arm. The owner asked for no client.toml special case, so a client.toml test would test the removed guard. Task 1.2 now checks it once by hand. |  |  |  | The BREAKING world-config delta removes the only scenario about a top client.toml. The REMOVED reason says "A stray file" covers it, but that scenario's GIVEN is worlds.toml, so this is coverage by name only. After the archive, no scenario says what a top client.toml gives, although the goal asks to keep that behaviour. |
| R-3 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"`mu server` and `mu world` still stop with exit status 1, and stderr still names the file."] | fixed | 72d561d517c97a18dfb07fbcd17752ccaf7617c1 | 1 |  |  | The proposal says mu server still stops with exit 1 on a top client.toml. No scenario or test covers a server start with any stray top file, only reloads, and Not covered does not list it. |
