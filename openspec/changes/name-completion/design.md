# Design

## Context

See proposal.md for the motivation.

Completion lives in `crates/mu-tui/src/completion.rs`. `matches` finds the word under the cursor and its matches, and `complete`, `show_next`, `show_ghost` and `Menu` act on the result. `command_text` ends each of them when the text is not a client command. When `complete` gives false, the key goes to the editor.

The client reads the whole journal at each start: its first `Subscribe` starts at event 1. The list of the worlds comes from `ListWorlds`. The client asks for it after the first event of each world, so old events reach the client before the list does.

A line rule is compiled in `crates/mu-core/src/rules.rs` with fancy-regex. `RuleState` holds the guards of a match: the backtrack limit, the limit of 250 ms, the catch of a panic, and the set of rules that are off. The session gives out its `line_break` through a `watch` channel, and `Portal::line_break` reads it for `ListWorlds`.

The module `@mu/mux` reads `p Jo Ann,Bob=hi` as two names, `Jo Ann` and `Bob`, on each type. TinyMUX itself splits a list at spaces and at commas, and only double quotes keep a name with a space together.

The facts about the servers come from their sources, read on 2026-12-11:

- TinyMUX `master`, `mux/src/speech.cpp`: the page texts are at lines 893 to 945, and the pose of a whisper at line 992. The page splits its list with `string_token st(p, T(", "))` at line 633, and a double quote starts a quoted name. The whisper does the same from line 1557, with the split at line 1567. The design of `mux-commands` says that TinyMUX does not read quotes in a list. The source shows that it does, and the live game of D10 decides.
- PennMUSH `master`, `src/speech.c`: the whisper texts are at lines 442 to 465, and the page text starts at line 1059. `next_in_list` in `src/strutil.c` lines 1540 to 1568 splits at spaces and reads double quotes. `do_whisper` and `do_page` call it.
- RhostMUSH `master` 9ae9a39e, `Server/src/speech.c`: the page texts are at lines 2108 to 2551, and the whisper text at line 3165. `tokenize_recipients` in `Server/src/mail.c` lines 1066 to 1116 splits at commas if the list holds one outside double quotes, else at spaces, and reads double quotes in both cases. `Server/src/speech.c` uses it for page and whisper from commit 59112c5f of 2026-06-10.
- Evennia v6.1.0: the page header is in `evennia/commands/default/comms.py`, and the whisper text in `evennia/objects/objects.py` line 2900. Both commands split at commas only. `muxcommand.py` line 178 keeps an empty part, so `tell Jo Ann,=hi` has an empty second receiver. `page` then looks for an account with an empty name, finds none and sends nothing.
- AresMUSH v2.16.0: the page line comes from the locale and the formatter of the plugin `page`. The markers `<` and `>` and the text `PM` come from the configuration of the game.

These are sources, not documentation, so no task reads a documentation page about a game first. The live games of D10 check TinyMUX and Evennia.

## Goals / Non-Goals

**Goals:**

- Names that need no new store and no new file format.
- One parser of a list of names for the server and the client.
- Patterns that a user can change and try with no server.

**Non-Goals:**

- A change of the journal file, of `NewEvent` or of the capability `event-journal`.
- A general system of actions on a line. #410 holds that.
- The exact grammar of each game. Completion reads the grammar of `@mu/mux`.

## Decisions

### D1: The server finds the names when it sends an event

`Event` in `crates/mu-proto/proto/mu/v1/portal.proto` gets `repeated string player_names = 9`. `event_stream` in `crates/mu-server/src/service.rs` fills it. A new type `NameFinder` in a new module `crates/mu-core/src/player_names.rs` does the work. Each event stream holds one `NameFinder`. It reads the `names` of the world of the event from the portal, as D5 says. For a line from the game it runs the patterns (D2). For an `input` event of the player it runs the parser of D3 on the text, which is the text that the game got. Each other event gets no name.

The server then leaves out each name that equals the login name or the character part of the id, in any case. A login name can have double quotes around it, because the login line needs them for a name with a space. The comparison takes them off. D5 says where it gets them. `mu world match --names` does not leave them out, because it shows what a pattern finds.

So the journal file does not change. The events that a journal holds today give names at once, and a better pattern also repairs old lines. The decision comment on #409 said that the names are in the journal. That holds for their source: the lines are in the journal, and the names come from them at each read.

Alternative: a field `names` of the stored event. Rejected: it changes the file format and its hash chain, so the server refuses each journal file of today. It also keeps the result of a wrong pattern for ever.

