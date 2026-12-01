# Spec Delta

## ADDED Requirements

### Requirement: mu config reload applies the directory
`mu config reload` SHALL ask the server to read and check the configuration directory again. The server SHALL apply the new client layers and the worlds. It SHALL NOT apply a change to `server.toml`, and the command SHALL print one line that says that this change applies at restart. The command SHALL print one line for each bad file to stderr. If every file is good, the exit status SHALL be 0. If a file is bad, it SHALL be 1. The good layers SHALL apply in both cases.

#### Scenario: A reload applies a client layer
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and `<dir>` holds no `clients` directory
- **WHEN** the user writes `echo = "hide"` to `<dir>/clients/global.toml`, runs `mu config reload --server unix://<dir>/s.sock`, and then runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** the exit status of the reload is 0
- **AND** stdout of the show holds `echo = "hide"` with the source `clients/global.toml`

#### Scenario: A reload with a bad layer
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user writes `echo = "show"` to `<dir>/clients/global.toml` and `echo = "loud"` to `<dir>/clients/devices/laptop.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds one line that contains `clients/devices/laptop.toml` and `echo`
- **AND** the exit status is 1
- **AND** `mu config show --server unix://<dir>/s.sock --device laptop` prints `echo = "show"` with the source `clients/global.toml`

#### Scenario: A reload applies a new world
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user writes `extends = "tinymux"`, `host = "localhost"` and `port = 4201` to `<dir>/games/beta.toml`, writes an empty `<dir>/characters/beta/bryn.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stdout holds the line `beta/bryn: added`
- **AND** the exit status is 0
- **AND** an API call on `<dir>/s.sock` lists `alpha/aria` and `beta/bryn`

#### Scenario: A reload with two bad world files
- **GIVEN** a server serves `<dir>` with the worlds `alpha/aria` and `beta/bryn` on `<dir>/s.sock`
- **WHEN** the user writes `port = 0` to `<dir>/characters/alpha/aria.toml` and to `<dir>/characters/beta/bryn.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml` and a line that contains `characters/beta/bryn.toml`
- **AND** the exit status is 1

#### Scenario: A reload with a bad game of two worlds
- **GIVEN** a server serves `<dir>` with the worlds `alpha/aria` and `alpha/ann` on `<dir>/s.sock`, both of the game `alpha`
- **WHEN** the user writes `port = 0` to `<dir>/games/alpha.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds exactly one line that contains `games/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A reload with two stray files
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user creates `<dir>/worlds.toml` and `<dir>/games/Beta.toml`, and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `worlds.toml` and a line that contains `games/Beta.toml`
- **AND** the exit status is 1

#### Scenario: A reload with a bad world file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria` on `<dir>/s.sock`
- **WHEN** the user writes `port = 0` to `<dir>/characters/alpha/aria.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml` and `port`
- **AND** the exit status is 1
- **AND** an API call on `<dir>/s.sock` still lists `alpha/aria`

#### Scenario: A reload with a link to nothing in games
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and then the user adds `<dir>/games/ghost.toml` as a symbolic link to a file that does not exist and writes `echo = "hide"` to `clients/global.toml`
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stderr contains `games/ghost.toml`, and the exit status is 1
- **AND** `mu config show --server unix://<dir>/s.sock --device laptop` prints `echo = "hide"`

#### Scenario: A reload lists a changed server file
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and `<dir>/server.toml` is empty
- **WHEN** the user writes `[telemetry]` to `<dir>/server.toml` and runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `server.toml` and `restart`
- **AND** the exit status is 0

