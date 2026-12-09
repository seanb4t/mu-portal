# Spec Delta

## MODIFIED Requirements

### Requirement: Rules and scripts accumulate
The array `rules` and the scripts of the layers SHALL accumulate across the layers in merge order. Each rule SHALL have an `id` that is a string. The id of a script SHALL be the name of its file without `.lua`. The array `disable` of a layer SHALL remove each inherited rule or script with an id that it names. An entry with the id of an entry that is still inherited SHALL replace that entry in its place. A `disable` id that names no inherited entry SHALL be an error.

#### Scenario: Entries from each layer
- **GIVEN** `global.toml` has the rule `hl-page`, the game `alpha` has the rule `hl-ooc`, and the character has the rule `hl-aria`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the rules `hl-page`, `hl-ooc` and `hl-aria`, in that order

#### Scenario: A layer disables an inherited rule
- **GIVEN** `global.toml` has the rules `hl-page` and `hl-ooc`, and the character sets `disable = ["hl-ooc"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists only the rule `hl-page`

#### Scenario: A layer replaces an inherited rule
- **GIVEN** `global.toml` has the rule `hl-page` with `pattern = "pages"` and the rule `hl-ooc`, and the game has the rule `hl-page` with `pattern = "pages you"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists `hl-page`, then `hl-ooc`
- **AND** the table of `hl-page` has the line `pattern = "pages you"`, and stdout does not have the line `pattern = "pages"`

#### Scenario: An entry with no id
- **GIVEN** the game `alpha` has a rule with no `id`, or a rule with `id = 1`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `id`
- **AND** the exit status is 1

#### Scenario: A disable with no target
- **GIVEN** the character sets `disable = ["nosuch"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `nosuch`
- **AND** the exit status is 1

#### Scenario: A layer disables an inherited script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input, and the character sets `disable = ["a"]`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi`

#### Scenario: A layer replaces an inherited script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input, and `scripts/games/alpha/a.lua` adds `?`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi?`

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `reconnect` and `tls`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. The arrays SHALL be `rules` and `disable`. An unknown field of a table, or a value of the wrong type, SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

#### Scenario: A scripts array in a layer file
- **GIVEN** the game `alpha` holds the array `scripts` with one entry that has `id = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `scripts`
- **AND** the exit status is 1

### Requirement: What the configuration directory holds
The configuration directory SHALL hold `global.toml`, `types/<name>.toml`, `games/<game>.toml` and `characters/<game>/<character>.toml`, and each file SHALL be optional. It can also hold `server.toml` at its top level, the configuration of the server, and the directory `clients`, the configuration of the clients. Neither SHALL make a world or a layer of a world. It can also hold the directory `scripts`, the Lua scripts of the layers.

#### Scenario: The file of the server
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and a `server.toml` that sets `[telemetry] endpoint = "http://127.0.0.1:4318"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A character named server
- **GIVEN** a directory with `games/alpha.toml` and `characters/alpha/server.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/server`
- **AND** the exit status is 0

#### Scenario: The file of the client
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "hide"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: An unreadable server file leaves world list
- **GIVEN** the test runs as a user that is not root, the directory holds the world `alpha/aria`, and `server.toml` exists with mode 000
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A game named clients
- **GIVEN** a directory with `games/clients.toml` and `characters/clients/aria.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `clients/aria`
- **AND** the exit status is 0

#### Scenario: A bad client layer does not stop the worlds
- **GIVEN** a directory with `games/alpha.toml`, `characters/alpha/aria.toml` and `clients/global.toml` that holds `echo = "loud"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`
- **AND** the exit status is 0

#### Scenario: A game named scripts
- **GIVEN** a directory with `games/scripts.toml`, `characters/scripts/aria.toml` and `scripts/games/scripts/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `scripts/aria`
- **AND** the exit status is 0

### Requirement: Built-in types set only quirks
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template`, `keepalive.command` and `keepalive.seconds`. With `extends`, it can name another built-in type, whose quirks it then gets where it sets none. It can also hold scripts. The types `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