Alternative: the client finds the typed names itself. Rejected: the old events come before the list of the worlds, so the client does not know the name commands yet.

### D2: A pattern is a regex with the guards of a line rule

`names.patterns` is a list of regexes of fancy-regex, with the limits of a rule pattern. Group 1 is the name. The patterns see the output of `plain`, cut at `match_kib`, as the rules do.

The guards of `RuleState` move into a type `MatchGuard` in `crates/mu-core/src/rules.rs`. It holds the clock, the catch of a panic, the set of subjects that are off, and the set of reported errors. `RuleState` uses it with a rule id as the subject, and `NameFinder` uses it with `names.patterns[<i>]`. The behavior of `RuleState` does not change, and its tests stay as they are.

`NameFinder` has two rules of its own on top of the guard. First, each error of the engine turns the pattern off, such as the backtrack limit or a stack overflow, as a slow match and a panic do. A line rule stays on there, because the user needs its stream. So each pattern gives one error until the next connect. Second, it gives only the first error of one match. A match at the backtrack limit can also take more than 250 ms, and the guard then reports both. The guard reports the engine error first, so that is the one that goes out. The text of a panic can quote the line, so it is not in the error.

A `NameFinder` holds one `MatchGuard` for each world. It starts a new one at each connect event of the world, and when the patterns of the world change. It gives its errors to the caller. `event_stream` writes them with `tracing::warn`, with the world and the subject and not the line. `mu world match --names` writes them to stderr.

Alternative: an action `name` of a line rule. Rejected: only the first rule that matches a line applies, so a rule of the user for pages would take the line away from the name rule.

### D3: One type and one parser of names, in `mu-config`

A new module `crates/mu-config/src/player_name.rs` holds two things. `PlayerName` is a checked name: trimmed, 1 to 64 characters, no control character, and none of `,`, `=`, `"`, `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`. A game can run a text with one of the last nine as code, and a hostile game line must not put such a text in a page. `NameList::parse(line, commands)` finds the list of names of a line: the command word, one or more spaces, and the text up to the first `=` or the end. A space is one of the bytes that `is_space` of `crates/mu-core/src/lua/mux.lua` takes: the space, and the bytes 9 to 13. A no-break space is part of a name. `NameList` gives the byte range of the list, whether a `=` ends it, and its names. `mu-core` and `mu-tui` both depend on `mu-config`, so the server and the client use the same parser.

A list with a double quote splits as TinyMUX splits it: a quoted text is one name, and spaces and commas split the rest. Each other list splits as `names_of` of `crates/mu-core/src/lua/mux.lua` does. A typed line gives names only if a `=` ends the list, because `page hello there` goes to the last person.

The parser is a short hand-written split, with no new crate. Alternative: winnow, which `mu-config` uses for layouts. Rejected: the grammar is one prefix and one split, and it reports no error.

### D4: The table `names`

`NamesFields` in `crates/mu-core/src/world/layer.rs` holds `commands` and `patterns`, both optional lists. `Quirks` gets the same table. The merge takes a list whole from the last layer that sets it, as it does for each value. `resolve.rs` gives a list that no layer sets as empty, with the source `default`, and `FIELD_PATHS` gets `names.commands` and `names.patterns`. `check.rs` checks the limits of the spec and compiles each pattern, so a bad pattern is an error at the load. The resolved world holds a `Names`, a cheap clone with the compiled patterns. `same_values` compares the texts.

The types set the two lists. `pennmush` and `rhostmush` get the commands from `tinymux` and set their own patterns. In this list, `NAME` is `([^,:="()\[\]“”]+?)` and `WORD` is `([^\s,:="()\[\]“”]+?)`. `END` is `(?=[\s,.!?;:]|$)`. The files hold the whole regexes:

- `tinymux`: `^(?:To [^:]+, )?NAME pages: `, `^From afar, (?:to [^:]+: )?WORD(?:'s)?END`, `^NAME whispers “`
- `pennmush`: `^NAME(?: \([^)]*\))? pages(?: [^:]+)?: `, `^From afar(?: \(to [^)]*\))?, WORD(?:'s)?END`, `^NAME whispers(?: to [^:]+)?: `, `^You sense: WORD(?:'s)?END`
- `rhostmush`: `^(?:\(To: .*?\) )?NAME(?:\([^)]*\))? pages: `, `^(?:\(To: .*?\) )?From afar, WORD(?:\([^)]*\))?(?:'s)?(?=[\s,.!?;:(]|$)`, `^(?:\(To: .*?\) )?You sense that NAME(?:\([^)]*\))? is looking for you in `, `^NAME whispers "`
- `evennia`: `^Account NAME pages: `, `^NAME whispers: "`
- `aresmush`: `^<PM> \(to [^)]*\) WORD(?:'s)?END`

