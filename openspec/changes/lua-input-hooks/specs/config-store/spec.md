# Spec Delta

## MODIFIED Requirements

### Requirement: A reload prints each change of a world
The command SHALL print one line on stdout for each world that the reload changed: `<id>: added`, `<id>: changed, applies at the next connect`, `<id>: scripts changed, applied`, `<id>: removed` or `<id>: removed, stays until it disconnects`. A world with the same values and the same scripts SHALL get no line.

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
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied`
- **AND** stdout holds no line with `applies at the next connect`

#### Scenario: A script and a field
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied` and `alpha/aria: changed, applies at the next connect`

## ADDED Requirements

### Requirement: A reload reports a script that does not load
IF a script of a world does not load at a reload, THEN the command SHALL print one line on stderr for that world. The line SHALL name the world, the file of the script and the line number of the error. The exit status SHALL be 1. The other changes of the reload SHALL apply.

#### Scenario: A syntax error in a script
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and `scripts/characters/alpha/aria/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error on line 2 of that file, adds the good world `beta/bryn`, and runs `mu config reload`
- **THEN** stderr holds one line that names `alpha/aria`, `scripts/characters/alpha/aria/a.lua` and the line 2
- **AND** stdout holds `beta/bryn: added`, and no line with `scripts changed`
- **AND** the exit status is 1

#### Scenario: A new world with a script that does not load
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`
- **WHEN** the user adds `characters/alpha/amy.toml` and a `scripts/characters/alpha/amy/a.lua` with a syntax error, and runs `mu config reload`
- **THEN** stderr holds one line that names `alpha/amy` and `scripts/characters/alpha/amy/a.lua`
- **AND** stdout holds `alpha/amy: added`
- **AND** the exit status is 1
