---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-02T21:27:37+00:00
head: 897865b29ca9b5385f6dd7f7470e093f6456529d
round: 1
next_id: 18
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
| A builder in `mu-server` that owns the recipe for a world | goal | The binary does not assemble the engine |
| the builder takes the parts that vary: the journal, the server handlers, the secret store and the transport | goal | none |
| `mu-cli` reads the arguments and the files, fills the builder and runs it | goal | The binary does not assemble the engine |
| No change of behavior | goal | none |
| no new edge between crates | goal | none |
| The closures `ServerCheck` and `NewWorld` go away, or become plain methods of the builder | goal | none |
| A new builder in `mu-server`, `HostBuilder`, takes the parts that vary. These are the journal, the server handlers, the secret store and the check of `server.toml`. They are also the sink of the store notices, the shown configuration directory and the control of the API. The last ones are the autoconnect record of a restart and the ids of the fake worlds. Each part has a default except the configuration directory and its snapshot. | what-changes | none |
| `HostBuilder::open` opens the store and resolves the worlds. It gives a `Host`, which takes the setup of each fake world and then serves on a socket until a stop. | what-changes | none |
| **BREAKING** (internal): a new type in `mu-server`, `WorldRecipe`, owns the recipe for a configured world. It is the code of `configured_setup`, which leaves `mu-cli`. The store and the API take a `WorldRecipe` in place of the `NewWorld` closure. | what-changes | The binary does not assemble the engine |
| **BREAKING** (internal): the type `NewWorld` goes away. `ServerCheck` and `NoticeSink` stay as the types of two builder methods. The public function `serve` with seven arguments becomes private to `mu-server`. | what-changes | none |
| `mu-cli` reads the arguments, the environment and the files, fills the builder and runs it. It still builds each fake world, because `mu-server` cannot depend on `mu-fake-server`. | what-changes | The binary does not assemble the engine |
| A new rule in `crates/mu-cli/tests/source_rules.rs`: the source of `mu-cli` names no part of the recipe for a world and no part of the engine that the host builds. | what-changes | The binary does not assemble the engine |
| The Contributing page for the workspace drops "The setup of a world" from the last column of the rule "`mu-cli` only composes". The page names the new test as an enforcement of the rule. | what-changes | none |
| No change of behavior. Each scenario of the current specs holds as it is. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The core of the goal, a builder that takes the journal, the server handlers and the secret store and whose open gives a Host, has no requirement. The one delta requirement only keeps names out of mu-cli, so the specs hold even if the host ignores the given journal or handlers. | .openspec.yaml > goal — "takes the parts that vary: the journal, the server handlers, the secret store and the transport" | Add a requirement, for example in server-process, that the server host records in the journal its caller gives, runs each handler its caller gives, and reads secrets from the store its caller gives, with scenarios a mu-server test decides. Map D2 and D3 to it in the Requirement map. |  | severity? should-fix 0.62 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The goal and the proposal ask for no change of behavior, and no delta requirement states it. The Enforcement table leans on the unchanged binary tests, but no requirement or scenario of the change names that constraint. | .openspec.yaml > goal — "No change of behavior" | Add a requirement that the server start, reload, restart and stop give the same results through the host, decided by the unchanged tests of crates/mu-cli/tests. Or the controller accepts that the current specs carry it. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The goal asks for no new edge between crates, and no delta requirement states it. Only the Enforcement table names workspace_boundary.rs. | .openspec.yaml > goal — "no new edge between crates" | Add a developer-workflow requirement that the crate edges stay inside the allowlist of workspace_boundary.rs, or the controller accepts the existing boundary test as its carrier. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The goal asks that the closures ServerCheck and NewWorld go away or become builder methods, and the proposal removes NewWorld. No requirement states it. D1 and D2 do it, but nothing in the specs fails if a closure comes back. | .openspec.yaml > goal — "The closures `ServerCheck` and `NewWorld` go away, or become plain methods of the builder" | Add a requirement that the store and the API of mu-server take the recipe of a world as a type and not as a closure from the caller, or the controller accepts D1 as an internal shape that no spec carries. |  |  | unmet-requirement |
| R-5 | plan-approach | blocker | in-change | The proposal changes the Contributing page so that it names the new test as the enforcement of the rule. No requirement states it. D6 and task 3.1 do it. | proposal.md > What Changes — "The Contributing page for the workspace drops "The setup of a world" from the last column of the rule "`mu-cli` only com" | Add a scenario to 'The binary does not assemble the engine' that the Contributing page names the source rule test as its enforcement, or the controller accepts D6 alone. |  | severity? should-fix 0.69 | unmet-requirement |
| R-6 | plan-approach,plan-edges | should-fix | in-change | pap-2: Task 1.3 and invariant I3 rest on an event that a world with no transport does not make. At head its connect returns TlsNotSupported before anything is recorded, so the journal and handler tests of I3 cannot pass as written.; ped-1: The I3 tests drive a world with no transport, whose connect is refused before any event is recorded, so the given journal and the handler see no event. | tasks.md > 1. The recipe and the host in `mu-server` — "It gets one world with no transport and autoconnect on, and the given journal then holds the event of its failed connect" | pap-2: In task 1.3, give the test world a transport that records an event, such as a TCP world on a listener of the test, and assert that the given journal holds its Connected event and that the given handler sees it.; ped-1: In crates/mu-server/tests/host.rs, give the world `WorldRecipe::new` and a TCP port that the test binds with tokio::net::TcpListener on 127.0.0.1, so the session records `Connected` (or a closed port, so it records `Disconnected`). Assert that the given journal's `last()` is past Seq(0) and that the counting handler saw that seq. Keep the break `serve uses its own journal`. Verify with `cargo nextest run -p mu-server --test host --locked`. |  |  | next-change |
| R-7 | plan-edges | should-fix | in-change | D2 takes one `handler` call per handler, but the only test passes one handler, so a builder that keeps only the last handler passes. | design.md > D2: `HostBuilder` takes the parts, and `open` gives a `Host` — "`handler(Arc<dyn Handler>)`, one call for each handler" | Add `the_host_runs_each_given_handler` to crates/mu-server/tests/host.rs: two `handler` calls with two counting handlers, and assert that each one counts the recorded event. Add the break `handler` replaces the list instead of pushing. Verify with `cargo nextest run -p mu-server --test host --locked`. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | I1 claims the same recipe at an add through the API, but the planned test drives only a reload, so an add path that builds an offline setup passes. | design.md > Invariants — "I1: A configured world gets the same setup at the start, at a reload and at an add, because one `WorldRecipe` makes each" | Add `the_recipe_of_the_start_is_the_recipe_of_an_add` to crates/mu-server/tests/host.rs: add a world through the AddWorld call of the API with the port of a test TcpListener, connect it, and assert that the listener accepts. Add the break `Store::add_world` uses `WorldRecipe::offline()`. Verify with `cargo nextest run -p mu-server --test host --locked`. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | I2's order (clash before any password) now depends on mu-cli calling open before it loads fake passwords, and no test passes a clashing fake world whose secret is unset. | design.md > Invariants — "I2: A fake id that is a configured world stops the start before any password is read. Enforced: `crates/mu-server/src/ho" | No test of crates/mu-cli/tests holds the clash text today. Add a test to crates/mu-cli/tests/server.rs: a configured `alpha/aria` and `--fake-world alpha/aria=env:<a variable the test removes>`. Assert exit 1, that stderr holds `alpha/aria: the id is both a fake world and a configured world`, and that stderr does not name the variable. Name mu-cli's load_worlds as the enforcement point of the order in I2. Verify with `cargo nextest run -p mu-cli --test server --locked`. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | The restart record moves into `Host::add_world` for fake worlds, and no test passes a `down` record for a fake world, the only value that differs from its default. | design.md > D2: `HostBuilder` takes the parts, and `open` gives a `Host` — "`add_world(WorldSetup)` adds a finished setup and applies the autoconnect record to it." | Add a test to crates/mu-cli/tests/server_control.rs: start with the fake world `alpha/aria` and `MU_RESTART_WORLDS=alpha/aria=down`, and assert that the world stays WORLD_STATE_DISCONNECTED. The only record test today, world_reload.rs:134, uses a configured world. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | The reused `scan` always applies the sleep rule, and three files of mu-cli/src sleep, so the repository scan reports hits even after task 2.2. | crates/mu-cli/tests/source_rules.rs:176 — "if SLEEPS.contains(&name.as_str()) {" | In task 2.1, state that the mu-cli scan runs only `EngineName`: pass the set of rules to `scan`, not a bool. Add a probe `engine_rule_ignores_a_sleep` that scans `fn f() { tokio::time::sleep(d).await; }` as a mu-cli file and asserts no hit. mu-cli sleeps at server_control.rs:108 and client.rs:283 and 303. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | unmet-requirement |
| R-12 | plan-edges | should-fix | in-change | The THEN asks for a hit that names file, line and name, and task 2.1 only says the `use` probe passes, on a one-line probe where line 1 is the default. | specs/developer-workflow/spec.md > Scenario: A file that names a part of the recipe fails — "the test reports a hit that names the file, the line and the name" | In `engine_name_is_found_in_a_use`, probe `\\nuse mu_core::TelnetFramer;` so that the name is on line 2. Assert `[Hit { file: "src/probe.rs", line: 2, rule: Rule::EngineName, text: "TelnetFramer" }]`, as `telnet_code_is_found_in_a_macro_body` does. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | false-test |
| R-13 | plan-edges | should-fix | in-change | The THEN asks for a hit that names the file and line of a full path, and task 2.1 names no assertion of the file or the line for the path probe. | specs/developer-workflow/spec.md > Scenario: A path to a part counts — "the test reports a hit that names the file and the line" | Probe `fn f() {\\n    let _ = mu_core::MemoryJournal::new(4);\\n}` and assert `[Hit { file: "src/probe.rs", line: 2, rule: Rule::EngineName, text: "MemoryJournal" }]`. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | false-test |
| R-14 | plan-edges | should-fix | in-change | D5 probes each of the eight names, but task 2.1 probes three. `Portal` is probed only where it must not hit, and `server_journal` not at all, so a misspelt entry passes. | design.md > D5: A source rule keeps the recipe out of `mu-cli` — "A test of the rule probes each name in a `use`, in a path and in a comment." | Add `each_engine_name_is_found` to crates/mu-cli/tests/source_rules.rs. It loops over the list of names, as `option_code_is_found_after_each_verb` does. For each name it asserts one EngineName hit in `use mu_core::{name};` and one in `fn f() { mu_server::{name}(); }`, and no hit in `// {name}`. Also assert that the list has the eight names of D5. Verify with `cargo nextest run -p mu-cli --test source_rules --locked`. |  |  | false-test |
| R-15 | plan-approach | suggestion | in-change | D3 keeps server_journal public because mu-core and mu-server tests read its limit. The mu-core test does not call it, and the only other caller is a unit test inside mu-server. | design.md > D3: `serve` takes the host — "`server_journal` stays public, because `mu-core` and `mu-server` tests read its limit." | Make server_journal pub(crate) in D3, or state the true reason it stays public. |  | severity? should-fix 0.69 |  |
| R-16 | plan-approach | suggestion | in-change | The goal asks for no change of behavior, but the builder takes the restart record before open. mu-cli must then decode it, and warn on a bad value, before the store notices and even when the fake-id clash stops the start. Today it decodes after both. | .openspec.yaml > goal — "No change of behavior, and no new edge between crates." | Record in D4 that the warning of a bad restart record moves before the open, or let the Host take the record after open. |  | severity? should-fix 0.71 |  |
| R-17 | plan-approach | suggestion | in-change | D5 reuses the token scan, which at head applies the sleep rule to every file. The mu-cli src holds three sleeps, so source_of_mu_cli_keeps_its_rules would also name client.rs and server_control.rs and still fail after task 2.2. D5 does not say whether the sleep rule holds in mu-cli. | design.md > Reuse — "The `EngineName` rule reuses the token scan of `crates/mu-cli/tests/source_rules.rs` and its `ALLOWED` table." | State in D5 that the mu-cli scan checks only the EngineName rule, and make scan take the set of rules to apply. |  | severity? should-fix 0.74 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 897865b29ca9b5385f6dd7f7470e093f6456529d | bfd87624bd04f6a4a4221fc90c1889e02fd2752ef8a537990485540f67c599dd | 9189c4a5e2e9 | changes-requested | 17 | 0 | 0 | 0 |  |

