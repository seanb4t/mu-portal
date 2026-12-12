---
verdict: approve
phase: plan
reviewed_at: 2026-12-12T00:08:21+00:00
head: 88e162224e1af54633e1c3c5f5c40cf719930154
round: 2
next_id: 18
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
| capture character names | goal | A pattern finds the sender of a game line; A name has a fixed form; A typed line gives the names of its list; The client keeps the names of each world; The words of a known name are one name |
| tab completion in commands like page, whisper | goal | A name list is the part of a line that takes names; Completion offers the names that start with the word; Complete puts a name in the list; Tab outside a command keeps its old effect; Each built-in type sets its name commands |
| Tab, Shift+Tab, the ghost text and the completion menu work in the list of names of a page or a whisper. `page bo` and Tab give `page Bob`. | what-changes | No ghost text outside a command; Tab outside a command keeps its old effect; The completion menu lists the matches; Typing in the menu edits the command; A name list is the part of a line that takes names; Completion offers the names that start with the word; The ghost text shows a name; Complete puts a name in the list |
| The names come from two sources. The first is the senders of the pages and the whispers that the character gets. The second is the names that the user types in a page or a whisper. | what-changes | A pattern finds the sender of a game line; A name has a fixed form; A typed line gives the names of its list; The words of a known name are one name; The patterns of TinyMUX find a sender; The patterns of PennMUSH find a sender; The patterns of RhostMUSH find a sender; The patterns of Evennia and AresMUSH find a sender; The fake world answers like a game |
| The newest name comes first. Each client builds the list from the journal, so the names survive a restart of the client and of the server, and each device has them. | what-changes | The client keeps the names of each world; The words of a known name are one name; The journal does not store names |
| The server finds the sender of a line with patterns, and gives the names of an event to each client. It stores nothing new, so a journal of today gives its names at once. | what-changes | A pattern finds the sender of a game line; The journal does not store names; A bad match turns its pattern off |
| A world gets a table `[names]` with two lists: `commands`, the commands that take names, and `patterns`, the patterns that find a sender. Each built-in type sets both. | what-changes | Built-in types set only quirks; The tables and arrays of a layer; The lists of the table names; A later layer replaces a list of names; Each built-in type sets its name commands; The patterns of TinyMUX find a sender; The patterns of PennMUSH find a sender; The patterns of RhostMUSH find a sender; The patterns of Evennia and AresMUSH find a sender; ListWorlds gives the state of each world; A changed world takes its settings at the next connect; The fake world stands in for a game |
| `mu world match --names` shows the name that the patterns find in each line of stdin. | what-changes | `mu world match --names` shows the name of each line |
| On TinyMUX, a page or a whisper to a list with commas now works with a name that holds a space. New scripts write `p Jo Ann,Bob=hi` as `p "Jo Ann" Bob=hi`. PennMUSH and RhostMUSH get the new whisper script too. | what-changes | TinyMUX pages and whispers a list with commas; Each built-in type holds its command scripts; RhostMUSH doubles the backslash and pages a list with commas |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6f7b560ea497240dba18678ad780f4ec18759ef0 | d5f919b7cab19cdd511c7fd04df679298d5f4c8cee53f03dae642b4f35b8f914 | 0c8270c361ef | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 88e162224e1af54633e1c3c5f5c40cf719930154 | fbd4f35d983b2154372f03526709b84953bf6c3efee1479638ec64a4666dad72 | 27e35c0b8c07 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A bad match turns its pattern off"],"The pattern SHALL be off for the rest of that stream until a connect event of the world."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | pap-1: No decision turns a name pattern off after a match that passes the backtrack limit. The guards of RuleState that D2 moves keep the subject on in that case.; ped-3: Nothing in the plan turns a name pattern off after the backtrack limit. D2 moves the guard of RuleState unchanged, and that guard leaves the subject on after the limit. The scenario cannot see it, because the guard reports each error only once: a probe of three such lines with a rule also gave one line on stderr. |
| R-2 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/mux-commands/spec.md","Requirement: RhostMUSH doubles the backslash and pages a list with commas"],"they SHALL join its names with commas and no space, and put a name that holds a space in double quotes."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.70 | D8 makes mux-page of rhostmush quote each name with a space, but gives it no test for a list that already holds a double quote. The module keeps typed quotes in the name, so `p "Jo Ann",=hi` becomes `p ""Jo Ann""=hi`. Today the script sends `p "Jo Ann"=hi`. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A pattern finds the sender of a game line"],"A pattern SHALL see the text of the line with no color codes, up to `match_kib`."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | pap-4: No decision gives the event stream the match_kib of a world. D5 publishes only Names, which D4 defines as the two lists and the compiled patterns, and match_kib stays in the private settings of the session.; ped-5: The event stream has no source for match_kib. D5 gives out only Names, which holds the commands and the compiled patterns, and match_kib is a separate setting of each session. No task brings it to event_stream, and no test reads a line at the limit. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/mux-commands/spec.md","Requirement: RhostMUSH doubles the backslash and pages a list with commas"],"put a name that holds a space in double quotes"] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.89 | On rhostmush, a page whose list holds a comma and a quoted name breaks: with D8, `p "Jo Ann",Bob=hi` becomes `p ""Jo Ann"",Bob=hi`. The same line passes unchanged today. Only the TinyMUX requirement excludes a list with a double quote. |
| R-5 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/command-completion/spec.md","Requirement: Completion offers the names that start with the word"],"IF the name list holds a name before the word and no comma, THEN a name with a space SHALL NOT be a match."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.75 | Completion of a spaced name before two or more names merges the later names. With the cursor after `jo`, `page jo Bob Carl=hi` becomes `page Jo Ann, Bob Carl=hi`, and the list then holds one receiver `Bob Carl`. The rule looks only at names before the word. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Scenario: A pattern that backtracks too much"],"stderr holds one line, which contains `names.patterns[0]` and `backtrack limit`, and the exit status is 0"] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | One match at the backtrack limit that also takes more than 250 ms gives two errors through the guards that D2 reuses, SlowMatch and SlowRule. So the single warning and the single stderr line of the scenarios do not hold on a busy machine. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D10: Tests, live games and docs"],"a page with no pose, and `p wizard,=` with a text, which proves the new script."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The live line `p wizard,=` does not prove the TinyMUX script. TinyMUX splits at commas itself, so the page arrives with no script too. The script matters only for a quoted name, and an earlier design says that TinyMUX does not read quotes in a list. No live line checks that fact. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"Untested on a live game: the patterns and the whisper script on PennMUSH and RhostMUSH."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The plan never shows how the whisper of TinyMUX splits its list or whether it reads double quotes. Context cites only the split of the page, and D10 sends no whisper on TinyMUX. The proposal names the whisper script as untested only on PennMUSH and RhostMUSH, and task 8.1 claims the whisper requirement. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A bad match turns its pattern off"],"The server SHALL write one warning to its log that names the world and the pattern"] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | A match that ends at the backtrack limit after more than 250 ms gives two errors with the guard that D2 reuses, but the spec allows one warning. The tests match_names_of_a_slow_pattern and the_warning_of_a_slow_name_pattern then fail on a busy machine. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"The character of the world SHALL NOT be in its list."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The client can leave out the own character only if its name equals the character part of the world id. That part holds only a-z, digits and hyphens, and login.name is free text, so a character `Jo Ann` or `Jo_Ann` stays in its own list. D6 names no source for the name, and ListWorlds carries none. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"The list SHALL hold at most 1000 names, and the oldest SHALL go first."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | No planned test names the edge of 1000 names or the name that goes out at 1001. A property test with generated lists of a usual size never reaches the limit, so known_names_are_unique_and_bounded passes with no limit in the code. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: The journal does not store names"],"An event of a world that the server does not hold SHALL carry no name."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The null case of the world has no scenario and no test: a journal event of a world that left the configuration. The scenarios of the requirement cover only a configured world. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"For an event with several names, the last one SHALL be the first in the list."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The order of several names of one event has no scenario, and no named test covers it. A client that puts the first name of `page Bob Ann=hi` at the front passes each planned scenario. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D8: TinyMUX gets `mux-page` and `mux-whisper`"],"`pennmush` and `rhostmush` inherit `mux-whisper` and replace `mux-page` with their own."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The new tinymux mux-page.lua rewrites a comma list to quoted names with mux.join(names, " ", true), which pennmush/mux-page.lua already does. D8 keeps both and does not say why PennMUSH cannot inherit the TinyMUX script. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-core/src/lua/mux.lua",62] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The command words that take names now live in two places: the new `names.commands` list per type, and the word tables hard-coded in mux.lua (p/page, w/whisper). Nothing ties them. Evennia and AresMUSH add `tell` and `pm` to the list, and the scripts do not know them. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"The comma tells every built-in type that `Jo Ann` is one name."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.72 | The comma after a spaced name relies on the scripts to clean the list, but no script reads `tell`. On Evennia, a completed `tell Jo Ann,=hi` reaches the game with the comma and an empty second receiver, and the plan does not say what Evennia does with it. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"The parser and the module `@mu/mux` split a list with no double quote in the same way."] | fixed | 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | I6 holds over every list with no double quote, and its test runs a fixed table. The two splits can differ on a space outside ASCII: the module splits by bytes, and a split at Unicode spaces in Rust also splits at a no-break space. A probe of `p Jo<U+00A0>Ann=hi` on pennmush kept one name. |
