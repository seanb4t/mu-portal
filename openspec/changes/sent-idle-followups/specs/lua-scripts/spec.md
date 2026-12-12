# Spec Delta

## MODIFIED Requirements

### Requirement: `mu world input` shows what the game gets
`mu world input <world> --config <dir>` SHALL read lines from stdin, and SHALL run the scripts of that world on each one. It SHALL use the origin `player` and one Lua state for the whole input. It SHALL print each line that the game gets on stdout, and SHALL filter it only for a terminal. It SHALL print each refusal, each script error and each log line on stderr. It SHALL need no server. An unknown world, a bad configuration or a script that does not load SHALL give the exit status 1.

#### Scenario: An unknown world
- **WHEN** the user runs `mu world input nowhere/nobody --config <dir>` with an empty stdin
- **THEN** stderr names `nowhere/nobody`
- **AND** the exit status is 1

#### Scenario: A world with no script
- **GIVEN** the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the lines `one` and `two`
- **AND** the exit status is 0

#### Scenario: A script that keeps a count
- **GIVEN** `scripts/global/a.lua` adds a count of its calls to each line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `x` and `x`
- **THEN** stdout is the lines `x1` and `x2`

#### Scenario: A script that does not load
- **GIVEN** `scripts/global/bad.lua` has a syntax error on its line 3, and `scripts/global/good.lua` adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`
- **AND** stderr names `scripts/global/bad.lua` and the line 3
- **AND** the exit status is 1

#### Scenario: A carriage return in a line
- **GIVEN** the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `h`, a CR, and `i`
- **THEN** stdout is the line `hi`

## ADDED Requirements

### Requirement: A dry run on a terminal shows no control character
WHERE stdout is a terminal, `mu world input` SHALL write each control character of a printed line but a tab as U+FFFD, with `--idle` and without it. WHERE stdout is not a terminal, it SHALL write the exact text of each line.

#### Scenario: A script puts an escape sequence in a line
- **GIVEN** `scripts/global/a.lua` replaces each line with `a`, a tab, `b`, ESC, `[2K`, U+009B and `c`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` on a terminal, and types the line `hi` and the end of the input
- **THEN** the terminal gets `a`, a tab, `b`, U+FFFD, `[2K`, U+FFFD and `c`
- **AND** the terminal gets no ESC and no U+009B
- **AND** the exit status is 0

#### Scenario: An anti-idle command holds an escape sequence
- **GIVEN** the game `alpha` sets `anti_idle.command` to `a`, ESC and `[2Kb`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>` on a terminal
- **THEN** the terminal gets `a`, U+FFFD and `[2Kb`, and no ESC
- **AND** the exit status is 0

#### Scenario: A pipe gets the exact line of a script
- **GIVEN** `scripts/global/a.lua` replaces each line with `a`, a tab, `b`, ESC, `[2K`, U+009B and `c`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi` and stdout in a pipe
- **THEN** stdout is exactly `a`, a tab, `b`, ESC, `[2K`, U+009B, `c` and a line end

#### Scenario: A pipe gets the exact anti-idle command
- **GIVEN** the game `alpha` sets `anti_idle.command` to `a`, ESC and `[2Kb`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>` with stdout in a pipe
- **THEN** stdout is exactly `a`, ESC, `[2Kb` and a line end
