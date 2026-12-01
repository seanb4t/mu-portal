---
verdict: approve
phase: plan
reviewed_at: 2026-12-01T17:23:23+00:00
head: aff883867143a34ba63a1c9a7b1bc8d2f8055858
round: 4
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
| mu config reload applies the worlds with no restart: it also reads the worlds again and applies the result, with no restart of the server | goal | mu config reload applies the directory; Only mu config reload applies the worlds; A reload leaves a fake world alone |
| A new world appears in mu world list and in the client, and it connects if it sets autoconnect | goal | A reload adds a world; The client follows the list of the worlds after a reload; mu config reload applies the directory |
| A removed world leaves the list | goal | A removed world leaves when it is not connected; A world that leaves the list leaves the screen |
| A world with no change keeps its session as it is | goal | A reload prints each change of a world; A reload connects a world that turns autoconnect on; A changed world takes its settings at the next connect |
| A bad world does not stop a running server; the server keeps the last good configuration of that world, writes one line to stderr, and sends a notice to each client that names the file and the field | goal | A bad file keeps the last good world; mu config reload applies the directory; Each client gets the notice of a bad world |
| Owner: a running or connected world is not affected by a reload, unless the configuration no longer holds it | goal | A changed world takes its settings at the next connect; A removed world leaves when it is not connected |
| Owner, on a removed world with an open session: Keep until it closes | goal | A removed world leaves when it is not connected |
| Owner, on a changed world: Any next connect | goal | A changed world takes its settings at the next connect |
| Owner, on autoconnect turned on: Yes | goal | A reload connects a world that turns autoconnect on |
| Owner, on server.toml: Separate issue | goal | mu config reload applies the directory |
| **BREAKING** `mu config reload` also reads the worlds again and applies the result, with no restart of the server. Before this change, a changed world waited for the restart. | what-changes | mu config reload applies the directory; Only mu config reload applies the worlds; A reload leaves a fake world alone |
| A new world joins the list. It connects if it sets `autoconnect`. | what-changes | A reload adds a world |
| A changed world keeps its open session. The new settings apply at its next connect, which can be an automatic reconnect. | what-changes | A changed world takes its settings at the next connect |
| A disconnected world whose `autoconnect` turns on connects. | what-changes | A reload connects a world that turns autoconnect on |
| A removed world leaves the list. A connected one stays until it disconnects, and it does not reconnect. | what-changes | A removed world leaves when it is not connected |
| A world with a bad file keeps its last good configuration. The server writes the line to stderr and sends a notice to each client. | what-changes | A bad file keeps the last good world; Each client gets the notice of a bad world; mu config reload applies the directory |
| The command prints one line for each world that the reload added, changed or removed. | what-changes | A reload prints each change of a world |
| Each attached terminal client follows the new list of the worlds. | what-changes | The client follows the list of the worlds after a reload; A world that leaves the list leaves the screen |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-17 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/271 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | d72abade489fbf404c59bd53896c45fc866e5bf1 | faf65200a84f493b6420c1a8b3e4095226fff0f694176d9f51cad1db270704ab | bbe7dd60c208 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 7fbf11db75b2ad922e20d8c6b597fdad140c9922 | 04a99bdef62c302c8532466bd26807fc2073b792764e2667c4154ded2defd00a | bbe7dd60c208 | changes-requested | 16 | 0 | 0 | 1 | The first pass stopped at the spec check, so no plan agent ran. The owner asked for the agent pass. |
| 3 | plan | check | 0f504affc8eb0d8eebad66df425af702c65ec13d | 1cd4e5584209b19d85f74e5c4b90931e25127fa7290a7f0f321573193030febf | a6a287e6d22d | approve | 0 | 0 | 0 | 0 |  |
| 4 | plan | check | aff883867143a34ba63a1c9a7b1bc8d2f8055858 | b681e5474604596e049ba51da97ca080c1cf69d1ceefc805f657f8a65a79179b | a6a287e6d22d | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed 7fbf11db75b2ad922e20d8c6b597fdad140c9922 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A change is listed once"],"**THEN** stdout holds no line that contains `alpha/`"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | No decision narrows the restart list to server.toml. Each reload then still prints a restart line for every world file that differs from the start, and the scenarios 'A change is listed once' and 'A comment is no change' fail. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload leaves a fake world alone"],"IF a new configured world has the id of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the id and exit with status 1."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload leaves a fake world alone' names D2, but D2 never mentions fake worlds. The store does not know the fake ids, which only mu-cli checks at start, so no decision ignores a configured world with a fake id or gives the stderr line and exit status 1. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload adds a world"],"A new world with `autoconnect = true` SHALL connect."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload adds a world' names D3 and D5, but neither says that an added world with autoconnect connects. The engine connects only the at_start list that Portal::start fixes. |
| R-5 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload connects a world that turns autoconnect on"],"WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload connects a world that turns autoconnect on' names D2 and D4. D2 only compares file values and D4 only holds a new setup until the next connect, so no decision starts that connect. |
| R-6 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A bad character file keeps the world"],"the fake game gets a connection"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The scenario of a bad character file asks that the kept world still connects to its game, and its only covering task runs loader tests that cannot start a server, connect or read an exit status. |
| R-7 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: A bad or unreadable file removes no world. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `an_unreadable_directory_removes_no_world`."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | I2 rests on mapping an error entry at a directory path to the ids under it, and the one planned test reads only an unreadable characters/<game>; the walk also records the error at `characters` itself and at a single character file. |
| R-8 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A removed world leaves when it is not connected"],"the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The retire of a world in the state connecting, whose transport is still opening, has no test; the planned tests cover connected, reconnecting and disconnected only, so an open that completes after the retire can bring back a removed world. |
| R-9 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The configuration watch tells that the list changed"],"an add, a removal, a line break, and the late removal of a retired world"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | No planned test proves that the server sends a new counter on WatchConfig; task 2.1 adds the counter with no test of it, and task 3.1 tests only the client model, so the scenario A new world appears is proven from the counter onward only. |
| R-10 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: Each client gets the notice of a bad world"],"the server SHALL send each attached client a notice that names the file and the field"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The scenario An attached client sees a bad world is covered by a test of a later client only; nothing proves that a reload whose only change is a bad world file changes the store hash, nor that a good file clears the notice. |
| R-11 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"`<id>: removed` or `<id>: removed, stays until it disconnects`"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The output line `removed, stays until it disconnects` and its boundary at the state connected have no test; each_kind_of_change_prints_once uses disconnected worlds, and the engine tests cannot read stdout. |
| R-12 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"Values are compared without `sources`."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | D2 compares values without sources, and the only planned no-change test adds a comment; a value that moves to another layer file, the case that sources would break, has no test. |
| R-13 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A second reload lists a changed server file again"],"**THEN** stdout holds a line that contains `server.toml` and `restart`"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | A world change is listed once and a server.toml change is listed again; the new scenario for the second server.toml line has no named test, and the existing test of that place asserts a world restart line that this change removes. |
| R-14 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: A world that leaves the list leaves the screen"],"WHEN a successful list does not hold a world, the client SHALL hide that world and its tab"] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | Only a successful list may hide a world, and no planned test gives the model a failed list after a list that held worlds. |
| R-15 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D3: The engine registry can change"],"`Portal` gets three operations: add, replace and retire."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | pfi-1: The add operation of D3 needs the per-world channels and spawn of Portal::start, and neither D3 nor Reuse names a shared function.; pfi-3: A reload connects worlds as connect_at_start does, but the design names no reuse of that server connect, and D3 lists no operation for it. |
| R-16 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D4: A session swaps its settings at a connect"],"A replace sends the new `WorldSetup` to the session, which holds it."] | fixed | 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The settings swap of D4 is a second mapping from WorldSetup to session settings, beside the one in Portal::start, with no shared conversion. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"it compares the new set with this set and gives a list of changes"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/271; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The change list of D2 is a diff over unbounded sets of worlds: diff(s, s) is empty, and applying diff(a, b) to a gives b whatever the order of the worlds. |
