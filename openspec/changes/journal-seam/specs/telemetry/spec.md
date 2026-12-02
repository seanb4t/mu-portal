## MODIFIED Requirements

### Requirement: A span for each connection of a world
The server SHALL make one span named `world.connection` for each connection and for each attempt of a world. It SHALL cover the time from the open of the transport to the disconnect of the world. It SHALL carry `mu.world`, and at its end `mu.connection.end`. The value of `mu.connection.end` SHALL be `connect_failed`, `timeout`, `lost`, `journal`, `closed`, `player` or `stopped`. A span that ends with `connect_failed`, `timeout`, `lost` or `journal` SHALL have the status `error`.

#### Scenario: The connection of a fake world
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** the world connects at the start, and the server gets SIGTERM
- **THEN** the collector got one span named `world.connection` with `mu.world` equal to `alpha/aria` and `mu.connection.end` equal to `stopped`

#### Scenario: A connect that fails
- **GIVEN** a server that exports to a fake collector, and a configured world `alpha/aria` with `reconnect.mode = "off"` whose port has no listener
- **WHEN** a client calls `Connect` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `connect_failed` and the status `error`

#### Scenario: The game closes the connection
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client sends `@drop` to `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `closed`, and its status is not `error`

#### Scenario: A connection that is lost
- **GIVEN** a world on a test transport whose writes fail, connected, with a fake collector
- **WHEN** a client sends `hello` to the world
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `lost` and the status `error`

#### Scenario: A connection that the journal ends
- **GIVEN** a connected world `alpha/aria` with a fake collector, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `journal` and the status `error`

## ADDED Requirements

### Requirement: Metrics of a failing journal
The server SHALL count each failed try of an append in the sum `mu.journal.failures`. It SHALL count each world that the journal halted in the sum `mu.journal.halts`. Both sums SHALL carry `mu.world`.

#### Scenario: Failed tries of an append
- **GIVEN** a connected world `alpha/aria` that exports to a fake collector, and a journal that fails its next 2 records
- **WHEN** the game sends a line
- **THEN** the server records 2 in `mu.journal.failures` for `alpha/aria`
- **AND** the server records no value of `mu.journal.halts`

#### Scenario: A world that the journal halted
- **GIVEN** a connected world `alpha/aria` that exports to a fake collector, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the server records 1 in `mu.journal.halts` for `alpha/aria`
- **AND** the server records 10 in `mu.journal.failures` for `alpha/aria`, 9 tries of the line and one try of the disconnect
