# Design

## Context

See proposal.md for the reason and the scope. These facts of the code shape the design:

- `crates/mu-core/src/script.rs` holds the trait `Hook` and `HookAction` with `Pass`, `Change` and `Gag`. `run_hooks` runs the hooks of a world on one line. The binary registers no hook.
- `crates/mu-core/src/session.rs` calls `run_hooks` for each `Command::Send`, after it replaces the line breaks. The login line and the keepalive line go to `write_line` with no hook.
- `Request::Replace` gives a session a new `Settings` value, and the session takes it at its next connect.
- `crates/mu-core/src/world/snapshot.rs` keeps only the `.toml` files and the files under `clients/`. `crates/mu-core/src/world/dir.rs` maps the path of a TOML file to a layer.
- `ResolvedWorld.scripts` holds the entries of the TOML array `scripts`. Nothing reads them.
- `crates/mu-core/src/rules.rs` has the guard of the line rules: a private trait measures each match, and a match of more than 250 ms turns its rule off.
- `mu-tui` does not depend on `mu-core`. The allowlist is in `crates/mu-cli/tests/workspace_boundary.rs`.

## Goals / Non-Goals

**Goals:**

- A script cannot stop the session of its world, read a file, start a process or read a secret.
- The Lua host is one implementation of `Hook`. The session knows no Lua.
- The check of a script takes its text and not a path, so that a later API call can use the same check.
- The dry run and the session run the same code on a line.

**Non-Goals:**

- A watcher of the script files, a raw send, and scripts for the built-in types. See proposal.md.
- A limit that a world can set.
- A Lua state that survives a change of the scripts.

## Decisions

### D1: `mlua` with Lua 5.4 from source, in `mu-core` only

The workspace gets `mlua` with the features `lua54`, `vendored` and `send`. `vendored` builds Lua from C source, as `rusqlite` builds SQLite with `bundled`. `send` makes the Lua state `Send` and `Sync`, which `Hook` asks for. Only `mu-core` depends on it. The boundary test refuses `mlua` in each other crate.

The host is the module `crates/mu-core/src/lua.rs`. The session and the dry run of `mu-cli` call it through `mu-core`.

Rejected: a crate `mu-lua`. It adds a seam between two crates that have one user each. Rejected: Luau or LuaJIT. The decision page chose stock Lua 5.4. Rejected: `piccolo`. It is not complete for Lua 5.4.

### D2: A script is a file of the snapshot and a part of its layer

The snapshot also keeps the Lua files under the top directory `scripts`. A Lua file has a name that ends in `.lua`, in any case, and that does not start with `.`. The snapshot keeps no other file of that directory. A new function `script_key_of` beside `key_of` in `dir.rs` maps `scripts/global/<id>.lua` to the global layer, and the three other forms to their layers. It gives a `ConfigError` for a name that is not an id. It gives the same error for a path in no layer directory, and for a layer that has no file. The global layer needs no `global.toml`.

`LayerFields.scripts` becomes a list of `ScriptFile` with `id`, `path` and `text`. The TOML field `scripts` leaves the layer structs, so the parser refuses it as an unknown field. `check_ids` still refuses a rule and a script with one id in a layer, and names the layer file.

An error of a Lua file is an error of its layer, so the requirement "A bad file keeps the last good world" covers it. A Lua file with no layer is an error of no world, as a TOML file with an unknown path is today.

A script file that is not UTF-8 text is kept, and fails at its load.

Rejected: a `[[scripts]]` entry that names a file. The owner asked for drop-in directories, and an entry is a second place that must agree with the file. Rejected: an error for a hidden file such as `.#a.lua`. Editors make these files, and an error in `scripts/global` blocks the reload of every world.

### D3: The resolver accumulates, then sorts into the run order

`accumulate` in `crates/mu-core/src/world/resolve.rs` keeps its logic for the scripts: merge order, a replacement in the place of the inherited entry, and `disable`. Each script keeps the layer of the entry that first held its place. After the accumulation, the resolver sorts the scripts by the rank of that layer and then by the bytes of the id. The ranks are: character 0, game 1, global 2, the type of the game 3, and one more for each type after it in the chain.

`ResolvedWorld.scripts` holds `Script` values with `id`, `origin` and `text`, in the run order. `mu world show` prints them in that order with their sources.

