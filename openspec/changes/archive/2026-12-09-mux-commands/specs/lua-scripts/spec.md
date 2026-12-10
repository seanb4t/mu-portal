# Spec Delta

## MODIFIED Requirements

### Requirement: A script gets only the safe libraries
A script SHALL get the libraries `string`, `table`, `math` and `utf8`, the table `mu` and the function `require`. A script SHALL NOT get `os`, `debug`, `coroutine`, `bit32`, `buffer` or `vector`. A script SHALL NOT get the functions `getfenv`, `setfenv`, `loadstring`, `collectgarbage`, `newproxy` or `gcinfo`. This SHALL hold for a script of each layer and of a built-in type.

#### Scenario: The names that a script has
- **GIVEN** a script that returns, for each name of the requirement, the name and the Lua type of its value
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout shows `table` for `string`, `table`, `math`, `utf8` and `mu`
- **AND** stdout shows `function` for `require`
- **AND** stdout shows `nil` for each other name of the requirement

## ADDED Requirements

### Requirement: A script loads a built-in module with require
WHEN a script calls `require` with the name of a built-in module, `require` SHALL return the value that the text of that module returns. The name of a built-in module SHALL start with `@mu/`. The binary SHALL hold the text of each built-in module. IF the name is not the name of a built-in module, THEN `require` SHALL end with a Lua error that holds the name.

#### Scenario: A script requires the module mux
- **GIVEN** `scripts/global/a.lua` returns `type(require("@mu/mux"))` from its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `table`

#### Scenario: An unknown module at the load
- **GIVEN** `scripts/global/a.lua` calls `require("@mu/none")` at its top level
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stderr names `scripts/global/a.lua` and `@mu/none`
- **AND** the exit status is 1

#### Scenario: A path of the configuration directory
- **GIVEN** `scripts/global/lib.lua` holds `return {}`, and `scripts/global/a.lua` calls `require("./lib")` at its top level
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stderr names `scripts/global/a.lua` and `./lib`
- **AND** the exit status is 1

#### Scenario: An unknown module in a call
- **GIVEN** `scripts/global/a.lua` calls `require("@mu/none")` in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is empty
- **AND** stderr holds one line that names `a` and `@mu/none`, and holds `x`

#### Scenario: A name that is not a string
- **GIVEN** `scripts/global/a.lua` calls `require(7)` for the line `n`, and `require(nil)` for the line `z`, in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `n` and `z`
- **THEN** stdout is empty
- **AND** stderr holds two lines that each name `a`
- **AND** the first line holds `number`, and the second line holds `nil`

### Requirement: Each script gets its own copy of a module
WHEN a script calls `require` for a module the first time, the server SHALL run the text of the module once for that script. A later call of `require` with the same name in the same script SHALL return the same value. Another script SHALL get its own copy. A value that one script sets in its copy SHALL NOT be visible in another script.

#### Scenario: Two calls in one script
- **GIVEN** `scripts/global/a.lua` returns `tostring(require("@mu/mux") == require("@mu/mux"))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `true`

#### Scenario: A value set in the copy of another script
- **GIVEN** `scripts/characters/alpha/aria/a.lua` sets `require("@mu/mux").seen` to `1`
- **AND** `scripts/global/b.lua` returns `tostring(require("@mu/mux").seen)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

### Requirement: A module has the names of a script but mu and require
The text of a built-in module SHALL run with the libraries and the base names of a script. It SHALL NOT get the table `mu` or the function `require`. A global name that a module sets SHALL NOT be visible in the script that requires it.

#### Scenario: The names of a module
- **GIVEN** a test module `@mu/leak` that sets the global `leaked` to `1`, and returns `type(mu) .. " " .. type(require)`
- **AND** a world whose script `a` returns the value of `require("@mu/leak")`, a space and `tostring(leaked)`
- **WHEN** the line `x` goes through the scripts
- **THEN** the result is `nil nil nil`

### Requirement: A module runs under the limits of its script
The text of a module SHALL run under the limits of the call or the load that requires it. These are the step limit, the time limit and the memory limit. IF the text of a module ends with a Lua error, THEN `require` SHALL end with that error.

#### Scenario: The steps of a module count against the load
- **GIVEN** a test module `@mu/loop` that runs `while true do end`
- **AND** a world whose script `a` requires `@mu/loop` at its top level
- **WHEN** the world loads its scripts
- **THEN** the load gives one error that names `a` and the step limit

#### Scenario: The steps of a module count against a call
- **GIVEN** a test module `@mu/loop` that runs `while true do end`
- **AND** a world whose script `a` requires `@mu/loop` in its input function, and whose script `b` adds `!` to the line
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** the results are a held line and `two!`
- **AND** one script error names `a` and the step limit

#### Scenario: An error in a module
- **GIVEN** a test module `@mu/bad` that runs `error("broken")`
- **AND** a world whose script `a` requires `@mu/bad` in its input function
- **WHEN** the lines `x` and `y` go through the scripts
- **THEN** both lines are held
- **AND** two script errors each name `a` and hold `broken`

#### Scenario: The steps of a module and of its call add up
- **GIVEN** a test module `@mu/count` that runs a loop of 600,000 steps
- **AND** a world whose script `a` runs a loop of 600,000 steps, and then requires `@mu/count`, in its input function
- **WHEN** the line `x` goes through the scripts
- **THEN** the line is held, and one script error names `a` and the step limit

#### Scenario: The steps of a module and of its call under the limit
- **GIVEN** a test module `@mu/count` that runs a loop of 300,000 steps
- **AND** a world whose script `a` runs a loop of 300,000 steps, then requires `@mu/count`, and then adds `!` to the line
- **WHEN** the line `x` goes through the scripts
- **THEN** the result is `x!`
