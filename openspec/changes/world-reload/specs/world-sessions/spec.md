# Spec Delta

## ADDED Requirements

### Requirement: A reload adds a world
WHEN a reload finds a new world, the server SHALL add it to the list. A new world with `autoconnect = true` SHALL connect. Each other new world SHALL start in the state `disconnected`, and `Connect` SHALL connect it.

#### Scenario: A new world that connects
- **GIVEN** a running server and a fake game on TCP
- **WHEN** the user adds a world with the host and port of the game and `autoconnect = true`, and runs `mu config reload`
- **THEN** the fake game gets a connection

#### Scenario: A new world that waits
- **WHEN** the user adds a world with no `autoconnect`, and runs `mu config reload`
- **THEN** `ListWorlds` holds it in the state `disconnected`

### Requirement: A changed world takes its settings at the next connect
A reload SHALL NOT close or change the open session of a changed world. The new settings SHALL apply at its next connect, asked for or automatic. `ListWorlds` SHALL give the line break that the open session uses.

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

### Requirement: A reload connects a world that turns autoconnect on
WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world. A reload SHALL NOT connect any other existing world.

#### Scenario: Autoconnect turns on
- **GIVEN** the disconnected world `alpha/aria` has no `autoconnect` and the port of a fake game
- **WHEN** the user sets `autoconnect = true` and runs `mu config reload`
- **THEN** the fake game gets a connection

#### Scenario: A world that the user disconnected
- **GIVEN** `alpha/aria` has `autoconnect = true`, and the user disconnected it
- **WHEN** the user changes `columns` of it and runs `mu config reload`
- **THEN** the fake game gets no new connection

#### Scenario: A restart record does not hide the file value
- **GIVEN** `alpha/aria` has `autoconnect = true`, the user disconnected it, and `mu server restart` ran
- **WHEN** the user runs `mu config reload` with no change of a file
- **THEN** `ListWorlds` holds `alpha/aria` in the state `disconnected`

### Requirement: A removed world leaves when it is not connected
WHEN a reload no longer finds the character file of a world, the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect. A `connected` world SHALL stay until it disconnects, SHALL NOT reconnect, and SHALL then leave the list.

#### Scenario: A removed disconnected world
- **WHEN** the user removes the character file of the disconnected world `alpha/aria` and runs `mu config reload`
- **THEN** `ListWorlds` does not hold `alpha/aria`, and `Connect` of it fails with `not_found`

#### Scenario: A removed connected world
- **GIVEN** `alpha/aria` with reconnect on is connected to a fake game
- **WHEN** the user removes its character file and runs `mu config reload`
- **THEN** `ListWorlds` still holds `alpha/aria`, and the game gets a line that the user sends
- **AND** after the game closes the connection, `ListWorlds` does not hold it, and the game gets no new connection

#### Scenario: A removed world that waits to reconnect
- **GIVEN** `alpha/aria` is in the state `reconnecting`
- **WHEN** the user removes its character file and runs `mu config reload`
- **THEN** `ListWorlds` does not hold `alpha/aria`

#### Scenario: A world comes back before it leaves
- **GIVEN** a reload printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user restores the file, runs `mu config reload`, and then disconnects `alpha/aria`
- **THEN** `ListWorlds` still holds `alpha/aria`

### Requirement: A reload leaves a fake world alone
A reload SHALL NOT change or remove a fake world. IF a new configured world has the id of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the id and exit with status 1.

#### Scenario: A configured world with a fake id
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user adds the files of a world `alpha/aria` and runs `mu config reload`
- **THEN** stderr holds a line that contains `alpha/aria`, and the exit status is 1
- **AND** `ListWorlds` holds one `alpha/aria`
- **AND** a second `mu config reload` exits with status 1 and names `alpha/aria` again
