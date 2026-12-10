## MODIFIED Requirements

### Requirement: A reload prints each change of a world
The command SHALL print one line on stdout for each world that the reload changed: `<id>: added`, `<id>: changed, applies at the next connect`, `<id>: scripts changed, applied`, `<id>: removed` or `<id>: removed, stays until it disconnects`. A world with the same values and the same scripts SHALL get no line. A script that a pass of the watcher of the scripts already applied SHALL get no line.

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

#### Scenario: A changed script
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied`
- **AND** stdout holds no line with `applies at the next connect`

#### Scenario: A script and a field
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied` and `alpha/aria: changed, applies at the next connect`