The equality of two worlds splits in two: the values with the rules, and the scripts. The reload needs both answers.

Rejected: a sort in the Lua host. Then `mu world show` and the host can disagree.

### D4: A built-in type holds scripts in the binary

Each entry of `BUILT_IN_TYPES` in `crates/mu-core/src/world/builtin.rs` gets a list of scripts, each an id and a text from `include_str!`. The list is empty for each type in this change. `built_in_layers` puts the scripts into the layer of the type with the origin `LayerOrigin::BuiltIn`. `resolve` takes its layers as an argument, so a test gives it a built-in layer with a script.

### D5: One Lua state for a world, and one environment for each script

`LuaHost::load(world)` makes one state with `Lua::new_with` and the libraries `string`, `table`, `math` and `utf8`. It takes `dump` out of `string`. It then makes a base table from an allow list. The list holds the four libraries and these base names:

- `assert`, `error`, `pcall` and `xpcall`
- `ipairs`, `next`, `pairs` and `select`
- `getmetatable`, `setmetatable`, `rawequal`, `rawget`, `rawlen` and `rawset`
- `tonumber`, `tostring`, `type` and `_VERSION`
 A name that is not in the list is not in a script. So `dofile`, `loadfile`, `load`, `collectgarbage` and `warn` are gone with no code that removes each one.

Each script gets its own environment table. Its metatable reads from the base table, and `_G` is the environment. The environment holds `print` and the table `mu` of that script, so each log line and each registration knows its script. The host loads the text with the mode `ChunkMode::Text`, which refuses bytecode, and with the path of the file as the chunk name.

`mu.on_input` stores the function of its script, and fails on a second call. `mu.refuse(text)` returns a userdata value that the host knows. `mu.world` is a table that the host builds from `ResolvedWorld`: `id`, `game`, `character`, `types` and `login`. `ResolvedWorld` holds the source of a secret, such as `env:NAME`, and not its value. `mu.time()` reads `SystemTime::now()`.

Rejected: one Lua state for each script. The memory limit is for a world, and a later `require` needs one state. Rejected: a deny list of globals. A new Lua release can add a name.

### D6: The limits

The instruction limit uses `Lua::set_hook` with `HookTriggers::every_nth_instruction(1000)`. The host sets a counter to zero before each call and before each load. The hook adds 1000. When the counter passes 1,000,000, the hook returns an error. So a call can run up to 999 instructions more than the limit.

A script can catch that error with `pcall`. So the `pcall` and `xpcall` of the base table are wrappers in Lua around the real functions. After the real function returns an error, the wrapper asks the host for the state of the counter. If the counter is over the limit, the wrapper raises the error again. The hook keeps its error on each trigger after the limit, so a handler of `xpcall` or a `__close` method stops too. A script has no coroutine, so no coroutine can hold a second stack.

The memory limit is `Lua::set_memory_limit` with 16 MiB. An allocation over it fails with the memory error of Lua. A script can catch that error, and the state stays under the limit.

The time limit follows the guard of `rules.rs`. A private trait `Timer` in `lua.rs` runs one call and gives its result with its time. `Stopwatch`, the timer of production, reads `Instant::now()` before and after the call. The public `LuaHost::run` uses `Stopwatch`, and `run_with` takes any `Timer`. A unit test gives a timer that reports a time on purpose. The trait is private, so it is no seam.

The host keeps the set of the scripts that are off behind a `Mutex`. `Hook::on_connect` clears it.

Rejected: a hook on each instruction. It costs one call into Rust for each instruction of each script. Rejected: a thread that stops a slow call. Lua has no safe stop from another thread.

### D7: The hook seam gets a refusal, the origin and notes

`HookAction` gets `Refuse { text }`. `Hook::on_player_line` takes a `PlayerLine` with the text and the `Origin`, and a list of `Note` that it can add to. A `Note` has a kind and a text. The kinds are the five kinds of D11 and the two log levels `debug` and `info`. `Hook` gets `on_connect` with an empty default. `on_game_line` does not change.

`run_hooks` stops at a refusal, as it stops at a gag. A refusal from `on_game_line` counts as a pass.

