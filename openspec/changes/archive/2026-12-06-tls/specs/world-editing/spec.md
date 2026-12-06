# Spec Delta

## MODIFIED Requirements

### Requirement: mu world add writes a new world
`mu world add <game>/<character>` SHALL ask the server to add the world. WHEN `games/<game>.toml` does not exist, the server SHALL write it with `host`, `port` and `extends`, and with `tls.enabled` from `--tls` or `--tls=false` if given. The server SHALL write `characters/<game>/<character>.toml`. If the flags give a login, the file SHALL hold `login.name` and `login.secret`. The command SHALL print each path that it wrote, then `<id>: added`, and exit with status 0.

#### Scenario: A world on a new game
- **GIVEN** a server serves `<dir>/conf`, which holds no world, on `<dir>/s.sock`
- **WHEN** the user runs `mu world add alpha/aria --server unix://<dir>/s.sock --host mux.example.org --port 4201 --tls --type tinymux --login-name Aria --secret env:ARIA_PW`
- **THEN** stdout is the lines `games/alpha.toml`, `characters/alpha/aria.toml` and `alpha/aria: added`
- **AND** `mu world show alpha/aria --config <dir>/conf` shows `host = "mux.example.org"`, `port = 4201` and `enabled = true` under `tls` with the source `games/alpha.toml`, and `name = "Aria"` and `secret = "env:ARIA_PW"` with the source `characters/alpha/aria.toml`
- **AND** `<dir>/conf/games/alpha.toml` holds `extends = "tinymux"`
- **AND** the exit status is 0

#### Scenario: A world with no login
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** the exit status is 0, and `mu world show alpha/aria --config <dir>/conf` shows no login

#### Scenario: The new world joins the list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world add beta/bryn` on its socket with `--host b.example.org --port 4000 --type tinymux`
- **THEN** `ListWorlds` holds `alpha/aria` and `beta/bryn`, and `beta/bryn` is `disconnected`

#### Scenario: A new game with TLS off
- **GIVEN** a server serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux --tls=false`
- **THEN** the exit status is 0, and `<dir>/conf/games/alpha.toml` holds `enabled = false` in the table `tls`

### Requirement: An add reuses an existing game
WHEN the file `games/<game>.toml` exists, the add SHALL NOT write it. A game flag SHALL be accepted when it equals the value that the world gets from its layers without the flag. For `--type`, that value is the `extends` of the game file. IF a game flag differs from that value, THEN the call SHALL fail and write nothing. Its error SHALL name `games/<game>.toml` and the field.

#### Scenario: A second character on a game
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world add alpha/ann` on its socket with no game flag
- **THEN** stdout is the lines `characters/alpha/ann.toml` and `alpha/ann: added`
- **AND** `games/alpha.toml` holds what it held

#### Scenario: A game flag with the same value
- **GIVEN** `games/alpha.toml` sets `host = "mux.example.org"` and `port = 4201`
- **WHEN** the user runs `mu world add alpha/ann` with `--host mux.example.org --port 4201`
- **THEN** the exit status is 0, and `games/alpha.toml` holds what it held

#### Scenario: A game flag with another value
- **GIVEN** `games/alpha.toml` sets `port = 4201`
- **WHEN** the user runs `mu world add alpha/ann` with `--port 4202`
- **THEN** stderr names `games/alpha.toml` and `port`
- **AND** `characters/alpha/ann.toml` does not exist
- **AND** the exit status is 1

#### Scenario: A type flag with another value
- **GIVEN** `games/alpha.toml` sets `extends = "tinymux"`
- **WHEN** the user runs `mu world add alpha/ann` with `--type evennia`
- **THEN** stderr names `games/alpha.toml` and `extends`, and the exit status is 1

#### Scenario: A flag that equals a value from a type
- **GIVEN** `types/secure.toml` sets `extends = "tinymux"`, and `global.toml` sets `tls.enabled = true`, and `games/alpha.toml` sets `extends = "secure"` with no `tls`
- **WHEN** the user runs `mu world add alpha/ann` with `--tls`
- **THEN** the exit status is 0, and `games/alpha.toml` holds what it held
