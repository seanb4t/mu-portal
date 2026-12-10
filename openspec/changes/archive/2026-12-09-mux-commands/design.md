# Design

## Context

See proposal.md for the motivation. The Lua host is `crates/mu-core/src/lua.rs`. It makes one Lua state for each world, and one environment for each script. An environment reads the base names from one shared table. It holds its own copy of `string`, `table`, `math` and `utf8`, its own `mu` and its own `print`. The step limit and the time limit run through one interrupt for the state. The memory limit is for the state.

`crates/mu-core/src/world/builtin.rs` already gives each built-in type a list of scripts, as pairs of an id and a Luau text, and each list is empty. The resolver accumulates the scripts of a type chain as it accumulates the scripts of the other layers. So a script of `tinymux` reaches a `pennmush` world, and a script of `pennmush` with the same id replaces it in its place.

The exploration found the forms of each family in the survey of #370. The facts about AresMUSH and Evennia that this design uses come from their documentation, read on 2026-12-09:

- AresMUSH drops a leading `@`, `+`, `/`, `=` or `&` from the command word.
- Evennia's default `CMD_IGNORE_PREFIXES` is `@&/+`. If no other command is named `@emit`, `@emit` finds the command `emit`.

## Goals / Non-Goals

**Goals:**

- One parser of the TinyMUX forms, in Luau, that each type script and a script of the owner can use.
- A rewrite for each family that changes only the forms that the family reads in another way.

**Non-Goals:**

- A module loader for the configuration directory, and a path syntax for it.
- A rewrite of a line that is not a clear form, also where a guess is likely right.
- A change to the step limit, the time limit or the memory limit.

## Decisions

### D1: `require` is a function of each environment, with a fixed table of modules

Each script environment gets its own function `require`. The host builds it from a fixed table of built-in modules: pairs of a name, such as `@mu/mux`, and a Luau text. The function takes one string. If the name is in the table, the function loads the text of the module once for that environment. It keeps the value, and gives the same value at each later call. If the name is not in the table, the function ends with a Lua error that holds the name. If the value is not a string, the error holds its type.

The cache is a table that the function holds, so it lives as long as the environment. Two environments never share an entry. The host never reads a file for a module. The step limit and the time limit cover the load of a module with no new code. The load runs inside the call or the load of the script, and the interrupt counts its steps. The counter is not reset. The memory limit covers it because the module lives in the same state. The function stores a value in the cache only after the text of the module returns. So a module that fails leaves no entry, and the next call runs its text again and fails again.

`LuaHost::build` takes the table of modules as an argument. The server passes the table of the binary. The unit tests in `lua.rs` pass test modules, such as `@mu/loop`, `@mu/bad` and `@mu/leak`, which the binary does not hold.

Enforced by the tests of `lua-scripts` in `crates/mu-cli/tests/world_input.rs` and in the unit tests of `lua.rs`.

Rejected: the `Require` trait of `mlua`, with `Lua::create_require_function`. It brings the path rules of Luau's require-by-string, with aliases, relative paths and a cache for the state. This change needs none of the path rules, and it needs a cache for each script. Task 1.1 reads the current documentation of the trait. If the trait can serve text from memory with a cache for each environment, the change uses it and this decision changes. Rejected: one copy of a module for the state, with `table.freeze`. `table.freeze` is shallow, so a nested table stays shared, and a script can then pass values to another script through it.

### D2: A module runs in an environment like that of a script, with no `mu` and no `require`

The host makes the environment of a module with the code that makes the environment of a script. It gets the shared base table and its own copies of the four libraries. It then leaves out `mu`, `print` and `require`. A module that needs no host function cannot depend on one, and a module cannot require another module. The code that makes an environment moves into one function that both paths call.

Enforced by the unit test of the scenario "The names of a module".

Rejected: a module with `mu`. A module then acts for the script, for example it logs in the name of the script. No module needs it yet.

### D3: The Luau texts are files of the crate, read in at the build

The text of `@mu/mux` is the file `crates/mu-core/src/lua/mux.lua`. The scripts of a type are files under `crates/mu-core/src/world/types/<type>/`, one file for each id, such as `crates/mu-core/src/world/types/evennia/mux-page.lua`. `include_str!` reads each one into the binary, as it reads the quirks of each type today. The list of each type in `BUILT_IN_TYPES` names its scripts in the byte order of their ids. That is the order of a directory of scripts.

Enforced by the test of invariant I3, which loads each built-in type with no load error.

Rejected: Luau text in Rust string literals. A file can be read and checked as Luau by an editor, and its line numbers match the line numbers in an error.

### D4: The parser of `@mu/mux`

The module returns a table with four functions: `page`, `whisper`, `pose` and `emit`. Each one takes a line and returns a table of its parts, or `nil`. The spec of `mux-commands` holds the forms and the fields. The parser uses Luau string patterns, and these rules:

