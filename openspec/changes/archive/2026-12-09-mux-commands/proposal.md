# Proposal

## Why

The GitHub issue #370 tracks this change, and the change closes it. The engine sends each line to the game as the player typed it. Each game family reads page, whisper, pose and emit in its own way, so the player must remember the forms of each game. The player wants to type the TinyMUX form on every game. #375 gave the engine Lua input scripts, and a built-in type can hold scripts, but no built-in type ships one yet.

## What Changes

- A script can load a built-in module with `require("@mu/<name>")`. A built-in module is Luau source text inside the binary. Each script that requires a module gets its own copy of it, so a module does not let two scripts share a value. A module runs under the limits of the script that requires it. No module comes from the configuration directory.
- The binary ships one module, `@mu/mux`. It reads a line in its TinyMUX form, and gives the parts of a page, a whisper, a pose or an emit. A script of the owner can use it too.
- The built-in types ship one script for each command that they must rewrite. The ids are `mux-emit`, `mux-pose`, `mux-page` and `mux-whisper`. A child type inherits the scripts of its parent type, and a script with the same id replaces the one of the parent.

  | Type | Scripts | What they do |
  |---|---|---|
  | `tinymux` | `mux-emit` | `emit text` becomes `@emit text` |
  | `pennmush` | `mux-page`, and `mux-emit` of `tinymux` | A list of names with commas becomes a list with spaces |
  | `rhostmush` | `mux-emit`, `mux-page` | `\text` becomes `\\text`, and `emit text` becomes `@emit text`. A list of names with commas has no spaces |
  | `aresmush` | `mux-page` | A list of names with commas becomes a list with spaces |
  | `evennia` | `mux-pose`, `mux-page`, `mux-whisper` | `;'s` becomes `:'s`. `p a b=hi` becomes `page a,b = hi`. `w a=hi` becomes `whisper a = hi`. A pose with no space in a page, and any pose in a whisper, is refused |

- **BREAKING**: the built-in types now ship scripts, so a page, a whisper, a pose or an emit no longer reaches every game as typed. The world-config requirement "A built-in type can hold scripts" gives way to "A built-in type holds scripts".
- A layer can turn off one of these scripts with `disable = ["mux-page"]`, or replace it with a script of the same id.
- The live tests of TinyMUX, AresMUSH and Evennia send an emit, an `@emit`, a pose and a page in the TinyMUX form. Each test checks what the game shows.
- The guide shows the commands of each built-in type, `require`, and an example script for one game that rewrites `\text` to `\\ text`.
- The decision page on Lua scripting allows built-in modules.

## Choices the owner will notice

- The TinyMUX form is the standard. A line in another form passes as typed.
- A script acts only on a clear form. A clear form starts with `\`, `:` or `;`. An emit with text is a clear form. So is a page or a whisper with a `=`. A bare `p`, `page`, `w` or `whisper` with no `=` passes as typed. So `p hi`, a page to the last player paged, works where the game has it.
- The command words `p`, `page`, `w`, `whisper` and `emit` match in any case, as the games read them. A command word with a switch, such as `page/noeval`, passes as typed.
- `emit` and `@emit` both work on each type. AresMUSH and Evennia drop a leading `@` from a command, so their scripts leave `@emit` and `emit` as typed. On Evennia, `emit` needs the Builder permission, and the game answers a player with no permission.
- If a list of names holds a comma, a comma separates the names. Otherwise a space does, as on TinyMUX. So `p Jo Ann,Bob=hi` pages `Jo Ann` and `Bob`, and `p Jo Ann=hi` pages `Jo` and `Ann`.
- On PennMUSH, a name with a space gets double quotes: `p Jo Ann,Bob=hi` becomes `p "Jo Ann" Bob=hi`.
- On Evennia, a pose with no space works only before `'`, `,` and `:`. So `;'s hat` becomes `:'s hat`. Any other `;text` passes as typed, and the game answers that the command does not exist.
- On Evennia, `p Bob=;'s hat` is refused with the text `Evennia has no pose with no space in a page.`, and `w Bob=:waves` with `Evennia has no pose in a whisper.`. Without the refusal, the game sends the text as typed, with no warning.
- On AresMUSH, a page to a name with a space is refused with the text `AresMUSH has no name with a space.`. AresMUSH names are one word, so the game would read two names.
- On AresMUSH, a whisper passes as typed, and the game answers that it has no whisper.
- `r`, a reply to the last page, is not translated. Each game keeps its own reply command.
- `require` takes only a name that starts with `@mu/`. An unknown name is a Lua error that names it. A module gets the libraries and the base names of a script, and gets neither `mu` nor `require`.
- Each script that requires `@mu/mux` runs its text once more. The memory of the copies counts against the 16 MiB of the world.
- `mu world show` lists the scripts of the built-in type of a world, as it lists the other scripts.
- Untested: RhostMUSH. No live test runs it, and its help text and its source differ on a whisper to several players. A whisper on RhostMUSH passes as typed.
- Untested on a live game: PennMUSH. Its rules come from its help text and its source.

## Where this differs from the convention of the field

- A MUSH client such as MUSHclient or TinyFugue leaves the commands to the player. Here the built-in type of a world rewrites them, and the player turns a rewrite off with `disable`.
- Luau's `require` caches one module for the whole Lua state. Here each requiring script gets its own copy, because each script has its own global names.
- Luau's `require` reads modules from files. Here a module comes only from the binary.

## What is not in this change

- Modules from the configuration directory, such as a `scripts/lib/` directory. A follow-up issue tracks them.
- `r` and the other reply commands.
- A raw send that skips the scripts: #379.
- A watcher that applies a saved script by itself: #380.
- A live test of PennMUSH or RhostMUSH.
- The script of the owner's own Evennia game. The guide shows it as an example, and the owner copies it into the configuration directory.

## Capabilities

### New Capabilities

- `mux-commands`: the module `@mu/mux`, and the TinyMUX forms of page, whisper, pose and emit that each built-in type rewrites for its game.

### Modified Capabilities

- `lua-scripts`: a script gets `require` for the built-in modules, and the list of names that a script does not get loses `require`.
- `live-games`: the live test of each family sends the commands in their TinyMUX form.
- `world-config`: a built-in type ships scripts, so `mu world show` of a world of a built-in type lists them.

## Impact

- `crates/mu-core/src/lua.rs`: the function `require` in each environment, and the built-in modules.
- `crates/mu-core/src/lua/` or a nearby directory (new): the Luau text of `@mu/mux`.
- `crates/mu-core/src/world/builtin.rs` and `crates/mu-core/src/world/types/`: the Luau text of the scripts of each built-in type.
- `crates/mu-cli/tests/world_input.rs`: the tests of `require` and of the rewrite of each type, through `mu world input`.
- `crates/mu-cli/tests/`: a test that shows a world with `mu world show` lists the new scripts of its type.
- `crates/mu-server/tests/live_games.rs`: the checks of the commands on each live game.
- The guide `guides/configuration.md` and the decision page `decisions/lua-scripting.md`.
- No change to the API, the journal format, a client or a dependency.
