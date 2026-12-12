# player-names Specification

## Purpose

The server finds the names of players in the pages and the whispers of a world, and gives them to each client with the event. The client keeps them in a list for each world, so that completion can offer them.

## Requirements

### Requirement: A pattern finds the sender of a game line
For each line from the game, the server SHALL try the `names.patterns` of its world in order. The first pattern that matches SHALL decide, and its group 1 is the name. A pattern SHALL see the text of the line with no color codes, up to `match_kib`. The event that a client gets SHALL carry the name in `player_names`. A line with no match SHALL carry no name. A pattern SHALL NOT change the streams of a line.

#### Scenario: The sender of a page
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `@line Bob pages: hi` to `alpha/aria` and reads the stream
- **THEN** the game event `Bob pages: hi` has the one player name `Bob` and the one stream `main`

#### Scenario: A line that only quotes a page
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `Bob pages: hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "Bob pages: hi"` has no player name

#### Scenario: A colored page
- **GIVEN** a world of the type `tinymux` whose game sends `ESC [1m`, `Bob`, `ESC [0m` and ` pages: hi` as one line
- **WHEN** a client reads the stream
- **THEN** the event of the line has the one player name `Bob`

### Requirement: A name has a fixed form
The server SHALL trim the spaces around each name. A name SHALL have 1 to 64 characters, and SHALL hold no control character and none of `,`, `=`, `"`, `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`. The server SHALL leave out a name that breaks one of these rules. If a pattern matches but gives no such name, the line SHALL have no name, and no later pattern SHALL run.

#### Scenario: The edges of a name
- **GIVEN** the game `alpha` sets `names.patterns = ['^<(.*)> ', '^<a(.)']`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `< Bob > x`, `<> x`, `<a,b> x`, `<a=b> x`, `<a"b> x`, `<a[u(b)]> x`, and two lines `<n> x` where `n` is 64 and 65 letters `é`
- **THEN** the part of stdout before the first TAB is `Bob` for the first line and the 64 letters for the seventh line
- **AND** it is empty for each other line

### Requirement: A typed line gives the names of its list
WHEN a line of the player starts with a command of `names.commands` in any case and one or more spaces, and holds a `=` after them, its event SHALL carry the names before the first `=`. If the list holds a double quote, each quoted text is one name, and spaces and commas split the rest. Otherwise commas split the list, or spaces if it holds no comma. The line SHALL be the text that the game got. Each other event that is not a game line SHALL carry no name.

#### Scenario: Three forms of a list
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `page Bob  Ann=hi`, `P Jo Ann, Bob=hi` and `w "Jo Ann" Bob=a=b` to `alpha/aria` and reads the stream
- **THEN** the player events have the names `Bob` and `Ann`, then `Jo Ann` and `Bob`, then `Jo Ann` and `Bob`

#### Scenario: Lines with no list of names
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends `page hello there`, `look Bob=x`, `pages Bob=x`, `page =hi` and `page/noeval Bob=hi` to `alpha/aria` and reads the stream
- **THEN** no player event has a player name

### Requirement: The own character gives no name
The server SHALL leave out of `player_names` each name that equals the login name of the world without double quotes around it, or the character part of its id, in any case. `mu world match --names` SHALL still print such a name.

#### Scenario: A login name with a space
- **GIVEN** the configured world `alpha/jo-ann` of the type `tinymux` with the login name `Jo Ann`, or the same name in double quotes, whose game sent `Jo Ann pages: a` and `Bob pages: b`
- **WHEN** a client reads the stream
- **THEN** the event `Jo Ann pages: a` has no player name, and the event `Bob pages: b` has the one player name `Bob`

#### Scenario: The character part of the id
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `@line Aria pages: a`, types `page ` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

### Requirement: The journal does not store names
The server SHALL find the names of an event when it sends the event to a client, and SHALL NOT write them to the journal. It SHALL use the `names` that `ListWorlds` describes for that world at that moment, for old events too. An event of a world that the server does not hold SHALL carry no name.

