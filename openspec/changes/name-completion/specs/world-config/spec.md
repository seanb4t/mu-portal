## MODIFIED Requirements

### Requirement: Built-in types set only quirks
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template`, `anti_idle.command`, `names.commands` and `names.patterns`. With `extends`, it gets each quirk that it does not set from another built-in type. It can hold scripts. The types `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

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
- **THEN** for each game, stdout shows `charset = "utf-8"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls` and `names`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`. `anti_idle` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. `names` holds `commands` and `patterns`. The arrays SHALL be `rules` and `disable`. An unknown field or a wrong type SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"`, `keepalive.mode = "interval"`, `anti_idle.mode = "always"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A keepalive command
- **GIVEN** the game `alpha` sets `keepalive.command = "IDLE"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.command`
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

#### Scenario: A wrong names table
- **GIVEN** the game `alpha` sets `names.commands = "page"`, `names.patterns = [1]` or `names.words = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

### Requirement: A script is a file in the directory of its layer
The scripts of the global layer SHALL be the files `scripts/global/<id>.lua`. The scripts of a user type, a game and a character SHALL be the files `scripts/types/<name>/<id>.lua`, `scripts/games/<game>/<id>.lua` and `scripts/characters/<game>/<character>/<id>.lua`. An id SHALL be 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`. The server SHALL ignore a file under `scripts` whose name starts with `.`, or does not end in `.lua` in any case.

#### Scenario: A script of each layer
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `c`, `g`, `o` and `t`, and `mux-emit`, `mux-page` and `mux-whisper` of the built-in type `tinymux`

#### Scenario: A global script with no global file
- **GIVEN** a directory with no `global.toml`, and `scripts/global/a.lua` that adds `!` to each line of input
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`

#### Scenario: Files that are not Lua files
- **GIVEN** the game `alpha` extends `tinymux`
- **AND** the directory `scripts/global` holds `a.lua~`, `notes.txt`, `notes.toml`, `.#a.lua` and `.a.lua.swp`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, each with the source `built-in tinymux`, and no other script
- **AND** the exit status is 0

#### Scenario: The edges of an id
- **GIVEN** `scripts/global` holds one file: `10-a_b.lua`, or a file with an id of 64 characters `a`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0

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
- **THEN** stdout lists the scripts `mux-emit` and `mux-page` with the source `built-in rhostmush`, `mux-whisper` with the source `built-in tinymux`, and no other script

## ADDED Requirements

### Requirement: The lists of the table names
`names.commands` and `names.patterns` SHALL be lists of at most 32 texts. A command SHALL have 1 to 32 characters. It SHALL hold no space, no control character, no `,`, no `=` and no double quote, and SHALL NOT start with `/`. A pattern SHALL be a regex in the syntax of a line rule, and SHALL have a group 1. A value that breaks one of these rules SHALL be an error that names the file and the field. With no layer that sets a list, the list SHALL be empty.

#### Scenario: The edges of a command
- **GIVEN** the game `alpha` sets `names.commands` to a list of one of these texts: `+finger`, 32 letters `é`, an empty text, 33 letters `é`, `a b`, `a,b`, `a=b`, `a"b`, `/page`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first two texts
- **AND** for each other text, stderr names `games/alpha.toml` and `names.commands`, and the exit status is 1

#### Scenario: A bad pattern
- **GIVEN** the game `alpha` sets `names.patterns` to a list of one of these texts: `^(`, `^Bob pages`, and an empty text
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `names.patterns`
- **AND** the exit status is 1

#### Scenario: The edges of a list
- **GIVEN** the game `alpha` sets `names.commands` or `names.patterns` to a list of 0, 32 or 33 good items
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 items
- **AND** for 33 items, stderr names `games/alpha.toml` and the field, and the exit status is 1

### Requirement: A later layer replaces a list of names
IF a later layer sets `names.commands` or `names.patterns`, THEN its list SHALL replace the whole list of the layers before it. `mu world show` SHALL print each of the two lists under `names`, with the source of the layer that gave it.

#### Scenario: A game with its own commands
- **GIVEN** the game `alpha` extends `tinymux` and sets `names.commands = ["page", "+finger"]`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `commands` is exactly `page` and `+finger`, with the source `games/alpha.toml`
- **AND** `patterns` has the source `built-in tinymux`