The scenarios of `world-config` hold the lines that these patterns must read. A script outside the repository ran the patterns on those lines with the regex engine of Python, and each one gave the right name. The tests run them with fancy-regex.

Alternative: the type holds one page format as a template. Rejected: each server has four or more formats, and a regex is what a user of line rules knows.

### D5: The session gives out its names

`SessionParts` and `Entry` get a second `watch` channel, beside `line_break`. Its value is a `NameSettings`: the `Names` of the world, its `match_kib`, and its login name if it has one. `NameFinder` needs nothing else, and it reads the character part from the id of the event. The session publishes the new value where it publishes the line break, at the start and at each connect that takes new settings. A change counts as a change of the list of the worlds, so each client asks for the list again. `Portal::names(world)` reads the channel, and gives none for a world that the portal does not hold. The login name is not a secret, but it does not go to a client in this change. `World` in the API gets `repeated string name_commands = 5`.

Alternative: the line break goes into the same struct. The apply can choose it if the two sends make the code longer. The behavior is the same.

### D6: The client keeps the names

A new module `crates/mu-tui/src/names.rs` holds `KnownNames`, one for each `World` of the model. It is a list with the newest name first, and each entry holds the spelling and whether a game line gave it. `on_event` in `crates/mu-tui/src/update.rs` gives it the `player_names` of each event, before the branch that leaves early for `echo = "hide"`. `KnownNames` does the join of the words of a known name, the merge of two cases and the limit of 1000. For the join, it reads the list from the text of the typed line with `NameList`, and takes the first word as the command. So it sees a word that the server left out as the own character, and it does not join names that a comma or a quote keeps apart. The server leaves out the own character (D1), because the client knows only the id, and an id holds no space and no capital letter. A `Reset` clears it, and the replay fills it again. The client checks each name again with `PlayerName`, because the server can be another build.

Two names are equal if their lowercase forms are equal, with `str::to_lowercase`.

### D7: Completion of a name uses the present machine

`Matches` gets a third kind, `Player`. `matches` first reads a client command, as now. If the text is none, it calls `NameList::parse` with the name commands of the world in focus, and finds the word at the cursor. So `complete`, `complete-next`, the ghost text and the menu need no second path. `completion.rs` decides three things by the kind: the filter (prefix only), the text to insert (a comma after a spaced name in a list with no comma), and the title `name`. With a cursor in a name list, `complete` gives true with no match, so the key does not reach the editor. A move of the focus closes the menu, because its matches belong to the world and the editor that it left.

The text after the cursor and before the next comma, space or `=` stays as it is. A name with a space is not offered after a name with no comma before it, because a comma after it would join the two names. It is also not offered before two or more names with no comma, because the new comma would join those. Before one name it is offered, and the comma splits the two.

Alternative: quotes around a spaced name, as TinyMUX reads them. Rejected: Evennia splits only at commas, and the scripts of Evennia and PennMUSH do not read a quoted name in a list with commas. The comma is the form that `@mu/mux` defines for each type.

### D8: TinyMUX gets `mux-page` and `mux-whisper`

`crates/mu-core/src/world/types/tinymux/mux-page.lua` and `mux-whisper.lua` act on a line whose list holds a comma and no double quote. They write the names with `mux.join(names, " ", true)`, so `p Jo Ann,=hi` becomes `p "Jo Ann"=hi`. `pennmush` inherits both, and the change deletes `crates/mu-core/src/world/types/pennmush/mux-page.lua`, which does the same work for a list with a comma. A page with no comma or with a double quote now passes as typed, and three kinds of line change by it. The script of today damages `p "Jo Ann" Bob=hi` with more quotes. It takes out the spaces around the `=` in `p Bob = :waves`. It also writes `p "Bob",Ann=hi` with a space for the comma. The game now gets the three lines as typed. `rhostmush` inherits `mux-whisper` and keeps its own `mux-page`, because it joins with commas. That script gives `true` as the last value of `mux.join`, so it quotes a name with a space. It leaves a list with a double quote as typed, so `p "Jo Ann",Bob=hi` still works. Without the `true`, `p Jo Ann,=hi` becomes `p Jo Ann=hi`, which RhostMUSH reads as two names.

