# Spec Delta

## ADDED Requirements

### Requirement: The server verbs find the server by its URL
`mu server start`, `stop`, `restart` and `status` SHALL take the server URL from `--server`, then `MU_SERVER`, then the default socket, by the rules of `client-bootstrap`. `MU_SOCKET` SHALL NOT change it. A flag of `mu server` before one of these verbs SHALL be a usage error with exit status 2. `mu server` with no verb SHALL serve in the foreground.

#### Scenario: The server flag names the server
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and stdout contains `<dir>/s.sock`

#### Scenario: The socket variable does not count
- **GIVEN** a server serves `<dir>/other.sock`, nothing serves the default socket, and `MU_SOCKET` is `<dir>/other.sock`
- **WHEN** the user runs `mu server status`
- **THEN** the exit status is 3

#### Scenario: No verb serves in the foreground
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with no verb
- **THEN** that process serves `<dir>/s.sock` and does not exit

#### Scenario: A flag before a verb
- **WHEN** the user runs `mu server --socket <dir>/s.sock stop`
- **THEN** the exit status is 2
- **AND** no file `<dir>/s.sock` exists

### Requirement: mu server status reports the server
WHEN a server answers, `mu server status` SHALL write its process id and socket path, its version line and the version line of `mu`, its configuration directory and the count of connected worlds, one line each with no control character, and exit 0. IF nothing listens on the socket, THEN it SHALL write that no server runs and exit 3. IF something listens and gives no good answer, THEN it SHALL write an error to stderr and exit 1.

#### Scenario: A running server
- **GIVEN** a server with the configuration directory `<dir>/conf` and two fake worlds serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout contains `running`, the process id of the server, `<dir>/s.sock`, the version line twice, `<dir>/conf` and `2 connected of 2`
- **AND** the exit status is 0

#### Scenario: No server
- **GIVEN** no file `<dir>/s.sock` exists
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout contains `not running` and `<dir>/s.sock`
- **AND** the exit status is 3

#### Scenario: A stale socket file
- **GIVEN** `<dir>/s.sock` is a socket file that no process serves
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** the exit status is 3

#### Scenario: A listener that does not answer
- **GIVEN** a test listens on `<dir>/s.sock`, accepts each connection and never answers
- **WHEN** the user runs `mu server status --server "unix://<dir>/s.sock?connect_wait=0.2"`
- **THEN** stderr contains `<dir>/s.sock`
- **AND** the exit status is 1

### Requirement: Status says if the server runs this build
`mu server status` SHALL write `same` when the binary file of the server at its start and the binary file of `mu` have the same size and modification time, `different` if not, and `unknown` if either file could not be read.

#### Scenario: The same binary
- **GIVEN** a server and `mu` run from the same file
- **WHEN** the user runs `mu server status`
- **THEN** stdout holds a line that contains `build` and `same`

#### Scenario: A file that cannot be read
- **WHEN** `status` renders with no size and time for a binary
- **THEN** the line `build` holds `unknown`

#### Scenario: A newer binary
- **GIVEN** a server runs from a copy of `mu`, and the user then runs a copy with a later modification time
- **WHEN** the newer copy runs `server status`
- **THEN** stdout holds a line that contains `build` and `different`

### Requirement: mu server start starts a background server
WHEN nothing listens on the socket, `mu server start` SHALL start `mu server` for it in the background, with its `--config` if given, wait until it answers, write its process id and exit 0. The new server SHALL write to `server.log` next to the socket. IF it does not answer in the `connect_wait` time, THEN `start` SHALL name the log on stderr and exit 1.

#### Scenario: Start with no server
- **GIVEN** nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock`
- **THEN** the exit status is 0, and stdout contains the process id of the new server
- **AND** an API call on `<dir>/run/s.sock` succeeds after `start` exits
- **AND** the file `<dir>/run/server.log` exists

#### Scenario: Start with a configuration directory
- **GIVEN** `<dir>/conf` holds the world `alpha/aria`, and nothing serves `<dir>/run/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock --config <dir>/conf`
- **THEN** an API call on `<dir>/run/s.sock` lists `alpha/aria`

#### Scenario: The new server cannot start
- **GIVEN** `<dir>/conf` holds a world file with a bad value
- **WHEN** the user runs `mu server start --server unix://<dir>/run/s.sock --config <dir>/conf`
- **THEN** stderr contains `<dir>/run/server.log`
- **AND** the exit status is 1