#### Scenario: A character with no name commands
- **GIVEN** the game `alpha` extends `tinymux`, and `characters/alpha/aria.toml` sets `names.commands = []`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `names`, `commands` is an empty list, with the source `characters/alpha/aria.toml`

### Requirement: Each built-in type sets its name commands
The type `tinymux` SHALL set `names.commands` to `p`, `page`, `w` and `whisper`. The types `pennmush` and `rhostmush` SHALL get them from `tinymux`. `evennia` SHALL set `p`, `page`, `w` and `whisper`. `aresmush` SHALL set `p`, `page`, `pm` and `tell`.

#### Scenario: The name commands of each type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** `names.commands` of each world is the list of its type, and for `beta` and `gamma` it has the source `built-in tinymux`

### Requirement: The patterns of TinyMUX find a sender
The type `tinymux` SHALL set `names.patterns`, so that the server finds the sender of a page and of a spoken whisper in the default format of TinyMUX, also for a page to several characters. A pose in a page SHALL give the first word of the pose.

#### Scenario: Lines of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Jo Ann pages: hi: you`, `To Aria, Dave, and Carol, Bob pages: hi`, `From afar, Bob waves.`, `From afar, Bob's eyes close.`, `From afar, to Aria and Carol: Bob waves.` and `Bob whispers “hi”`
- **THEN** the names are `Jo Ann` for the first line and `Bob` for each other line

#### Scenario: Other lines of TinyMUX
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Long distance to Bob: Aria waves`, `You paged Bob with ‘hi’`, `Bob whispers something to Ann.`, `Bob says, “Carol pages: hi”`, `[Public] Bob pages: hi` and `You sense danger.`
- **THEN** no line has a name

### Requirement: The patterns of PennMUSH find a sender
The type `pennmush` SHALL set `names.patterns`, so that the server finds the sender of a page and of a whisper in the default format of PennMUSH, also with an alias after the name or for several receivers. A pose SHALL give its first word.

#### Scenario: Lines of PennMUSH
- **GIVEN** the game `alpha` extends `pennmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi`, `Bob (b) pages: hi`, `Bob pages Aria and Carol: hi`, `From afar, Bob waves.`, `From afar (to Aria, Carol), Bob (b) waves.`, `Bob whispers: hi`, `Bob whispers to Aria and Carol: hi`, `You sense: Bob waves.` and `Ann says, "Bob pages: hi"`
- **THEN** the last line has no name, and the name of each other line is `Bob`

### Requirement: The patterns of RhostMUSH find a sender
The type `rhostmush` SHALL set `names.patterns`, so that the server finds the sender of a page, of a page with no text and of a spoken whisper in the default format of RhostMUSH, also with an alias after the name or for several receivers. A pose in a page SHALL give its first word.

#### Scenario: Lines of RhostMUSH
- **GIVEN** the game `alpha` extends `rhostmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi`, `Bob(b) pages: hi`, `(To: Aria(a), and Carol(c)) Bob(b) pages: hi`, `From afar, Bob(b)'s here.`, `(To: Aria, Carol) From afar, Bob waves.`, `You sense that Bob(b) is looking for you in The Park`, `Bob whispers "hi"` and `You sense danger.`
- **THEN** the last line has no name, and the name of each other line is `Bob`

### Requirement: The patterns of Evennia and AresMUSH find a sender
The types `evennia` and `aresmush` SHALL set `names.patterns`. On `evennia`, the server SHALL find the sender of a page and of a whisper in the default format. On `aresmush`, it SHALL find the sender of a page in the default format, which is the first word after the list of receivers.

#### Scenario: Lines of Evennia
- **GIVEN** the game `alpha` extends `evennia`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Account Jo Ann pages: Jo Ann waves`, `Bob whispers: "hi"` and `Bob says, "hi"`
- **THEN** the names are `Jo Ann`, `Bob` and none

#### Scenario: Lines of AresMUSH
- **GIVEN** the game `alpha` extends `aresmush`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `<PM> (to Aria) Bob says, "hi"`, `<PM> (to Aria<DND>, Carol<3m>) Bob waves.`, `<PM> (to Aria) Bob's here.` and `Bob says, "hi"`
- **THEN** the last line has no name, and the name of each other line is `Bob`
