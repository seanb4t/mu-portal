# Proposal

## Why

GitHub issue #290 tracks this change. The binary assembles the server, and `mu-server` cannot choose its own parts. `configured_setup` in `crates/mu-cli/src/server.rs` holds the recipe for a world: the transport, the framer, the login moment and the secret source. `serve` in `crates/mu-server/src/serve.rs` builds the memory journal itself. It starts the `Portal` with no server handlers, so no caller can give it another journal or a handler. `Store` takes the closures `ServerCheck`, `NewWorld` and `NoticeSink` from the binary, and `serve` takes seven arguments. The next changes need these parts: journal-on-disk (#57) chooses a journal, TLS (#58) adds a transport, and #60 passes handlers. A desktop host (Phase 5) builds a server without `mu-cli`.

## What Changes

- A new builder in `mu-server`, `HostBuilder`, takes the parts that vary. These are the journal, the server handlers, the secret store and the check of `server.toml`. They are also the sink of the store notices, the shown configuration directory and the ids of the fake worlds. Each part has a default except the configuration directory and its snapshot.
- `HostBuilder::open` opens the store and resolves the worlds. It gives a `Host`, which takes the autoconnect record of a restart and each fake world. The `Host` then serves on a socket until a stop.
- **BREAKING** (internal): a new type in `mu-server`, `WorldRecipe`, owns the recipe for a configured world. It is the code of `configured_setup`, which leaves `mu-cli`. The store and the API take a `WorldRecipe` in place of the `NewWorld` closure.
- **BREAKING** (internal): the type `NewWorld` goes away. `ServerCheck` and `NoticeSink` stay as the types of two builder methods. The public function `serve` with seven arguments becomes private to `mu-server`.
- `mu-cli` reads the arguments, the environment and the files, fills the builder and runs it. It still builds each fake world, because `mu-server` cannot depend on `mu-fake-server`.
- A new rule in `crates/mu-cli/tests/source_rules.rs`: the source of `mu-cli` names no part of the recipe for a world and no part of the engine that the host builds.
- The Contributing page for the workspace drops "The setup of a world" from the last column of the rule "`mu-cli` only composes". The page names the new test as an enforcement of the rule.
- No change of behavior. Each scenario of the current specs holds as it is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: a new requirement. The source of `mu-cli` names no part of the recipe for a world or of the engine. A test enforces it.
- `server-process`: a new requirement. The server host uses the journal, the handlers and the secret store that its caller gives. A configured world gets the same setup at the start, at a reload and at an add.

## Impact

- `crates/mu-server`: a new module `host` with `HostBuilder`, `Host` and `WorldRecipe`. `serve.rs` and `service.rs` take the journal, the handlers and the recipe from the host. `store.rs` and `store/worlds.rs` take a `WorldRecipe`. `lib.rs` exports change.
- `crates/mu-cli`: `server.rs` loses `configured_setup` and the assembly of the store and the engine. `tests/source_rules.rs` gets the new rule.
- `crates/mu-server/tests`: the tests that open a store or build an engine use the builder or the recipe.
- `docs`: the Contributing page for the workspace. No architecture page names the assembly of the server.
- Dependencies: none. No new edge between crates and no new third-party crate.

## Choices the owner will notice

- The recipe picks the transport. A configured world that is not TLS gets TCP, and a TLS world gets no transport, as today. TLS (#58) changes the recipe, and the builder takes no transport.
- The builder takes no handler and the memory journal of 100,000 events by default, as `serve` does today.
- `WorldRecipe` has a second constructor that gives each world no transport. The tests of `mu-server` use it in place of the closure `WorldSetup::without_transport`.
- A fake world whose id is also a configured world still stops the start, with the same text. The builder checks it before it reads a password, as today.
- The check of `server.toml` stays a closure from `mu-cli`, because the telemetry code is in `mu-cli`.
- Untested: a host that a desktop build makes. Only `mu-cli` fills the builder in this change.

## Not in this change

- A journal on disk (#57), a TLS transport (#58) and server handlers (#60). The builder only takes them.
- A trait for the choice of a transport. The owner chose the recipe.
- A move of the telemetry code or of the reading of `server.toml` out of `mu-cli`.
- The client rules that `mu-cli` takes from `mu-tui`. They stay in the last column of the rule.
- A change of the restart record, the check of a restart, the telemetry start or the signals.

## Where this differs from the convention of the field

- The ask names the transport as a part of the builder. Here the recipe picks it, by the owner's choice in clarify.md, so the builder has no transport method.
- A builder in Rust often returns the finished server from `build`. Here `open` returns a `Host` that still takes the fake worlds. A fake world needs the global rules, and only the open of the store resolves them.