### Requirement: Start leaves a running server alone
IF a server already answers on the socket, THEN `mu server start` SHALL start nothing, write that a server is already running, with its process id, and exit 0. WHERE the command gave `--config`, the message SHALL also say that the flag was not applied.

#### Scenario: A server is already running
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/s.sock`
- **THEN** stdout contains `already running` and the process id of that server
- **AND** the exit status is 0

#### Scenario: A flag that is not applied
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server start --server unix://<dir>/s.sock --config <dir>/other`
- **THEN** stdout contains `--config` and `not applied`

### Requirement: mu server stop stops the server
WHEN a server answers, `mu server stop` SHALL ask it to stop, wait until it released its socket, write the process id of the stopped server and exit 0. The server SHALL stop as it does on a signal. IF nothing listens on the socket, THEN `stop` SHALL write that no server runs and exit 0.

#### Scenario: Stop a running server
- **GIVEN** a server with no worlds serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stdout contains the process id of the server, and the exit status is 0
- **AND** the server process exits with status 0
- **AND** no file `<dir>/s.sock` exists

#### Scenario: Stop with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and stdout contains `no server`

### Requirement: Stop and restart protect live worlds
IF a world is not disconnected and the command has no `--force`, THEN `mu server stop` and `mu server restart` SHALL change nothing, name each such world and `--force` on stderr, and exit 1. WHERE the command has `--force`, it SHALL go ahead. A server SHALL accept one stop or restart, and SHALL refuse a later one. A refused request SHALL NOT count.

#### Scenario: Stop with a connected world
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stderr contains `alpha/aria` and `--force`, and the exit status is 1
- **AND** `alpha/aria` stays connected

#### Scenario: Restart with a connected world
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** stderr contains `alpha/aria` and `--force`, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A world that waits to reconnect
- **GIVEN** a world of the server waits for its next attempt
- **WHEN** the user runs `mu server stop --server unix://<dir>/s.sock`
- **THEN** stderr names that world, and the exit status is 1

#### Scenario: A second request during a restart check
- **GIVEN** the check of a restart still runs
- **WHEN** a client asks the server to stop
- **THEN** the server refuses the stop

#### Scenario: Stop with force
- **GIVEN** a server with the connected fake world `alpha/aria` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server stop --force --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and no file `<dir>/s.sock` exists

### Requirement: mu server restart runs the server again
WHEN a restart is accepted, the server SHALL stop as on a signal and then run its command name again, with the same arguments, environment, working directory, process id and stderr. `mu server restart` SHALL wait until the new server answers, write its process id and exit 0. IF nothing listens on the socket, THEN it SHALL start nothing, write an error that names `mu server start`, and exit 1.

#### Scenario: A restart keeps the process and the flags
- **GIVEN** a foreground server with `--fake-world alpha/aria=env:PW` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --force --server unix://<dir>/s.sock`
- **THEN** the exit status is 0
- **AND** the server instance id changes, and the process id does not
- **AND** the stderr of the first server gets a second serving line
- **AND** the new server lists `alpha/aria`

#### Scenario: A restart reads the configuration again
- **GIVEN** a server serves `<dir>` with no worlds, and the user then adds the world `alpha/aria` to `<dir>`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** an API call lists `alpha/aria`

#### Scenario: Restart with no server
- **GIVEN** nothing serves `<dir>/s.sock`
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** stderr contains `mu server start`, and the exit status is 1
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A started server follows its link
- **GIVEN** `mu server start` ran from the link `<dir>/mu`, and the user then points the link at a newer copy
- **WHEN** the user runs `mu server restart`
- **THEN** the new run is the newer copy, and `mu server status` from it shows `same`

#### Scenario: The command is gone after the check
- **GIVEN** a server accepted a restart, and the file at its command name is then removed
- **WHEN** the server tries to run it
- **THEN** the server writes the command name to its log and exits 1

