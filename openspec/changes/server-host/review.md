---
verdict: approve
phase: plan
reviewed_at: 2026-12-02T23:13:15+00:00
head: fa034859382062bfa87bcd2f749e77c89c909a47
round: 2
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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"takes the parts that vary: the journal, the server handlers, the secret store and the transport"] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.62 | The core of the goal, a builder that takes the journal, the server handlers and the secret store and whose open gives a Host, has no requirement. The one delta requirement only keeps names out of mu-cli, so the specs hold even if the host ignores the given journal or handlers. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal and the proposal ask for no change of behavior, and no delta requirement states it. The Enforcement table leans on the unchanged binary tests, but no requirement or scenario of the change names that constraint. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"no new edge between crates"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal asks for no new edge between crates, and no delta requirement states it. Only the Enforcement table names workspace_boundary.rs. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"The closures `ServerCheck` and `NewWorld` go away, or become plain methods of the builder"] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override |  | The goal asks that the closures ServerCheck and NewWorld go away or become builder methods, and the proposal removes NewWorld. No requirement states it. D1 and D2 do it, but nothing in the specs fails if a closure comes back. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace drops \\"The setup of a world\\" from the last column of the rule \\"`mu-cli` only composes\\"."] | accepted | ticket: none; reason: Existing carriers hold these: the unchanged binary tests of crates/mu-cli/tests for behavior, workspace_boundary.rs for crate edges, D1 for the closures as internal shape, and D6 with task 3.1 for the Contributing page. |  | operator override | severity? should-fix 0.69 | The proposal changes the Contributing page so that it names the new test as the enforcement of the rule. No requirement states it. D6 and task 3.1 do it. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["tasks.md","1. The recipe and the host in `mu-server`"],"It gets one world with no transport and autoconnect on, and the given journal then holds the event of its failed connect."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | pap-2: Task 1.3 and invariant I3 rest on an event that a world with no transport does not make. At head its connect returns TlsNotSupported before anything is recorded, so the journal and handler tests of I3 cannot pass as written.; ped-1: The I3 tests drive a world with no transport, whose connect is refused before any event is recorded, so the given journal and the handler see no event. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`handler(Arc<dyn Handler>)`, one call for each handler"] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | D2 takes one `handler` call per handler, but the only test passes one handler, so a builder that keeps only the last handler passes. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A configured world gets the same setup at the start, at a reload and at an add, because one `WorldRecipe` makes each."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | I1 claims the same recipe at an add through the API, but the planned test drives only a reload, so an add path that builds an offline setup passes. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: A fake id that is a configured world stops the start before any password is read. Enforced: `crates/mu-server/src/host.rs`."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | I2's order (clash before any password) now depends on mu-cli calling open before it loads fake passwords, and no test passes a clashing fake world whose secret is unset. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: `HostBuilder` takes the parts, and `open` gives a `Host`"],"`add_world(WorldSetup)` adds a finished setup and applies the autoconnect record to it."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The restart record moves into `Host::add_world` for fake worlds, and no test passes a `down` record for a fake world, the only value that differs from its default. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-cli/tests/source_rules.rs",176] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The reused `scan` always applies the sleep rule, and three files of mu-cli/src sleep, so the repository scan reports hits even after task 2.2. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A file that names a part of the recipe fails"],"the test reports a hit that names the file, the line and the name"] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The THEN asks for a hit that names file, line and name, and task 2.1 only says the `use` probe passes, on a one-line probe where line 1 is the default. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Scenario: A path to a part counts"],"the test reports a hit that names the file and the line"] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | The THEN asks for a hit that names the file and line of a full path, and task 2.1 names no assertion of the file or the line for the path probe. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: A source rule keeps the recipe out of `mu-cli`"],"A test of the rule probes each name in a `use`, in a path and in a comment."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  |  | D5 probes each of the eight names, but task 2.1 probes three. `Portal` is probed only where it must not hit, and `server_journal` not at all, so a misspelt entry passes. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: `serve` takes the host"],"`server_journal` stays public, because `mu-core` and `mu-server` tests read its limit."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.69 | D3 keeps server_journal public because mu-core and mu-server tests read its limit. The mu-core test does not call it, and the only other caller is a unit test inside mu-server. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"No change of behavior, and no new edge between crates."] | fixed | 8b9c875dbbc03f03b1c080e33ea59bb167a3bf91 | 1 |  | severity? should-fix 0.71 | The goal asks for no change of behavior, but the builder takes the restart record before open. mu-cli must then decode it, and warn on a bad value, before the store notices and even when the fake-id clash stops the start. Today it decodes after both. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The `EngineName` rule reuses the token scan of `crates/mu-cli/tests/source_rules.rs` and its `ALLOWED` table."] | duplicate | R-11 |  |  | severity? should-fix 0.74 | D5 reuses the token scan, which at head applies the sleep rule to every file. The mu-cli src holds three sleeps, so source_of_mu_cli_keeps_its_rules would also name client.rs and server_control.rs and still fail after task 2.2. D5 does not say whether the sleep rule holds in mu-cli. |