The session handles the notes of a line before it handles the action. It records each note of an error kind with `script_error`. It writes a `debug` or `info` note to the log of the server with `tracing`. For a refusal, it records one event of the kind `Echo` with the origin `Origin::Script`. The text is the text of the refusal, then `: `, then the line.

`Hook` is a seam, so it gets contract tests in `crates/mu-core/tests/hook_contract.rs`. One generic function takes any `Hook`. It calls both methods with the empty line, a line of 8 KiB and a line with characters of 4 bytes. It does that for each origin, and each call must return. It also makes sure that the same line gives the same action again after `on_connect`. It runs for a hook with the defaults, for a test hook and for a `LuaHost`.

Rejected: a held line as its own action. A held line is a gag with a note. Rejected: a hook that writes to the journal. Then a hook needs the session.

### D8: What each result of an input function does

| Result | The line | The script | Note |
|---|---|---|---|
| nothing or `nil` | goes on | on | none |
| a string | goes on with the new text | on | none |
| `false` | dropped | on | none |
| the value of `mu.refuse` | refused | on | none |
| any other value | held | on | `lua-error` |
| a Lua error | held | on | `lua-error` |
| over the instruction limit | held | off | `lua-limit` |
| a memory error that ends the call | held | off | `lua-limit` |
| more than 250 ms, with any result above | as that result | off | `lua-slow`, after the note of the result |

The text of an error note is the id of the script, the message of Lua with its line number, and the held line. The host cuts a string result with a CR or LF no more than the session does: the session refuses it with `line-break`, as today.

### D9: The log goes through notes

`mu.log.debug`, `mu.log.info`, `mu.log.warn`, `mu.log.error` and `print` add a note to the list of the running call. The host cuts the text at 1024 characters. `warn` and `error` make a `lua-log` note. `print` joins its arguments with a tab, as Lua does.

The session takes one cell of the rate limiter of the world for each `lua-log` note. If the limiter refuses, the session drops the note and calls `rate_drop`, which records at most one `rate` error in each second. The text of `rate_drop` takes the subject as an argument.

A log call at the load of a script adds its note to the notes of the load.

### D10: The load, and the swap at a reload

`LuaHost::load` returns the host and one `lua-load` note for each script that fails. A script that fails is not in the host. The caller decides what a failure means:

- At the start of a session, `crates/mu-server/src/host.rs` builds the host and gives it to `WorldSetup` with the notes. At its start, the session records the notes.
- At a reload, `crates/mu-server/src/store.rs` loads a new host for each world whose scripts differ from the scripts that it serves. With no failure, it sends `Request::Hooks` with the new hooks. The session puts them in its `Settings`, and in its pending `Settings` too. With a failure, it sends only the notes, and it keeps the old scripts as the served scripts. So the next reload loads again and reports again.
- `Request::Replace` of the same reload carries the hooks that are good at that time.

The store builds the host outside the task of the session. A line that arrives before the swap runs on the old state.

`WorldChange` gets `ScriptsApplied`, and `WorldChangeKind` of `crates/mu-proto/proto/mu/v1/portal.proto` gets `WORLD_CHANGE_KIND_SCRIPTS_APPLIED`. A world can be in the list twice: once with `Changed` and once with `ScriptsApplied`. A failed load adds a notice to `Reloaded.failures`. The notice holds the path of the script, and a text with the id of the world and the error. `crates/mu-cli/src/config_verb.rs` prints the new kind, and already prints each failure and exits with 1.

A fake world of `mu server` gets the scripts of the global layer, where it gets the rules of `global.toml`.

Rejected: a swap of one script inside the state. A script can hold values that depend on the old text of another one. Rejected: a new state that leaves out the bad script at a reload. The owner then loses a translator without a reconnect, and lines go to the game with the wrong form.

### D11: The kinds of the script errors

`lua-error`, `lua-limit`, `lua-slow`, `lua-load` and `lua-log` join the values of `mu.script.error.kind`. The table of `docs/src/content/docs/decisions/telemetry.md` gets them. The session passes the kind of a note to `script_error`, which counts it. A refusal and a drop are not errors, and count nothing.

### D12: `mu world input`

