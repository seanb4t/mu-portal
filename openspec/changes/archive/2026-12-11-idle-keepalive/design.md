# Design

## Context

See proposal.md for the motivation.

The keepalive today is `Keepalive` in `crates/mu-core/src/world/mod.rs`: a schedule (`idle` or `interval`), a command and the seconds. When the merged table has both halves, `resolve.rs` builds it. The session in `crates/mu-core/src/session.rs` holds one timer for it (`Timer::Keepalive`). `on_keepalive` writes the command with `write_line`, which sets `last_write` of the live phase. The deadline is the latest of the connect, `last_write` and `last_keepalive`, plus the seconds. The session already writes raw bytes with `write_bytes`, and `crates/mu-core/src/telnet.rs` defines `IAC` and `NOP`.

A built-in type is quirks TOML in `crates/mu-core/src/world/types/`. `Quirks` in `crates/mu-core/src/world/layer.rs` is its schema, and it has a table `keepalive` with `command` and `seconds`.

The session holds its scripts only as `Vec<Arc<dyn Hook>>` in its settings. The trait `Hook` in `crates/mu-core/src/script.rs` has `on_game_line`, `on_player_line` and `on_connect`, each with a default. `run_player_hooks` runs the hooks on a player line, and `player_send` turns the result into a `PlayerSend`: a line, a gag, a refusal, or `LineBreak` for a text with a CR or an LF. `LuaHost` in `crates/mu-core/src/lua.rs` is the hook of the Lua scripts. Its `Loaded` holds one input function, so the load keeps only the scripts that call `mu.on_input`. `LuaHost::run` calls `run_with`, which runs the input function of each script that is on, in the run order. It turns each result into an `Outcome` and stops at a drop, a refusal, a held line or a limit. `mu world input` in `crates/mu-cli/src/world.rs` loads a `LuaHost` for one world and runs it on each stdin line. `mu world show` prints each path of `FIELD_PATHS` in `crates/mu-core/src/world/resolve.rs` through `value_of` in `crates/mu-cli/src/world.rs`.

The client draws an event in `on_event` of `crates/mu-tui/src/update.rs`. A player event becomes echo rows, and a system event a system row. The change of #408 gives the echo of a player event the stream `sent`. The constant `SENT` in `crates/mu-config/src/stream.rs` names it, and the layout `default` names `sent` as a quiet stream. This change starts after #408 merges and builds on both.

The facts about the servers come from their sources. A research agent read them on 2026-12-11, from clones of each upstream repository:

- TinyMUX: `IDLE` exists from commit `67ad1cb4`, first in Build-2.13.0.8, and does not reset `last_time` (`mux/src/net.cpp` lines 2971 to 2988 on `master`). Build-2.10.1.12 sends it to `do_command`, so it gives `Huh?` (`mux/src/netcommon.cpp` lines 2936 to 2970). The telnet table drops a NOP (`mux/src/bsd.cpp` lines 2663 to 2733 in 2.10, `mux/src/telnet.cpp` lines 77 to 87 on `master`). `@@` is `CA_PUBLIC` and runs the empty `do_comment` (`mux/src/command.cpp` line 588 and `mux/src/predicates.cpp` lines 1702 to 1709 in 2.10). Each line but `IDLE` sets `last_time`. The default `idle_timeout` is 3600.
- PennMUSH 188p0 and `master`: `IDLE` is a case-sensitive prefix and does not reset the idle time (`src/bsd.c` lines 4175 to 4185 on `master`). `handle_telnet` drops a NOP. `@@` runs the empty `cmd_null` (`src/command.c` line 84, `src/cmds.c` line 1797). The default `idle_timeout` is 0, so no boot.
- RhostMUSH `master` 9ae9a39: a read of the socket sets `last_time` before the parse, so a NOP resets the idle time (`Server/src/bsd.c` line 1084). `@@` runs the empty `do_comment` (`Server/src/command.c` lines 1362 to 1363). The switch `null_is_idle`, off by default, makes a bare `@@` act like `idle` (`Server/src/bsd.c` lines 1207 and 1217, `Server/src/conf.c` line 356). The default `idle_timeout` is 3600.
- Evennia v6.1.0: Twisted 24.11.0 hands a NOP to `unhandledCommand`, which does nothing (`src/twisted/conch/telnet.py` lines 617 to 626). `idle` resets `cmd_last` and not `cmd_last_visible` (`evennia/server/inputfuncs.py` lines 36 to 37 and 88 to 90). The default `IDLE_TIMEOUT` is -1, so no boot.
- AresMUSH v2.16.0: `TelnetNegotiation#handle_input` drops a NOP (`engine/aresmush/telnet_negotiation.rb` lines 28 to 91). `keepalive`, alias `@@`, gives no output and resets `last_activity` (`plugins/login/commands/keepalive_cmd.rb`, `engine/aresmush/client/client.rb` lines 82 to 85). The distributed configuration boots after 300 minutes (`install/game.distr/config/utils.yml` line 7).

