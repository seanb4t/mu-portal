## MODIFIED Requirements

### Requirement: The scripts run on each Send and on no other line
The server SHALL run the input functions of a world on the text of each `Send`. It SHALL run them after the line breaks of the text are replaced. The server SHALL NOT run an input function on the login line, on a keepalive NOP or on an anti-idle line.

#### Scenario: A script does not see the login line
- **GIVEN** a world with a login, and a script that refuses every line
- **WHEN** the world connects and logs in
- **THEN** the game gets the login line
- **AND** the journal holds no echo event of a refusal

#### Scenario: A script does not see a keepalive line
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, and a script that refuses every line in its input function
- **WHEN** the clock passes 60 seconds after the connect
- **THEN** the game gets `IAC NOP`
- **AND** the journal holds no script error and no echo event of a refusal

#### Scenario: A script does not see an anti-idle line
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, and a script that refuses every line in its input function
- **WHEN** the clock passes 60 seconds after the connect
- **THEN** the game gets `@@`

## ADDED Requirements

### Requirement: A script registers one idle function
A script SHALL register at most one idle function, with `mu.on_idle`. A script with no idle function SHALL load, and SHALL change no anti-idle line. A second call of `mu.on_idle` in one script SHALL be a load error. A call of `mu.on_idle` with a value that is not a function SHALL be a load error that names the type of the value. The server SHALL run the idle functions only at an anti-idle deadline and for `mu world input --idle`, and never on a player line.

#### Scenario: A second idle function
- **GIVEN** `scripts/global/two.lua` calls `mu.on_idle` twice
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `scripts/global/two.lua`
- **AND** the exit status is 1

#### Scenario: An idle function that is not a function
- **GIVEN** `scripts/global/a.lua` holds `mu.on_idle(5)` on its line 1
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `scripts/global/a.lua`, the line 1 and `number`
- **AND** the exit status is 1

#### Scenario: An idle function does not see a player line
- **GIVEN** a world with anti-idle off, and a script with no input function whose idle function logs `idle ran` and returns `x`
- **WHEN** the user sends `hi`
- **THEN** the game gets `hi`
- **AND** the journal holds the `input` event of `hi` and no script error and no log line

### Requirement: The idle functions decide the anti-idle line
At each anti-idle deadline, the idle functions SHALL run in the order of the input functions, from the character to the type. The first SHALL get `anti_idle.command`, and each next one the line that the one before it gave. `nil` or nothing SHALL keep the line, a string SHALL replace it, and `false` SHALL skip this deadline and end the run. Any other value, a refusal included, SHALL count as a Lua error. The limits of a call and the off state of a script SHALL apply as for an input function.

#### Scenario: An idle function replaces the line
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function(line) return line .. " x" end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `@@ x`
- **AND** the exit status is 0

#### Scenario: The idle functions run from the character to the type
- **GIVEN** the game `alpha` extends `tinymux`
- **AND** the character `alpha/aria` has a script whose idle function returns `IDLE`
- **AND** a global script adds ` g` to the line in its idle function
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `IDLE g`

#### Scenario: An idle function skips a deadline
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script whose idle function returns `false` at its first call and nothing after it
- **WHEN** the clock reaches 150
- **THEN** the game gets `@@` at the time 120 and no other line
- **AND** the journal holds one `input` event with the source `system`

#### Scenario: An idle function returns a refusal
- **GIVEN** `scripts/global/a.lua` holds `mu.on_idle(function() return mu.refuse("no") end)`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty, and stderr names `a`
- **AND** the exit status is 0

### Requirement: The world checks the line of the idle functions
IF the line after the last idle function is empty, THEN the world SHALL skip this deadline. IF that line holds a CR or an LF, THEN the world SHALL send nothing at this deadline. It SHALL record one script error of the kind `line-break`. `mu world input --idle` SHALL apply the same checks.

#### Scenario: An idle function returns an empty line
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function() return "" end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty
- **AND** the exit status is 0

#### Scenario: An idle function returns a line break
- **GIVEN** a world on a paused clock with `line_break = "%r"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script whose idle function returns `"a\nb"`
- **WHEN** the clock reaches 90
- **THEN** the game gets no anti-idle line
- **AND** the journal holds one script error of the kind `line-break` and no `input` event

### Requirement: A Lua error in an idle function sends nothing
IF a call of an idle function ends with a Lua error, THEN the world SHALL send no anti-idle line at that deadline. The server SHALL record one script error that names the script and the line number of the error. The script SHALL stay on, and the next deadline SHALL run the idle functions again.

#### Scenario: An error at one deadline
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script `a` whose idle function calls `error("bad")` at its first call and returns `line .. " ok"` after it
- **WHEN** the clock reaches 150
- **THEN** the game gets `@@ ok` at the time 120 and no other line
- **AND** the journal holds one script error that holds `a` and `bad`

### Requirement: `mu world input --idle` shows the anti-idle line
`mu world input <world> --idle --config <dir>` SHALL run the idle functions of that world once, from `anti_idle.command`, whatever the value of `anti_idle.mode`. It SHALL print the line that the game gets on stdout, or nothing for a skip. It SHALL print each script error and each log line on stderr. It SHALL read no stdin and SHALL need no server. A world with no `anti_idle.command` SHALL give the exit status 1, with stderr that names `anti_idle.command`.

#### Scenario: The command of the type
- **GIVEN** the game `alpha` extends `aresmush`, and the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `keepalive`
- **AND** the exit status is 0

#### Scenario: A world with no anti-idle command
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field, and no layer sets `anti_idle.command`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: A skip
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function() return false end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty
- **AND** the exit status is 0