`run_input` in `crates/mu-cli/src/world.rs` follows `run_match`. It resolves the world from the directory, loads a `LuaHost`, and frames stdin with `LineFramer`. For each line it calls `on_player_line` with the origin `player`. It prints the line of a pass or a change on stdout. It prints each note and each refusal on stderr, with the id of the script, and the level for a log note. A `lua-load` note makes the exit status 1 after all the lines ran.

It does not apply the `line_break` of the world, and it has no rate limit. Both belong to the session.

### D13: The pages

`docs/src/content/docs/decisions/lua-scripting.md` says today that the scripts of the owner are trusted and run with no limit. The change corrects it: each script has the limits, and the reasons are on the page. `docs/src/content/docs/decisions/world-type-profiles.md` says that a built-in type sets only quirks. It gets the scripts. `docs/src/content/docs/guides/configuration.md` gets the directory `scripts`, the run order, the Lua surface, the limits, the reload and `mu world input`. It loses the array `scripts`.

## Risks / Trade-offs

- [One C function of Lua runs long, such as a pattern match that backtracks] → The count hook does not see it. The time check after the call turns the script off. The memory limit bounds `string.rep`.
- [mlua differs from what D5 and D6 assume] → Task 1.1 reads the documentation of each call before any code, and corrects the design.
- [The wrappers of `pcall` miss a path that catches the stop] → Invariant I3 has a test for each path that Lua 5.4 gives: `pcall`, `xpcall` with a handler, `__close` and `__gc`.
- [A Lua call blocks the task of the session for 250 ms or more] → The line rules run there today, with the same limit.
- [The build needs a C compiler] → It needs one today for SQLite.
- [A bad global script gives one failure for each world] → Each line names its world, so the owner sees the reach.

## Requirement map

| Requirement | Decision |
|---|---|
| A script registers one input function | D5 |
| The input function decides what the game gets | D7, D8 |
| A refused line tells the player why | D7, D8 |
| The scripts run from the character to the built-in type | D3 |
| The scripts run on each Send and on no other line | D7 |
| A script knows its world and the origin of a line | D5, D7 |
| A script gets only the safe libraries | D5 |
| Each script has its own global names | D5 |
| A Lua error holds the line | D8 |
| A call has an instruction limit | D6, D8 |
| The Lua state of a world has a memory limit | D6, D8 |
| A slow call turns the script off | D6, D8 |
| A script that is off skips its lines until it is on again | D6 |
| A script writes to the log through mu.log | D9 |
| Warnings and errors of a script count against the rate | D9 |
| A script reads the time through mu.time | D5 |
| A script that does not load at the start is left out | D10 |
| `mu world input` shows what the game gets | D12 |
| Rules and scripts accumulate | D2, D3 |
| The tables and arrays of a layer | D2 |
| What the configuration directory holds | D2 |
| A script is a file in the directory of its layer | D2 |
| A Lua file with no layer is an error | D2 |
| Show lists the scripts of a world in their run order | D3 |
| A built-in type can hold scripts | D4 |
| A hook can change a line before the journal | D7 |
| A hook can refuse a player line | D7 |
| A changed world takes its settings at the next connect | D10 |
| A fake world takes the rules of global.toml | D10 |
| A reload applies changed scripts to the open session | D10 |
| A changed script that does not load keeps the old scripts | D10 |
| A reload prints each change of a world | D10 |
| A reload reports a script that does not load | D10 |
| A script error names its kind | D11 |

## Reuse

