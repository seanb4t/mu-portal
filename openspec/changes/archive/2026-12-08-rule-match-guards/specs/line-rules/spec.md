## ADDED Requirements

### Requirement: A rule sees the start of a long line
The server SHALL give `pattern` and `until` only the first `match_kib` KiB of the text of a line without its color codes. It SHALL cut the text at the last character boundary at or before that count of bytes, so no character is cut in two. The cut SHALL change only what a rule sees: the event and the output of `mu world match` SHALL hold the whole line.

#### Scenario: A word after the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8192 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `main`
- **AND** the second field holds all 8193 characters of the input line

#### Scenario: A word before the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8191 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: A character across the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'é'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8191 `a` characters and then `é`, which is 2 bytes in UTF-8
- **THEN** the first field of the line on stdout is `main`

#### Scenario: A world that sets a wider cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and the character `alpha/aria` sets `match_kib = 32`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with two stdin lines
- **AND** the first line is 32767 `a` characters and then `b`, and the second line is 32768 `a` characters and then `b`
- **THEN** the first fields of the two lines on stdout are `x` and `main`

#### Scenario: A character that ends at the cut
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'é'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of 8190 `a` characters and then `é`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: A wider cut in the session
- **GIVEN** the world `alpha/aria` on the fake game has `match_kib = 32` and the rule `end` with `pattern = 'b"$'` and `stream = "x"`
- **WHEN** the session of the world sends a line of 9000 `a` characters and then `b`, and the game echoes it
- **THEN** the game event of the echo has the one stream `x`
- **AND** its text holds all 9001 characters that the session sent

