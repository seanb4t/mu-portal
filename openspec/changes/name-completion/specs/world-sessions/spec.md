## MODIFIED Requirements

### Requirement: ListWorlds gives the state of each world
The API call `ListWorlds` SHALL return each world with its id and its state, one of `connecting`, `connected`, `reconnecting` and `disconnected`. A world in the state `reconnecting` SHALL also carry the time of its next attempt. A world with a `line_break` SHALL also carry that text, and a world with none SHALL carry no such field. Each world SHALL also carry its `names.commands`. **BREAKING**: the state `reconnecting` is new, so a client that refuses an unknown state fails on it.

#### Scenario: A world that waits to reconnect
- **GIVEN** a configured world `alpha/aria` in the state `reconnecting`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` in the state `reconnecting`, with a time of the next attempt that is after the call

#### Scenario: The line break of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` with no `line_break`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the line break `%r`
- **AND** the reply holds `beta/bryn` with no line break

#### Scenario: The name commands of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` whose user type sets no `names`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the name commands `p`, `page`, `w` and `whisper`
- **AND** the reply holds `beta/bryn` with no name command

### Requirement: A changed world takes its settings at the next connect
A reload SHALL NOT close the open session of a changed world. Each new setting other than the scripts SHALL apply at its next connect, asked for or automatic. `ListWorlds` SHALL give the line break and the name commands that the open session uses, and a change of them SHALL count as a change of the list of the worlds. The names of an event SHALL come from the same settings.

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

#### Scenario: The name commands of an open session
- **GIVEN** `alpha/aria` is connected with `names.commands = ["page"]`
- **WHEN** the user sets `names.commands = ["tell"]` and runs `mu config reload`
- **THEN** `ListWorlds` gives `page` until the next connect, and `tell` after it

### Requirement: The fake world stands in for a game
The hidden flag `--fake-world <id>=env:<NAME>` of `mu server` SHALL add a fake world. The flag can repeat. The fake world SHALL take the password from the environment variable `<NAME>` and the login name from the character part of the id. A fake world SHALL send its login as soon as it connects. It SHALL have no keepalive, SHALL NOT reconnect, and SHALL have `line_break = "%r"` and the `names` of the type `tinymux`. `mu server --help` SHALL NOT list the flag.

#### Scenario: The flag is hidden
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `fake-world`

#### Scenario: A missing password variable
- **GIVEN** the environment variable `ALPHA_PW` is not set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria=env:ALPHA_PW`
- **THEN** stderr contains `ALPHA_PW`
- **AND** the exit status is 1

#### Scenario: A fake world does not reconnect
- **GIVEN** a server with the fake world `alpha/aria`, connected
- **WHEN** a client sends `@drop` to `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no new connection

#### Scenario: The fake world gets a joined line
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `one` followed by LF and `two` to `alpha/aria`
- **THEN** the stream holds a game event with the text `You say, "one%rtwo"`

### Requirement: The fake world answers like a game
The fake world SHALL greet, accept the login line `connect <login> <password>`, and answer each later line `<text>` with `You say, "<text>"`. On the line `@drop`, it SHALL close the connection. On the line `@line <text>`, it SHALL send `<text>` as it is. It SHALL answer `IAC DO TIMING-MARK` with `IAC WILL TIMING-MARK`, after it answers every line that came before the mark, before and after the login. A mark SHALL NOT count as a line that the game got.

#### Scenario: The fake world answers
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the stream holds a game event with the text `Welcome, aria.`
- **AND** the stream then holds a game event with the text `You say, "hello"`

#### Scenario: The fake world answers a mark in order
- **GIVEN** a connection to the fake game, logged in
- **WHEN** the connection sends the line `one` and then `IAC DO TIMING-MARK`
- **THEN** the connection reads `You say, "one"` and then `IAC WILL TIMING-MARK`
- **AND** the lines that the game got are the login and `one`

#### Scenario: The fake world sends a given line
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `@line Bob pages: hi` to `alpha/aria`
- **THEN** the next game event has the text `Bob pages: hi`