- The Lua runtime is the crate `mlua`, in `Cargo.toml` and `crates/mu-core/Cargo.toml`. The change writes no interpreter and no sandbox of its own.
- `crates/mu-core/src/lua.rs` (new) holds `LuaHost`. It implements `Hook` of `crates/mu-core/src/script.rs`.
- `Timer` and `Stopwatch` follow `Guard` and `Watch` in `crates/mu-core/src/rules.rs`, with the same limit of 250 ms.
- The set of the scripts that are off follows the rules that are off in `crates/mu-core/src/rules.rs`.
- `script_key_of` follows `key_of` in `crates/mu-core/src/world/dir.rs`, and the kept script files follow `kept` in `crates/mu-core/src/world/snapshot.rs`.
- `ScriptFile` in `crates/mu-core/src/world/layer.rs` and `Script` in `crates/mu-core/src/world/mod.rs` take the place of the `toml::Table` entries of the scripts.
- The scripts of a built-in type follow the `include_str!` of the quirks in `crates/mu-core/src/world/builtin.rs`.
- `Request::Hooks` follows `Request::Replace` in `crates/mu-core/src/session.rs`, and the call of the portal follows the one for `Replace` in `crates/mu-core/src/portal.rs`.
- The notes of a log go through the limiter and `rate_drop` of `crates/mu-core/src/session.rs`.
- `WorldChange::ScriptsApplied` follows `WorldChange::Changed` in `crates/mu-server/src/store.rs`, `crates/mu-server/src/service.rs` and `crates/mu-cli/src/config_verb.rs`.
- `run_input` follows `run_match` in `crates/mu-cli/src/world.rs`, with the `LineFramer` of `crates/mu-core/src/framer.rs`.
- `crates/mu-core/tests/hook_contract.rs` (new) follows `crates/mu-core/tests/transport_contract.rs`.
- The session tests go into `crates/mu-core/tests/scripts.rs`, with the helpers of `crates/mu-core/tests/support/mod.rs`.
- The tests of the verb go into `crates/mu-cli/tests/world_input.rs` (new), which follows `crates/mu-cli/tests/world_config.rs`. The tests of the reload go into `crates/mu-cli/tests/world_reload.rs`.

## Invariants

- I1: Only `mu-core` depends on `mlua`. Enforced: `crates/mu-cli/tests/workspace_boundary.rs`. Test: `only_mu_core_names_mlua` in `crates/mu-cli/tests/workspace_boundary.rs`.
- I2: The environment of a script reaches only the names of the allow list, `print` and `mu`. Enforced: `crates/mu-core/src/lua.rs`. Test: `a_script_reaches_only_the_allow_list` in `crates/mu-core/src/lua.rs`, which walks the environment and the base table from Lua.
- I3: A call of the host returns, whatever the script does. Enforced: `crates/mu-core/src/lua.rs`. Test: `no_script_runs_past_the_budget` in `crates/mu-core/src/lua.rs`. It puts an endless loop in the function, inside `pcall` and inside the handler of `xpcall`. It also puts one in a `__close` method and in a `__gc` method.
- I4: A script that is off runs no function until `on_connect` or a new load. Enforced: `crates/mu-core/src/lua.rs`. Test: `a_script_that_is_off_runs_no_function` in `crates/mu-core/src/lua.rs`.
- I5: The table `mu.world` holds exactly five keys, and no value of a secret. Enforced: `crates/mu-core/src/lua.rs`. Test: `the_keys_of_the_world_table` in `crates/mu-cli/tests/world_input.rs`.
- I6: The scripts of a world are in the order of the rank of their layer and then of their id, for any set of layers. Enforced: `crates/mu-core/src/world/resolve.rs`. Test: the proptest `the_run_order_holds_for_any_layers` in `crates/mu-core/src/world/resolve.rs`.
- I7: A reload with a script that does not load leaves the hooks of the session as they were. Enforced: `crates/mu-server/src/store.rs`. Test: `a_syntax_error_in_a_changed_script` and `a_good_change_beside_a_bad_one` in `crates/mu-cli/tests/world_reload.rs`.
- I8: The login line and the keepalive line reach no hook. Enforced: `crates/mu-core/src/session.rs`. Test: `a_script_does_not_see_the_login_line` and `a_script_does_not_see_a_keepalive_line` in `crates/mu-core/tests/scripts.rs`.

## Not covered

- One C function of Lua that runs for a long time. The count hook cannot stop it. The script goes off after the call.
- A script that changes a field of a library table, such as `string.upper`, or the metatable of the strings. The other scripts of that world see the change. All the scripts of a world belong to its owner.
- The memory that a script holds after it goes off. It stays until the next load of the scripts.
- A script that catches the memory error and goes on. The state stays under the limit, and the server records nothing.
- What a script kept in a variable, across a reconnect. The state stays today, and no requirement says so.
- A line that a client sends while a reload loads the new scripts. It runs on the old scripts or on the new ones.
- A real call of more than 250 ms. The tests give the timer a time.
- A build on Windows.
- A script file behind a symbolic link, and a script file of a great size. The rules of the snapshot apply, and this change adds none.
- The held line in the input of a client. #379 puts it back.
