# Proposal

## Why

The GitHub issue #375 tracks this change, and the change closes it. The engine sends each line to the game as the player typed it, and each game family reads the social commands in its own way. #370 makes those commands the same on every game. The owner wants that translation in Lua, so that it can change with no new build. No Lua runs in the engine yet: the seam for hooks exists, and the binary registers none.

## What Changes

- The server gets a Luau runtime. Luau is a dialect of Lua that comes from Lua 5.1, and its host can stop a script at any step. Each world has one Lua state, inside the session of that world. No client runs Lua.
- A script is a Lua file under `scripts/` in the configuration directory, in the directory of its layer: `scripts/global/`, `scripts/types/<name>/`, `scripts/games/<game>/` or `scripts/characters/<game>/<character>/`. The file name without `.lua` is the id of the script. A built-in type can also hold scripts, inside the binary.
- **BREAKING**: a layer file no longer takes the array `scripts`. A script is a file, not an entry of a TOML file. The array `disable` still removes an inherited script by its id, and a script with the id of an inherited script still replaces it.
- A script registers one function for the lines of input. On each line that goes to the game, the functions run in this order: the scripts of the character, of the game and of `global.toml`, then the scripts of the type chain, with the built-in type last. Within one layer, the scripts run in the sort order of their file names.
- The function passes the line, changes it, drops it, or refuses it with a text for the player. A refused line does not reach the game, and the player gets one echo event with the text and the line.
- A script sees the id of the world, the game, the character, the type chain and the login name, and the origin of each line. It sees no secret, and it does not know which client sent the line.
- Every script runs with limits, the scripts of the owner too. It gets only the libraries `string`, `table`, `math` and `utf8`. One call gets 1,000,000 steps and 1 second, and the Lua state of a world gets 16 MiB. A call of more than 250 ms turns its script off. One call writes 100 log lines at most.
- A script gets logging and a clock from the engine. `mu.log.warn` and `mu.log.error` make a script error event. `mu.log.debug`, `mu.log.info` and `print` go to the log of the server.
- A hook that fails holds its line: the line does not reach the game, and one script error names the script and quotes the line. After a Lua error, the script stays on. After a limit, the script is off until it loads again or the world connects again.
- `mu config reload` applies a changed script to the open session at once, and does not touch the connection. If a changed script does not load, the world keeps all its old scripts, and the reload reports the error.
- At the start of a session, a script that does not load is left out, with one script error. The other scripts run.
- `mu world remove` also deletes the scripts of the character. A script whose character has no file is an error of the directory, so the scripts cannot stay.
- A new verb, `mu world input <world>`, reads lines from stdin and prints the line that the game gets for each one. It needs no server.

## Choices the owner will notice

