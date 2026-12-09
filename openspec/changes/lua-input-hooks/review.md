---
verdict: approve
phase: plan
reviewed_at: 2026-12-09T02:44:32+00:00
head: 62b8ed55b0b44d1cd21afe981559342cafb35b7a
round: 2
next_id: 20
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
| Run /opsx:propose for #375 (the owner answered go ahead) | goal | A script registers one input function; The input function decides what the game gets; A refused line tells the player why; The scripts run from the character to the built-in type; The scripts run on each Send and on no other line; A script knows its world and the origin of a line; A script gets only the safe libraries; Each script has its own global names; A Lua error holds the line; A call has an instruction limit; The Lua state of a world has a memory limit; A slow call turns the script off; A script that is off skips its lines until it is on again; A script writes to the log through mu.log; Warnings and errors of a script count against the rate; A script reads the time through mu.time; A script that does not load at the start is left out; `mu world input` shows what the game gets; Rules and scripts accumulate; The tables and arrays of a layer; What the configuration directory holds; A script is a file in the directory of its layer; A Lua file with no layer is an error; Show lists the scripts of a world in their run order; A built-in type can hold scripts; A hook can change a line before the journal; A changed world takes its settings at the next connect; A fake world takes the rules of global.toml; A reload applies changed scripts to the open session; A changed script that does not load keeps the old scripts; A hook can refuse a player line; A reload prints each change of a world; A reload reports a script that does not load; A script error names its kind |
| The server gets a Lua 5.4 runtime. Each world has one Lua state, inside the session of that world. No client runs Lua. | what-changes | A script registers one input function; The Lua state of a world has a memory limit; A reload applies changed scripts to the open session |
| A script is a Lua file under `scripts/` in the configuration directory, in the directory of its layer. The file name without `.lua` is the id of the script. A built-in type can also hold scripts, inside the binary. | what-changes | A script is a file in the directory of its layer; A Lua file with no layer is an error; What the configuration directory holds; A built-in type can hold scripts; A fake world takes the rules of global.toml |
| BREAKING: a layer file no longer takes the array `scripts`. The array `disable` still removes an inherited script by its id, and a script with the id of an inherited script still replaces it. | what-changes | The tables and arrays of a layer; Rules and scripts accumulate |
| A script registers one function for the lines of input, and the functions run from the character, the game and global.toml to the type chain, in the sort order of the file names within a layer. | what-changes | A script registers one input function; The scripts run from the character to the built-in type; The scripts run on each Send and on no other line; Show lists the scripts of a world in their run order |
| The function passes the line, changes it, drops it, or refuses it with a text for the player. A refused line does not reach the game, and the player gets one echo event with the text and the line. | what-changes | The input function decides what the game gets; A refused line tells the player why; A hook can refuse a player line; A hook can change a line before the journal |
| A script sees the id of the world, the game, the character, the type chain and the login name, and the origin of each line. It sees no secret, and it does not know which client sent the line. | what-changes | A script knows its world and the origin of a line |
| Every script runs with limits: only `string`, `table`, `math` and `utf8`, 1,000,000 Lua instructions and 250 ms for one call, and 16 MiB for the Lua state of a world. | what-changes | A script gets only the safe libraries; Each script has its own global names; A call has an instruction limit; A slow call turns the script off; The Lua state of a world has a memory limit |
| A script gets logging and a clock from the engine. `mu.log.warn` and `mu.log.error` make a script error event. `mu.log.debug`, `mu.log.info` and `print` go to the log of the server. | what-changes | A script writes to the log through mu.log; Warnings and errors of a script count against the rate; A script reads the time through mu.time; A script error names its kind |
| A hook that fails holds its line, and one script error names the script and quotes the line. After a Lua error, the script stays on. After a limit, the script is off until it loads again or the world connects again. | what-changes | A Lua error holds the line; A call has an instruction limit; The Lua state of a world has a memory limit; A slow call turns the script off; A script that is off skips its lines until it is on again; A script error names its kind |
| `mu config reload` applies a changed script to the open session at once, and does not touch the connection. If a changed script does not load, the world keeps all its old scripts, and the reload reports the error. | what-changes | A reload applies changed scripts to the open session; A changed script that does not load keeps the old scripts; A changed world takes its settings at the next connect; A reload prints each change of a world; A reload reports a script that does not load |
| At the start of a session, a script that does not load is left out, with one script error. The other scripts run. | what-changes | A script that does not load at the start is left out |
| A new verb, `mu world input <world>`, reads lines from stdin and prints the line that the game gets for each one. It needs no server. | what-changes | `mu world input` shows what the game gets |
| The decision page for Lua and the guide for the configuration describe all of this. | what-changes | none |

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
| 1 | plan | pass | 127582a7f2ceac6b40b9079b1c1eeee37fd094f4 | 8d640a20c62f0d89d1238b05ae373f53b786bb0660761d8c1b9d5ec2541ec48e | 75bbad70a3ae | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 62b8ed55b0b44d1cd21afe981559342cafb35b7a | 7ecece151c0058176ef55cde61a9e74a32af15c0946b7d7f981cd2e3fbc5535d | b5c47a10146e | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: The fields of the world"],"stdout is the line `alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria`"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D5 builds mu.world.types from ResolvedWorld, but ResolvedWorld holds no type chain at head, and no decision adds one. The resolver drops the chain after the merge. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: Each level in the dry run"],"stderr holds five lines, and each one holds `a`, its level and `t`"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.75 | A Note has only a kind and a text, and both warn and error give the kind lua-log. So the dry run cannot print the level warn or error that the scenario asks for. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: A file of bytecode"],"stderr names `scripts/global/bin.lua`"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.81 | Several load scenarios need the path of the script on stderr, but D12 prints the id, and no decision says that a lua-load note holds the path. The Lua message of a refused binary chunk or of a hook stop carries no chunk name. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page for Lua and the guide for the configuration describe all of this."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? suggestion 0.64 | An item of What Changes asks for documentation pages that no requirement carries. D13 and tasks 2.4, 4.2, 5.2 and 6.3 produce the pages, and the project context says that no test reads a documentation page. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A syntax error in a script"],"the exit status is 1"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D10 says config_verb.rs already exits with 1 for each failure. At head it prints failures but exits with 1 only when notices is not empty, so a script that does not load at a reload exits 0. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A built-in type holds scripts in the binary"],"`resolve` takes its layers as an argument, so a test gives it a built-in layer with a script."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D4 says a test can give resolve a built-in layer because resolve takes its layers as an argument. At head resolve reads the built-in layers itself, and refuses a given type layer with the name of a built-in type. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q1: Where does the Lua file of a script live, and what names it?"],"The server takes each Lua file of a directory in the sort order of the file names, as the usual drop-in directories do."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Clarify Q1 and the proposal order scripts by file name, but D3 and the spec sort by the bytes of the id. The two differ when an id is a prefix followed by '-': a.lua runs after a-x.lua by file name, before it by id. No reason is recorded. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Risks / Trade-offs"],"Invariant I3 has a test for each path that Lua 5.4 gives: `pcall`, `xpcall` with a handler, `__close` and `__gc`."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The design relies on the count hook to stop a __gc method, but Lua 5.4 turns hooks off while it runs a finalizer (lgc.c GCTM sets allowhook to 0). An endless loop in __gc then never returns and blocks the session. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D12: `mu world input`"],"It does not apply the `line_break` of the world, and it has no rate limit. Both belong to the session."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The dry run prints a string result that holds LF as lines the game gets, while the session drops that line with a line-break error. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"It also puts one in a `__close` method and in a `__gc` method."] | duplicate | R-8 |  |  |  | Lua 5.4 turns debug hooks off inside a __gc finalizer, so the count hook cannot stop an endless loop there and I3 cannot hold. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: The input function decides what the game gets"],"IF it returns any other value, THEN the server SHALL treat the call as a Lua error."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | No test passes `true`, the other side of the `false` drop, so a host that drops on any boolean passes every planned test. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: A script knows its world and the origin of a line"],"The input function SHALL get the line and its origin: `player`, `script` or `system`."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Only the origin `player` is tested, and only through the dry run, which hard-codes it. A session that passes `player` for a handler line passes every planned test. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Scenario: A call under the limit"],"runs a loop of 1000 steps in its input function"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The test below the instruction limit runs 1000 steps, deep inside the range of 1,000,000. No test sits near the limit or runs two scripts on one line. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The load, and the swap at a reload"],"`Request::Replace` of the same reload carries the hooks that are good at that time."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | No test sends a line after a reconnect that follows a reload with a field change. The Change path rebuilds the setup, so the pending Settings can take a host other than the served one. |
| R-15 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-cli/tests/world_config.rs",1143] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The one test of a rule and a script with one id uses the `[[scripts]]` array, which becomes an unknown field. No task plans that check again with a Lua file. |
| R-16 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: Each script has its own global names"],"A global name that one script sets SHALL NOT be visible in another script of the same world."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | getmetatable is allowed and the metatable of an environment reads from the shared base table. A script can write a name there that each other script then sees. |
| R-17 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Scenario: Each kind of a Lua script error"],"a slow call gives the kind `lua-slow`"] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Task 4.2 must prove that a slow call gives the kind lua-slow in an engine test, but the timer is private and no real slow call is planned. The task names no step that makes the note. |
| R-18 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`Timer` and `Stopwatch` follow `Guard` and `Watch` in `crates/mu-core/src/rules.rs`, with the same limit of 250 ms."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The design adds a second 250 ms slow-call limit and a second timing seam (Timer/Stopwatch) beside the existing SLOW_MATCH and Guard/Watch, so the two limits can drift apart. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: A reload reports a script that does not load"],"IF a script of a world does not load at a reload, THEN the command SHALL print one line on stderr for that world."] | fixed | 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.69 | A world that a reload adds with a script that does not load can take the path of a start, which leaves the script out with no stderr line and an exit status of 0. |
