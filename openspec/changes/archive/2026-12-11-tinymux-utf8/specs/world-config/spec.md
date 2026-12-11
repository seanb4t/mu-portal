## MODIFIED Requirements

### Requirement: A layer names its parent with extends
A game file SHALL name its type with `extends`. A user type file can name another type with `extends`. The value SHALL be the name of a built-in type or of a user type. A type with no `extends` SHALL come right after `global.toml`. `global.toml` and a character file SHALL NOT hold `extends`. An unknown name, a game with no `extends` and a loop SHALL each be an error that names the files.

#### Scenario: A user type extends a built-in type
- **GIVEN** `types/rp.toml` sets `extends = "tinymux"` and `columns = 78`, and the game `alpha` sets `extends = "rp"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `charset = "utf-8"` on a line that names `built-in tinymux`, and `columns = 78`

#### Scenario: An unknown type
- **GIVEN** the game `alpha` sets `extends = "nosuch"`
- **OR** `types/rp.toml` sets `extends = "nosuch"`, and no game extends `rp`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file that sets it and `nosuch`
- **AND** the exit status is 1

#### Scenario: A game with no type
- **GIVEN** `games/alpha.toml` has no `extends`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `extends`
- **AND** the exit status is 1

#### Scenario: A loop of types
- **GIVEN** `types/a.toml` sets `extends = "b"`, and `types/b.toml` sets `extends = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/a.toml` and `types/b.toml`
- **AND** the exit status is 1

#### Scenario: A type that extends itself
- **GIVEN** `types/a.toml` sets `extends = "a"`, and the game `alpha` sets `extends = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/a.toml`
- **AND** the exit status is 1

#### Scenario: A character that names a parent
- **GIVEN** `characters/alpha/aria.toml` sets `extends = "beta"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `extends`
- **AND** the exit status is 1

### Requirement: Built-in types set only quirks
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template`, `keepalive.command` and `keepalive.seconds`. With `extends`, it can name another built-in type, whose quirks it then gets where it sets none. It can also hold scripts. The types `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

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

### Requirement: The quirks of the built-in types
The built-in type `tinymux` SHALL set `charset = "utf-8"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`. The types `tinymux` and `aresmush` SHALL set `line_break = "%r"`, and `evennia` SHALL set `line_break = "|/"`. A name of a character set SHALL match with no regard to case.

#### Scenario: The character set of the TinyMUX family
- **GIVEN** the games `alpha`, `beta` and `gamma` extend `tinymux`, `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` on a line that names `built-in tinymux`

#### Scenario: A game overrides the character set of its type
- **GIVEN** the game `alpha` extends `tinymux` and sets `charset = "iso-8859-1"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `charset = "iso-8859-1"` on a line that names `games/alpha.toml`

#### Scenario: The line break of each built-in type
- **GIVEN** the games `alpha`, `beta` and `gamma` extend `tinymux`, `aresmush` and `evennia`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** stdout shows `line_break = "%r"` for `alpha` and `beta`, and `line_break = "|/"` for `gamma`

#### Scenario: A game overrides the line break of its type
- **GIVEN** the game `alpha` extends `tinymux` and sets `line_break = "%R"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `line_break = "%R"`
