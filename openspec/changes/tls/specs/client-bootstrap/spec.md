## MODIFIED Requirements

### Requirement: The server URL
`mu client`, `mu config`, `mu world add`, `mu world remove` and `mu world forget-certificate` SHALL take the URL of the server from the flag `--server`, then from `MU_SERVER`. An empty `MU_SERVER` SHALL count as unset. With neither, the URL SHALL be `unix://` and the default socket path of `mu server`. `MU_SOCKET` SHALL NOT change the URL of a client.

#### Scenario: The server flag wins
- **GIVEN** a server serves `<dir>/flag.sock`, nothing serves `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/flag.sock --device laptop`
- **THEN** the exit status is 0

#### Scenario: The server variable
- **GIVEN** a server serves `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: An empty server variable
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>`, `mu server` with no `--socket` serves, and `MU_SERVER` is the empty string
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: The default
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>`, `mu server` with no `--socket` serves, and neither `MU_SERVER` nor `--server` is given
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 0

#### Scenario: MU_SOCKET does not count
- **GIVEN** `XDG_RUNTIME_DIR` is `<dir>/run`, a server serves `<dir>/other.sock`, nothing serves the default socket, and `MU_SOCKET` is `<dir>/other.sock`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** the exit status is 1, and stderr names the default socket path

#### Scenario: The server variable for a world verb
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria` on `<dir>/env.sock`, and `MU_SERVER` is `unix://<dir>/env.sock`
- **WHEN** the user runs `mu world remove alpha/aria` with no `--server`
- **THEN** stdout is `alpha/aria: removed` and a line end, and the exit status is 0
