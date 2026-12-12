# Spec Delta

## MODIFIED Requirements

### Requirement: A pass changes only the scripts
A pass SHALL NOT add, remove, connect or disconnect a world. It SHALL NOT change a value of a world other than its scripts. It SHALL NOT change the configuration of a client or report a change of `server.toml`. The scripts of a world SHALL come from the files at the pass. The type chain, the lists of the table `disable` and the login name of those files SHALL apply to the scripts.

#### Scenario: A changed field waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user runs `mu config reload`
- **THEN** stdout holds the line `alpha/aria: changed, applies at the next connect`
- **AND** stdout holds no line `alpha/aria: scripts changed, applied`

#### Scenario: A new world waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds the files of the world `beta/ben`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **THEN** `ListWorlds` does not hold `beta/ben`

#### Scenario: A disable of the TOML file applies with the saved script
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds `!` to each line of input, and `scripts/global/b.lua` adds `.`
- **WHEN** the user sets `disable.scripts = ["a"]` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/b.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`
