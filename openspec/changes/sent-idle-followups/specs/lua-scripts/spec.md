# Spec Delta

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
