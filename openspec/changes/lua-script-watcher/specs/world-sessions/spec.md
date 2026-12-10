# Spec Delta

## MODIFIED Requirements

### Requirement: A reload applies changed scripts to the open session
WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua state. IF each script loads, THEN the session SHALL use the new state from its next line on, and the connection SHALL stay open. The journal of that world SHALL then hold one echo event with the source system and the text `scripts changed, applied`. A reload that changes no script of a world SHALL keep the Lua state of that world.

#### Scenario: A changed script with no reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`
- **AND** the game got one connection in all

#### Scenario: A new script and a removed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user removes `a.lua`, adds `scripts/global/b.lua` that adds `?`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload with no change of a script keeps the state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `characters/alpha/aria.toml`, runs `mu config reload`, and sends `x`
- **THEN** the game gets the line `x2`

#### Scenario: A changed script starts with a new state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `scripts/global/a.lua`, runs `mu config reload`, and sends `x`
- **THEN** the game gets the line `x1`

#### Scenario: A world that is not connected
- **GIVEN** `alpha/aria` is disconnected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, runs `mu config reload`, connects `alpha/aria` and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A changed script beside a changed field, after a reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **AND** the user disconnects `alpha/aria`, connects it again, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload that swaps the scripts records a system line
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?` and runs `mu config reload`
- **THEN** the journal of `alpha/aria` holds one echo event with the source system and the text `scripts changed, applied`

#### Scenario: A reload with no change of a script records no system line
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds a comment line to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: A reload that adds a world records no system line
- **GIVEN** a running server, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds the files of the world `beta/ben` and runs `mu config reload`
- **THEN** the journal of `beta/ben` holds no event with the text `scripts changed, applied`

## ADDED Requirements

### Requirement: A saved script applies with no reload
WHEN a file under `scripts/` of the configuration directory changes, the server SHALL make a pass after that path had no change for 300 ms. A pass SHALL swap the scripts of each world whose scripts changed, as a reload does, and the connection SHALL stay open. For each swapped world, the journal SHALL hold exactly one echo event with the source system and the text `scripts changed, applied`. A world whose scripts did not change SHALL record nothing.

#### Scenario: A saved script with no reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`
- **AND** the game got one connection in all
- **AND** the journal of `alpha/aria` holds exactly one event with the text `scripts changed, applied`

#### Scenario: A new script and a removed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user removes `a.lua` and adds `scripts/global/b.lua` that adds `?`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A saved script starts with a new state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `x`
- **THEN** the game gets the line `x1`

#### Scenario: A script of one character
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, and neither has a script
- **WHEN** the user adds `scripts/characters/alpha/aria/a.lua` that adds `?`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi` to each world
- **THEN** the game of `alpha/aria` gets the line `hi?`, and the game of `alpha/bea` gets the line `hi`
- **AND** the journal of `alpha/bea` holds no event with the text `scripts changed, applied`

#### Scenario: A world that is not connected
- **GIVEN** `alpha/aria` is disconnected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and the user connects `alpha/aria` and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A world whose scripts did not change keeps its state
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, `scripts/characters/alpha/aria/a.lua` adds a count of its calls to each line, and a client sent `x` to `alpha/aria`
- **WHEN** the user adds `scripts/characters/alpha/bea/b.lua` that adds `?`
- **AND** the journal of `alpha/bea` holds the echo event `scripts changed, applied`, and a client sends `x` to `alpha/aria`
- **THEN** the game of `alpha/aria` gets the line `x2`
- **AND** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: A configuration directory behind a link
- **GIVEN** `<link>` is a symbolic link to the configuration directory, and a server runs with `--config <link>`
- **AND** `alpha/aria` is connected to a fake game
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua` in the directory
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload after a pass finds no change of a script
- **GIVEN** a pass applied a new `scripts/global/a.lua` to `alpha/aria`
- **WHEN** the user runs `mu config reload`
- **THEN** stdout holds no line `alpha/aria: scripts changed, applied`

### Requirement: A saved script that does not load keeps the old scripts
IF a script of a world does not load at a pass, THEN the session of that world SHALL keep its Lua state. Each script SHALL stay as it was. The server SHALL record one script error for that world that names the file of the script and the line number of the error. The server log SHALL name the world, the file and the error. The world SHALL record no echo event `scripts changed, applied` at that pass.

