# Spec Delta

## MODIFIED Requirements

### Requirement: The fields of a rule are checked at the load
In a rule with an action, `pattern` and `until` SHALL be strings that compile as regular expressions. `lines` SHALL be an integer from 1 to 1000, in a rule that has `until`. `stream` SHALL be a string or a list of 1 to 8 strings. The server SHALL turn each entry of `stream` with no `$` to lower case. Then each such entry SHALL be a valid stream name other than `notices` and `sent`, because only the client writes those streams. Each error SHALL name the file, the id and the field.

#### Scenario: A pattern that does not compile
- **GIVEN** the character `alpha/aria` has the rule `chan` with `pattern = "(["` and `stream = "chat"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml`, `chan` and `pattern`
- **AND** the exit status is 1

#### Scenario: A fixed stream that is not a name
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["chat", "1chat"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `1chat`
- **AND** the exit status is 1

#### Scenario: A fixed stream in upper case
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\['` and `stream = "Chat"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `chat` TAB `[Public] hi`

#### Scenario: An empty list of streams
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = []`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `stream`
- **AND** the exit status is 1

#### Scenario: Too many streams
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and a `stream` list of 9 names
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `stream`
- **AND** the exit status is 1

#### Scenario: Lines out of range
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"`, `until = "y"` and `lines = 1001`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: Lines of zero
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"`, `until = "y"` and `lines = 0`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: Lines without until
- **GIVEN** the game `alpha` has the rule `who` with `pattern = "x"`, `stream = "who"` and `lines = 5`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `who` and `lines`
- **AND** the exit status is 1

#### Scenario: A fixed stream names the notices
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["NOTICES", "main"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `NOTICES`
- **AND** the exit status is 1

#### Scenario: A fixed stream names sent
- **GIVEN** the game `alpha` has the rule `chan` with `pattern = "x"` and `stream = ["main", "SENT"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml`, `chan` and `SENT`
- **AND** the exit status is 1

#### Scenario: A fixed stream that starts with sent
- **GIVEN** `global.toml` has the rule `mail` with `pattern = '^MAIL'` and `stream = "sent-mail"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `MAIL: one`
- **THEN** stdout is the line `sent-mail` TAB `MAIL: one`

### Requirement: A bad name is reported once
A name from a capture is bad if it is not valid, or if it is `notices` or `sent`, because only the client writes those streams. If a name from a capture is bad, the server SHALL record a script error event that names the rule and the name. It SHALL record no other bad-name event for that rule until the world connects again.

#### Scenario: Two bad names
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Role Play] one` and then `[Role Play] two` to `alpha/aria`, and reads the stream
- **THEN** the stream holds exactly one script error event for `alpha/aria`, and its text contains `chan` and `chan-role play`
- **AND** the game events `You say, "[Role Play] one"` and `You say, "[Role Play] two"` each have the one stream `main`

#### Scenario: A capture names the notices
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[(\w+)\] '` and `stream = "$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[notices] hi`
- **THEN** stdout is the line `main` TAB `[notices] hi`
- **AND** stderr names `chan` and `notices`

#### Scenario: A capture names sent
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^\[(\w+)\] '` and `stream = "$1"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `[sent] hi` and `[Sent] yo`
- **THEN** stdout is the lines `main` TAB `[sent] hi` and `main` TAB `[Sent] yo`
- **AND** exactly one line of stderr names `chan` and `sent`

## ADDED Requirements

### Requirement: A hook cannot name a stream of the client
IF a hook gives a line from the game a list of streams that holds `notices` or `sent`, THEN the line SHALL have the one stream `main`. The server SHALL record a script error event that names that stream. It SHALL record no other such error for the hooks of that world until the world connects again.

#### Scenario: A hook names the notices
- **GIVEN** a world with a test hook that gives each game line that contains `hi` the streams `notices` and `pages`
- **WHEN** the game sends `hi one` and then `hi two`
- **THEN** both game events have the one stream `main`
- **AND** the journal holds exactly one script error event, and its text contains `notices`

#### Scenario: A hook names sent
- **GIVEN** a world with a test hook that gives each game line that contains `hi` the streams `pages` and `sent`
- **WHEN** the game sends `hi one` and then `hi two`
- **THEN** both game events have the one stream `main`
- **AND** the journal holds exactly one script error event, and its text contains `sent`
