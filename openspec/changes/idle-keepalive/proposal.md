# Proposal

## Why

The GitHub issue #412 tracks this change, and the change closes it and #426. Today one keepalive sends a game command, such as `IDLE`, after a quiet minute. On TinyMUX before Build-2.13.0.8, `IDLE` is no command, so each quiet minute gives `Huh?`. The Phase 1 acceptance night (#340) found it on a TinyMUX 2.10 game. The type `aresmush` sends nothing, so an idle AresMUSH connection has no keepalive at all (#426).

The sources of the five servers show that one line cannot do both jobs of a keepalive:

- Telnet `IAC NOP` keeps the connection open on each server and shows nothing to the player. TinyMUX, PennMUSH, Evennia and AresMUSH drop it with no change to the idle time. RhostMUSH strips it, but its read of the socket resets the idle time.
- Only a real game command stops the idle boot of a game. TinyMUX boots a player after 3600 s by default, RhostMUSH after 3600 s, and AresMUSH after 300 minutes. `IDLE` on TinyMUX and PennMUSH, and `idle` on RhostMUSH, do not reset the idle time, so they do not stop the boot.
- A silent command that stops the boot exists on each server: `@@` on TinyMUX, PennMUSH and RhostMUSH, `idle` on Evennia, and `keepalive` on AresMUSH.

design.md cites the file and the line of each fact.

## What Changes

- **BREAKING**: The keepalive sends telnet `IAC NOP` and no game line. `[keepalive]` keeps `mode` and `seconds`. The field `keepalive.command` and the mode `interval` go away.
- Each world has a keepalive by default, with `keepalive.mode = "idle"` and `keepalive.seconds = 60`. `keepalive.mode = "off"` turns it off.
- A new table `[anti_idle]` holds `mode`, `command` and `seconds`. With `anti_idle.mode = "idle"`, the world sends the anti-idle line after `anti_idle.seconds` with no line written to the game. The default mode is `off`, and the default of `seconds` is 600.
- **BREAKING**: The built-in types set `anti_idle.command` and no `[keepalive]` table. `tinymux` sets `@@`, and `pennmush` and `rhostmush` get it from `tinymux`. `evennia` sets `idle`, and `aresmush` sets `keepalive`.
- A script can register an idle function with `mu.on_idle`. The idle functions run as a chain, with the contract of the input functions. The chain starts with `anti_idle.command`. An empty line after the chain skips the deadline, and an empty `anti_idle.command` is a configuration error.
- The journal records each anti-idle line as an input event with the source `system`. The client shows it in the stream `sent`, with the mark of a system line.
- `mu world input <world> --idle` prints the anti-idle line that the game gets, with no server.

The configuration guide and the decision page on world type profiles also change, as design.md says. They state the two mechanisms, the default command of each type, and that a NOP resets the idle time on RhostMUSH. No requirement holds the prose, because no test reads a page. Review alone checks it.

Not in this change:

- A reload that restarts the timers of an open connection. Until #415, a changed keepalive or anti-idle takes effect at the next connect, as each other setting does.
- A choice of the anti-idle line from the version of the game. A script can do it with `mu.on_idle`, but mu reads no version.
- The TCP option `SO_KEEPALIVE`. The NOP already crosses each proxy and TLS terminator, because it is data in the stream.
- An anti-idle line before the login. Both timers start at the move of the world to `connected`, as the keepalive does today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-connection`: the keepalive sends `IAC NOP`. A new requirement holds the anti-idle line, its clock and its journal event.
- `world-config`: the tables `keepalive` and `anti_idle`, their defaults and ranges, the quirk fields of the built-in types, and the default `anti_idle.command` of each type. The requirement "A keepalive has both halves" goes away.
- `lua-scripts`: the hook `mu.on_idle`, its chain, its error rule, and `mu world input --idle`.
- `terminal-client`: the client shows an input event of the source `system` in the stream `sent`.
- `telemetry`: `mu.keepalive.sent` counts each NOP, and a new sum `mu.anti_idle.sent` counts each anti-idle line.

## Choices the owner will notice

- Each world now sends a NOP after 60 s with no write. A world that sets nothing gets it, also a world of no type.
- Anti-idle is off for each world until the user sets `anti_idle.mode = "idle"`. The built-in command shows nothing in the game, but the game counts it as activity. So the idle time that other players see stays near zero on TinyMUX, PennMUSH and AresMUSH. On Evennia, `idle` resets only the timeout, not the idle time that others see.
- On RhostMUSH, the NOP alone resets the idle time and stops the boot. A RhostMUSH game with `null_is_idle` on makes `@@` act like `idle`, and then `@@` does not stop the boot.
- The default of `anti_idle.seconds` is 600, under the shortest default boot of the five servers. The range is 1 to 86400, as for `keepalive.seconds`.
- A NOP does not count as a line written to the game. So the anti-idle clock runs on through the NOPs, and a NOP never delays the anti-idle line.
- An anti-idle line counts as a write for the keepalive, as each other line does.
- A Lua error in an idle function sends nothing at that deadline and records the error, as a script error does today. The next deadline tries again.
- `false` from an idle function skips one deadline. The clock starts again from that deadline.
- Untested on CI: the reply of each real server to the NOP and to the anti-idle command. The live games of `mise run test:games` cover TinyMUX, Evennia and AresMUSH, and design.md says what they check.

## Where this differs from the convention of the field

- TinyMUX from Build-2.13.0.8 and PennMUSH offer `IDLE` as the keepalive command of a client. mu does not send it, because older TinyMUX answers `Huh?`, and a NOP does the same job on each server.
- mu splits the two jobs of a keepalive. So a user can keep the connection open and still look idle to the other players.
