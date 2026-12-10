# Spec Delta

## MODIFIED Requirements

### Requirement: A script is a file in the directory of its layer
The scripts of the global layer SHALL be the files `scripts/global/<id>.lua`. The scripts of a user type, a game and a character SHALL be the files `scripts/types/<name>/<id>.lua`, `scripts/games/<game>/<id>.lua` and `scripts/characters/<game>/<character>/<id>.lua`. An id SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. The server SHALL ignore a file under `scripts` whose name starts with `.`, or does not end in `.lua` in any case.

#### Scenario: A script of each layer
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `c`, `g`, `o` and `t`, and `mux-emit` of the built-in type `tinymux`

#### Scenario: A global script with no global file
- **GIVEN** a directory with no `global.toml`, and `scripts/global/a.lua` that adds `!` to each line of input
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`

#### Scenario: Files that are not Lua files
- **GIVEN** the game `alpha` extends `tinymux`
- **AND** the directory `scripts/global` holds `a.lua~`, `notes.txt`, `notes.toml`, `.#a.lua` and `.a.lua.swp`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists one script, `mux-emit`, with the source `built-in tinymux`
- **AND** the exit status is 0

#### Scenario: The edges of an id
- **GIVEN** `scripts/global` holds one file: `10-a_b.lua`, or a file with an id of 64 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

## REMOVED Requirements

### Requirement: A built-in type can hold scripts
**Reason**: Its scenario "No built-in type ships a script" is false once the built-in types ship the command scripts.
**Migration**: The ADDED requirement "A built-in type holds scripts" keeps the other scenarios and states what a built-in type ships.

## ADDED Requirements

### Requirement: A built-in type holds scripts
A built-in type SHALL hold scripts, inside the binary. A world SHALL get the scripts of each built-in type of its type chain, as it gets the scripts of a user type. `mu world show` SHALL name the source `built-in <type>` for such a script. A layer SHALL be able to disable or replace such a script by its id.

#### Scenario: A script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the game `alpha` extends `tinymux`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds the script `t`, and its source is `built-in tinymux`

#### Scenario: A character disables the script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the character `aria` sets `disable = ["t"]`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds no script

#### Scenario: The shipped scripts of a built-in type
- **GIVEN** the game `alpha` extends `rhostmush`, and the directory has no `scripts`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-page` and `mux-emit`, each with the source `built-in rhostmush`, and no other script
