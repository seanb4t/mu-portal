# Spec Delta

## ADDED Requirements

### Requirement: A remove deletes the scripts of the character
`mu world remove <game>/<character>` SHALL also delete the directory `scripts/characters/<game>/<character>` with each file in it. IF that directory is a link, THEN the server SHALL delete the link, and the directory that it names SHALL stay. The server SHALL NOT delete the scripts of another character.

#### Scenario: Remove a world with scripts
- **GIVEN** a server serves a directory with the worlds `alpha/aria` and `alpha/ann`, and the files `scripts/characters/alpha/aria/a.lua` and `scripts/characters/alpha/ann/a.lua`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** `scripts/characters/alpha/aria` does not exist, and `scripts/characters/alpha/ann/a.lua` exists
- **AND** `mu world list --config <dir>` exits with status 0

#### Scenario: Remove a linked scripts directory
- **GIVEN** `scripts/characters/alpha/aria` is a symbolic link to `<dir>/shared/aria`, which holds `a.lua`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the link does not exist, and `<dir>/shared/aria/a.lua` exists
