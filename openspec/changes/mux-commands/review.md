---
verdict: approve
phase: plan
reviewed_at: 2026-12-10T01:01:59+00:00
head: 7d1c1f285da260b01af0687757e89f44c7ee5ec7
round: 2
next_id: 15
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Run /opsx:propose for #370 (the owner answered yes): the player types page, whisper, pose and emit in their TinyMUX form on every game | goal | A script loads a built-in module with require; The module mux reads a page; The module mux splits a list of names; The module mux reads a whisper; The module mux reads a pose; The module mux reads an emit; Each built-in type holds its command scripts; TinyMUX and its children turn emit into @emit; PennMUSH pages a list with spaces; RhostMUSH doubles the backslash and pages a list with commas; AresMUSH pages a list with spaces; Evennia gets a pose with no space only where it has one; Evennia gets the page command it reads; Evennia gets the whisper command it reads; Evennia leaves the emit forms as typed; A layer turns a command script off or replaces it; The commands in their TinyMUX form work on each live game |
| A script can load a built-in module with `require("@mu/<name>")`. A built-in module is Luau source text inside the binary. Each script that requires a module gets its own copy of it, so a module does not let two scripts share a value. A module runs under the limits of the script that requires it. No module comes from the configuration directory. | what-changes | A script gets only the safe libraries; A script loads a built-in module with require; Each script gets its own copy of a module; A module has the names of a script but mu and require; A module runs under the limits of its script |
| The binary ships one module, `@mu/mux`. It reads a line in its TinyMUX form, and gives the parts of a page, a whisper, a pose or an emit. A script of the owner can use it too. | what-changes | The module mux reads a page; The module mux splits a list of names; The module mux reads a whisper; The module mux reads a pose; The module mux reads an emit |
| The built-in types ship one script for each command that they must rewrite. The ids are `mux-emit`, `mux-pose`, `mux-page` and `mux-whisper`. A child type inherits the scripts of its parent type, and a script with the same id replaces the one of the parent. | what-changes | Each built-in type holds its command scripts; TinyMUX and its children turn emit into @emit; PennMUSH pages a list with spaces; RhostMUSH doubles the backslash and pages a list with commas; AresMUSH pages a list with spaces; Evennia gets a pose with no space only where it has one; Evennia gets the page command it reads; Evennia gets the whisper command it reads; Evennia leaves the emit forms as typed |
| A layer can turn off one of these scripts with `disable = ["mux-page"]`, or replace it with a script of the same id. | what-changes | A layer turns a command script off or replaces it |
| The live tests of TinyMUX, AresMUSH and Evennia send an emit, an `@emit`, a pose and a page in the TinyMUX form. Each test checks what the game shows. | what-changes | The commands in their TinyMUX form work on each live game |
| The guide shows the commands of each built-in type, `require`, and an example script for one game that rewrites `\\text` to `\\\\ text`. | what-changes | none |
| The decision page on Lua scripting allows built-in modules. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | accepted | Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  |
| R-3 | blocker | accepted | Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0bbdbbcc66f4eb85851ed7b742aa5fc012beb38a | e3a1c85adb35b8743af99f2ca86f7533fcf6d2ae66e63d114ce4eaca815a1d50 | b3de878efb86 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | 7d1c1f285da260b01af0687757e89f44c7ee5ec7 | 919d205629d71e765b38fa0514fc801a85228f9bbe27f048ad2864bb59fbed19 | 4c79951d4ab2 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/live-games/spec.md","Requirement: The commands in their TinyMUX form work on each live game"],"Each line SHALL go through the scripts of the built-in type."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The live test builds its world with WorldRecipe::setup, which attaches no hook, so the lines never go through the type scripts; D7 and task 4.1 add no step that loads the Lua host into the live world. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guide shows the commands of each built-in type, `require`, and an example script for one game that rewrites `\\\\text` to `\\\\\\\\ text`."] | accepted | ticket: none; reason: Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  | operator override | severity? should-fix 0.62 | The What Changes item on the guide maps to no requirement. Only D8 and tasks 2.3 and 3.4 produce it, and the project's config says review alone covers documentation prose. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page on Lua scripting allows built-in modules."] | accepted | ticket: none; reason: Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  | operator override |  | The What Changes item on the decision page maps to no requirement. Only D8 and task 2.3 produce it, and the change is a documentation page that review alone covers. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Remove the test `no_built_in_type_ships_a_script` of `crates/mu-cli/tests/world_config.rs`."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.68 | Task 3.2 deletes the test of the world-config scenario 'No built-in type ships a script', and no delta spec modifies that requirement, so the archived spec keeps a scenario the change makes false. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["path","openspec/specs/world-config/spec.md",6] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.71 | The world-config scenario 'Files that are not Lua files' runs on the base world, which extends tinymux, and says stdout lists no script; after the change that world lists mux-emit, and task 3.2 only corrects the test, not the scenario. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Verify with `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/page\|whisper\|pose\|emit\|names\|commas/)'`"] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The Verify filter of task 3.1 matches no test named after the scenarios 'A text with a second equals sign', 'A bare w', 'The backslash forms' and 'The word forms', so the task passes with those THEN steps unproven. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Verify with `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type\|world_input\|scripts_of_a/)'`"] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The nextest filter test() of task 3.2 matches test names, not the binary, so 'world_input' matches none of the type-scenario tests or other_lines_pass_each_type; the Verify step runs only the load test and the world show tests. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D1: `require` is a function of each environment, with a fixed table of modules"],"The load runs inside the call or the load of the script, and the interrupt counts its steps. The counter is not reset."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | D1 says the step counter is not reset by a module load, but both step scenarios use an endless loop, which hits the limit even if require calls Shared::start and resets the count. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D1: `require` is a function of each environment, with a fixed table of modules"],"If the value is not a string, the error holds its type."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | D1 says a name that is not a string gives an error with its type, but the scenario only asks that stderr names a; a require built on text_of coerces 7 to the text 7 and still passes. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: A module runs under the limits of its script"],"IF the text of a module ends with a Lua error, THEN `require` SHALL end with that error."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? blocker 0.73 | The scenario of a module error sends one line, so a cache that keeps an entry for a failed load (a placeholder set before the text runs) passes the test and lets a later require return that placeholder. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"a test in `crates/mu-cli/tests/world_input.rs` that sends a fixed list of other lines to a world of each built-in type."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | I4's test sends 'a fixed list of other lines' that no artifact names, so the boundary lines of a clear form may be missing from it. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/lua.rs",18] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | Each type script runs Luau patterns on every line, and each pattern try is a step; a long line can reach the step limit, which holds the line and turns the type script off, and no task sends a long line. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The scripts of each type"],"Names joined by spaces"] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? suggestion 0.89 | The page scripts of pennmush, aresmush, rhostmush and evennia (and evennia's whisper) each rebuild a line from the parsed names. Only the joiner and quoting differ, so the plan has 5 near copies of one block. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/mux-commands/spec.md","Requirement: The module mux reads a page"],"IF the text starts with `:` or `;`, THEN `mark` SHALL be that character and `text` the rest."] | fixed | 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.81 | A mark after a space, such as `p Bob= ;'s hat` or `w Bob = :waves`, gives mark nil, so on Evennia the refusal is skipped and the game gets the text as typed; Not covered does not list it. |
