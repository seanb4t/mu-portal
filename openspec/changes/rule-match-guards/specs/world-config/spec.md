## MODIFIED Requirements

### Requirement: Each value is in its range
The range of `port`, `columns` and `rows` SHALL be 1 to 65535. The range of `keepalive.seconds` SHALL be 1 to 86400. The range of `reconnect.initial` SHALL be 1 to 3600, of `reconnect.max` 1 to 86400, and of `reconnect.attempts` 0 to 10000. The range of `match_kib` SHALL be 8 to 32. A value outside its range SHALL be an error that names the file and the field.

#### Scenario: The edges of each range
- **GIVEN** a field of `port`, `columns`, `rows`, `keepalive.seconds`, `reconnect.initial` and `reconnect.max`, and for each field a value at its edges: 0, 1 and the top of its range, and one more than the top
- **AND** the game sets `reconnect.max = 86400` beside each value of `reconnect.initial`
- **WHEN** the user runs `mu world list --config <dir>` with the game `alpha` that sets that field to that value
- **THEN** the exit status is 0 for 1 and the top of the range
- **AND** for 0 and one more than the top, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: The edges of the attempts
- **GIVEN** the game `alpha` sets `reconnect.attempts` to 0, 10000 or 10001
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 10000
- **AND** for 10001, stderr names `games/alpha.toml` and `reconnect.attempts`, and the exit status is 1

#### Scenario: The edges of match_kib
- **GIVEN** the game `alpha` sets `match_kib` to 7, 8, 32 or 33
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 8 and 32
- **AND** for 7 and 33, stderr names `games/alpha.toml` and `match_kib`, and the exit status is 1

## ADDED Requirements

### Requirement: A line rule sees 8 KiB by default
Each layer SHALL accept the field `match_kib`: the count of KiB of a line that a line rule sees. It adds to the fields that the requirement "Each field is known" names. WHERE no layer of a world sets `match_kib`, the world SHALL have `match_kib = 8`. `mu world show` SHALL name the source `default` for it. A layer that sets it SHALL override the layers below it.

#### Scenario: The default of match_kib
- **GIVEN** a world `alpha/aria` whose layers do not set `match_kib`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `match_kib = 8`, and that line names the source `default`

#### Scenario: A character sets match_kib
- **GIVEN** `global.toml` sets `match_kib = 16`, and the character `alpha/aria` sets `match_kib = 24`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `match_kib = 24`, and that line names `characters/alpha/aria.toml`