The words of the commands are in two places, `names.commands` of each type and the module `@mu/mux`. The module keeps its own words, because a script of the user can call it on any world, and a world can set other name commands. A test compares them: each name command of a built-in type gets to a script of that type, apart from `pm` and `tell` of `aresmush`. No script reads those two. They need none, because AresMUSH has no name with a space, so completion adds no comma there.

One line changes its meaning on TinyMUX: `p Bob Ann, Carol=hi` went to three characters, and now goes to `Bob Ann` and `Carol`. Each other type of mu reads it in that way today.

### D9: `mu world match --names` and the fake world

`WorldCommand::Match` in `crates/mu-cli/src/world.rs` gets the flag `--names`. With it, the verb runs a `NameFinder` over the lines of stdin in place of the rules.

The fake world takes the `Names` of the built-in type `tinymux`. `serve` in `crates/mu-fake-server/src/memory.rs` answers `@line <text>` with `<text>`. The binary tests of the client use it to make a page arrive.

### D10: Tests, live games and docs

The tests of the built binary decide the scenarios, as tasks.md lists them. A property test covers `NameList::parse` and one covers `KnownNames`.

`crates/mu-server/tests/live_games.rs` checks the names on TinyMUX and Evennia. The account pages itself with a text, and the test runs the `NameFinder` of the world on the line that comes back. TinyMUX gets three more lines: a page with no pose, `p "wizard"=` with a mark, and `w "wizard"=` with a mark. The last two prove that the page and the whisper read a quoted name, which is what the new scripts write. The tests of `mu world input` prove the scripts. Evennia also whispers to itself. AresMUSH refuses a page to the sender alone, so no live check runs there. PennMUSH and RhostMUSH have no container.

The client guide `docs/src/content/docs/guides/client.md` gets a section on the names of players. The configuration guide `docs/src/content/docs/guides/configuration.md` gets the table `[names]`, `--names`, and the two new scripts. The decision page `docs/src/content/docs/decisions/world-type-profiles.md` names the quirk. The filter of `.github/workflows/games.yml` gets the files of the name finder, and `docs/src/content/docs/contributing/build.md` names them. Review alone checks the pages.

## Risks / Trade-offs

