# Design

## Context

See proposal.md for the motivation. The store in `crates/mu-server/src/store.rs` owns the files of the configuration directory. `Store::apply` runs `mu config reload`. Under the lock `reload`, it reads a `DirSnapshot`, makes the edits of the worlds, and calls `Store::swap_scripts`. That function compares the scripts that the store serves for each world (`Served`) with the scripts of the files, through `ResolvedWorld::same_scripts`. For each world whose scripts differ, it loads a new `LuaHost` and sends the hooks to the session through `Portal::set_hooks`. A failed load keeps the old hooks and records the script errors.

`serve::serve` in `crates/mu-server/src/serve.rs` starts the `Portal` and holds the store, the recipe and the shutdown signal. No part of the server watches a file today.

## Goals / Non-Goals

**Goals:**

- One pass after a burst of changes under `scripts/`, with the swap that a reload already makes.
- A pass that changes nothing but the hooks of the worlds that the store applied.
- One system line for each swap, from a pass or from a reload.

**Non-Goals:**

- A watcher of any file outside `scripts/`.
- A poll fallback for a disk where the system sends no change.
- A new kind of event, or a change of the API schema.

## Decisions

### D1: The watcher is `notify` with `notify-debouncer-mini`, in a new module of `mu-server`

The module `crates/mu-server/src/watch.rs` starts a recursive watch of the configuration directory with `notify-debouncer-mini` and a timeout of 300 ms. The debouncer runs on its own thread. It sends a changed path once that path had no event for 300 ms. In its default batch mode, a batch can wait up to 600 ms, and a burst over two paths can give two batches. The second pass then finds no changed script and does nothing (D3). Its handler sends a message to a `tokio` channel, and one task of the server reads the channel and runs the pass. The watch covers the whole directory, so a `scripts/` directory that appears after the start is seen. The server makes the path of the directory canonical once, and it watches that canonical path. So the events and the rule of D2 use the same root, also for a `--config` that is a link or a relative path. The watch does not follow a link under the directory (`with_follow_symlinks(false)`, with the event mask `CORE` of the debouncer), so each backend acts as FSEvents does. A pass runs in a task of its own, so a pass that panics logs an error and the watcher goes on. An error of the backend starts a pass, and its warning says to run `mu config reload` after a save.

The handler starts a pass for a batch that holds a path under `scripts/` (D2). It also starts a pass for a rescan batch, which says that the system missed changes. An error of the handler goes to the log as a warning, and the watch goes on.

Alternatives: `notify` alone with a wait written over a `tokio` timer. Rejected: `notify-debouncer-mini` is the debouncer of the same project, and the rule of reuse asks for it. `notify-debouncer-full` tracks renames and file ids, which a pass does not need, because a pass reads the whole directory.

### D2: A path starts a pass if it is under `scripts/`

The function that decides takes the canonical path of the configuration directory and the path of one event. It strips the directory from the path. If the first part of the rest is `scripts`, it gives true. It does not look at the name of the file, so a temporary file of an editor starts a pass too. A pass that finds no changed script does nothing (D3). The root is the canonical path of D1, which is also the path that the watch got. An event path outside that root starts no pass.

Alternative: only Lua names start a pass. Rejected: an editor that saves through a rename can give an event of the temporary name only. A removed directory gives an event of the directory only.

### D3: A pass is a new function of the store that reuses the swap of a reload

`Store::apply_scripts(&self, portal: &Portal)` takes the lock `reload`, so a pass never runs beside a reload or a write of a world. It reads a `DirSnapshot` as `reload_locked` does, but it does not call `reload_from`: the client part, the notices of the world files and the check of `server.toml` stay as they are. It resolves the worlds of the snapshot with `WorldLoad::of`, and keeps each one whose id is in the applied set under the lock. A world that does not resolve is not in the result of `WorldLoad`, so it keeps its scripts and its `Served` entry. It then calls `Store::swap_scripts_of` for each world of that map, and reports each notice through the `NoticeSink` of the store. It does not call `Store::swap_scripts`, because that function drops the `Served` entry of each world outside its map. Then a world that does not resolve loses its entry. No later reload or pass swaps its scripts again.

The `Served` value of a world also keeps the world whose scripts did not load at the last try. A pass skips a load of the same scripts, so one save records each error once, also when the save gives two passes. A reload loads them again. A pass also writes each error of `WorldLoad` for a file under `scripts/` to the sink, if the last pass did not write the same error. A script name that is not valid is an example. It removes a layer, so later saves would otherwise do nothing with no word.

A reload swaps the scripts only of the worlds that its `WorldLoad` resolved. A world that the reload keeps (`WorldLoad::keeps`) keeps its `Served` value, which a pass can have swapped, so the reload does not put back the scripts of the last reload.

The pass does not write the applied set. That set holds the values of the files at the last reload, so the next `mu config reload` still finds each changed value. The `Served` value of a world holds the resolved world of the pass, so the next reload finds the same scripts and swaps nothing.

A fake world is never in the applied set, so the pass leaves it alone, as a reload does.

Alternative: keep the TOML of the last reload and read only the Lua files at a pass. The owner chose the files as they are (clarify Q1).