#### Scenario: Color codes do not count
- **GIVEN** `global.toml` has the rule `end` with `pattern = 'b'` and `stream = "x"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with one stdin line of ESC `[1m`, 8191 `a` characters and then `b`
- **THEN** the first field of the line on stdout is `x`

#### Scenario: The cut applies to until
- **GIVEN** `global.toml` has the rule `who` with `pattern = '^WHO'`, `until = 'End'` and `stream = "who"`, and no layer sets `match_kib`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `WHO`, a line of 8192 `a` characters and then `End`, and `x`
- **THEN** the first fields of the three lines on stdout are `who`, `who` and `who`

### Requirement: A slow rule is off until the world connects again
IF one match of a rule takes more than 250 ms, THEN the server SHALL turn that rule off until the world connects again. This applies to `pattern` and to `until`, and to each result of the match, an error of the engine included. A match of exactly 250 ms SHALL NOT be slow. The result of that match SHALL stand for its line. The server SHALL record one script error that names the rule and the limit of 250 ms. A rule that is off SHALL NOT run, SHALL start no capture, and SHALL record no other error.

#### Scenario: A slow pattern
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` takes more than 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `slow` and `rest`
- **AND** the first line gives one error whose text contains `slow` and `250 ms`, and the second line gives no error

#### Scenario: A slow pattern with no match
- **GIVEN** the rule `slow` with `pattern = '^b'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` takes more than 250 ms
- **WHEN** the rules of one world match the line `a1`
- **THEN** the stream of the line is `rest`
- **AND** the line gives one error whose text contains `slow` and `250 ms`

#### Scenario: A slow match that ends at the backtrack limit
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** the match of `slow` on the line `a1` ends at the backtrack limit after more than 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives an error whose text contains `slow` and `250 ms`, and the second line gives no error

#### Scenario: A slow pattern with a bad name
- **GIVEN** the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **AND** the match of `chan` on the line `[Role Play] hi` takes more than 250 ms
- **WHEN** the rules of one world match the line `[Role Play] hi`
- **THEN** the stream of the line is `main`
- **AND** the line gives two errors: one whose text contains `250 ms`, and one whose text contains `chan-role play`

#### Scenario: A match of exactly 250 ms
- **GIVEN** the rule `slow` with `pattern = '^a'` and `stream = "slow"`
- **AND** the match of `slow` on the line `a1` takes exactly 250 ms
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `slow` and `slow`
- **AND** neither line gives an error

#### Scenario: A connect turns the rule on again
- **GIVEN** the rule `slow` of the scenario "A slow pattern" is off after the line `a1`
- **WHEN** the world connects again, and the rules match the line `a3`
- **THEN** the stream of `a3` is `slow`

#### Scenario: A slow pattern starts no capture
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`
- **AND** the match of `who` on the line `WHO` takes more than 250 ms
- **WHEN** the rules of one world match the lines `WHO` and `Aria`
- **THEN** the streams of the two lines are `who` and `main`

#### Scenario: A slow until ends the capture
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`, and the line `WHO` started a capture
- **AND** the match of `until` on the line `Aria` takes more than 250 ms
- **WHEN** the rules of the world match the lines `Aria` and `Bob`
- **THEN** the streams of the two lines are `who` and `main`
- **AND** the line `Aria` gives one error whose text contains `who` and `250 ms`

### Requirement: An error of the engine counts as no match
IF a match of a rule fails with an error of the engine, THEN the match SHALL count as no match. The backtrack limit has its own requirement. For `pattern`, the server SHALL try the next rule. For `until`, the capture SHALL go on. The server SHALL record one script error that names the rule and the error of the engine. It SHALL record no other such error for that rule until the world connects again. A slow-match or bad-name error of the same rule SHALL NOT count against this limit.

#### Scenario: A stack overflow of the engine
- **GIVEN** the rule `deep` with `pattern = '^a'` and `stream = "deep"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** each match of `deep` fails with a stack overflow of the engine
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives one error whose text contains `deep` and `stack`, and not `backtrack limit`
- **AND** the second line gives no error

### Requirement: A panic in a match turns the rule off
IF the engine panics during a match of a rule, THEN the server SHALL catch the panic, and the session SHALL go on. This applies to `pattern` and to `until`. The match SHALL count as no match. The server SHALL turn that rule off until the world connects again, and SHALL record one script error that names the rule. A capture of that rule SHALL end, and the line SHALL keep the streams of the capture.

#### Scenario: A pattern that panics
- **GIVEN** the rule `boom` with `pattern = '^a'` and `stream = "boom"`, and then the rule `all` with `pattern = '^a'` and `stream = "rest"`
- **AND** each match of `boom` panics
- **WHEN** the rules of one world match the lines `a1` and `a2`
- **THEN** the streams of the two lines are `rest` and `rest`
- **AND** the first line gives one error whose text contains `boom` and `panicked`, and the second line gives no error

#### Scenario: An until that panics
- **GIVEN** the rule `who` with `pattern = '^WHO'`, `until = '^End'` and `stream = "who"`, and the line `WHO` started a capture
- **AND** the match of `until` on the line `Aria` panics
- **WHEN** the rules of the world match the lines `Aria` and `WHO`
- **THEN** the streams of the two lines are `who` and `main`
- **AND** the line `Aria` gives one error whose text contains `who` and `panicked`

## MODIFIED Requirements

### Requirement: A pattern has the full syntax of fancy-regex
A pattern SHALL accept named groups, lookahead, lookbehind, back-references and inline flags such as `(?i)`. Case SHALL count unless a flag says otherwise. A pattern SHALL match the text of the line without its color codes, cut as the requirement "A rule sees the start of a long line" says.

#### Scenario: A lookbehind and a named group
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '(?<=^\[)(?<chan>\w+)(?=\] )'` and `stream = "chan-$chan"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Ooc] hi`
- **THEN** stdout is the line `chan-ooc` TAB `[Ooc] hi`

#### Scenario: A back-reference
- **GIVEN** `global.toml` has the rule `twice` with `pattern = '^(\w+) \1$'` and `stream = "echo"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin lines `hey hey` and `hey you`
- **THEN** stdout is the lines `echo` TAB `hey hey` and `main` TAB `hey you`

#### Scenario: Case counts
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[public\]'` and `stream = "public"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line `[Public] hi`
- **THEN** stdout is the line `main` TAB `[Public] hi`

#### Scenario: A colored line
- **GIVEN** `global.toml` has the rule `pub` with `pattern = '^\[Public\] hi$'` and `stream = "public"`
- **WHEN** the user runs `mu world match alpha/aria --config <dir>` with the stdin line ESC `[1m[Public]` ESC `[0m hi`
- **THEN** the first field of the line on stdout is `public`
- **AND** the second field holds the two color codes of the input

### Requirement: A slow match counts as no match
If a match passes the backtrack limit of the engine, the match SHALL stop and count as no match for that rule, and the server SHALL try the next rule. The server SHALL record one script error event that names the rule and the backtrack limit. It SHALL record no other such event for that rule until the world connects again. Bad-name and slow-rule events SHALL NOT count against this limit.

#### Scenario: A pattern that backtracks too much
- **GIVEN** `global.toml` has the rule `slow` with `pattern = '^You say, "(a|aa)+\1b'` and `stream = "slow"`, and then the rule `all` with `pattern = '^You say, "a'` and `stream = "rest"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends a line of 40 `a` characters to `alpha/aria` and reads the stream
- **THEN** the game event of that line has the one stream `rest`
- **AND** the first script error event of that line has a text that contains `slow` and `backtrack limit`