- A command word matches in any case: the parser compares the lower case of the word. A word followed by `/` is a word with a switch, and does not match.
- The text of a page or a whisper is everything after the first `=`.
- If the list of names holds a comma, it splits at each comma. Otherwise it splits at each run of spaces. Each name is trimmed, and an empty name is left out.
- An emit with backslashes takes one or two `\`, and then drops one space.
- The parser skips the leading spaces of the text of a page or a whisper. The mark is the first character after them, as TinyMUX reads `p Bob= :waves`.

The module also returns `join(names, separator, quote)`, which joins a list of names. If `quote` is true, it puts a name with a space in double quotes. Each type script calls the parser and `join`. It then puts the command word, the names and the text in the order that its game reads. A type script holds no pattern of its own.

Each pattern of the parser is anchored at the start of the line, or runs once over the line. So the steps of a call grow with the length of the line, and a line of 64 KiB stays far under the step limit.

Enforced by the tests of the module requirements in `crates/mu-cli/tests/world_input.rs`.

### D5: The scripts of each type

| Type | Id | Rewrite |
|---|---|---|
| `tinymux` | `mux-emit` | `emit` to `@emit` |
| `pennmush` | `mux-page` | Names joined by spaces, a name with a space in double quotes |
| `rhostmush` | `mux-emit` | One or two `\` to `\\`, and `emit` to `@emit`. It replaces `mux-emit` of `tinymux` |
| `rhostmush` | `mux-page` | A list with a comma: names joined by commas, with no space |
| `aresmush` | `mux-page` | Names joined by spaces. A name with a space is refused |
| `evennia` | `mux-pose` | `;` to `:` before `'`, `,` or `:` |
| `evennia` | `mux-page` | `page`, names joined by commas, ` = `, the mark and the text. The mark `;` is refused |
| `evennia` | `mux-whisper` | `whisper`, names joined by commas, ` = ` and the text. Any mark is refused |

A rewrite on a MUSH family keeps the command word as typed, so `P` stays `P`. A rewrite on Evennia writes `page` or `whisper`, because Evennia has no `p` and its `w` is the exit west.

Each line that a script does not rewrite goes on as it is: the script returns nothing.

Enforced by the tests of the type requirements in `crates/mu-cli/tests/world_input.rs`, and by the live tests for TinyMUX, AresMUSH and Evennia.

### D6: The refusal texts

On Evennia, these are the refusal texts:

- A pose with no space in a page: `Evennia has no pose with no space in a page.`
- A pose in a whisper: `Evennia has no pose in a whisper.`

On AresMUSH, a name is one word, and the game matches the start of a name. So a page to a name with a space is refused with `AresMUSH has no name with a space.`, and it does not reach two other players.

Each text names the game and the form, so that the player knows what to type instead. The echo event of the refusal already holds the refused line.

Enforced by the tests of the scenarios that refuse a line.

### D7: The live checks

The live test builds its world with `WorldRecipe::setup`, which attaches no hook. So the test loads the scripts of the world with `LuaHost::load`. It attaches the host with `WorldSetup::with_hook` and the load notes with `WorldSetup::with_notes`. If the load gives a note, the test fails.

`crates/mu-server/tests/live_games.rs` gets, for each `Game`, a list of the command lines to send and the text that each one must show. Each line holds a mark text that the test makes unique, such as `mux-emit-1`. The test sends each line after the text check, and waits for a line from the game that holds the mark. The page goes to the account of the world, so the test needs no second player.

For the refused page on Evennia, the test sends the refused line and then a pose with a second mark. The helper `send` of the file fails when `Portal::send` gives no input event, and a refused line gives none. So the test sends the refused line with a second helper that expects no input event. It waits for the second mark, and then checks that no line from the game before it holds the first mark. So the test needs no wait for something that does not come.

Task 1.2 read the page code of each game. TinyMUX and Evennia send a page to the sender. AresMUSH refuses it with `You can't PM just yourself.` So on AresMUSH the test sends `p Headwiz,Headwiz=:` and a mark, and waits for that answer. Without the rewrite of the commas, the game answers that `Headwiz,Headwiz` is not someone you can PM.

Enforced by the live tests, in the games workflow. No required check runs them.

### D8: The docs

The guide `docs/src/content/docs/guides/configuration.md` gets a part on the commands of the built-in types. The part holds the table of D5, the rules of a clear form, `disable`, and `require` with the fields of `@mu/mux`. It gets an example game script, `scripts/games/<game>/mux-emit.lua`, that rewrites each backslash emit to `\\` and a space. The part "What a script can use" no longer lists `require` as absent.

The decision page `docs/src/content/docs/decisions/lua-scripting.md` changes "no module loading" to "only the built-in modules of the binary". The reason is that the scripts of the types share one parser. A module from the configuration directory waits for its own decision.

Enforced by review alone: no test reads the prose of a page.

## Risks / Trade-offs

- [No live game checks the rules for PennMUSH and RhostMUSH. They come from help text and source.] → The proposal lists them as untested. A game layer can `disable` a script or replace it.
- [A built-in script changes a line that a configuration sent as typed before.] → No release is published yet. So no configuration needs a migration. `disable` turns a script off.
- [Each script that requires `@mu/mux` holds its own copy.] → The module is a few functions, and the 16 MiB limit covers the world. A world with many scripts that each require it reaches the limit sooner.
- [A game can change its prefix setting. It can also add a softcode command that a script rewrites.] → A game layer replaces or disables the script. The guide says so.
- [The rewrite runs after the scripts of the owner.] → This is the run order of #375. A script of the owner sees the line as typed, and the type script rewrites the result.