These are sources, not documentation, so no task reads a documentation page first. The live game tests of D9 check the facts on the three servers that the project runs.

## Goals / Non-Goals

**Goals:**

- Two timers in one session, with no new task and no new lock.
- One chain model for the input functions and the idle functions, with the same limits and the same off state.
- An anti-idle line that a user can see after the fact, in the stream `sent`.

**Non-Goals:**

- A restart of the timers at a reload (#415).
- A change of the API schema. The anti-idle event is an existing `input` event with the existing source `system`.
- A change of the fake worlds of `mu server --fake-world`. They keep no keepalive and no anti-idle, as `world-sessions` requires.

## Decisions

### D1: The keepalive writes a NOP through `write_bytes`

`Keepalive` keeps only its seconds. `on_keepalive` writes the two bytes `IAC NOP` with `write_bytes` and sets `last_keepalive`. It does not set `last_write`, because `last_write` now means the last line. The keepalive deadline stays the latest of the connect, `last_write` and `last_keepalive`, plus the seconds. A new function `idle_deadline(connected, lasts, seconds)` in `crates/mu-core/src/world/mod.rs` computes it, and the anti-idle deadline of D2 calls it too. So a line and a NOP both start the keepalive time again. The NOP goes past the framer, because the framer encodes text and escapes each `IAC`. The type `Schedule` and the mode `interval` go away. `KeepaliveMode` keeps `idle` and `off`, and serde refuses `interval` as an unknown variant.

Alternative: a TCP keepalive with `SO_KEEPALIVE`. Rejected: its probes do not cross a proxy or a TLS terminator.

### D2: Anti-idle is a second timer with its own clock

A new `AntiIdle` in `crates/mu-core/src/world/mod.rs` holds the mode, an optional command and the seconds. The resolved world always holds one `AntiIdle`, whatever the mode, so `mu world show` can print each field. `AntiIdle::active` gives the command and the seconds only for the mode `idle`. The session reads only `active`. The live phase gets `last_anti_idle`, the time of the last anti-idle deadline. The deadline is `idle_deadline` of the connect, `last_write` and `last_anti_idle`, with the seconds. A NOP does not set `last_write`, so it does not move this deadline. `Timer` gets the variant `AntiIdle`, and `Conn::timer` returns the earlier of the two deadlines. `on_anti_idle` sets `last_anti_idle` first, so that a skip or a Lua error also starts the time again. Then it runs `run_idle_hooks` of D4 over the hooks of its settings, and records the notes as the `Send` path records them. For a line, it writes the line with `write_line`, which sets `last_write`, and records the event (D5). So the anti-idle line also starts the keepalive time again.

Alternative: one timer that picks a NOP or a line. Rejected: the two clocks differ, because a NOP moves one and not the other.

### D3: The configuration has the table `anti_idle`, and the types set its command

`KeepaliveFields` in `crates/mu-core/src/world/layer.rs` loses `command`. A new `AntiIdleFields` holds `mode`, `command` and `seconds`, and merges field by field as `KeepaliveFields` does. `AntiIdleMode` has `off` and `idle`. In `Quirks`, the table `keepalive` gives way to a table `anti_idle` with only `command`. `check.rs` refuses an `anti_idle.command` that is empty or holds a CR or an LF. It also checks `anti_idle.seconds` for its range, with the limit of `keepalive.seconds`. `resolve.rs` gives `keepalive.seconds` the default 60 and `anti_idle.seconds` the default 600, and names the source `default` for each. It refuses `anti_idle.mode = "idle"` with no command, with an error that names the world and `anti_idle.command`. `FIELD_PATHS` loses `keepalive.command` and gains `anti_idle.mode`, `anti_idle.command` and `anti_idle.seconds` after `keepalive.seconds`. `value_of` in `crates/mu-cli/src/world.rs` prints each of them from the `AntiIdle` of the world.

The type files change: `tinymux.toml` sets `anti_idle.command = "@@"` and loses `[keepalive]`. `rhostmush.toml` loses its `[keepalive]` and so gets `@@` from `tinymux`. `evennia.toml` sets `idle`, and `aresmush.toml` sets `keepalive`. `pennmush.toml` does not change.

### D4: `mu.on_idle` reuses the chain of `mu.on_input`

`Hook` gets `on_idle(&self, line: &str, notes: &mut Vec<Note>) -> HookAction`, with a default that passes. `crates/mu-core/src/script.rs` gets `run_idle_hooks(hooks, command, notes) -> PlayerSend`. It runs `run_hooks` with `on_idle`, and gives the result to the pure function `idle_send`. `idle_send` calls `player_send` and then turns an empty line into `Gagged`. So the anti-idle line gets the same `LineBreak` check as a `Send`, and an empty line is a skip. The session and `mu world input --idle` both call `run_idle_hooks`.

`mu.on_idle` registers a second function of the script, beside its input function, with the same load errors. `Loaded` holds an optional input function and an optional idle function. The load keeps a script that registers either one. `run_with` takes the kind of function to call and its arguments. It skips each script that is off or has no function of that kind. `run` calls it for the input functions with the line and the origin. `run_idle` calls it for the idle functions with the line alone. `LuaHost` implements `on_idle` with `run_idle`. A pass keeps the line, a text replaces it, and a drop ends the run with a gag. For an idle function, a refusal becomes a held line with a script error note, because the spec counts it as a Lua error. A limit turns the script off, as for an input function. The input functions and the idle functions share the off state of a script, so a script that is off skips both.

Alternative: a first-wins hook with no chain. Rejected by the owner (clarify.md Q3).

### D5: The journal records the anti-idle line as a system input

`on_anti_idle` records an `EventKind::Input` with `Origin::System` and the text of the line. It records after the write, as the session records a player line, so a failed write makes no event. The input functions do not run on it. A skip makes no event. The event carries the stream `main` on the wire, as each event that is not game text does under `line-rules`.

### D6: The client shows a system input in `sent`

`on_event` in `crates/mu-tui/src/update.rs` treats an input event of the source `system` as an echo: it takes the stream `sent`, as #408 does for a player event. Its rows have the prefix `> ` in the style of `Kind::System`. The `echo` field of the client configuration does not hide it, because that field is about the lines of the user. The quiet stream `sent` of the layout `default` keeps it from a notice.

Alternative: a new event kind or source for anti-idle. Rejected: it changes the API schema and the journal file for one line a few times an hour.

### D7: `mu world input --idle`

`WorldCommand::Input` in `crates/mu-cli/src/world.rs` gets the flag `--idle`. With it, the verb loads the `LuaHost` of the world and calls `run_idle_hooks` once with `anti_idle.command`. It prints the line, or nothing for a gag. It prints the notes on stderr as the input path does. A world with no `anti_idle.command` exits 1 with stderr that names `anti_idle.command`. It reads no stdin. It does not read `anti_idle.mode`, so a user can try a line before turning anti-idle on.

### D8: Two sums of telemetry

`on_keepalive` counts each NOP in `mu.keepalive.sent`, as today. `on_anti_idle` counts each line that the game gets in the new sum `mu.anti_idle.sent`, with `mu.world`. It uses the same target as the other sums of the session.

### D9: Tests, live checks and docs

The tests on a paused clock in `crates/mu-core/tests/connection.rs` decide the timer scenarios. The scripted game of those tests sees raw bytes, so a test can find `IAC NOP` in them. `crates/mu-cli/tests/world_config.rs` decides the configuration scenarios through the built binary. The live tests of `crates/mu-server/tests/live_games.rs` check each anti-idle command on TinyMUX, Evennia and AresMUSH. Each one waits for the `input` event of the anti-idle line, then sends a marker command and waits for its answer. It then requires that no line of the game came between the two. That proves the command gives no output, with no wait on the wall clock.

The configuration guide `docs/src/content/docs/guides/configuration.md` describes `[keepalive]` and `[anti_idle]`, the command of each type, the RhostMUSH NOP and `null_is_idle`, and `mu world input --idle`. The decision page `docs/src/content/docs/decisions/world-type-profiles.md` replaces the keepalive quirk with the anti-idle quirk. Review alone checks the pages.

## Risks / Trade-offs

- [A game behind a proxy that turns `IAC NOP` into text] → No tested server or proxy does it. The user sets `keepalive.mode = "off"`.
- [A RhostMUSH player looks active because of the NOP] → The guide says so. The user can set `keepalive.mode = "off"` on that world.
- [An admin restricts `@@` on a game] → The game answers with an error, and the anti-idle event in `sent` shows its cause. The user replaces the command.
- [A wide `sent` pane fills with anti-idle lines] → At the default of 600 s, it is 6 lines an hour.
- [#408 changes its design before it merges] → D6 depends on the stream `sent` and the quiet streams. The apply of this change starts after #408 merges, and its first task reads the merged code.

## Requirement map

| Requirement | Decision |
|---|---|
| The keepalive keeps an idle world connected | D1, D3 |
| The anti-idle line keeps the game from booting an idle player | D2 |
| The journal records each anti-idle line | D5 |
| Built-in types set only quirks | D3 |
| The tables and arrays of a layer | D1, D3 |
| Each value is in its range | D3 |
| The text of each text field | D3 |
| The connection fields have defaults | D3 |
| Each built-in type sets an anti-idle command | D3 |
| Anti-idle needs a command | D3 |
| The scripts run on each Send and on no other line | D1, D5 |
| A script registers one idle function | D4 |
| The idle functions decide the anti-idle line | D4 |
| The world checks the line of the idle functions | D3, D4, D7 |
| A Lua error in an idle function sends nothing | D2, D4 |
| `mu world input --idle` shows the anti-idle line | D7 |
| The echo of an anti-idle line | D6 |
| Metrics of the worlds | D8 |

## Reuse

- `AntiIdle` and `AntiIdleFields` follow `Keepalive` in `crates/mu-core/src/world/mod.rs` and `KeepaliveFields` in `crates/mu-core/src/world/layer.rs`.
- The anti-idle checks follow `check_keepalive` in `crates/mu-core/src/world/check.rs`, and the defaults follow `reconnect` in `crates/mu-core/src/world/resolve.rs`.
- `on_anti_idle` follows `on_keepalive` in `crates/mu-core/src/session.rs`, and writes the NOP with `write_bytes` there and the bytes of `crates/mu-core/src/telnet.rs`.
- The keepalive and the anti-idle timer share one deadline function, `idle_deadline`.
- `run_idle_hooks` reuses `run_hooks` and `player_send` of `crates/mu-core/src/script.rs`, the path of a `Send`.
- `run` and `run_idle` both call `run_with` in `crates/mu-core/src/lua.rs`, so the off state, the slow call note and the match of each `Outcome` exist once. `mu.on_idle` follows the registration of `mu.on_input`.
- The flag `--idle` follows the input verb in `crates/mu-cli/src/world.rs`.
- The echo of a system input follows the player echo in `crates/mu-tui/src/update.rs`, with `SENT` of `crates/mu-config/src/stream.rs`.
- The type files `crates/mu-core/src/world/types/tinymux.toml`, `crates/mu-core/src/world/types/rhostmush.toml`, `crates/mu-core/src/world/types/evennia.toml` and `crates/mu-core/src/world/types/aresmush.toml` change.

## Invariants

- I1: The keepalive writes only `IAC NOP` and never a line. Enforced: `crates/mu-core/src/session.rs`. Test: `keepalive_idle` in `crates/mu-core/tests/connection.rs`, which requires that the game gets no line but `hello`.
- I2: A NOP never moves the anti-idle deadline. Enforced: `crates/mu-core/src/session.rs`. Test: the scenario "A NOP does not delay the anti-idle line" in `crates/mu-core/tests/connection.rs`.
- I3: The input functions never run on an anti-idle line, and the idle functions never run on a player line. Enforced: `crates/mu-core/src/lua.rs`. Test: `a_script_does_not_see_an_anti_idle_line` and `an_idle_function_does_not_see_a_player_line` in `crates/mu-core/tests/scripts.rs`.
- I4: An anti-idle line in the journal is an `input` event with the source `system`, and no other event has that kind and source. Enforced: `crates/mu-core/src/session.rs`. Test: the scenario "An anti-idle line in the journal" in `crates/mu-core/tests/connection.rs`. The second half: review alone, because no test can list every event that the session can make.
- I5: An anti-idle line is not empty and holds no CR and no LF, whatever the idle functions return. Enforced: `idle_send` in `crates/mu-core/src/script.rs`. Test: the property test `idle_send_gives_one_line_or_nothing` in `crates/mu-core/src/script.rs`, and `an_idle_function_returns_a_line_break` in `crates/mu-core/tests/scripts.rs`.

## Not covered

- A reload does not restart the two timers. #415 holds it.
- PennMUSH and RhostMUSH get no live test, as before. The sources are the evidence for `@@` there.
- A game that boots an idle player before 600 s. The user lowers `anti_idle.seconds`.