#### Scenario: Each built-in type reads as quirks
- **WHEN** a test reads each built-in type with the schema of the quirk fields, which refuses every other field
- **THEN** each read succeeds

#### Scenario: A global preference is not hidden by a type
- **GIVEN** `global.toml` sets `columns = 100`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `columns = 100`

#### Scenario: A user type with a built-in name
- **GIVEN** a directory with `types/tinymux.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/tinymux.toml` and `tinymux`
- **AND** the exit status is 1

#### Scenario: A built-in type that extends another
- **GIVEN** the games `alpha` and `beta` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "iso-8859-1"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

## ADDED Requirements

### Requirement: A script is a file in the directory of its layer
The scripts of the global layer SHALL be the files `scripts/global/<id>.lua`. The scripts of a user type, a game and a character SHALL be the files `scripts/types/<name>/<id>.lua`, `scripts/games/<game>/<id>.lua` and `scripts/characters/<game>/<character>/<id>.lua`. An id SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. The server SHALL ignore a file under `scripts` whose name starts with `.`, or does not end in `.lua` in any case.

#### Scenario: A script of each layer
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `c`, `g`, `o` and `t`

#### Scenario: A global script with no global file
- **GIVEN** a directory with no `global.toml`, and `scripts/global/a.lua` that adds `!` to each line of input
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`

#### Scenario: Files that are not Lua files
- **GIVEN** the directory `scripts/global` holds `a.lua~`, `notes.txt`, `notes.toml`, `.#a.lua` and `.a.lua.swp`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists no script
- **AND** the exit status is 0

#### Scenario: The edges of an id
- **GIVEN** `scripts/global` holds one file: `10-a_b.lua`, or a file with an id of 64 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

### Requirement: A Lua file with no layer is an error
A Lua file is a file under `scripts` whose name ends in `.lua`, in any case of the letters. Its name SHALL be an id and then `.lua` in small letters. IF it is not, THEN the configuration SHALL have an error that names the file. A Lua file that is in no directory of a layer SHALL be the same error. So SHALL a Lua file of a game, a character or a user type that has no layer file.

#### Scenario: A name that is not an id
- **GIVEN** `scripts/global` holds `Social.lua`, `a b.lua`, `a.LUA` or a file with an id of 65 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file in no layer directory
- **GIVEN** the directory holds `scripts/a.lua`, `scripts/global/lib/a.lua` or `scripts/games/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file of a layer that does not exist
- **GIVEN** the directory holds `scripts/games/beta/a.lua` with no `games/beta.toml`, or `scripts/characters/alpha/bob/a.lua` with no `characters/alpha/bob.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names the file
- **AND** the exit status is 1

#### Scenario: A Lua file for a built-in type
- **GIVEN** the directory holds `scripts/types/tinymux/a.lua`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `scripts/types/tinymux/a.lua`
- **AND** the exit status is 1

### Requirement: Show lists the scripts of a world in their run order
`mu world show <id>` SHALL list each script of the world as an entry of `scripts` that holds its `id`. The entries SHALL be in the run order of the scripts. Each entry SHALL carry its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The run order and the sources
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and its `scripts` hold the ids `c`, `g`, `o` and `t`, in that order
- **AND** the entry of `g` names `scripts/games/alpha/g.lua`

### Requirement: A built-in type can hold scripts
A built-in type SHALL be able to hold scripts, inside the binary. A world SHALL get the scripts of each built-in type of its type chain, as it gets the scripts of a user type. `mu world show` SHALL name the source `built-in <type>` for such a script. A layer SHALL be able to disable or replace such a script by its id.

#### Scenario: A script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the game `alpha` extends `tinymux`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds the script `t`, and its source is `built-in tinymux`

#### Scenario: A character disables the script of a built-in type
- **GIVEN** a test gives the resolver the built-in type `tinymux` with the script `t`, and the character `aria` sets `disable = ["t"]`
- **WHEN** the test resolves the world `alpha/aria`
- **THEN** the world holds no script

#### Scenario: No built-in type ships a script
- **GIVEN** the game `alpha` extends `rhostmush`, and the directory has no `scripts`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists no script
