# Spec Delta

## MODIFIED Requirements

### Requirement: Each field is known
Each layer SHALL set only the fields of a world. The connection fields are `host`, `port` and `autoconnect`, and the table `tls`. The display fields are `charset`, `columns` and `rows`. The field `line_break` is the text that the game reads as a line break inside one command. A layer that allows it also sets `extends`. An unknown field, or a value of the wrong type or out of range, SHALL be an error that names the file and the field.

#### Scenario: An unknown field
- **GIVEN** the game `alpha` sets `hots = "mux.example.org"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `hots`
- **AND** the exit status is 1

#### Scenario: A port out of range
- **GIVEN** the game `alpha` sets `port = 70000`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `port`
- **AND** the exit status is 1

#### Scenario: A template with no password
- **GIVEN** the game `alpha` sets `login.template = "connect {login}"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `login.template`
- **AND** the exit status is 1

#### Scenario: The case of a character set
- **GIVEN** the games `alpha`, `beta` and `gamma` set `charset` to `ISO-8859-1`, `iso-8859-1` and `utf-8`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

#### Scenario: A character set that the engine cannot read
- **GIVEN** the game `alpha` sets `charset = "koi8-r"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `charset`
- **AND** the exit status is 1

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `reconnect` and `tls`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. The arrays SHALL be `rules`, `scripts` and `disable`. An unknown field of a table, or a value of the wrong type, SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

### Requirement: A shared plugin layer cannot set the connection
A layer from a shared plugin source SHALL NOT set `host`, `port`, `tls.enabled`, `tls.pin`, `autoconnect`, `login.name`, `login.secret` or `login.template`. Such a layer SHALL be an error that names the source and the field.

#### Scenario: A plugin sets a field of the connection
- **GIVEN** a layer from a shared plugin source named `colors` that sets one field of this list: `host = "evil.example.org"`, `port = 4201`, `tls.enabled = true`, `tls.pin = "<fingerprint>"`, `autoconnect = true`, `login.name = "Eve"`, `login.secret = "env:EVE_PW"` or `login.template = "page eve={password}"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and the field

#### Scenario: A plugin sets a preference
- **GIVEN** a layer from a shared plugin source named `colors` that sets `columns = 72`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer after the game
- **THEN** the resolved world has `columns = 72`

## ADDED Requirements

### Requirement: A pin turns TLS on
IF a world has a `tls.pin` and no layer sets `tls.enabled`, THEN TLS SHALL be on for the world. The source of `tls.enabled` SHALL then be the file of the pin, and the server SHALL log a warning. IF a layer sets `tls.enabled = false` and the world has a `tls.pin`, THEN the configuration SHALL be an error that names `tls.pin` and that layer.

#### Scenario: A pin with no enabled
- **GIVEN** the character `alpha/aria` sets `tls.pin`, and no layer sets `tls.enabled`
- **WHEN** the configuration resolves `alpha/aria`
- **THEN** TLS is on for `alpha/aria`, and the source of `tls.enabled` is `characters/alpha/aria.toml`

#### Scenario: A pin with TLS off
- **GIVEN** `global.toml` sets `tls.enabled = false`, and the character `alpha/aria` sets `tls.pin`
- **WHEN** the configuration resolves `alpha/aria`
- **THEN** the resolution fails with an error that names `tls.pin` and `global.toml`