## Judge

judge: 34 questions, 0.001 USD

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

- plan-approach: D1, D4 and D5 do produce the requirement 'The binary does not assemble the engine'. Every forbidden name at head is in configured_setup and its imports in crates/mu-cli/src/server.rs, and D4 leaves mu-cli with none of them.
- plan-approach: pap-6 to pap-9 follow the rule that every part of the ask with no delta requirement is an unaddressed blocker. These parts are constraints or internal shapes that the current specs, workspace_boundary.rs, D1 and D6 carry, and the specs instruction keeps internal type names out of specs. The controller may decide that the current carriers are enough.
- plan-approach: The builder takes no transport. clarify.md Q1 and proposal.md record the reason, so this agent raises no deviation for it.
- plan-edges: I1: A configured world gets the same setup at the start, at a reload and at an add \| enforced at crates/mu-server/src/host.rs (one Arc<WorldRecipe> to Store and PortalApi) \| boundary test the_recipe_of_the_start_is_the_recipe_of_a_reload (reload only; add untested, ped-3)
- plan-edges: I2: A fake id that is a configured world stops the start before any password is read \| enforced at HostBuilder::open for the clash, and at the order of mu-cli load_worlds for the password \| boundary test a_fake_id_that_is_configured_stops_the_open (text only; order untested, ped-4)
- plan-edges: I3: The Portal records in the given journal and runs each given handler \| enforced at crates/mu-server/src/serve.rs \| boundary test the_host_records_in_the_given_journal and the_host_runs_the_given_handler (input records no event, ped-1; one handler only, ped-2)
- plan-edges: I4: No Rust file of mu-cli/src names a recipe or engine part, and a comment or string does not count \| enforced at crates/mu-cli/tests/source_rules.rs EngineName \| boundary test three probes plus source_of_mu_cli_keeps_its_rules (sleep rule collision ped-6; weak probes ped-7, ped-8, ped-9)
- plan-edges: I5: The builder's default journal is server_journal (MEMORY_LIMIT 100,000, live channel DEFAULT_CAPACITY 1024) \| enforced at HostBuilder default \| boundary test none through the builder; service.rs the_limit_of_the_server_journal reads server_journal() directly, so a wrong default (e.g. MemoryJournal::new(64)) passes. Below the finding limit, so it is not a finding.
- plan-edges: I6: HostError texts equal today's texts \| enforced at HostError Display \| boundary test a_fake_id_that_is_configured_stops_the_open for FakeIsConfigured; Config(ConfigError) relies on mu-cli tests on the binary.
- plan-edges: I7: The restart record applies to configured and fake worlds \| enforced at HostBuilder::open and Host::add_world \| boundary test world_reload.rs a_restart_record_gives_no_change for configured only (ped-5).
- plan-edges: Order note: in D4 mu-cli passes the decoded restart record to the builder before open, so the warning for a bad MU_RESTART_WORLDS now comes before the store notices and the clash error. Today it comes after them (server.rs:261). bad_restart_record_warns checks only that the line exists.
- plan-edges: Scope note: rust_files reads src and tests, and crates/mu-cli/tests/telemetry_engine.rs:10 names Portal and MemoryJournal. D5 and task 2.1 limit the rule to src, so a reuse of rust_files("mu-cli") fails the repository scan. No probe proves that tests/ is out of scope. Not raised: the plan states src.
- plan-edges: Not covered lists the glob import `use mu_core::*`, so no finding for it.
- plan-edges: The enforcement point is a Rust test, not a script. Per the rules the tests were not run; the sleep collision is read from scan_tokens at source_rules.rs:176.
- plan-fit: WorldRecipe::setup is a move of configured_setup (crates/mu-cli/src/server.rs:195), so no second copy remains after the change.
- plan-fit: The forbidden names of EngineName occur in mu-cli/src only in configured_setup and its imports, which D4 removes, so the new rule starts green.
- plan-fit: WorldRecipe::offline wraps the existing WorldSetup::without_transport and replaces the test closure in crates/mu-server/tests/store.rs:1124; no duplicate.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"takes the parts that vary: the journal, the server handlers, the secret store and the transport"] |  |  |  |  | severity? should-fix 0.62 | The core of the goal, a builder that takes the journal, the server handlers and the secret store and whose open gives a Host, has no requirement. The one delta requirement only keeps names out of mu-cli, so the specs hold even if the host ignores the given journal or handlers. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior"] |  |  |  |  |  | The goal and the proposal ask for no change of behavior, and no delta requirement states it. The Enforcement table leans on the unchanged binary tests, but no requirement or scenario of the change names that constraint. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"no new edge between crates"] |  |  |  |  |  | The goal asks for no new edge between crates, and no delta requirement states it. Only the Enforcement table names workspace_boundary.rs. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The closures `ServerCheck` and `NewWorld` go away, or become plain methods of the builder"] |  |  |  |  |  | The goal asks that the closures ServerCheck and NewWorld go away or become builder methods, and the proposal removes NewWorld. No requirement states it. D1 and D2 do it, but nothing in the specs fails if a closure comes back. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace drops \\"The setup of a world\\" from the last column of the rule \\"`mu-cli` only composes\\"."] |  |  |  |  | severity? should-fix 0.69 | The proposal changes the Contributing page so that it names the new test as the enforcement of the rule. No requirement states it. D6 and task 3.1 do it. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["tasks.md","1. The recipe and the host in `mu-server`"],"It gets one world with no transport and autoconnect on, and the given journal then holds the event of its failed connect."] |  |  |  |  |  | pap-2: Task 1.3 and invariant I3 rest on an event that a world with no transport does not make. At head its connect returns TlsNotSupported before anything is recorded, so the journal and handler tests of I3 cannot pass as written.; ped-1: The I3 tests drive a world with no transport, whose connect is refused before any event is recorded, so the given journal and the handler see no event. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`handler(Arc<dyn Handler>)`, one call for each handler"] |  |  |  |  |  | D2 takes one `handler` call per handler, but the only test passes one handler, so a builder that keeps only the last handler passes. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A configured world gets the same setup at the start, at a reload and at an add, because one `WorldRecipe` makes each."] |  |  |  |  |  | I1 claims the same recipe at an add through the API, but the planned test drives only a reload, so an add path that builds an offline setup passes. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A fake id that is a configured world stops the start before any password is read. Enforced: `crates/mu-server/src/host.rs`."] |  |  |  |  |  | I2's order (clash before any password) now depends on mu-cli calling open before it loads fake passwords, and no test passes a clashing fake world whose secret is unset. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`add_world(WorldSetup)` adds a finished setup and applies the autoconnect record to it."] |  |  |  |  |  | The restart record moves into `Host::add_world` for fake worlds, and no test passes a `down` record for a fake world, the only value that differs from its default. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-cli/tests/source_rules.rs",176] |  |  |  |  |  | The reused `scan` always applies the sleep rule, and three files of mu-cli/src sleep, so the repository scan reports hits even after task 2.2. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A file that names a part of the recipe fails"],"the test reports a hit that names the file, the line and the name"] |  |  |  |  |  | The THEN asks for a hit that names file, line and name, and task 2.1 only says the `use` probe passes, on a one-line probe where line 1 is the default. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A path to a part counts"],"the test reports a hit that names the file and the line"] |  |  |  |  |  | The THEN asks for a hit that names the file and line of a full path, and task 2.1 names no assertion of the file or the line for the path probe. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: A source rule keeps the recipe out of `mu-cli`"],"A test of the rule probes each name in a `use`, in a path and in a comment."] |  |  |  |  |  | D5 probes each of the eight names, but task 2.1 probes three. `Portal` is probed only where it must not hit, and `server_journal` not at all, so a misspelt entry passes. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: `serve` takes the host"],"`server_journal` stays public, because `mu-core` and `mu-server` tests read its limit."] |  |  |  |  | severity? should-fix 0.69 | D3 keeps server_journal public because mu-core and mu-server tests read its limit. The mu-core test does not call it, and the only other caller is a unit test inside mu-server. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"No change of behavior, and no new edge between crates."] |  |  |  |  | severity? should-fix 0.71 | The goal asks for no change of behavior, but the builder takes the restart record before open. mu-cli must then decode it, and warn on a bad value, before the store notices and even when the fake-id clash stops the start. Today it decodes after both. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The `EngineName` rule reuses the token scan of `crates/mu-cli/tests/source_rules.rs` and its `ALLOWED` table."] |  |  |  |  | severity? should-fix 0.74 | D5 reuses the token scan, which at head applies the sleep rule to every file. The mu-cli src holds three sleeps, so source_of_mu_cli_keeps_its_rules would also name client.rs and server_control.rs and still fail after task 2.2. D5 does not say whether the sleep rule holds in mu-cli. |
