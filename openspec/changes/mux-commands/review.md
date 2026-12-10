---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-10T00:56:52+00:00
head: 0bbdbbcc66f4eb85851ed7b742aa5fc012beb38a
round: 1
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
| R-1 | plan-approach | blocker | in-change | The live test builds its world with WorldRecipe::setup, which attaches no hook, so the lines never go through the type scripts; D7 and task 4.1 add no step that loads the Lua host into the live world. | specs/live-games/spec.md > Requirement: The commands in their TinyMUX form work on each live game — "Each line SHALL go through the scripts of the built-in type." | In D7 and task 4.1, load the scripts with LuaHost::load(&world) and attach the host with WorldSetup::with_hook (and its notes with with_notes) before Portal::start, and fail the test on a load note. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The What Changes item on the guide maps to no requirement. Only D8 and tasks 2.3 and 3.4 produce it, and the project's config says review alone covers documentation prose. | proposal.md > What Changes — "The guide shows the commands of each built-in type, `require`, and an example script for one game that rewrites `\\text` " | Keep D8 as the only thing that produces it and accept this row as a review-only item, or add a requirement for the example script that a test of `mu world input` can check. |  | severity? should-fix 0.62 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The What Changes item on the decision page maps to no requirement. Only D8 and task 2.3 produce it, and the change is a documentation page that review alone covers. | proposal.md > What Changes — "The decision page on Lua scripting allows built-in modules." | Keep D8 as the only thing that produces it and accept this row as a review-only item. |  |  | unmet-requirement |
| R-4 | plan-edges | blocker | in-change | Task 3.2 deletes the test of the world-config scenario 'No built-in type ships a script', and no delta spec modifies that requirement, so the archived spec keeps a scenario the change makes false. | tasks.md > 3. The module `@mu/mux` and the scripts of the types — "Remove the test `no_built_in_type_ships_a_script` of `crates/mu-cli/tests/world_config.rs`." | Add specs/world-config/spec.md to the change with a MODIFIED 'A built-in type can hold scripts' whose scenario replaces 'No built-in type ships a script' (a rhostmush world lists mux-page and mux-emit), and name that test in task 3.2 instead of only deleting the old one. |  | severity? should-fix 0.68 | unmet-requirement |
| R-5 | plan-edges | blocker | in-change | The world-config scenario 'Files that are not Lua files' runs on the base world, which extends tinymux, and says stdout lists no script; after the change that world lists mux-emit, and task 3.2 only corrects the test, not the scenario. | openspec/specs/world-config/spec.md:6 — "`games/alpha.toml` sets `extends = "tinymux"`, `host = "mux.example.org"` and `port = 4201`." | In the world-config delta, MODIFY 'A script is a file in the directory of its layer' so the THEN of 'Files that are not Lua files' says stdout lists no script of the global layer (only mux-emit of built-in tinymux), and name files_that_are_not_lua_files in task 3.2 as the test to change. |  | severity? should-fix 0.71 | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | The Verify filter of task 3.1 matches no test named after the scenarios 'A text with a second equals sign', 'A bare w', 'The backslash forms' and 'The word forms', so the task passes with those THEN steps unproven. | tasks.md > 3. The module `@mu/mux` and the scripts of the types — "Verify with `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/page\|whisper\|pose\|emit\|names\|commas/)'`" | Change the filter of task 3.1 to 'test(/page\|whisper\|pose\|emit\|names\|commas\|equals_sign\|bare_w\|_forms/)', or run the whole `--test world_input` as task 2.2 does. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The nextest filter test() of task 3.2 matches test names, not the binary, so 'world_input' matches none of the type-scenario tests or other_lines_pass_each_type; the Verify step runs only the load test and the world show tests. | tasks.md > 3. The module `@mu/mux` and the scripts of the types — "Verify with `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type\|world_input\|scripts_of_a/)'`" | Use -E 'test(/built_in_type\|scripts_of_a/) \| binary(world_input)' in task 3.2, so each type scenario test and other_lines_pass_each_type runs. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | D1 says the step counter is not reset by a module load, but both step scenarios use an endless loop, which hits the limit even if require calls Shared::start and resets the count. | design.md > D1: `require` is a function of each environment, with a fixed table of modules — "The load runs inside the call or the load of the script, and the interrupt counts its steps. The counter is not reset." | Add to task 2.1 the unit test a_module_shares_the_steps_of_its_call: a script loops 600,000 steps and then requires a module that loops 600,000 steps, and the line is held with the step limit; with 300,000 and 300,000 the line passes. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | D1 says a name that is not a string gives an error with its type, but the scenario only asks that stderr names a; a require built on text_of coerces 7 to the text 7 and still passes. | design.md > D1: `require` is a function of each environment, with a fixed table of modules — "If the value is not a string, the error holds its type." | Add to the THEN of 'A name that is not a string' that the line holds `number`, and add require(nil) with a line that holds `nil`, in a_name_that_is_not_a_string of world_input.rs. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | The scenario of a module error sends one line, so a cache that keeps an entry for a failed load (a placeholder set before the text runs) passes the test and lets a later require return that placeholder. | specs/lua-scripts/spec.md > Requirement: A module runs under the limits of its script — "IF the text of a module ends with a Lua error, THEN `require` SHALL end with that error." | In an_error_in_a_module of lua.rs, send the lines x and y, and assert that both are held with one script error each that holds broken. |  | severity? blocker 0.73 | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | I4's test sends 'a fixed list of other lines' that no artifact names, so the boundary lines of a clear form may be missing from it. | design.md > Invariants — "a test in `crates/mu-cli/tests/world_input.rs` that sends a fixed list of other lines to a world of each built-in type." | Name the lines in task 3.2 for all five types: the empty line, `p`, `p hi`, `p =hi`, `p , ,=hi`, `page/noeval Bob=hi`, `w hi`, `r Bob=hi`, `emit`, `emitter hi`, `@emit/room hi`, `;s here` and `pose Bob=hi`, each back as typed with empty stderr. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | Each type script runs Luau patterns on every line, and each pattern try is a step; a long line can reach the step limit, which holds the line and turns the type script off, and no task sends a long line. | crates/mu-core/src/lua.rs:18 — "/// or one try of a pattern match." | Add to other_lines_pass_each_type a line of 65,536 letters a with no =, and a page p Bob= with a 65,536-letter text, on each type; assert the lines come back as typed or rewritten and stderr is empty. |  |  | wrong-behaviour |
| R-13 | plan-fit | should-fix | in-change | The page scripts of pennmush, aresmush, rhostmush and evennia (and evennia's whisper) each rebuild a line from the parsed names. Only the joiner and quoting differ, so the plan has 5 near copies of one block. | design.md > D5: The scripts of each type — "Names joined by spaces" | Give @mu/mux a builder, such as mux.page_line(parts, {sep=, quote=, word=}) and the same for whisper, so each type script is a call with parameters. Name it in D4 and the Reuse rows. |  | severity? suggestion 0.89 | drift |
| R-14 | plan-edges | suggestion | in-change | A mark after a space, such as `p Bob= ;'s hat` or `w Bob = :waves`, gives mark nil, so on Evennia the refusal is skipped and the game gets the text as typed; Not covered does not list it. | specs/mux-commands/spec.md > Requirement: The module mux reads a page — "IF the text starts with `:` or `;`, THEN `mark` SHALL be that character and `text` the rest." | Decide whether the parser skips spaces before the mark. Either add `p Bob= ;'s hat` and `w Bob = :waves` to the Evennia refusal scenarios, or list the form in Not covered of design.md. |  | severity? should-fix 0.81 |  |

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

## Judge

judge: 28 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-2 and pap-3 are written because the envelope gate requires an unaddressed blocker for each What Changes item with no requirement. openspec/config.yaml says that no test reads the prose of a documentation page and that review alone covers it, so the controller may accept both as review-only items.
- plan-approach: D7 sends the refused Evennia page through the existing send helper of live_games.rs, which panics when Portal::send gives no input event (live_games.rs:232). A refused line gives none (session.rs:1419 returns Ok(None)), so task 4.1 needs a send for the refused line that accepts None.
- plan-approach: D1's rejection of the mlua Require trait holds at mlua 0.12.3: create_require_function caches results in one registry table for the state (src/luau/require.rs:444, LOADER_CACHE).
- plan-approach: The resolver ranks the scripts of the type of the game before those of its parent type (resolve.rs:325), so the PennMUSH order mux-page then mux-emit in the scenario holds; a replaced script keeps its old rank, so a RhostMUSH world lists mux-page before mux-emit.
- plan-edges: I1: A value one script sets in a module never reaches another script \| enforced at crates/mu-core/src/lua.rs (a require cache for each environment, task 2.1) \| boundary test a_value_set_in_the_copy_of_another_script. The character script runs before the global script by rank() in crates/mu-core/src/world/resolve.rs, so the test can fail.
- plan-edges: I2: require never reads a file \| enforced at the fixed module table in crates/mu-core/src/lua.rs (task 2.1) \| boundary test a_path_of_the_configuration_directory
- plan-edges: I3: Each built-in module and type script loads with no error \| enforced at crates/mu-core/src/world/builtin.rs and the load in lua.rs \| boundary test each_built_in_type_loads_its_scripts. It proves @mu/mux only if a type script requires it at its top level; otherwise the world_input tests prove it.
- plan-edges: I4: A line that is not a clear form passes each built-in type as typed \| enforced at crates/mu-core/src/lua/mux.lua \| boundary test other_lines_pass_each_type, with no named lines (ped-8, ped-9)
- plan-edges: I5: The steps of a module load count against the running call or load, with no reset \| enforced at Shared::step in crates/mu-core/src/lua.rs \| boundary test none at the limit (ped-5)
- plan-edges: I6: A name that is not a string gives an error that holds its type \| enforced at the planned require of lua.rs \| boundary test none (ped-6)
- plan-edges: I7: A module gets no mu, print or require, and its globals stay in it \| enforced at the module environment of D2 in lua.rs \| boundary test the_names_of_a_module. That test does not check print.
- plan-edges: I8: A failed module load leaves no cache entry \| enforced at none named \| boundary test none (ped-7)
- plan-edges: I9: The type of the game runs before its parent type, so pennmush mux-page runs before tinymux mux-emit \| enforced at rank() in crates/mu-core/src/world/resolve.rs \| boundary test the_scripts_of_a_pennmush_world
- plan-edges: I10: A disable or a same-id script of a layer removes or replaces a type script \| enforced at accumulate() in resolve.rs \| boundary test a_game_turns_the_page_script_off and a_pennmush_game_replaces_the_emit_script_of_tinymux. 'A game replaces the emit script' uses evennia, which has no mux-emit, so it adds a script and proves no replacement.
- plan-edges: No probe ran: the enforcement points (mux.lua, the require of lua.rs) do not exist at head, and lua.rs is Rust, not a script.
- plan-edges: Findings past 10, left out by severity: property-candidate for I4 over unbounded lines (proptest is a dev-dependency of mu-core; the example is the prop_assert test near line 838 of crates/mu-core/src/world/resolve.rs); unlisted-edge for a backslash emit with three backslashes or with no text (`\\\\\\hi`, `\\`) and `emit ` with a trailing space only; no-boundary-test for the Evennia pose before `:` (`;:x`), where the scenario tests only `'` and `,`.
- plan-fit: D1 rejects mlua's Require trait with a reason and a task (1.1) that rechecks it, so no bespoke-over-library finding.
- plan-fit: Type script files under types/<type>/ sit beside types/<type>.toml and are read by include_str! in builtin.rs, as the quirks files are: they fit.
- plan-fit gap: specs/**/spec.md and tasks.md not read; the Reuse rows were judged against design.md, proposal.md, lua.rs and builtin.rs.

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
