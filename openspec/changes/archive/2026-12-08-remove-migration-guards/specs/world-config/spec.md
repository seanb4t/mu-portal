## ADDED Requirements

### Requirement: Where the configuration directory is
The flag `--config <dir>` of `mu server` and of the read verbs of `mu world` SHALL name the configuration directory, then `MU_CONFIG`. An empty `MU_CONFIG` SHALL count as unset. Next comes `mu` under `XDG_CONFIG_HOME`, then `.config/mu` under `HOME`. Each of these two SHALL count only with an absolute path. With none, there SHALL be no directory. A missing directory SHALL hold no worlds and SHALL NOT be an error. If `--config` or `MU_CONFIG` names a missing directory, stderr SHALL name it.

#### Scenario: The flag wins over the environment
- **GIVEN** `MU_CONFIG` is `<dir>/env` with the world `alpha/aria`, and `<dir>/flag` holds the world `beta/bryn`
- **WHEN** the user runs `mu world list --config <dir>/flag`
- **THEN** stdout is `beta/bryn` and a line end
- **AND** the exit status is 0

#### Scenario: The default directory
- **GIVEN** `XDG_CONFIG_HOME` is `<dir>`, `<dir>/mu` holds the world `alpha/aria`, and neither `MU_CONFIG` nor `--config` is given
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: The directory under the home directory
- **GIVEN** `XDG_CONFIG_HOME` is empty, `HOME` is `<dir>`, and `<dir>/.config/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: An empty MU_CONFIG
- **GIVEN** `MU_CONFIG` is empty, `XDG_CONFIG_HOME` is `<dir>`, and `<dir>/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: A relative XDG_CONFIG_HOME
- **GIVEN** the current directory is `<dir>`, `XDG_CONFIG_HOME` is `xdg`, and `<dir>/xdg/mu` holds the world `beta/bryn`
- **AND** `HOME` is `<dir>/home`, and `<dir>/home/.config/mu` holds the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is `alpha/aria` and a line end

#### Scenario: No home directory
- **GIVEN** `MU_CONFIG` and `XDG_CONFIG_HOME` are not set, `HOME` is empty, and the current directory `<dir>` holds `.config/mu` with the world `alpha/aria`
- **WHEN** the user runs `mu world list`
- **THEN** stdout is empty
- **AND** the exit status is 0

#### Scenario: A missing directory
- **WHEN** the user runs `mu world list --config <dir>/none`
- **THEN** stdout is empty
- **AND** stderr names `<dir>/none`
- **AND** the exit status is 0

#### Scenario: A missing default directory
- **GIVEN** `XDG_CONFIG_HOME` is `<dir>`, `<dir>/mu` does not exist, and neither `MU_CONFIG` nor `--config` is given
- **WHEN** the user runs `mu world list`
- **THEN** stdout and stderr are empty
- **AND** the exit status is 0

#### Scenario: The client warns of a missing directory
- **GIVEN** `MU_CONFIG` is `<dir>/none`, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu client --server unix://<dir>/run/s.sock` in a terminal
- **THEN** the top row shows `no worlds`
- **AND** `<dir>/run/server.log` names `<dir>/none`

### Requirement: What the configuration directory holds
The configuration directory SHALL hold `global.toml`, `types/<name>.toml`, `games/<game>.toml` and `characters/<game>/<character>.toml`, and each file SHALL be optional. It can also hold `server.toml` at its top level, the configuration of the server, and the directory `clients`, the configuration of the clients. Neither SHALL make a world or a layer of a world.

#### Scenario: The file of the server
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and a `server.toml` that sets `[telemetry] endpoint = "http://127.0.0.1:4318"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A character named server
- **GIVEN** a directory with `games/alpha.toml` and `characters/alpha/server.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/server`
- **AND** the exit status is 0

#### Scenario: The file of the client
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "hide"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: An unreadable server file leaves world list
- **GIVEN** the test runs as a user that is not root, the directory holds the world `alpha/aria`, and `server.toml` exists with mode 000
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A game named clients
- **GIVEN** a directory with `games/clients.toml` and `characters/clients/aria.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `clients/aria`
- **AND** the exit status is 0

#### Scenario: A bad client layer does not stop the worlds
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "loud"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

## REMOVED Requirements

### Requirement: The configuration directory
**Reason**: The scenario "The client takes the flag" guarded the move of the client configuration to the server. The project has no published release, so no user needs that guard. OpenSpec cannot drop one scenario from a requirement, so the requirement "Where the configuration directory is" replaces this one with the same text and the other scenarios.
**Migration**: None. The project has no published release.

### Requirement: The files of the configuration directory
**Reason**: The scenario "A leftover client.toml" guarded the move of `client.toml` to `clients/global.toml`. The project has no published release, so no user needs that guard. A top `client.toml` is now a stray file, which the scenario "A stray file" covers. OpenSpec cannot drop one scenario from a requirement, so the requirement "What the configuration directory holds" replaces this one with the same text and the other scenarios.
**Migration**: None. The project has no published release.