- [The patterns run again at each start of a client, on each line of the journal] → Each pattern starts at the start of the line and fails early on most lines. Task 6.3 measured 100,000 lines of 200 characters on a release build. With the patterns of `tinymux`, the finder took 63 ms to 89 ms for each of six kinds of line. With no pattern, it took less than 1 ms. The limit was one second.
- [A line of a character looks like a page, such as a pose that starts with `From afar, `] → The list gets a wrong name. It does no more harm than a wrong offer.
- [A pose whisper on TinyMUX and RhostMUSH has the form `You sense Bob waves`] → The patterns leave it out, because `You sense danger` has the same form.
- [A word of a typed page stays in the list, such as a typing error] → Newer names push it down. The user sees the offer before it goes anywhere.
- [A private name shows on the screen during a screen share] → The names come only from lines that the same client shows.
- [The change for #441 and #445 edits the same function] → The apply starts after it merges, and its first task reads the merged code.

## Requirement map

| Requirement | Decision |
|---|---|
| A pattern finds the sender of a game line | D1, D2 |
| A name has a fixed form | D3 |
| A typed line gives the names of its list | D1, D3 |
| The own character gives no name | D1, D5 |
| The journal does not store names | D1, D5 |
| A bad match turns its pattern off | D2 |
| `mu world match --names` shows the name of each line | D9 |
| The client keeps the names of each world | D6 |
| The words of a known name are one name | D6 |
| No ghost text outside a command | D7 |
| Tab outside a command keeps its old effect | D7 |
| The completion menu lists the matches | D7 |
| Typing in the menu edits the command | D7 |
| A name list is the part of a line that takes names | D3, D7 |
| Completion offers the names that start with the word | D7 |
| The ghost text shows a name | D7 |
| Complete puts a name in the list | D7 |
| Built-in types set only quirks | D4 |
| The tables and arrays of a layer | D4 |
| The lists of the table names | D4 |
| A later layer replaces a list of names | D4 |
| Each built-in type sets its name commands | D4 |
| The patterns of TinyMUX find a sender | D4 |
| The patterns of PennMUSH find a sender | D4 |
| The patterns of RhostMUSH find a sender | D4 |
| The patterns of Evennia and AresMUSH find a sender | D4 |
| ListWorlds gives the state of each world | D5 |
| A changed world takes its settings at the next connect | D5 |
| The fake world stands in for a game | D9 |
| The fake world answers like a game | D9 |
| Each built-in type holds its command scripts | D8 |
| A script is a file in the directory of its layer | D8 |
| A built-in type holds scripts | D8 |
| CI runs the live tests for the changes that can break them | D10 |
| PennMUSH pages a list with spaces | D8 |
| RhostMUSH doubles the backslash and pages a list with commas | D8 |
| TinyMUX pages and whispers a list with commas | D8 |

## Reuse

- `crates/mu-core/src/player_names.rs` (new) uses `plain`, `cut` and the compile of a pattern from `crates/mu-core/src/rules.rs`, and the guards that move into `MatchGuard` there.
- `crates/mu-config/src/player_name.rs` (new) follows the checked names of `crates/mu-config/src/names.rs`.
- `NamesFields` follows `AntiIdleFields` in `crates/mu-core/src/world/layer.rs`, `crates/mu-core/src/world/check.rs` and `crates/mu-core/src/world/resolve.rs`.
- The channel of `Names` follows `line_break` in `crates/mu-core/src/session.rs`, `crates/mu-core/src/portal.rs` and `crates/mu-core/src/registry.rs`.
- `crates/mu-tui/src/names.rs` (new) is the list of a world. The completion of a name uses the functions of `crates/mu-tui/src/completion.rs`.
- `crates/mu-core/src/world/types/tinymux/mux-page.lua` (new) and `crates/mu-core/src/world/types/tinymux/mux-whisper.lua` (new) take the place of `crates/mu-core/src/world/types/pennmush/mux-page.lua` (removed).
- The flag `--names` follows the match verb in `crates/mu-cli/src/world.rs`.
- The line `@line` follows `@drop` in `crates/mu-fake-server/src/memory.rs`.

## Invariants

- I1: No name is written to the journal. Enforced: `crates/mu-core/src/player_names.rs`. Test: none: the event of the journal has no field for a name, so review alone checks that the change adds none.
- I2: Each name that the server sends has 1 to 64 characters and holds no control character and no character that splits a list, ends it or runs code in a game. Enforced: `crates/mu-config/src/player_name.rs`. Test: the property test `a_parsed_list_gives_only_good_names` in `crates/mu-config/src/player_name.rs`.
- I3: A completion in a name list changes only the word, and adds at most one comma. Enforced: `crates/mu-tui/src/completion.rs`. Test: the property test `a_name_changes_only_the_word` in `crates/mu-tui/tests/app.rs`.
- I4: The list of a world holds at most 1000 names, and no two that differ only in case. Enforced: `crates/mu-tui/src/names.rs`. Test: the property test `known_names_are_unique_and_bounded` in `crates/mu-tui/src/names.rs`.
- I5: The patterns never change the streams of a line. Enforced: `crates/mu-server/src/service.rs`. Test: the scenario "The sender of a page" in `crates/mu-cli/tests/worlds.rs`.
- I6: The parser and the module `@mu/mux` split a list with no double quote in the same way. Enforced: `crates/mu-config/src/player_name.rs`. Test: the property test `the_parser_splits_as_the_module_mux` in `crates/mu-cli/tests/world_input.rs`, with lists of letters, commas, spaces, tabs and no-break spaces.

## What enforces each rule

- Tests of the built binary decide each scenario, as tasks.md lists them. `mise run check` runs them in CI.
- The live games check the formats of TinyMUX and Evennia. The games workflow runs them for a change of a type.
- Review alone checks the documentation pages, and the formats of PennMUSH, RhostMUSH and AresMUSH against a real game.

## Not covered

- Characters with no width in a name, such as U+200B. Such a name looks like another one, and the game does not find it.
- A name with a space in a page that is a pose. The pattern gives its first word.
- The other receivers of a page to several characters. Only the sender gives a name.
- A typed name with a space on Evennia, before the list holds that name. Its words are two names.
- `tell` on Evennia, which fails with a comma after the last name.
- `me`, `here` and `#12` in a typed list. They go in the list as typed.
- A `WHO` list (#447).
- A client that is attached while the patterns change. It gets new names only for later lines, until it starts again.
- A list of names longer than one screen row, and the place of the cursor in it. The editor handles it as any other text.
