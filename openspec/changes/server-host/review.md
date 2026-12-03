---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-03T00:08:56+00:00
head: ef8ee04189ece862a1d47ffc07c0abe97ab3eef6
round: 3
next_id: 20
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
| R-18 | verify | blocker | in-change | ver-1.1: Task 4.2 is not done at head. Its step is the suite review of the branch and the full workspace check, which is neither this review nor the archive, so it stays an open task until the author runs it after this review passes.; ver-2.1: Task 4.2 is not done. Its only step is not this review or the archive, so it is an open task. | tasks.md > 4. Reviews and checks — "- [ ] 4.2 Run /sb:suite-review on the branch, and fix or triage each blocker and major finding." | ver-1.1: After this review passes, run /sb:suite-review on the branch, fix or triage each blocker and major finding, run `mise run check`, and tick 4.2 when it exits 0.; ver-2.1: Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run `mise run check`, and tick task 4.2. |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | D2 gives the second argument of Host::add_world the type Option<String>, but the code takes the mu_core Secret type there, and design.md records no deviation. | design.md > D2: `HostBuilder` takes the parts, and `open` gives a `Host` — "`add_world(ResolvedWorld, Option<String>, Arc<dyn Transport>)` adds a fake world." | Change the signature in D2 so that its second argument is the Option of the mu_core Secret type, as the code has it. |  |  | drift |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | accepted | Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  |
| R-3 | blocker | accepted | Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  |
| R-4 | blocker | accepted | Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  |
| R-5 | blocker | accepted | Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 897865b29ca9b5385f6dd7f7470e093f6456529d | bfd87624bd04f6a4a4221fc90c1889e02fd2752ef8a537990485540f67c599dd | 9189c4a5e2e9 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | fa034859382062bfa87bcd2f749e77c89c909a47 | f918b0c0b32d66818a1f47150319348ab1b8d569f4ead30e4d0fa407a633b77e | f6f0231e8292 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | ef8ee04189ece862a1d47ffc07c0abe97ab3eef6 | 17d9a17fd3d8fd8a5144cd22360cdc549899e7396573440fa444fbd6e4244245 | f6f0231e8292 | changes-requested | 2 | 0 | 0 | 12 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The binary does not assemble the engine | MET | crates/mu-cli/src/server.rs:197 — "let mut builder = HostBuilder::new(dir, snapshot)"; crates/mu-server/src/host.rs:64 — "let transport = TcpTransport::new(world.host.clone(), world.port);"; crates/mu-cli/tests/source_rules.rs:362 — ".flat_map(\|(name, text)\| scan(&format!("crates/mu-cli/{name}"), text, Rules::MU_CLI))"; crates/mu-cli/tests/source_rules.rs:223 — "} else if rules.engine && ENGINE_NAMES.contains(&name.as_str()) {"; crates/mu-cli/tests/source_rules.rs:584 — "[engine_hit(2, "TelnetFramer")]"; crates/mu-cli/tests/source_rules.rs:592 — "[engine_hit(2, "MemoryJournal")]"; crates/mu-cli/tests/source_rules.rs:599 — "probe_mu_cli("// the Portal\\nfn f() { let _ = \\"Portal\\"; }")," |  | 3 |
| The server host uses the parts that its caller gives | MET | crates/mu-server/src/host.rs:313 — "let journal = self.journal.unwrap_or_else(\|\| Arc::new(server_journal()));"; crates/mu-server/src/serve.rs:158 — "let portal = Portal::start(journal, worlds, handlers);"; crates/mu-server/src/host.rs:133 — "self.handlers.push(handler);"; crates/mu-server/src/host.rs:208 — "recipe: Arc::new(WorldRecipe::new(Arc::clone(&secrets))),"; crates/mu-server/src/store.rs:842 — "let connected = portal.add(recipe.setup(world)).await;"; crates/mu-server/src/service.rs:790 — ".add_world(self.portal.clone(), recipe, request)"; crates/mu-server/tests/host.rs:179 — "connects_in(&journal).len() == 1"; crates/mu-server/tests/host.rs:204 — "assert_eq!((first.seen(), second.seen()), (connects.clone(), connects));"; crates/mu-server/tests/host.rs:225 — "assert_ne!(count, 0, "the server closed before the login");"; crates/mu-server/tests/host.rs:271 — "let _game = accepted(&listener).await;" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The source of the repository passes | crates/mu-cli/tests/source_rules.rs: source_of_mu_cli_keeps_its_rules | covered | pass | 3 |
| A file that names a part of the recipe fails | crates/mu-cli/tests/source_rules.rs: engine_name_is_found_in_a_use | covered | pass | 3 |
| A comment or a string does not count | crates/mu-cli/tests/source_rules.rs: engine_name_in_a_comment_or_string_passes | covered | pass | 3 |
| A path to a part counts | crates/mu-cli/tests/source_rules.rs: engine_name_is_found_in_a_path | covered | pass | 3 |
| The given journal holds the events | crates/mu-server/tests/host.rs: the_host_records_in_the_given_journal | covered | pass | 3 |
| Each given handler runs | crates/mu-server/tests/host.rs: the_host_runs_each_given_handler | covered | pass | 3 |
| The given secret store gives the password | crates/mu-server/tests/host.rs: the_host_reads_the_given_secret_store | covered | pass | 3 |
| A reload and an add use the recipe of the start | crates/mu-server/tests/host.rs: the_recipe_of_the_start_is_the_recipe_of_a_reload, the_recipe_of_the_start_is_the_recipe_of_an_add | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate server-host --strict`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo clippy -p mu-server --all-targets --locked -- -D warnings`
- exit 0: `cargo nextest run -p mu-server --test host --locked`
- exit 0: `cargo nextest run -p mu-cli --test server --test server_control --locked`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked`
- exit 0: `cargo nextest run -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=source_of_mu_cli_keeps_its_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=engine_name_is_found_in_a_use)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=engine_name_in_a_comment_or_string_passes)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=engine_name_is_found_in_a_path)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=the_host_records_in_the_given_journal)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=the_host_runs_each_given_handler)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=the_host_reads_the_given_secret_store)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=the_recipe_of_the_start_is_the_recipe_of_a_reload)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=the_recipe_of_the_start_is_the_recipe_of_an_add)'`