### Requirement: A signal wins over a restart
IF SIGTERM or SIGINT arrives after a restart is accepted and before the server runs its command again, THEN the server SHALL exit 0 and not run again.

#### Scenario: A signal during a restart
- **GIVEN** a server accepted a restart and did not yet run its command again
- **WHEN** the server process gets SIGTERM
- **THEN** the server exits with status 0 and does not run again

### Requirement: A restart checks before it drops anything
BEFORE it stops anything, the server SHALL run its command name with its arguments in a check mode that reads the configuration and opens no socket and no world. The check SHALL fail if a configuration directory that the server read at its start is gone. IF the check fails or takes 4 seconds, THEN the server SHALL keep running unchanged, and `mu server restart` SHALL write the reason to stderr and exit 1.

#### Scenario: A bad world file refuses the restart
- **GIVEN** a server serves `<dir>`, and the user then writes a bad value to a world file of `<dir>`
- **WHEN** the user runs `mu server restart --force --server unix://<dir>/s.sock`
- **THEN** stderr names the file, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A bad program at the command path refuses the restart
- **GIVEN** a server runs from the link `<dir>/mu`, and the user then points the link at a program that exits 1
- **WHEN** the user runs `mu server restart --server unix://<dir>/s.sock`
- **THEN** the exit status is 1, and the server keeps serving

#### Scenario: A check that does not end
- **GIVEN** a server runs from the link `<dir>/mu`, and the user then points the link at a program that does not exit
- **WHEN** the user runs `mu server restart --server "unix://<dir>/s.sock?connect_wait=20"`
- **THEN** the exit status is 1, and the server keeps serving

#### Scenario: The configuration directory is gone
- **GIVEN** a server read the directory `<dir>/conf`, and the user then moved it away
- **WHEN** the user runs `mu server restart --force`
- **THEN** stderr says that the directory is gone, and the exit status is 1
- **AND** the server instance id does not change

#### Scenario: A restart after a refused one
- **GIVEN** a restart was refused for a bad world file, and the user then repaired the file
- **WHEN** the user runs `mu server restart`
- **THEN** the exit status is 0, and the server instance id changes

#### Scenario: A reason with control characters
- **GIVEN** a world file whose bad value holds ESC
- **WHEN** the user runs `mu server restart`
- **THEN** stderr holds no ESC byte

#### Scenario: The check opens nothing
- **GIVEN** a server serves `<dir>/s.sock` with a world that connects at the start
- **WHEN** the check mode runs with the same arguments
- **THEN** it exits 0, the game gets no new connection, and the first server keeps serving

### Requirement: A restart brings the worlds back
AFTER a restart, each world that was not disconnected SHALL connect again, and each world that was disconnected SHALL stay disconnected, whatever its `autoconnect` says. A world that is new to the server SHALL follow its `autoconnect`. A world that the configuration no longer holds SHALL be ignored. IF the record of the worlds does not parse, THEN the server SHALL warn and follow `autoconnect`.

#### Scenario: A world connected by hand comes back
- **GIVEN** a world without `autoconnect` that the user connected
- **WHEN** the user restarts the server with `--force`
- **THEN** the world connects again

#### Scenario: A world that waits comes back
- **GIVEN** a world that waits for its next attempt
- **WHEN** the user restarts the server with `--force`
- **THEN** the new server tries to connect that world

#### Scenario: A world disconnected by hand stays down
- **GIVEN** a world with `autoconnect` that the user disconnected
- **WHEN** the user restarts the server
- **THEN** the world stays disconnected

#### Scenario: A new world follows autoconnect
- **GIVEN** the user adds a world with `autoconnect` to the directory of a running server
- **WHEN** the user restarts the server
- **THEN** the new world connects

#### Scenario: A bad record
- **WHEN** the server starts with `MU_RESTART_WORLDS` set to `alpha/aria=sideways`
- **THEN** stderr holds a warning that names `MU_RESTART_WORLDS`
- **AND** `alpha/aria` follows its `autoconnect`

#### Scenario: A removed world
- **GIVEN** a connected world whose file the user removes
- **WHEN** the user restarts the server with `--force`
- **THEN** the server starts and does not list that world
