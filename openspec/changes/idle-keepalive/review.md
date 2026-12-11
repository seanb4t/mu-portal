---
verdict: approve
phase: plan
reviewed_at: 2026-12-11T19:24:02+00:00
head: ae5a2da19084676ea92f35f09a2db1bd971b9caf
round: 2
next_id: 16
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
| I want both: the keepalive that keeps the connection open | goal | The keepalive keeps an idle world connected; The connection fields have defaults |
| the latter ( anti game idle ) | goal | The anti-idle line keeps the game from booting an idle player |
| needs to be probably per user configured | goal | The tables and arrays of a layer; Each value is in its range; The text of each text field; The connection fields have defaults; Anti-idle needs a command; A script registers one idle function; The idle functions decide the anti-idle line; A Lua error in an idle function sends nothing; `mu world input --idle` shows the anti-idle line |
| with some options that work per world type | goal | Each built-in type sets an anti-idle command; Built-in types set only quirks |
| **BREAKING**: The keepalive sends telnet `IAC NOP` and no game line. `[keepalive]` keeps `mode` and `seconds`. The field `keepalive.command` and the mode `interval` go away. | what-changes | The keepalive keeps an idle world connected; The tables and arrays of a layer; The scripts run on each Send and on no other line; Metrics of the worlds |
| Each world has a keepalive by default, with `keepalive.mode = "idle"` and `keepalive.seconds = 60`. `keepalive.mode = "off"` turns it off. | what-changes | The connection fields have defaults; The keepalive keeps an idle world connected |
| A new table `[anti_idle]` holds `mode`, `command` and `seconds`. With `anti_idle.mode = "idle"`, the world sends the anti-idle line after `anti_idle.seconds` with no line written to the game. The default mode is `off`, and the default of `seconds` is 600. | what-changes | The tables and arrays of a layer; Each value is in its range; The text of each text field; The connection fields have defaults; The anti-idle line keeps the game from booting an idle player; Anti-idle needs a command |
| **BREAKING**: The built-in types set `anti_idle.command` and no `[keepalive]` table. `tinymux` sets `@@`, and `pennmush` and `rhostmush` get it from `tinymux`. `evennia` sets `idle`, and `aresmush` sets `keepalive`. | what-changes | Built-in types set only quirks; Each built-in type sets an anti-idle command |
| A script can register an idle function with `mu.on_idle`. The idle functions run as a chain, with the contract of the input functions. The chain starts with `anti_idle.command`. | what-changes | A script registers one idle function; The idle functions decide the anti-idle line; A Lua error in an idle function sends nothing; The scripts run on each Send and on no other line |
| The journal records each anti-idle line as an input event with the source `system`. The client shows it in the stream `sent`, with the mark of a system line. | what-changes | The journal records each anti-idle line; The echo of an anti-idle line |
| `mu world input <world> --idle` prints the anti-idle line that the game gets, with no server. | what-changes | `mu world input --idle` shows the anti-idle line |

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
| 1 | plan | pass | 841b83ecd9fca86afde2ae116205bb2eab07abd8 | 49ab9aff1b3a03c4e6508db3830b8fab2ac287593149078e86d1febc9ebd72ba | ca68c4caa54a | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 0d9c8c97098cf68a056de970fb5186cb3b97c630aa0fb0f65b60e0cc5243b987 | e42689a13484 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: An idle function skips a deadline"],"**THEN** the game gets `@@` at the time 120 and no other line"] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The session cannot reach the idle functions: D4 puts run_idle on LuaHost alone, but the session holds its scripts only as dyn Hook, and the Hook trait gets no idle method. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: An idle function replaces the line"],"**THEN** stdout is the line `@@ x`"] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | LuaHost keeps only the scripts that register an input function, so a script with only mu.on_idle is dropped at the load and its idle function never runs. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Scenario: The defaults"],"**AND** stdout shows `mode = \\"off\\"` and `seconds = 600` under `anti_idle`"] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The resolved world carries anti-idle only as Option<AntiIdle> of a command and seconds, after Keepalive, which is none for off or no command. So mu world show cannot print the mode-off defaults or a type command, and D7 has no command path. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The configuration has the table `anti_idle`, and the types set its command"],"`mu world show` prints the table `anti_idle` after `keepalive`, through the snapshot of `crates/mu-core/src/world/snapshot.rs`."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | D3 and task 2.2 say mu world show prints through snapshot.rs, but that file is the directory snapshot. mu world show prints through render and value_of in mu-cli and FIELD_PATHS in resolve.rs. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: none: the line check of a `Send` has its own tests, and the property holds by that path."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | I5 (no CR or LF in an anti-idle line) has a planned enforcement point and no test. The Send path has two checks with different results: joined() replaces an LF with line_break, and player_send() drops the line with a script error. Nothing fails if run_idle output goes through the wrong one. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Requirement: The idle functions decide the anti-idle line"],"The limits of a call and the off state of a script SHALL apply as for an input function."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The input and idle functions share one off state, and a limit turns the script off. No task tests either limb: a limit hit in an idle function, or an input-function limit that should make the idle function skip. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Requirement: A Lua error in an idle function sends nothing"],"The script SHALL stay on, and the next deadline SHALL run the idle functions again."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The scenario's idle function returns nothing after its error. So if the Lua error wrongly turned the script off, the game would still get `@@` at 120, and the test cannot prove that the script stays on. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `a_script_does_not_see_an_anti_idle_line` in `crates/mu-core/tests/scripts.rs`, and the scenario \\"A script changes a line\\" that exists."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | For the second half of I3 (idle functions never run on a player line), the design names the existing scenario 'A script changes a line'. That script has no idle function, so the test passes even if `run` calls idle functions. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-config/spec.md","Requirement: Built-in types set only quirks"],"The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template` and `anti_idle.command`."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | A built-in type must set only `anti_idle.command`, so that anti-idle stays off by default. No task tests that the quirk schema refuses `anti_idle.mode` or `anti_idle.seconds`. The layer test that guards built-in fields today clears the whole keepalive table, a pattern that would hide a stray mode. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Scenario: The input functions do not see an anti-idle line"],"- **AND** the journal holds no script error"] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | Scenario 'The input functions do not see an anti-idle line' gets no test from tasks 3.1 and 3.2, which cover its requirement. The nearest test, task 4.2's `a_script_does_not_see_an_anti_idle_line`, checks only that the game gets `@@`, not the journal. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`run_idle` follows `run_with` and the registration of `mu.on_input` in `crates/mu-core/src/lua.rs`."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | run_idle is planned as a second walk over the scripts that follows run_with. The off set, the slow-call note and the Outcome-to-action match would exist twice and could drift. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: Anti-idle is a second timer with its own clock"],"The deadline is the latest of the connect, `last_write` and `last_anti_idle`, plus the seconds."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? suggestion 0.63 | AntiIdle gets its own deadline rule (latest of connect, last_write and its last time, plus the seconds). That is the rule that Keepalive::deadline keeps for the idle mode. Two copies of one formula would sit in world/mod.rs and the timer code. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The keepalive writes a NOP through `write_bytes`"],"its probes do not cross a proxy or a TLS terminator, and the configuration of the host sets their interval."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? should-fix 0.74 | The second reason for rejecting SO_KEEPALIVE is false: socket2, already in the lock file, sets the probe time and interval for each socket. The first reason, about proxies and TLS terminators, still holds. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: An anti-idle line holds no CR and no LF, whatever the idle functions return."] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | I5 is stated over every string that an idle function can return, an unbounded domain. The repository already proves the same property for `joined` with proptest. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/world/check.rs",92] | fixed | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? should-fix 0.82 | Nothing covers an empty anti-idle line, and `## Not covered` does not list it. `anti_idle.command = ""` passes the text check, which tests only for CR and LF, and an idle function may return an empty string. The world would then send an empty line, which may not count as activity on the game. |