#### Scenario: A syntax error in a saved script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error on line 2 of `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds a script error, and a client sends `hi`
- **THEN** the game gets the line `hi!`
- **AND** the script error names `scripts/global/a.lua` and the line 2
- **AND** stderr of the server holds a warning that names `alpha/aria` and `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: The script loads after a fix
- **GIVEN** the pass of the scenario "A syntax error in a saved script" ran
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

### Requirement: A pass reports each error once
A pass SHALL NOT load again the scripts of a world that did not load at the last try, if they have the same text. A reload SHALL load them again. A pass SHALL write each error of a file under `scripts/` to the server log, such as a script name that is not valid, if the last pass did not write the same error.

#### Scenario: A save of the script of another world records no error again
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games
- **WHEN** the user writes a syntax error to `scripts/characters/alpha/aria/a.lua`, and the journal of `alpha/aria` holds a script error
- **AND** the user writes a script that adds `?` to `scripts/characters/alpha/bea/b.lua`, and the journal of `alpha/bea` holds the echo event `scripts changed, applied`
- **AND** a client sends `hi` to `alpha/aria`
- **THEN** the journal of `alpha/aria` holds one script error

#### Scenario: A script with a name that is not valid
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games
- **WHEN** the user writes `scripts/characters/alpha/aria/Greet.lua`, and stderr of the server holds a line that names it
- **AND** the user writes a script that adds `?` to `scripts/characters/alpha/bea/b.lua`, and the journal of `alpha/bea` holds the echo event `scripts changed, applied`
- **THEN** stderr of the server holds one line that names `scripts/characters/alpha/aria/Greet.lua`

### Requirement: A pass changes only the scripts
A pass SHALL NOT add, remove, connect or disconnect a world. It SHALL NOT change a value of a world other than its scripts. It SHALL NOT change the configuration of a client or report a change of `server.toml`. The scripts of a world SHALL come from the files at the pass. The type chain, the `disable` lists and the login name of those files SHALL apply to the scripts.

#### Scenario: A changed field waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user runs `mu config reload`
- **THEN** stdout holds the line `alpha/aria: changed, applies at the next connect`
- **AND** stdout holds no line `alpha/aria: scripts changed, applied`

#### Scenario: A new world waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds the files of the world `beta/ben`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **THEN** `ListWorlds` does not hold `beta/ben`

#### Scenario: A disable of the TOML file applies with the saved script
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds `!` to each line of input, and `scripts/global/b.lua` adds `.`
- **WHEN** the user sets `disable = ["a"]` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/b.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

### Requirement: A change of a TOML file starts no pass
A change of a file outside `scripts/` of the configuration directory SHALL start no pass. A change under `scripts/` SHALL start a pass, whatever the name of the file.

#### Scenario: The paths that start a pass
- **WHEN** the watcher reports a change of each of these paths: `characters/alpha/aria.toml`, `global.toml`, `server.toml`, `clients/default.toml`, `scripts/global/a.lua`, `scripts/characters/alpha/aria/b.lua` and `scripts/global/.a.lua.swp`
- **THEN** only the three paths under `scripts/` start a pass

### Requirement: A world that does not resolve at a pass keeps its scripts
IF the files of a world do not resolve at a pass, THEN that world SHALL keep its Lua state. The pass SHALL record nothing in its journal. The other worlds SHALL take their changed scripts. A reload that keeps the last good values of a world SHALL keep the scripts that a pass applied to it.

#### Scenario: A bad character file beside a saved global script
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes an unknown field to `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/bea` holds the echo event `scripts changed, applied`, and a client sends `hi` to each world
- **THEN** the game of `alpha/aria` gets the line `hi!`, and the game of `alpha/bea` gets the line `hi?`
- **AND** stderr of the server holds no line that names `characters/alpha/aria.toml`
- **AND** the configuration of a client holds no notice that names `characters/alpha/aria.toml`

#### Scenario: A world that did not resolve takes its scripts at the next reload
- **GIVEN** the pass of the scenario "A bad character file beside a saved global script" ran
- **WHEN** the user removes the unknown field from `characters/alpha/aria.toml`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** the game of `alpha/aria` gets the line `hi?`

#### Scenario: A reload that keeps a world after a pass
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`, and the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user writes an unknown field to `characters/alpha/aria.toml`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** stdout of the reload holds no line `alpha/aria: scripts changed, applied`
- **AND** the game gets the line `hi?`

### Requirement: A pass leaves a fake world alone
A pass SHALL NOT change the scripts of a fake world.

#### Scenario: A fake world beside a configured world
- **GIVEN** a server runs with `--config <dir>`, the fake world `beta/ben` and the configured world `alpha/aria`
- **AND** both worlds are connected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi` to `beta/ben`
- **THEN** the fake game of `beta/ben` gets the line `hi!`

### Requirement: A server whose watcher cannot start runs on
IF the watcher cannot start, THEN the server SHALL write one warning that names the watcher to its log, and SHALL serve as before. `mu config reload` SHALL still apply a changed script.

#### Scenario: A configuration directory that does not exist
- **WHEN** a server starts with `--config <dir>`, and `<dir>` does not exist
- **THEN** stderr of the server holds one warning that names the watcher of the scripts
- **AND** the server serves `ListWorlds`

#### Scenario: A reload still applies a script with no watcher
- **GIVEN** a server started with `--config <dir>`, and `<dir>` did not exist at the start
- **WHEN** the user makes `<dir>` with the files of `alpha/aria` and `scripts/global/a.lua` that adds `!`, and runs `mu config reload`
- **AND** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout of the second reload holds the line `alpha/aria: scripts changed, applied`

### Requirement: The watcher of the scripts has a setting
`mu server` SHALL take the flag `--script-watch <on|off>` and the variable `MU_SCRIPT_WATCH`. The default SHALL be on, and the flag SHALL win over the variable. IF the setting is off, THEN the server SHALL start no watcher and write no warning about one, and `mu config reload` SHALL still apply a changed script. Any other value SHALL be a usage error with exit status 2.

#### Scenario: The setting off starts no watcher
- **WHEN** a server starts with `--script-watch off` and `--config <dir>`, and `<dir>` does not exist
- **THEN** the server serves `ListWorlds`
- **AND** stderr of the server holds no line that names the watcher of the scripts

#### Scenario: The variable turns the watcher off
- **WHEN** a server starts with `MU_SCRIPT_WATCH=off` and `--config <dir>`, and `<dir>` does not exist
- **THEN** the server serves `ListWorlds`
- **AND** stderr of the server holds no line that names the watcher of the scripts

#### Scenario: The flag wins over the variable
- **WHEN** a server starts with `MU_SCRIPT_WATCH=off`, `--script-watch on` and `--config <dir>`, and `<dir>` does not exist
- **THEN** stderr of the server holds one warning that names the watcher of the scripts

#### Scenario: A bad value of the setting
- **WHEN** the user runs `mu server --script-watch maybe`
- **THEN** the command exits with status 2
