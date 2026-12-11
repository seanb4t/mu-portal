## MODIFIED Requirements

### Requirement: The keepalive keeps an idle world connected
A world with `keepalive.mode = "idle"` SHALL send the telnet bytes `IAC NOP` each time `keepalive.seconds` pass with no write to the game. Each write to the game, a line or a NOP, SHALL start that time again. With `off`, it SHALL send none. At the move of the world to the state `connected`, the time SHALL start. The keepalive SHALL send no game line. The journal SHALL NOT record a NOP.

#### Scenario: Idle
- **GIVEN** a world on a paused clock with `keepalive.mode = "idle"` and `keepalive.seconds = 60`, connected and logged in at the time 0
- **WHEN** a client sends `hello` at the time 30, and the clock reaches 200
- **THEN** the game gets the bytes `IAC NOP` at the times 90 and 150, and at no other time
- **AND** the game gets no line but `hello`

#### Scenario: Interval
- **GIVEN** the game `alpha` sets `keepalive.mode = "interval"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.mode`
- **AND** the exit status is 1

#### Scenario: Off
- **GIVEN** the same world with `keepalive.mode = "off"`
- **WHEN** the clock reaches 200
- **THEN** the game gets no `IAC NOP`

#### Scenario: The journal holds no keepalive
- **GIVEN** the world with `keepalive.mode = "idle"` after the clock reached 200
- **WHEN** a test reads the journal of the world
- **THEN** the journal holds no event with a time after 30

#### Scenario: No keepalive before the login
- **GIVEN** a world on a paused clock with a login, `keepalive.seconds = 1`, and a fake game that sends one line each half second
- **WHEN** the world connects
- **THEN** the first bytes that the game gets are the login line, 10 seconds after the connect

## ADDED Requirements

### Requirement: The anti-idle line keeps the game from booting an idle player
A world with `anti_idle.mode = "idle"` SHALL send the anti-idle line each time `anti_idle.seconds` pass with no line written to the game. Each line written to the game, the anti-idle line included, SHALL start that time again. A NOP SHALL NOT start it again. With `off`, the world SHALL send no anti-idle line. At the move of the world to the state `connected`, the time SHALL start. The requirement "The idle functions decide the anti-idle line" of `lua-scripts` gives the line.

#### Scenario: Anti-idle after a send
- **GIVEN** a world on a paused clock with `keepalive.mode = "off"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** a client sends `hello` at the time 30, and the clock reaches 1300
- **THEN** the game gets `@@` at the times 630 and 1230, and at no other time

#### Scenario: A NOP does not delay the anti-idle line
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** the clock reaches 700
- **THEN** the game gets `@@` at the time 600 and no other line

#### Scenario: The anti-idle line starts the keepalive time again
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 90`, connected at the time 0
- **WHEN** the clock reaches 200
- **THEN** the game gets `IAC NOP` at the times 60 and 150
- **AND** the game gets `@@` at the times 90 and 180

#### Scenario: Anti-idle is off by default
- **GIVEN** a world on a paused clock of the type `tinymux`, with no `anti_idle.mode` in any layer, connected at the time 0
- **WHEN** the clock reaches 1300
- **THEN** the game gets no `@@`

#### Scenario: No anti-idle line before the login
- **GIVEN** a world on a paused clock with a login, `anti_idle.mode = "idle"`, `anti_idle.seconds = 1`, and a fake game that sends one line each half second
- **WHEN** the world connects
- **THEN** the first line that the game gets is the login line, 10 seconds after the connect

### Requirement: The journal records each anti-idle line
The journal SHALL record each anti-idle line that the game gets as an `input` event with the source `system` and the text of the line. The input functions of the scripts SHALL NOT run on an anti-idle line. An anti-idle line that the idle functions skip SHALL make no event.

#### Scenario: An anti-idle line in the journal
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 600`, connected at the time 0
- **WHEN** the clock reaches 700, and a test reads the journal of the world
- **THEN** the journal holds one `input` event with the source `system` and the text `@@`, at the time 600

#### Scenario: The input functions do not see an anti-idle line
- **GIVEN** the same world, and `scripts/global/a.lua` refuses every line in its input function
- **WHEN** the clock reaches 700
- **THEN** the game gets `@@` at the time 600
- **AND** the journal holds no script error
