# Proposal

## Why

The GitHub issue #380 tracks this change, and the change closes it. Since #375, a changed Lua script reaches the open session of a world only after `mu config reload`. The owner wants Lua to be fully dynamic: the server sees a saved script by itself, applies it once it loads, and does not touch the connection. A script changes often while its owner writes it, so one command less on each save matters.

## What Changes

- The server watches the configuration directory for changes under `scripts/`. A file watcher is a library that the operating system tells of each change to a file. The server waits until a changed path had no change for 300 ms, and then makes a pass.
- A pass reads the configuration directory and resolves each world that the server applied from the files. It swaps the scripts of each world whose scripts changed. The swap is the swap of `mu config reload`: a new Lua state, the connection stays open, and a script that does not load keeps the old scripts and records one script error.
- A pass changes only the scripts. It does not add or remove a world, apply another value of a world, change the client part, or report a change to `server.toml`. Those still need `mu config reload`.
- A change of a TOML file alone starts no pass.
- Each swap of the scripts of a world records one system line in the journal of that world: `scripts changed, applied`. This holds for a swap from a pass and for a swap from `mu config reload`. Each client shows the line in the panes of the world.
- A good swap from a pass writes no line to the stderr of the server. A script that does not load writes a warning there, as at a reload.
- `mu server` takes the setting `--script-watch <on|off>` and the variable `MU_SCRIPT_WATCH`. The default is on. With off, the server starts no watcher.
- `notify` and `notify-debouncer-mini` become dependencies of `mu-server`. `deny.toml` gets an exception for the licenses of `notify` and `xxhash-rust`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-sessions`: the server applies a saved script with no reload, a pass changes only the scripts, and each swap of scripts records a system line.

## Choices the owner will notice

- The watcher is on by default. `mu server --script-watch off`, or `MU_SCRIPT_WATCH=off`, turns it off. The flag wins over the variable. No setting changes the wait.
- The wait is 300 ms after the last change under `scripts/`. A save that an editor makes in two steps gives one pass.
- The script set of a world comes from the files as they are at the pass. So a saved script also brings in an edit of `extends`, `disable` or the login name of a TOML file, for the scripts only. The other values of that edit wait for `mu config reload`. The owner chose this over the TOML of the last reload.
- A world whose files do not resolve at a pass keeps its scripts. The pass records nothing for that world. `mu config reload` names the bad file.
- A fake world keeps its scripts, as at a reload.
- A good swap shows the system line `scripts changed, applied` in each client, and nothing on the stderr of the server. The owner chose this over a line in the server log. `mu config reload` now records the same line for each world whose scripts it swapped.
- A swap gives the world a new Lua state, so what a script kept in a variable is gone. This was already so at a reload.
- A script that still does not load records its error once. A pass does not load the same text again, and a reload does. A pass writes an error of a file under `scripts/`, such as a script name that is not valid, once to the server log.
- If the watcher cannot start, for example at the limit of watches of the system, the server logs one warning and runs on. `mu config reload` still applies the scripts.
- The license of `notify` is CC0-1.0, a public domain dedication. `deny.toml` allows it for that one crate, as it allows MPL-2.0 for `nucleo-matcher`. `notify` needs `xxhash-rust`, whose license is BSL-1.0, the Boost Software License. `deny.toml` allows it for that one crate too.
- Untested: the wait of 300 ms. The tests do not time the writes of an editor. Review covers the wait.
- Untested: a configuration directory on a network disk or on a container mount, where the system can miss a change. There, `mu config reload` still applies the scripts.
- The watcher does not follow a link under the configuration directory. A change behind a link under `scripts/` needs `mu config reload`.
- A reload keeps the scripts that a pass applied to a world whose files the reload keeps.
- The scenarios of `config-store` for the line `scripts changed, applied` run with the watcher off: a pass that applied a script first gives that line no reason.

## Where this differs from the convention of the field

- MUSHclient, Mudlet and TinyFugue load a script again only on a command of the player. Here a save is enough.
- A hot reload of code often keeps the state of the code. Here each swap starts a new Lua state, as at a reload.

## What is not in this change

- A watcher for the TOML files or the client layers. A change of a TOML file still needs `mu config reload`.
- A save of a script through the API. The design leaves room for it: a write of the server starts a pass that changes nothing.
- A poll of the directory for a disk where the system sends no change.
- A field in `server.toml` for the watcher, or a setting of the wait.
- The scripts of a fake world. A fake world takes `scripts/global/` at the start only.

## Impact

- `crates/mu-server`: a new module for the watcher, a script pass in the store, and its start in the host. The system line goes through `Portal::set_hooks`.
- `crates/mu-core`: if a request for new hooks asks for the system line, the session records it.
- `crates/mu-cli`: the setting `--script-watch` and `MU_SCRIPT_WATCH` of `mu server`.
- `Cargo.toml`, `deny.toml` and `crates/mu-cli/tests/workspace_boundary.rs`: the two new crates.
- `crates/mu-cli/tests/`: tests of the pass on the built binary.
- `docs/`: the guide of the configuration and the decision page of the Lua scripts.
