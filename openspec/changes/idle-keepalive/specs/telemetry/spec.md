## MODIFIED Requirements

### Requirement: Metrics of the worlds
The server SHALL count each dropped command in the sum `mu.commands.dropped`. Its attributes SHALL be `mu.world` and `mu.drop.reason`, `depth` or `rate`. It SHALL count each script error in the sum `mu.script.errors`, with `mu.world` and `mu.script.error.kind`. It SHALL count each keepalive NOP in the sum `mu.keepalive.sent`, with `mu.world`. It SHALL count each anti-idle line that the game gets in the sum `mu.anti_idle.sent`, with `mu.world`.

#### Scenario: A command past the depth limit
- **GIVEN** a world with the depth limit of 8, and a handler that answers each event of the world with one `Echo`
- **WHEN** a client sends one line, so that the chain of `Echo` commands passes the depth 8
- **THEN** the server records 1 in `mu.commands.dropped` with `mu.drop.reason` equal to `depth`
- **AND** it records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `depth`

#### Scenario: A command over the rate
- **GIVEN** a world with a paused clock and the rate limit of 20 commands in each second
- **AND** a handler that sends 25 commands for one event
- **WHEN** the engine handles the 25 commands
- **THEN** the server records 5 in `mu.commands.dropped` for that world, with `mu.drop.reason` equal to `rate`
- **AND** it records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `rate`

#### Scenario: Commands at the rate
- **GIVEN** a world with a paused clock and the rate limit of 20 commands in each second
- **AND** a handler that sends 20 commands for one event
- **WHEN** the engine handles the 20 commands
- **THEN** the server records no value of `mu.commands.dropped` for that world

#### Scenario: The keepalive lines
- **GIVEN** a world on a paused clock with `keepalive.mode = "idle"` and `keepalive.seconds = 60`, connected at the time 0
- **WHEN** the clock reaches 130
- **THEN** the server records 2 in `mu.keepalive.sent` for that world

#### Scenario: The anti-idle lines
- **GIVEN** a world on a paused clock with `keepalive.mode = "off"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **WHEN** the clock reaches 130
- **THEN** the server records 2 in `mu.anti_idle.sent` for that world
- **AND** it records no value of `mu.keepalive.sent` for that world