### D4: A swap asks the session to record the system line

`Portal::set_hooks` takes the hooks, the notes and a flag `applied`. If the flag is set and the hooks are some, the session records one event after it takes the hooks and records the notes. The event has the kind `Echo`, the origin `System` and the text `scripts changed, applied`. `Served::swap` sets the flag for a load that succeeded, so a reload and a pass both record the line. The add of a world, which also calls `set_hooks`, does not set it.

The client shows an event of the source system as a system row (`on_event` in `crates/mu-tui/src/update.rs`), so the client needs no change. The text is one constant, `SCRIPTS_APPLIED`, in `crates/mu-core/src/session.rs`. The session uses it, and `world_lines` in `crates/mu-cli/src/config_verb.rs` uses it in place of its own literal. `mu-cli` already depends on `mu-core`.

A good swap from a pass writes no line to stderr. The stderr layer of `mu server` keeps only `WARN` and above, and a good swap is no warning. The journal line is the record of the swap. A script that does not load gives a notice through the `NoticeSink`, which `mu server` writes as a warning, as at a reload.

Alternatives: a new event kind. Rejected: it changes the schema, and every client and the journal file must know it. A new variant of `Note`: rejected, because a note is something that a script made, and the dry run of `mu world input` handles notes too.

### D5: The watcher starts in `serve` and stops with it

If the setting of D9 is on and the store has a directory, `serve::serve` starts the watcher after `Portal::start`, with a clone of the `Arc` of the store before `PortalApi::new` takes it. The task that runs the passes holds a receiver of the `stopping` channel of `serve::serve`. The task ends at the first `true` on that channel. The drop of the debouncer stops it. If the watch cannot start, for example because the directory does not exist or the system has no watch left, the server writes one warning: `<dir>: the watcher of the scripts cannot start: <error>`. The server writes the warning before its socket serves, so a client that got an answer of `ListWorlds` can read it on stderr. The server then serves with no watcher. A restart of the server starts a new watcher.

### D6: The license of `notify`

`notify` has the license CC0-1.0. `deny.toml` gets the exception `{ crate = "notify", allow = ["CC0-1.0"] }`, beside the one of `nucleo-matcher`. The allow list stays as it is, so no other crate can bring CC0-1.0 in without a review. `notify` also depends on `xxhash-rust`, which is not optional and has the license BSL-1.0, the Boost Software License. That license is permissive and OSI approved. `deny.toml` gets the exception `{ crate = "xxhash-rust", allow = ["BSL-1.0"] }` too. `notify-debouncer-mini` and `notify-types` have the licenses MIT or Apache-2.0, which the list allows. Both crates enter through `[workspace.dependencies]` and the list `ALLOWED_CRATES` of `crates/mu-cli/tests/workspace_boundary.rs` for `mu-server`.

### D7: The tests wait for an event, never for a time

A test of a pass writes a script with a write to a temporary file outside `scripts/` and a rename into place. So no pass reads a half-written file. The test then waits through `Session::until` in `crates/mu-cli/tests/support/process.rs` for the echo event `scripts changed, applied` or for the script error. Each wait has the bound `BOUND`. A test that needs a world to keep its scripts waits for the system line of another world of the same pass. Or it runs `mu config reload` after the line and reads its output.

The scenario "The paths that start a pass" is a unit test of the function of D2 in `crates/mu-server/src/watch.rs`. The 300 ms wait has no test: it is a setting of the debouncer, and a test of it tests `notify-debouncer-mini`. Review alone covers it.

### D9: The setting of the watcher

`mu server` in `crates/mu-cli/src/server.rs` takes `--script-watch <on|off>`, a clap value enum with `env = "MU_SCRIPT_WATCH"` and the default `on`, as `--journal-kind` does with `MU_JOURNAL_KIND`. Clap makes the flag win over the variable, and gives exit status 2 for another value. The server passes the setting through the builder of `Host` to `serve::serve`. With `off`, `serve` starts no watcher and writes no warning, so `mu config reload` is the one path that swaps scripts.

The test environment of `crates/mu-cli/tests/support/mod.rs` (`test_env`) sets `MU_SCRIPT_WATCH=off`. So a test that writes a script and then runs `mu config reload` never races a pass. Each server of `crates/mu-cli/tests/script_watch.rs` starts with `--script-watch on`.

Alternative: no setting, and tests of a reload that accept either order. Rejected: a check such as "exactly one script error" then fails at random. The owner wants the setting.

### D8: The docs

The part "Lua scripts" of the guide `docs/src/content/docs/guides/configuration.md` says that the server applies a saved script by itself. It gives the 300 ms wait, the system line, what a pass does not change, and what to do on a network disk. The table of flags of `docs/src/content/docs/guides/server.md` gets a row for `--script-watch` and `MU_SCRIPT_WATCH`. The decision page `docs/src/content/docs/decisions/lua-scripting.md` changes its part "A reload" to cover the pass, and names this change in its source. No page names the issue.

## Risks / Trade-offs

