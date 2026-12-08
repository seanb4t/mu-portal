## ADDED Requirements

### Requirement: A script error names its kind
The attribute `mu.script.error.kind` of `mu.script.errors` SHALL be `bad-name`, `slow-match`, `slow-rule`, `engine-error` or `panicked` for an error of a line rule. It SHALL be `depth`, `rate` or `line-break` for a command that the engine dropped.

#### Scenario: A rule error names its kind
- **GIVEN** a world with the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the game sends the line `[Role Play] hi`
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `bad-name`

#### Scenario: A hook that adds a line break
- **GIVEN** a world with a hook that changes each player line to `say hi`, a line break and `say bye`
- **WHEN** a client sends `hi` to that world
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `line-break`

## MODIFIED Requirements

### Requirement: Metrics of the worlds
The server SHALL count each dropped command in the sum `mu.commands.dropped`. Its attributes SHALL be `mu.world` and `mu.drop.reason`, `depth` or `rate`. It SHALL count each script error in the sum `mu.script.errors`, with `mu.world` and `mu.script.error.kind`. It SHALL count each keepalive line in the sum `mu.keepalive.sent`, with `mu.world`.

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
- **GIVEN** a world on a paused clock with `keepalive.mode = "interval"` and `keepalive.seconds = 60`, connected at the time 0
- **WHEN** the clock reaches 130
- **THEN** the server records 2 in `mu.keepalive.sent` for that world