- The file name rule: 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`, then `.lua`. A name such as `10-social.lua` gives the id `10-social`. A Lua file with another name is an error that names the file. The server ignores a file that does not end in `.lua`, and a file whose name starts with `.`.
- A Lua file under `scripts/` that is in no directory of a layer is an error. So is a directory of scripts for a game, a character or a type that has no layer file.
- The array `scripts` in a layer file is now an unknown field, and so an error.
- The Lua surface has these functions: `mu.on_input(function(line, origin) ... end)`, `mu.refuse(text)` and `mu.time()`. The log functions are `mu.log.debug`, `mu.log.info`, `mu.log.warn` and `mu.log.error`. The table `mu.world` holds `id`, `game`, `character`, `types` and `login`.
- What the function returns: nothing or `nil` passes the line, a string changes it, `false` drops it, and the value of `mu.refuse(text)` refuses it. Any other value is a Lua error.
- A script can call `mu.on_input` once. A second call is a Lua error at the load.
- Inside a layer, the order is the byte order of the file names. So `a-x.lua` runs before `a.lua`, as a sorted list of the directory shows them.
- The run order is not the merge order. `global.toml` merges before the types, but its scripts run before the scripts of the types.
- A script that replaces an inherited script runs in the place of the script that it replaces. So a character file named as the script of a type runs last, where the type script ran.
- Each script has its own global names. A global of one script is not visible in another script.
- These functions do not exist in a script: `getfenv`, `setfenv`, `loadstring`, `require`, `collectgarbage`, `newproxy` and `gcinfo`. The libraries `os`, `debug`, `coroutine`, `bit32`, `buffer` and `vector` do not exist.
- A script can catch a Lua error with `pcall`. If it catches the stop at the step limit, its next step stops it again.
- The language is Luau, not Lua 5.4. Luau has no integer type, no bit operators, no `goto`, no `__gc` method and no `<close>` variable. It adds `continue`, `+=` and optional types.
- A step is one turn of a loop, one call of a function, one return of a function, or one try of a pattern match. So the limit also stops a slow pattern.
- The limits are fixed. No field sets them. A call of exactly 250 ms is not slow.
- A slow call keeps its result: the line goes on, and the script is then off. A call over the step limit or the memory limit holds its line.
- A held line and a refused line are gone from the input of the terminal client. The Up key brings the typed text back. #379 puts the line back in the editor and offers a raw send.
- The echo line and the journal show the text that the game got, after the scripts. The typed text is not recorded.
- The scripts run on each `Send`, also one from `mu` on the command line. The login line and the keepalive line never reach a script.
- `mu config reload` prints `<id>: scripts changed, applied` for a world whose scripts changed. For a script that does not load, it prints the world, the file and the error on stderr and exits with status 1. A bad global script gives one line for each world.
- A swap gives the world a new Lua state. What a script kept in a variable is gone.
- `mu.log.warn` and `mu.log.error` count against the rate of 20 script commands in each second for a world. The server cuts a log text at 1024 characters.
- `mu world input` prints a refusal, each script error and each log line on stderr. If a script does not load, it exits with status 1.
- A fake world takes the scripts of `scripts/global/`, as it takes the rules of `global.toml`.
- This change ships no script for a built-in type. #370 writes them.
- Untested: a real call that takes more than 250 ms. Tests give the timer a time on purpose.
- Untested: a build on Windows. The server runs on Linux and macOS.

## Where this differs from the convention of the field

- MUSHclient, Mudlet and TinyFugue run scripts in the client, with the full standard library. This server runs them in the server, with no file, process or module access, also for the scripts of the owner.
- In those clients, an alias matches a line once. Here each script of the chain sees the line that the script before it gave.
- A drop-in directory normally loads each file in one order. Here the directory of each layer has its place in the run order, and the type chain runs last.
- Lua's `print` normally writes to stdout. Here it writes an info line to the log of the server.

## What is not in this change

- A watcher that applies a saved script file by itself: #380.
- The offer of the client for a held line, and a raw send that skips the scripts: #379.
- The scripts of the built-in types and the social commands: #370.
- A script that reads lines from the game, handlers, timers, client commands, configuration Lua, the server-level state and shared plugins: #60.
- An API call that saves a script from a client. The check takes the text of a script and not a path, so that such a call can use it later.
- `require` between scripts.
- A field that sets a limit.

## Capabilities

### New Capabilities

- `lua-scripts`: what a Lua script of a world can do, and the order of the scripts on a line of input. It also holds the limits of a script, the result of a failure, and the verb `mu world input`.

### Modified Capabilities

- `world-config`: a script is a file under `scripts/`, and a layer file takes no array `scripts`. A built-in type can hold scripts.
- `world-sessions`: a hook can refuse a line with a text. A reload applies changed scripts to the open session. A fake world takes the scripts of the global layer.
- `config-store`: a reload prints a line for a world whose scripts changed, and reports a script that does not load.
- `telemetry`: the kinds of the script errors of Lua.
- `world-editing`: a remove also deletes the scripts of the character.

## Impact

- `Cargo.toml` and `crates/mu-core/Cargo.toml`: the crate `mlua`, with Luau built from source, which needs a C++ compiler. The dev profile builds `mlua` with optimization.
- `crates/mu-core/src/lua.rs` (new): the Lua host of a world, its limits and the dry run.
- `crates/mu-core/src/script.rs`, `crates/mu-core/src/session.rs` and `crates/mu-core/src/portal.rs`: the refusal, the origin of a line, the notes of a hook, and the swap of the scripts.
- `crates/mu-core/src/world/`: the script files in the snapshot, the layer, the check and the resolver, and the scripts of the built-in types.
- `crates/mu-server/src/store.rs`, `crates/mu-server/src/host.rs` and `crates/mu-server/src/service.rs`: the load at the start, and the reload that applies and reports the scripts.
- `crates/mu-cli/src/world.rs`, `crates/mu-cli/src/lib.rs` and `crates/mu-cli/src/config_verb.rs`: the verb `mu world input`, `mu world show` with script files, and the new line of the reload.
- `crates/mu-cli/tests/workspace_boundary.rs`: only `mu-core` names `mlua`.
- `crates/mu-proto/proto/mu/v1/portal.proto`: `WorldChangeKind` gets one value, for a world whose scripts a reload applied.
- `crates/mu-core/tests/hook_contract.rs` (new): the contract tests of `Hook`.
- The decision pages `decisions/lua-scripting.md`, `decisions/world-type-profiles.md` and `decisions/telemetry.md`, and the guide `guides/configuration.md`.
- No change to the journal format or to a client.