#### Scenario: A second reload lists a changed server file again
- **GIVEN** a server serves `<dir>` on `<dir>/s.sock`, and after the start `<dir>/server.toml` got `[telemetry]` and `mu config reload --server unix://<dir>/s.sock` ran once
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock` again
- **THEN** stdout holds a line that contains `server.toml` and `restart`

#### Scenario: A reload with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu config reload --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and stderr contains `<dir>/s.sock`
- **AND** no file `<dir>/server.log` exists

### Requirement: A reload prints each change of a world
The command SHALL print one line on stdout for each world that the reload changed: `<id>: added`, `<id>: changed, applies at the next connect`, `<id>: removed` or `<id>: removed, stays until it disconnects`. A world with the same values SHALL get no line.

#### Scenario: Each kind of change
- **GIVEN** a server serves `<dir>` with the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, removes `characters/alpha/ann.toml`, adds `characters/alpha/amy.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applies at the next connect`, `alpha/ann: removed` and `alpha/amy: added`

#### Scenario: A change is listed once
- **GIVEN** a reload printed `alpha/amy: added`
- **WHEN** the user runs `mu config reload` again with no change of a file
- **THEN** stdout holds no line that contains `alpha/`

#### Scenario: A comment is no change
- **WHEN** the user adds only a comment line to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** stdout holds no line that contains `alpha/aria`

### Requirement: A bad file keeps the last good world
IF a world has a bad character file, or takes values from a bad `global.toml`, game file or type file, THEN the server SHALL keep the last good configuration of that world, and SHALL add no world that has none. A file or directory that the server cannot read SHALL remove no world. The other worlds SHALL apply.

#### Scenario: A bad character file keeps the world
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, which has the port of a fake game on TCP
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml`, runs `mu config reload`, and then connects `alpha/aria`
- **THEN** the exit status of the reload is 1
- **AND** the fake game gets a connection

#### Scenario: A bad file beside a good change
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml`, adds the good world `beta/bryn`, and runs `mu config reload`
- **THEN** an API call lists `alpha/aria` and `beta/bryn`

#### Scenario: A removed game file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user removes `games/alpha.toml` and runs `mu config reload`
- **THEN** stderr holds a line that contains `characters/alpha/aria.toml`
- **AND** an API call still lists `alpha/aria`

#### Scenario: A bad global file
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user writes `port = 0` to `global.toml`, adds `characters/alpha/amy.toml`, and runs `mu config reload`
- **THEN** an API call lists `alpha/aria` and not `alpha/amy`

#### Scenario: An unreadable character directory
- **GIVEN** the test runs as a user that is not root, and a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user sets the mode of `characters/alpha` to 000 and runs `mu config reload`
- **THEN** the exit status is 1, and an API call still lists `alpha/aria`

### Requirement: Only mu config reload applies the worlds
A write through the API, such as a saved layout, SHALL NOT add, change or remove a world.

#### Scenario: A saved layout leaves the worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then added the good files of `beta/bryn`
- **WHEN** the user runs `mu layout use` with a built-in layout
- **THEN** an API call lists `alpha/aria` and not `beta/bryn`

### Requirement: Each client gets the notice of a bad world
WHEN a reload finds a bad world file, the server SHALL send each attached client a notice that names the file and the field. A client that attaches later SHALL get the notice too, until a reload finds the file good.

#### Scenario: An attached client sees a bad world
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user writes `port = 0` to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** the screen shows a notice with `characters/alpha/aria.toml` and `port`

#### Scenario: A later client sees a bad world
- **GIVEN** a reload found `port = 0` in `characters/alpha/aria.toml`
- **WHEN** the user starts `mu client`
- **THEN** the screen shows a notice with `characters/alpha/aria.toml`

#### Scenario: A good file ends the notice
- **GIVEN** a reload found `port = 0` in `characters/alpha/aria.toml`
- **WHEN** the user fixes the file, runs `mu config reload`, and then starts `mu client`
- **THEN** the screen shows no notice with `characters/alpha/aria.toml`

## REMOVED Requirements

### Requirement: mu config reload reads the directory again
**Reason**: A reload now applies the worlds. The requirement "mu config reload applies the directory" replaces it.
**Migration**: None. The project has no release.
