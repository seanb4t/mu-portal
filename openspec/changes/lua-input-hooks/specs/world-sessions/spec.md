# Spec Delta

## MODIFIED Requirements

### Requirement: A hook can change a line before the journal
The engine SHALL run each hook of a world on each line from the game and from the player. The hooks run before the event reaches the journal. A hook SHALL pass the line, replace its text, gag it or refuse it. A gagged line SHALL make no event. A gagged player line SHALL not reach the game. A hook can replace a player line with a text that holds CR or LF. Then the line SHALL not reach the game and SHALL make no player event, and the engine SHALL record a script error.

#### Scenario: A hook gags a game line
- **GIVEN** a world with a test hook that gags each game line that contains `spam`
- **WHEN** the game sends `buy spam now` and then `hello`
- **THEN** the journal holds a game event for `hello`
- **AND** no event contains `spam`

#### Scenario: A hook replaces a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with `say hi`
- **WHEN** a client sends `hi`
- **THEN** the game gets the line `say hi`
- **AND** the journal holds a player event with the text `say hi`

#### Scenario: A hook puts a line break in a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with a text that holds LF
- **WHEN** a client sends `hi`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one script error and no player event

#### Scenario: A hook gags a player line
- **GIVEN** a world with a test hook that gags the player line `secret plan`
- **WHEN** a client sends `secret plan`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** no event contains `secret plan`


### Requirement: A changed world takes its settings at the next connect
A reload SHALL NOT close the open session of a changed world. Each new setting other than the scripts SHALL apply at its next connect, asked for or automatic. `ListWorlds` SHALL give the line break that the open session uses.

#### Scenario: A connected world with a new port
- **GIVEN** `alpha/aria` is connected to fake game A
- **WHEN** the user sets the port of fake game B, runs `mu config reload`, and sends a line to `alpha/aria`
- **THEN** game A gets the line, and game B gets no connection
- **AND** after a disconnect and a connect, game B gets a connection

#### Scenario: An automatic reconnect takes the new port
- **GIVEN** `alpha/aria` with reconnect on is connected to fake game A, and a reload set the port of fake game B
- **WHEN** game A closes the connection
- **THEN** game B gets a connection

#### Scenario: The line break of an open session
- **GIVEN** `alpha/aria` is connected with `line_break = "%r"`
- **WHEN** the user sets `line_break = "%n"` and runs `mu config reload`
- **THEN** `ListWorlds` gives `%r` until the next connect, and `%n` after it

#### Scenario: A new port beside a changed script
- **GIVEN** `alpha/aria` is connected to fake game A, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets the port of fake game B, changes the script to add `?`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** game A gets the line `hi?`, and game B gets no connection

### Requirement: A fake world takes the rules of global.toml
If `mu server` runs with `--config <dir>`, each fake world SHALL take the rules of `global.toml` in that directory, after the `disable` of that file. It SHALL also take the scripts of `scripts/global` in that directory. A fake world SHALL take no other field of a layer. A bad rule in `global.toml` SHALL stop the start, as for a configured world.

#### Scenario: A fake world with a rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "[Public] hi"` has the one stream `chat`

#### Scenario: A fake world with no rules
- **GIVEN** `global.toml` has no rule
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "[Public] hi"` has the one stream `main`

#### Scenario: A fake world with a script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `hi` to `alpha/aria`
- **THEN** the game gets the line `hi!`

## ADDED Requirements

### Requirement: A reload applies changed scripts to the open session
WHEN a reload finds that the scripts of a world changed, the server SHALL load the scripts of that world into a new Lua state. IF each script loads, THEN the session SHALL use the new state from its next line on, and the connection SHALL stay open. A reload that changes no script of a world SHALL keep the Lua state of that world.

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

### Requirement: A changed script that does not load keeps the old scripts
IF a script of a world does not load at a reload, THEN the session of that world SHALL keep its Lua state. Each script SHALL stay as it was. The server SHALL record one script error for that world. The text SHALL name the file of the script and the line number of the error.

#### Scenario: A syntax error in a changed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error to `scripts/global/a.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi!`
- **AND** the journal of `alpha/aria` holds one script error that names `scripts/global/a.lua`

#### Scenario: A good change beside a bad one
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds `!` to each line of input, and `scripts/global/b.lua` adds `.`
- **WHEN** the user changes `a.lua` to add `?`, writes a syntax error to `b.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi!.`

#### Scenario: The script loads again after a fix
- **GIVEN** the reload of the scenario "A syntax error in a changed script" ran
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A bad script beside a changed field, after a reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error to the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **AND** the user disconnects `alpha/aria`, connects it again, and sends `hi`
- **THEN** the game gets the line `hi!`

### Requirement: A hook can refuse a player line
WHEN a hook refuses a player line with a text, the line SHALL NOT reach the game and SHALL make no player event. The engine SHALL record one echo event that holds the text. The hooks after it SHALL NOT run on that line. A hook SHALL NOT refuse a line from the game: the engine SHALL treat that as a pass.

#### Scenario: A hook refuses a player line
- **GIVEN** a world with a test hook that refuses the player line `x` with the text `not here`
- **WHEN** a client sends `x`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one echo event that holds `not here`, and no player event

#### Scenario: A hook refuses a line from the game
- **GIVEN** a world with a test hook that refuses each line from the game with the text `no`
- **WHEN** the game sends the line `hello`
- **THEN** the journal holds the game event `hello`, and no echo event
