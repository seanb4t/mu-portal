## MODIFIED Requirements

### Requirement: Built-in types set only quirks
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template` and `anti_idle.command`. With `extends`, it can name another built-in type, whose quirks it then gets where it sets none. It can also hold scripts. The types `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

#### Scenario: Each built-in type reads as quirks
- **WHEN** a test reads each built-in type with the schema of the quirk fields, which refuses every other field
- **THEN** each read succeeds

#### Scenario: A global preference is not hidden by a type
- **GIVEN** `global.toml` sets `columns = 100`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `columns = 100`

#### Scenario: A user type with a built-in name
- **GIVEN** a directory with `types/tinymux.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/tinymux.toml` and `tinymux`
- **AND** the exit status is 1

#### Scenario: A built-in type that extends another
- **GIVEN** the games `alpha` and `beta` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect` and `tls`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`. `anti_idle` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. The arrays SHALL be `rules` and `disable`. An unknown field of a table, or a value of the wrong type, SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"`, `keepalive.mode = "interval"`, `anti_idle.mode = "always"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A keepalive command
- **GIVEN** the game `alpha` sets `keepalive.command = "IDLE"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.command`
- **AND** the exit status is 1

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

#### Scenario: A scripts array in a layer file
- **GIVEN** the game `alpha` holds the array `scripts` with one entry that has `id = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `scripts`
- **AND** the exit status is 1

### Requirement: Each value is in its range
The range of `port`, `columns` and `rows` SHALL be 1 to 65535. The range of `keepalive.seconds` and of `anti_idle.seconds` SHALL be 1 to 86400. The range of `reconnect.initial` SHALL be 1 to 3600, of `reconnect.max` 1 to 86400, and of `reconnect.attempts` 0 to 10000. The range of `match_kib` SHALL be 8 to 32. A value outside its range SHALL be an error that names the file and the field.

#### Scenario: The edges of each range
- **GIVEN** a field of `port`, `columns`, `rows`, `keepalive.seconds`, `anti_idle.seconds`, `reconnect.initial` and `reconnect.max`
- **AND** for each field, a value at each of its edges: 0, 1, the top of its range, and one more than the top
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

### Requirement: The text of each text field
`login.name`, `login.template` and `anti_idle.command` SHALL hold no CR and no LF. `anti_idle.command` SHALL NOT be empty. `line_break` SHALL hold 1 to 16 characters and no control character. `login.template` SHALL hold `{password}`. A value that breaks one of these rules SHALL be an error that names the file and the field.

#### Scenario: A line break in a line field
- **GIVEN** the game `alpha` sets one of `login.name`, `login.template` and `anti_idle.command` to a value with a CR or an LF
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: An empty anti-idle command
- **GIVEN** the game `alpha` sets `anti_idle.command = ""`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: The edges of the line break
- **GIVEN** the game `alpha` sets `line_break` to one of these values: an empty text, `%r`, 16 letters `x`, 17 letters `x`, 16 letters `é` and 17 letters `é`
- **AND** the other values are `%` with one of these characters: a tab, an LF, a CR, U+0085 and DEL
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for `%r`, for 16 letters `x` and for 16 letters `é`
- **AND** for each other value, stderr names `games/alpha.toml` and `line_break`, and the exit status is 1

### Requirement: The connection fields have defaults
A world that no layer gives the field SHALL have `autoconnect = false`, `keepalive.mode = "idle"` and `keepalive.seconds = 60`. It SHALL have `anti_idle.mode = "off"` and `anti_idle.seconds = 600`. It SHALL have `reconnect.mode = "backoff"`, `reconnect.initial = 1`, `reconnect.max = 60` and `reconnect.attempts = 30`. `mu world show` SHALL name the source `default` for each of them.

#### Scenario: The defaults
- **GIVEN** a world `alpha/aria` whose layers set none of these fields
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `autoconnect = false`, and `mode = "idle"` and `seconds = 60` under `keepalive`
- **AND** stdout shows `mode = "off"` and `seconds = 600` under `anti_idle`
- **AND** stdout shows `mode = "backoff"`, `initial = 1`, `max = 60` and `attempts = 30` under `reconnect`
- **AND** each of these lines names the source `default`

## ADDED Requirements

### Requirement: Each built-in type sets an anti-idle command
The type `tinymux` SHALL set `anti_idle.command = "@@"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`. The type `evennia` SHALL set `anti_idle.command = "idle"`, and `aresmush` SHALL set `anti_idle.command = "keepalive"`. A layer of the game or of the character can replace the command of its type.

#### Scenario: The anti-idle command of each built-in type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** stdout shows `command = "@@"` under `anti_idle` for `alpha`, `beta` and `gamma`, on a line that names `built-in tinymux`
- **AND** stdout shows `command = "idle"` for `delta` and `command = "keepalive"` for `epsilon`, under `anti_idle`

#### Scenario: A character overrides the anti-idle command of its type
- **GIVEN** the game `alpha` extends `tinymux`, and the character file `alpha/aria.toml` sets `anti_idle.command = "IDLE"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `command = "IDLE"` under `anti_idle`, on a line that names the character file

### Requirement: Anti-idle needs a command
After the merge, a world with `anti_idle.mode = "idle"` SHALL have `anti_idle.command`. A world with that mode and no command SHALL be an error that names the world and `anti_idle.command`. A world with `anti_idle.mode = "off"` needs no command.

#### Scenario: Anti-idle with no command
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field, and the game sets `anti_idle.mode = "idle"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `alpha/aria` and `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: Anti-idle with the command of the type
- **GIVEN** the game `alpha` extends `aresmush`, and the character `alpha/aria` sets `anti_idle.mode = "idle"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `mode = "idle"` and `command = "keepalive"` under `anti_idle`
- **AND** the exit status is 0

## REMOVED Requirements

### Requirement: A keepalive has both halves
**Reason**: The keepalive sends `IAC NOP` and has no command. `keepalive.seconds` has a default, so a keepalive has no missing half. "Anti-idle needs a command" holds the one rule that is left.
**Migration**: None. The project has no published release.
