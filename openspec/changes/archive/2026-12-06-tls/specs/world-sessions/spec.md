# Spec Delta

## MODIFIED Requirements

### Requirement: Worlds connect at the start or on request
At the start of the server, each fake world and each configured world with `autoconnect = true` SHALL connect. Each other configured world SHALL start in the state `disconnected`, and `Connect` SHALL connect it. A world with a login SHALL wait for its login moment before it sends the login.

#### Scenario: Two worlds connect
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** a client calls `ListWorlds` after both connect events
- **THEN** the reply holds `alpha/aria` and `beta/bryn`, each in the state `connected`

#### Scenario: A configured world waits
- **GIVEN** a server with the fake world `beta/bryn` and a configuration that holds the world `alpha/aria`, with no `autoconnect`
- **WHEN** a client calls `ListWorlds` after the connect event of `beta/bryn`
- **THEN** the reply holds `alpha/aria` in the state `disconnected` and `beta/bryn` in the state `connected`

#### Scenario: A configured world that connects at the start
- **GIVEN** a fake game on TCP, and a configuration that holds the world `alpha/aria` with its host and port and `autoconnect = true`
- **WHEN** the server starts
- **THEN** the stream holds a connect event for `alpha/aria` with no call of `Connect`

#### Scenario: A configured world connects on request
- **GIVEN** a fake game on TCP, and a configuration that holds the world `alpha/aria` with its host and port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the call succeeds, and the stream holds a connect event for `alpha/aria`

#### Scenario: A failed connect at the start
- **GIVEN** a server with the fake world `beta/bryn`, and a configuration that holds the world `alpha/aria` with `autoconnect = true`
- **AND** the secret of `alpha/aria` names an environment variable that is not set
- **WHEN** a client calls `ListWorlds` after the connect event of `beta/bryn`
- **THEN** the server started
- **AND** the reply holds `alpha/aria` in the state `disconnected` and `beta/bryn` in the state `connected`
