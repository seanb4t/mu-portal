# Design

## Context

See proposal.md, Why. The start of `mu server` has four steps today, and three of them are in `mu-cli`.

1. `load` in `crates/mu-cli/src/server.rs` takes the snapshot of the configuration directory, checks `server.toml` and starts the telemetry. The check of a restart (`--check`) stops after this step and the next one.
2. `load_worlds` opens the `Store` with two closures. It refuses a fake world whose id is a configured world. It applies the restart record and calls `configured_setup` for each world. It then loads the password of each fake world and builds its setup with `FakeTransport`.
3. `serve_worlds` builds the `Control` and calls `mu_server::serve` with seven arguments.
4. `serve` in `crates/mu-server/src/serve.rs` takes the lock, binds the socket, builds the memory journal and the `Portal` with no handler, and runs the API.

`mu-server` cannot depend on `mu-fake-server` (`crates/mu-cli/tests/workspace_boundary.rs`), so the fake worlds stay in `mu-cli`. The telemetry code is in `mu-cli`, so the check of `server.toml` stays a closure (clarify.md, Q2).

## Goals / Non-Goals

**Goals:**

- One owner of the recipe for a configured world: `mu-server`.
- One place that builds the engine: the journal, the handlers and the `Portal`.
- The same behavior at the start, at a reload, at an add and a remove of a world, at a restart and at a stop.

**Non-Goals:**

- A transport method on the builder (clarify.md, Q1).
- A builder that a desktop host uses. Only `mu-cli` fills it in this change.

## Decisions

### D1: `WorldRecipe` owns the setup of a configured world

A new type `WorldRecipe` in `crates/mu-server/src/host.rs` holds the secret store. Its method `setup(&self, world: ResolvedWorld) -> WorldSetup` is the body of `configured_setup`, unchanged. A TLS world gets no transport. Another world gets `TcpTransport` and the `TelnetFramer` with the charset and window size of the world. It also gets the `Quiet` login moment and, with a login, `SecretSource::Store`.

A second constructor, `WorldRecipe::offline()`, gives each world `WorldSetup::without_transport`. The tests of `mu-server` use it, because they build an engine with no game.

`Store::apply`, `Store::add_world`, `Store::remove_world` and `PortalApi` take `Arc<WorldRecipe>` in place of `Arc<NewWorld>`. The type `NewWorld` goes away.

Alternative: keep `NewWorld` as a closure that the builder makes. Rejected: the ask removes it, and a closure hides which recipe the store runs.

### D2: `HostBuilder` takes the parts, and `open` gives a `Host`

`HostBuilder::new(dir: Option<&Path>, snapshot: DirSnapshot)` starts the builder. Each other part is a method that returns the builder:

| Method | Default |
|---|---|
| `journal(Arc<dyn Journal>)` | the server journal of 100,000 events, from `server_journal` |
| `handler(Arc<dyn Handler>)`, one call for each handler | no handler |
| `secrets(Arc<dyn SecretStore + Send + Sync>)` | `EnvSecretStore` |
| `server_check(ServerCheck)` | accept each `server.toml` |
| `notices(NoticeSink)` | a `tracing` warning for each notice |
| `shown_dir(String)` | none: `ListWorlds` reports no directory |
| `fake_ids(impl IntoIterator<Item = WorldId>)` | none |

`open(self) -> Result<Host, HostError>` runs, in this order, the steps of `load_worlds` that are not about fake worlds. It opens the store, gives each notice to the sink and refuses a fake id that is a configured world. It reserves the fake ids and keeps each configured world, still with no setup. `HostError` has the variants `Config(ConfigError)` and `FakeIsConfigured(WorldId)`, whose texts are the texts of today. These are the `ConfigError` itself, and `<id>: the id is both a fake world and a configured world`. Two more variants, `UndeclaredFake` and `FakeAddedTwice`, come from `Host::add_world`.

`Host` gives `global_rules()` and `secrets()` to the caller that builds a fake world. `autoconnect(BTreeMap<WorldId, bool>)` takes the record of a restart after `open`, so its warning comes after the store notices and after the clash check, as today. `add_world(ResolvedWorld, Option<Secret>, Arc<dyn Transport>) -> Result<(), HostError>` adds a fake world. It refuses an id that the builder did not get through `fake_ids`, and an id that the host already has. So the clash check and the reservation of the store cover each fake world. `serve(self, socket: &Path, control: Control, shutdown) -> Result<Ending, ServeError>` applies the record to each world. It then builds each configured setup through the `WorldRecipe` and serves.

Alternative: one `build` that also takes the fake worlds as closures of the global rules. Rejected: it brings a closure back, and the fake worlds need the secret store too.

### D3: `serve` takes the host

The public function `serve` becomes `pub(crate)`. It takes the socket, the control, the shutdown and a struct of the host parts. The parts are the worlds, the store, the recipe, the journal, the handlers and the shown directory. It calls `Portal::start(journal, worlds, handlers)`. The lock, the socket, the line on stderr and the stop do not change. `server_journal` becomes `pub(crate)`. Only the default of `HostBuilder` and a unit test in `crates/mu-server/src/service.rs` call it.

### D4: `mu-cli` fills the builder

`load_worlds` in `crates/mu-cli/src/server.rs` builds the `ServerCheck` from `server_config::check`. It fills the builder with the snapshot, the check and the sink `crate::warn`. It also gives the shown directory and the fake ids, and calls `open`. It then decodes the restart record and gives it to `host.autoconnect`. For each fake world, it loads the password from `host.secrets()` after `open`, so the clash check comes first. It builds the world with `FakeTransport` and the global rules of the host, and calls `host.add_world`. `serve_worlds` builds the `Control` and calls `host.serve`. `Loaded` holds the `Host` and the socket. `configured_setup` and its imports go away.