- [The system misses a change on a network disk or a container mount] → The guide says to run `mu config reload` there. A reload swaps the same scripts.
- [FSEvents limits the number of roots of the process] → The server watches one root. If the server hits the limit, the warning of D5 names the cause.
- [A link under `scripts/`] → The watch does not follow it on any backend. The guide says that a change behind such a link needs `mu config reload`.
- [Docker under emulation on macOS has no native watch] → The watch fails to start, and the warning of D5 names the error. `mu config reload` still applies the scripts.
- [A script that does not load records a script error at each pass] → A pass skips scripts with the text that did not load at the last try (owner's choice). A reload still loads them again.
- [A pass reads the whole directory at each save] → A configuration directory is small, and `DirSnapshot::take` already runs at each reload.

## Requirement map

| Requirement | Decision |
|---|---|
| A reload applies changed scripts to the open session | D4 |
| A saved script applies with no reload | D1, D3, D4, D5 |
| A saved script that does not load keeps the old scripts | D3 |
| A pass changes only the scripts | D3 |
| A change of a TOML file starts no pass | D2 |
| A pass reports each error once | D3 |
| A world that does not resolve at a pass keeps its scripts | D3 |
| A pass leaves a fake world alone | D3 |
| A server whose watcher cannot start runs on | D5 |
| The watcher of the scripts has a setting | D5, D9 |

## Reuse

- `crates/mu-server/src/watch.rs` (new): the watcher and the path rule. Its task ends on the `stopping` channel of `crates/mu-server/src/serve.rs`, as `PortalApi` does.
- `Store::apply_scripts` in `crates/mu-server/src/store.rs`: reuses `Store::swap_scripts_of`, `WorldLoad::of` and the snapshot read of `reload_locked`.
- `SCRIPTS_APPLIED` in `crates/mu-core/src/session.rs`: replaces the literal of `world_lines` in `crates/mu-cli/src/config_verb.rs`.
- The flag `applied` of `Portal::set_hooks` in `crates/mu-core/src/portal.rs` and its handling in `crates/mu-core/src/session.rs`: follows `Session::on_hooks`, which records the notes of a load.
- The log line: the words of `world_lines` in `crates/mu-cli/src/config_verb.rs`.
- `crates/mu-cli/tests/script_watch.rs` (new): follows `crates/mu-cli/tests/world_reload.rs` and the helpers of `crates/mu-cli/tests/support/process.rs`.
- The exception in `deny.toml` follows the entry of `nucleo-matcher`.

## Invariants

- I1: A pass and a reload never run at the same time. Enforced: `crates/mu-server/src/store.rs`, the lock `reload`. Test: none: an overlap depends on the timing of threads, and the lock is the whole guard. Review covers it.
- I2: A pass never changes the applied set, the client part or the connection of a world. Enforced: `crates/mu-server/src/store.rs`. Test: the scenarios "A changed field waits for the reload", "A new world waits for the reload" and "A bad character file beside a saved global script" in `crates/mu-cli/tests/script_watch.rs`. If a pass calls `reload_from`, the last one fails: that function puts a notice of the bad file in the client part, and the test reads the notices of a client. If a pass calls `reload_locked`, the same test fails on stderr, because that function reports each notice there.
- I3: Only a path under `scripts/` of the configuration directory starts a pass, for any path that the system gives. Enforced: `crates/mu-server/src/watch.rs`. Test: a property test in `crates/mu-server/src/watch.rs` over paths made of random parts, beside the unit test of the scenario.
- I4: A swap records the system line for each load that succeeded, and for no other call of `set_hooks`. Enforced: `crates/mu-server/src/store.rs` and `crates/mu-core/src/session.rs`. Test: the scenarios of the system line in `crates/mu-cli/tests/world_reload.rs` and `crates/mu-cli/tests/script_watch.rs`. These include "A reload that adds a world records no system line" and "A syntax error in a saved script".
- I5: A pass records nothing for a world whose scripts did not change. Enforced: `crates/mu-server/src/store.rs`, `ResolvedWorld::same_scripts` in `Served::swap`. Test: the scenario "A world whose scripts did not change keeps its state".
- I6: An applied world that a pass leaves out keeps its `Served` entry. Enforced: `crates/mu-server/src/store.rs`, `Store::apply_scripts` through `Store::swap_scripts_of`. Test: the scenario "A world that did not resolve takes its scripts at the next reload".
- I7: A pass loads scripts that did not load at the last try only after their text changes, and writes an error of a file under `scripts/` once. Enforced: `crates/mu-server/src/store.rs`, `Served::swap` with `Retry::Skip` and `Store::apply_scripts`. Test: the scenarios "A save of the script of another world records no error again" and "A script with a name that is not valid".
- I8: A reload swaps no scripts of a world that it keeps. Enforced: `crates/mu-server/src/store.rs`, `Store::swap_scripts`. Test: the scenario "A reload that keeps a world after a pass".

## Not covered

- The 300 ms wait. It is a setting of `notify-debouncer-mini`. Review covers it.
- A configuration directory on a network disk or a container mount. The system can send no change there.
- A change behind a link under `scripts/`. The watch does not follow the link.
- A watcher that the system stops after the start. An example is a directory that the owner removes and makes again. The server does not start the watch again. A restart of the server does.