#### Scenario: Names after a restart of the server
- **GIVEN** a server with a journal file and the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob pages: hi`
- **WHEN** the server stops and starts again, and a client reads the stream from the first event
- **THEN** the event `Bob pages: hi` has the one player name `Bob`

#### Scenario: A new pattern reads old events
- **GIVEN** the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob beeps you.`
- **WHEN** the user sets `names.patterns = ['^(\w+) beeps you']`, runs `mu config reload` and connects the world again, and a client then reads the stream from the first event
- **THEN** the event `Bob beeps you.` has the one player name `Bob`

#### Scenario: A world that left the configuration
- **GIVEN** the configured world `alpha/aria` of the type `tinymux`, whose game sent `Bob pages: hi`
- **WHEN** the user runs `mu world remove alpha/aria`, and a client then reads the stream from the first event
- **THEN** the event `Bob pages: hi` has no player name

### Requirement: A bad match turns its pattern off
IF a match ends in an error of the engine, such as the backtrack limit, takes more than 250 ms or ends in a panic of the engine, THEN that pattern SHALL give no name for the line, and the next pattern SHALL run. The pattern SHALL be off for the rest of that stream until a connect event of the world. The server SHALL write one warning to its log that names the world and the pattern, such as `names.patterns[0]`. The warning SHALL NOT hold the text of the line.

#### Scenario: A pattern that backtracks too much
- **GIVEN** the game `alpha` sets `names.patterns = ['^(a|aa)+\1b', '^(a)']`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with two stdin lines of 40 letters `a`
- **THEN** stdout has two lines that start with `a` TAB
- **AND** stderr holds one line, which contains `names.patterns[0]` and `backtrack limit`, and the exit status is 0

#### Scenario: The warning of the server
- **GIVEN** a configured world `alpha/aria` with `names.patterns = ['^(a|aa)+\1b']`, whose game sent two lines of 40 letters `a`
- **WHEN** a client reads the stream
- **THEN** the log of the server holds one warning with `alpha/aria` and `names.patterns[0]`
- **AND** the warning does not hold the line

### Requirement: `mu world match --names` shows the name of each line
`mu world match <world> --names --config <dir>` SHALL read stdin as `mu world match` does. For each line, it SHALL print the name that `names.patterns` finds, or nothing, then a TAB, then the line. It SHALL run no line rule. It SHALL print each error of a pattern on stderr and still exit 0. An unknown world or a bad configuration SHALL be an error with the exit status 1.

#### Scenario: One page and one other line
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin lines `Bob pages: hi` and `hello`
- **THEN** stdout is the lines `Bob` TAB `Bob pages: hi` and TAB `hello`
- **AND** the exit status is 0

#### Scenario: A rule does not show
- **GIVEN** `global.toml` has the rule `page` with `pattern = 'pages: '` and `stream = "pages"`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world match alpha/aria --names --config <dir>` with the stdin line `Bob pages: hi`
- **THEN** stdout is the line `Bob` TAB `Bob pages: hi`

### Requirement: The client keeps the names of each world
The client SHALL keep one list of names for each world, the newest first. A name of a new event SHALL move to the front. For an event with several names, the last one SHALL be the first in the list. Two names that differ only in case SHALL be one name, with the spelling of the last game line that gave it. The list SHALL hold at most 1000 names, and the oldest SHALL go first.

#### Scenario: The newest name comes first
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a`, `@line Ann pages: b` and `@line Bob pages: c`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Bob` and `Ann`

#### Scenario: The spelling of the game
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `@line Bob pages: a` and `page bob=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Bob`

#### Scenario: Two names of one line
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `page Bob Ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the rows of the completion menu are `Ann` and `Bob`

#### Scenario: Two worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the game of `beta/bryn` sent `Bob pages: hi`
- **WHEN** the user types `page ` in `alpha/aria` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A new client has the names
- **GIVEN** a server with the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** a second client starts, and the user types `page bo` in it and presses Tab
- **THEN** its editor holds `page Bob`

### Requirement: The words of a known name are one name
IF a list of a line of the player holds no comma and no double quote, and its words, joined with one space each, are a name that the client already holds in any case, THEN the client SHALL take them as that one name. This SHALL also hold if one word is the own character. An Evennia world needs this, because its game gets a name with a space and no mark around it.

#### Scenario: A name with a space on a second page
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Ann pages: a` and `page jo ann=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Ann`

#### Scenario: A known name that holds the own character
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `@line Jo Aria pages: a` and `page jo aria=hi`, types `page ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Jo Aria`