The check of a restart still runs `open` and stops before `serve`, so it reads the same files as today.

### D5: A source rule keeps the recipe out of `mu-cli`

`crates/mu-cli/tests/source_rules.rs` gets a new rule, `EngineName`, for the Rust files under `crates/mu-cli/src`. The function `scan` takes the set of rules to apply in place of a bool. The scan of `crates/mu-cli/src` applies only `EngineName`, because the sleep rule is for test files and `mu-cli` sleeps in its source. A hit is an identifier token equal to a forbidden name. The names are `TcpTransport`, `TelnetFramer`, `TelnetSettings`, `Quiet`, `SecretSource`, `MemoryJournal`, `server_journal` and `Portal`. The scan already reads tokens, so a comment or a string does not count, and a path such as `mu_core::MemoryJournal` holds the identifier. A test of the rule probes each name in a `use`, in a path and in a comment. Another test makes sure that the list holds the eight names.

Alternative: forbid the module paths `mu_core::transport` and others. Rejected: `mu_core` re-exports each name at its root, so a path rule misses them.

### D6: Documentation

In `docs/src/content/docs/contributing/workspace.md`, the row "`mu-cli` only composes" names the source rule test with review. Its last column keeps only the client rules that `mu-cli` takes from `mu-tui`. No architecture page names the assembly of the server, so no other page changes.

### Enforcement

| Rule | What enforces it |
|---|---|
| The recipe and the engine are not in `mu-cli` | The `EngineName` source rule test (D5) |
| No change of behavior | The tests of `crates/mu-cli/tests` on the built binary, unchanged |
| No new edge between crates | `crates/mu-cli/tests/workspace_boundary.rs` |
| The host uses the given journal, handlers and secret store | The tests of D2 in `crates/mu-server/tests/host.rs` |

No new trait and no new implementation of a trait at a seam, so the change adds no contract test.

## Risks / Trade-offs

- [A setup that differs from the setup of today] → `WorldRecipe::setup` is a move of the body of `configured_setup`. The tests of connection, world editing and reload in `crates/mu-cli/tests` run on the built binary unchanged.
- [An error text that changes at the start] → `HostError` keeps both texts, and the order of the checks stays the same. The tests of `crates/mu-cli/tests/server.rs` that read the text of a failed start run unchanged.
- [The default notice sink goes to `tracing`, and a desktop host can miss it] → `mu-cli` sets the sink, as today. A later host sets its own.
- [The `EngineName` rule refuses a later honest use of a name, such as a client type called `Quiet`] → The rule scans only `crates/mu-cli/src`. A later change can rename the type, or add an allowed entry with a reason.

## Requirement map

| Requirement | Decision |
|---|---|
| The binary does not assemble the engine | D1, D4, D5 |
| The server host uses the parts that its caller gives | D1, D2, D3 |

## Reuse

- `crates/mu-server/src/host.rs` (new) follows the builder methods of `WorldSetup` in `crates/mu-core/src/portal.rs` (`with_framer`, `with_login_moment`, `with_secret_source`).
- `crates/mu-server/tests/host.rs` (new) follows the store and engine helpers of `crates/mu-server/tests/store.rs`.
- The `EngineName` rule reuses the token scan of `crates/mu-cli/tests/source_rules.rs` and its `ALLOWED` table.
- `WorldRecipe::setup` is the body of `configured_setup` in `crates/mu-cli/src/server.rs`.

## Invariants

- I1: A configured world gets the same setup at the start, at a reload and at an add, because one `WorldRecipe` makes each. Enforced: `crates/mu-server/src/host.rs`. Test: `the_recipe_of_the_start_is_the_recipe_of_a_reload` and `the_recipe_of_the_start_is_the_recipe_of_an_add` in `crates/mu-server/tests/host.rs`.
- I2: A fake id that is a configured world stops the start before any password is read. Enforced: the clash check in `crates/mu-server/src/host.rs`, and the order of `load_worlds` in `crates/mu-cli/src/server.rs`. Test: `a_fake_id_that_is_configured_stops_the_open` in `crates/mu-server/tests/host.rs`, and `a_fake_id_that_is_configured_reads_no_secret` in `crates/mu-cli/tests/server.rs`.
- I3: The `Portal` records in the journal that the builder got, and runs each handler that it got. The recipe reads secrets from the store that the builder got. Enforced: `crates/mu-server/src/serve.rs` and `crates/mu-server/src/host.rs`. Test: `the_host_records_in_the_given_journal`, `the_host_runs_each_given_handler` and `the_host_reads_the_given_secret_store` in `crates/mu-server/tests/host.rs`.
- I5: A restart record applies to a fake world as to a configured world. Enforced: `Host::serve`. Test: `a_restart_record_keeps_a_fake_world_down` in `crates/mu-cli/tests/server_control.rs`.
- I4: No Rust file of `mu-cli` names a part of the recipe or of the engine. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `source_of_mu_cli_keeps_its_rules`.

## Not covered

- A host that a desktop build fills. No such build exists yet.
- A second recipe, such as TLS. #58 adds it to `WorldRecipe`.
- A name of the recipe or the engine that reaches `mu-cli` through a `use ... as` rename of a module. The rule sees the identifier at the `use`, but not a glob import such as `use mu_core::*`. No file of `mu-cli` uses a glob import of `mu_core` today.