## Dropped

None.

## Lens notes

- verify: Task 4.1 is this review, so it is open by the rule and gets no open-task finding.
- verify: D4, D5 and D6 match the code at head: load_worlds fills HostBuilder and calls open before it loads a fake password (crates/mu-cli/src/server.rs:197-219), scan takes a Rules set and the mu-cli scan applies only the engine rule, and the Seams row of workspace.md names the source rule test.
- verify: A search of crates/mu-cli/src at head for the eight names of D5 as whole words finds none, which agrees with the passed run of source_of_mu_cli_keeps_its_rules.
- verify: each_engine_name_is_found probes each of the eight names in a use, in a path and in a comment, and the_engine_names_are_the_parts_of_the_host pins the list to the eight names of D5.
- verify: The requirement says the handlers run in the order of the calls. No scenario and no test checks the order. The code keeps it: HostBuilder::handler pushes onto a Vec, and serve passes that Vec to Portal::start unchanged.
- verify: The reload and add tests rely on alpha/aria not autoconnecting: its character file is empty, the default autoconnect is false, and a built-in type cannot set autoconnect, so the one accepted connect is the new world bryn.
- verify: Invariants I1, I2, I3 and I5 hold at their Enforced paths, and each named Test exists: host.rs tests, a_fake_id_that_is_configured_reads_no_secret in crates/mu-cli/tests/server.rs, and a_restart_record_keeps_a_fake_world_down in crates/mu-cli/tests/server_control.rs.
- verify: The open-task finding ver-1 is change-wide, so batch 1 may raise it too.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"takes the parts that vary: the journal, the server handlers, the secret store and the transport"] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.62 | The core of the goal, a builder that takes the journal, the server handlers and the secret store and whose open gives a Host, has no requirement. The one delta requirement only keeps names out of mu-cli, so the specs hold even if the host ignores the given journal or handlers. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal and the proposal ask for no change of behavior, and no delta requirement states it. The Enforcement table leans on the unchanged binary tests, but no requirement or scenario of the change names that constraint. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"no new edge between crates"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal asks for no new edge between crates, and no delta requirement states it. Only the Enforcement table names workspace_boundary.rs. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The closures `ServerCheck` and `NewWorld` go away, or become plain methods of the builder"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal asks that the closures ServerCheck and NewWorld go away or become builder methods, and the proposal removes NewWorld. No requirement states it. D1 and D2 do it, but nothing in the specs fails if a closure comes back. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace drops \\"The setup of a world\\" from the last column of the rule \\"`mu-cli` only composes\\"."] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override | severity? should-fix 0.69 | The proposal changes the Contributing page so that it names the new test as the enforcement of the rule. No requirement states it. D6 and task 3.1 do it. |
| R-6 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["tasks.md","1. The recipe and the host in `mu-server`"],"It gets one world with no transport and autoconnect on, and the given journal then holds the event of its failed connect."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | pap-2: Task 1.3 and invariant I3 rest on an event that a world with no transport does not make. At head its connect returns TlsNotSupported before anything is recorded, so the journal and handler tests of I3 cannot pass as written.; ped-1: The I3 tests drive a world with no transport, whose connect is refused before any event is recorded, so the given journal and the handler see no event. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`handler(Arc<dyn Handler>)`, one call for each handler"] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | D2 takes one `handler` call per handler, but the only test passes one handler, so a builder that keeps only the last handler passes. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A configured world gets the same setup at the start, at a reload and at an add, because one `WorldRecipe` makes each."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | I1 claims the same recipe at an add through the API, but the planned test drives only a reload, so an add path that builds an offline setup passes. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A fake id that is a configured world stops the start before any password is read. Enforced: `crates/mu-server/src/host.rs`."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | I2's order (clash before any password) now depends on mu-cli calling open before it loads fake passwords, and no test passes a clashing fake world whose secret is unset. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`add_world(WorldSetup)` adds a finished setup and applies the autoconnect record to it."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The restart record moves into `Host::add_world` for fake worlds, and no test passes a `down` record for a fake world, the only value that differs from its default. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["path","crates/mu-cli/tests/source_rules.rs",176] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The reused `scan` always applies the sleep rule, and three files of mu-cli/src sleep, so the repository scan reports hits even after task 2.2. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A file that names a part of the recipe fails"],"the test reports a hit that names the file, the line and the name"] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The THEN asks for a hit that names file, line and name, and task 2.1 only says the `use` probe passes, on a one-line probe where line 1 is the default. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A path to a part counts"],"the test reports a hit that names the file and the line"] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The THEN asks for a hit that names the file and line of a full path, and task 2.1 names no assertion of the file or the line for the path probe. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: A source rule keeps the recipe out of `mu-cli`"],"A test of the rule probes each name in a `use`, in a path and in a comment."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | D5 probes each of the eight names, but task 2.1 probes three. `Portal` is probed only where it must not hit, and `server_journal` not at all, so a misspelt entry passes. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: `serve` takes the host"],"`server_journal` stays public, because `mu-core` and `mu-server` tests read its limit."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.69 | D3 keeps server_journal public because mu-core and mu-server tests read its limit. The mu-core test does not call it, and the only other caller is a unit test inside mu-server. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"No change of behavior, and no new edge between crates."] | resolved | resolved in round 3 from fixed 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.71 | The goal asks for no change of behavior, but the builder takes the restart record before open. mu-cli must then decode it, and warn on a bad value, before the store notices and even when the fake-id clash stops the start. Today it decodes after both. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The `EngineName` rule reuses the token scan of `crates/mu-cli/tests/source_rules.rs` and its `ALLOWED` table."] | duplicate | R-11 |  |  | severity? should-fix 0.74 | D5 reuses the token scan, which at head applies the sleep rule to every file. The mu-cli src holds three sleeps, so source_of_mu_cli_keeps_its_rules would also name client.rs and server_control.rs and still fail after task 2.2. D5 does not say whether the sleep rule holds in mu-cli. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Reviews and checks"],"- [ ] 4.2 Run /sb:suite-review on the branch, and fix or triage each blocker and major finding."] | fixed | 96a6381bcf7570607533ff82e4a22ea597c562ac | 3 |  |  | ver-1.1: Task 4.2 is not done at head. Its step is the suite review of the branch and the full workspace check, which is neither this review nor the archive, so it stays an open task until the author runs it after this review passes.; ver-2.1: Task 4.2 is not done. Its only step is not this review or the archive, so it is an open task. |
| R-19 | 3 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`add_world(ResolvedWorld, Option<String>, Arc<dyn Transport>)` adds a fake world."] | fixed | 93b0340d0f8e876dadf656fb155983b5ea728f38 | 3 |  |  | D2 gives the second argument of Host::add_world the type Option<String>, but the code takes the mu_core Secret type there, and design.md records no deviation. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/server.rs | 13301896a6742fef1363bf49994eb4e95744fe6e |
| crates/mu-cli/tests/server.rs | 4557ab556316ad0842785d6d61113a20cda1129f |
| crates/mu-cli/tests/server_control.rs | 5ddf4b6b595099f04285a6df115312f2be08ef11 |
| crates/mu-cli/tests/source_rules.rs | 2eaf126c1ae28e9533a1cd5ed8a0552198e1c6d6 |
| crates/mu-server/src/host.rs | 27a0ea7149666b493e0e0a21ceeecbd55e389e5e |
| crates/mu-server/src/lib.rs | 9092edd192a3e8b9944140c00a50cf97b93b38f3 |
| crates/mu-server/src/serve.rs | f1ccecebcb87802eb4dc27db8df40a551b9a79a6 |
| crates/mu-server/src/service.rs | f02aec2ec7076a09b54d641edeb1d84fc8df1eda |
| crates/mu-server/src/store.rs | 22b8ea036aeb74b552b5f4915d6ee91122341dec |
| crates/mu-server/src/store/worlds.rs | bdffe5171f90949586e9bde1ce0279db35f6217e |
| crates/mu-server/tests/host.rs | 8365c3a2bd90a6d41a65a3170dbd555a0466ff26 |
| crates/mu-server/tests/store.rs | dff3e00addcb745ed77133923a5c9780feacd0e8 |
| docs/src/content/docs/contributing/workspace.md | 32a7af16dd497d991e96b778df34f80f4fe969bc |
| openspec/changes/server-host/.openspec.yaml | 6f4e1d7c82ab8adeae407d13d185fad32675af58 |
| openspec/changes/server-host/clarify.md | 85335846c10dc69de38eaafc690e628b904e7993 |
| openspec/changes/server-host/design.md | 10d437c2b579bcce8d943ac855f891c79848dffa |
| openspec/changes/server-host/proposal.md | 4cb0787bca895682175d201f99dbf3dfa20b3057 |
| openspec/changes/server-host/specs/developer-workflow/spec.md | 2d461aff610eddfad5ed0414114277853f1c2a00 |
| openspec/changes/server-host/specs/server-process/spec.md | 5e737440fc2d601ed6f8c7e927cb0416bd58ad30 |
| openspec/changes/server-host/tasks.md | sha256:baefa3d0db9af7b65072b94936257aa522d1ee0b448920bff35efb55be28ea36 |
| openspec/review.json | absent |

## Plan review (2026-12-02)

Verdict approve at head fa034859382062bfa87bcd2f749e77c89c909a47.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