## Requirement map

| Requirement | Decision |
|---|---|
| A script gets only the safe libraries | D1 |
| A script loads a built-in module with require | D1, D3 |
| Each script gets its own copy of a module | D1 |
| A module has the names of a script but mu and require | D2 |
| A module runs under the limits of its script | D1 |
| The module mux reads a page | D4 |
| The module mux splits a list of names | D4 |
| The module mux reads a whisper | D4 |
| The module mux reads a pose | D4 |
| The module mux reads an emit | D4 |
| Each built-in type holds its command scripts | D3, D5 |
| TinyMUX and its children turn emit into @emit | D5 |
| PennMUSH pages a list with spaces | D5 |
| RhostMUSH doubles the backslash and pages a list with commas | D5 |
| AresMUSH pages a list with spaces | D5 |
| Evennia gets a pose with no space only where it has one | D5 |
| Evennia gets the page command it reads | D5, D6 |
| Evennia gets the whisper command it reads | D5, D6 |
| Evennia leaves the emit forms as typed | D5 |
| A layer turns a command script off or replaces it | D5 |
| The module mux joins a list of names | D4 |
| A line that is not a clear form passes each type | D4, D5 |
| A script is a file in the directory of its layer | D5 |
| A built-in type holds scripts | D3, D5 |
| The commands in their TinyMUX form work on each live game | D7 |

## Reuse

- `require` and the module environment follow the environment of a script in `crates/mu-core/src/lua.rs`, and reuse its base table, its library copies and its limits.
- The module text `crates/mu-core/src/lua/mux.lua` (new) follows the Luau scripts of the tests in `crates/mu-cli/tests/world_input.rs`.
- The type scripts follow the quirks files, such as `crates/mu-core/src/world/types/tinymux.toml`, read in by `crates/mu-core/src/world/builtin.rs`. The new files are:
  - `crates/mu-core/src/world/types/tinymux/mux-emit.lua` (new)
  - `crates/mu-core/src/world/types/pennmush/mux-page.lua` (new)
  - `crates/mu-core/src/world/types/rhostmush/mux-emit.lua` (new)
  - `crates/mu-core/src/world/types/rhostmush/mux-page.lua` (new)
  - `crates/mu-core/src/world/types/aresmush/mux-page.lua` (new)
  - `crates/mu-core/src/world/types/evennia/mux-pose.lua` (new)
  - `crates/mu-core/src/world/types/evennia/mux-page.lua` (new)
  - `crates/mu-core/src/world/types/evennia/mux-whisper.lua` (new)
- The tests of the scripts follow `crates/mu-cli/tests/world_input.rs` and its helpers in `crates/mu-cli/tests/support/mod.rs`.
- The live checks follow the `Game` table and the `Watch` helper of `crates/mu-server/tests/live_games.rs`.

## Invariants

- I1: A value that one script sets in a module never reaches another script. Enforced: `crates/mu-core/src/lua.rs`. Test: the scenario "A value set in the copy of another script" in `crates/mu-cli/tests/world_input.rs`.
- I2: `require` never reads a file. Enforced: `crates/mu-core/src/lua.rs`. Test: the scenario "A path of the configuration directory" in `crates/mu-cli/tests/world_input.rs`.
- I3: Each built-in module and each script of each built-in type loads with no error. Enforced: `crates/mu-core/src/world/builtin.rs`. Test: a unit test in `crates/mu-core/src/lua.rs` that loads a world of each built-in type and finds no load note.
- I4: A line that is not a clear form passes each built-in type as typed, at any length. Enforced: `crates/mu-core/src/lua/mux.lua`. Test: `other_lines_on_each_type` and `a_long_line_on_each_type` in `crates/mu-cli/tests/world_input.rs`.
- I5: A module that fails to load leaves no entry in the cache of its script. Enforced: `crates/mu-core/src/lua.rs`. Test: `an_error_in_a_module` in `crates/mu-core/src/lua.rs`.
- I6: The steps of a module load add to the steps of its call, with no reset. Enforced: `crates/mu-core/src/lua.rs`. Test: `the_steps_of_a_module_and_of_its_call_add_up` in `crates/mu-core/src/lua.rs`.

## Not covered

- A name in quotes, such as `p "Jo Ann"=hi`. TinyMUX does not read quotes in a list of names. The script splits the list at the spaces, so the quotes stay on the parts of the name.
- The forms of a page to the last player paged with a pose, such as `p :waves`. They have no `=`, so they pass as typed.
- A command word with a switch, such as `page/noeval` or `@emit/room`. It passes as typed.
- A game that changed its prefix setting, or that added its own `emit`, `page` or `whisper` in softcode. A game layer handles it.
- A whisper to several players on RhostMUSH. Its help text and its source differ, and no live game checks it.
- The behavior of PennMUSH and RhostMUSH on a live game. No container runs them.
