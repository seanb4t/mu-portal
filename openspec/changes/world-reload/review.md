---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-01T17:21:09+00:00
head: 7fbf11db75b2ad922e20d8c6b597fdad140c9922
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
| R-2 | plan-approach | blocker | in-change | No decision narrows the restart list to server.toml. Each reload then still prints a restart line for every world file that differs from the start, and the scenarios 'A change is listed once' and 'A comment is no change' fail. | specs/config-store/spec.md > Scenario: A change is listed once — "**THEN** stdout holds no line that contains `alpha/`" | Add to D2 that the restart list holds only server.toml: changed() compares only the server file, and the doc comment of ReloadConfigResponse.restart in portal.proto changes with it. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The row 'A reload leaves a fake world alone' names D2, but D2 never mentions fake worlds. The store does not know the fake ids, which only mu-cli checks at start, so no decision ignores a configured world with a fake id or gives the stderr line and exit status 1. | specs/world-sessions/spec.md > Requirement: A reload leaves a fake world alone — "IF a new configured world has the id of a fake world, THEN the server SHALL ignore that world, and the command SHALL pri" | State in D2 or D5 that serve gives the store the fake ids, and that a reload drops a configured world with such an id from its set and adds a notice that names the id. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The row 'A reload adds a world' names D3 and D5, but neither says that an added world with autoconnect connects. The engine connects only the at_start list that Portal::start fixes. | specs/world-sessions/spec.md > Requirement: A reload adds a world — "A new world with `autoconnect = true` SHALL connect." | State in D3 that add connects a new world with autoconnect as the system, as connect_at_start does, and logs a refused connect. |  |  | unmet-requirement |
| R-5 | plan-approach | blocker | in-change | The row 'A reload connects a world that turns autoconnect on' names D2 and D4. D2 only compares file values and D4 only holds a new setup until the next connect, so no decision starts that connect. | specs/world-sessions/spec.md > Requirement: A reload connects a world that turns autoconnect on — "WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world." | State in D2 that a change from off to on of autoconnect in the file values marks the change, and that the reload call connects that world after the replace when its state is disconnected. |  |  | unmet-requirement |
| R-6 | plan-edges | blocker | in-change | The scenario of a bad character file asks that the kept world still connects to its game, and its only covering task runs loader tests that cannot start a server, connect or read an exit status. | specs/config-store/spec.md > Scenario: A bad character file keeps the world — "the fake game gets a connection" | Plan `a_bad_character_file_keeps_its_connection` in crates/mu-cli/tests/world_reload.rs under task 2.1: start a server with alpha/aria on a fake game port, write port = 0, reload, assert exit 1, call Connect and assert the fake game accepts a connection. Add the requirement to the Covers line of 2.1. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | I2 rests on mapping an error entry at a directory path to the ids under it, and the one planned test reads only an unreadable characters/<game>; the walk also records the error at `characters` itself and at a single character file. | design.md > Invariants — "I2: A bad or unreadable file removes no world. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `an_unreadable_directo" | In task 1.1 add to crates/mu-core/tests/world_config.rs the cases characters at mode 000 (every id kept), characters/alpha/aria.toml at mode 000 (alpha/aria kept), and an unreadable characters/al beside a removed characters/alpha/aria.toml (alpha/aria removed, so the prefix match stops at a slash). Probe output of the current walk: `characters: Permission denied` and `characters/alpha/aria.toml: Permission denied`. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The retire of a world in the state connecting, whose transport is still opening, has no test; the planned tests cover connected, reconnecting and disconnected only, so an open that completes after the retire can bring back a removed world. | specs/world-sessions/spec.md > Requirement: A removed world leaves when it is not connected — "the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect" | Add `a_removed_connecting_world_leaves` to crates/mu-core/tests/portal.rs in task 1.2: hold a fake transport open in Connecting under the paused clock, retire the world, release the transport, and assert the world is not listed and the fake game holds no open stream. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | No planned test proves that the server sends a new counter on WatchConfig; task 2.1 adds the counter with no test of it, and task 3.1 tests only the client model, so the scenario A new world appears is proven from the counter onward only. | design.md > D6: The configuration watch tells that the list changed — "an add, a removal, a line break, and the late removal of a retired world" | Add `the_watch_tells_each_change_of_the_list` to crates/mu-cli/tests/world_reload.rs in task 2.1, after the after_save helper of crates/mu-cli/tests/client.rs: read the first message, then assert a new counter after a reload that adds a world, after the late removal of a retired connected world (no reload), and after a connect that changes the line break. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | The scenario An attached client sees a bad world is covered by a test of a later client only; nothing proves that a reload whose only change is a bad world file changes the store hash, nor that a good file clears the notice. | specs/config-store/spec.md > Requirement: Each client gets the notice of a bad world — "the server SHALL send each attached client a notice that names the file and the field" | Add `an_attached_client_gets_the_world_notice` in crates/mu-cli/tests/world_reload.rs (task 2.2): watch_config, write port = 0 to characters/alpha/aria.toml only, reload, assert a new hash and a fetched part whose notice names the file and `port`; then fix the file, reload, assert another hash and no notice. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | in-change | The output line `removed, stays until it disconnects` and its boundary at the state connected have no test; each_kind_of_change_prints_once uses disconnected worlds, and the engine tests cannot read stdout. | specs/config-store/spec.md > Requirement: A reload prints each change of a world — "`<id>: removed` or `<id>: removed, stays until it disconnects`" | Add `a_connected_removal_prints_that_it_stays` to crates/mu-cli/tests/world_reload.rs in task 2.2: remove a connected world and a reconnecting world in one reload, assert `alpha/aria: removed, stays until it disconnects` for the connected one and `<id>: removed` for the reconnecting one. |  |  | unmet-requirement |
| R-12 | plan-edges | should-fix | in-change | D2 compares values without sources, and the only planned no-change test adds a comment; a value that moves to another layer file, the case that sources would break, has no test. | design.md > D2: The store holds the applied set of worlds — "Values are compared without `sources`." | Add `a_moved_value_is_no_change` to crates/mu-cli/tests/world_reload.rs in task 2.2: move `columns = 72` from characters/alpha/aria.toml to games/alpha.toml, reload, assert no stdout line contains `alpha/aria` and exit 0. |  |  | wrong-behaviour |
| R-13 | plan-edges | should-fix | in-change | A world change is listed once and a server.toml change is listed again; the new scenario for the second server.toml line has no named test, and the existing test of that place asserts a world restart line that this change removes. | specs/config-store/spec.md > Scenario: A second reload lists a changed server file again — "**THEN** stdout holds a line that contains `server.toml` and `restart`" | In task 2.2 name the rewrite: replace a_second_reload_lists_the_world_change_again with `a_second_reload_lists_a_changed_server_file_again`, which changes server.toml and a world, reloads twice and asserts the second stdout holds the server.toml restart line and no `alpha/` line. |  |  | unmet-requirement |
| R-14 | plan-edges | should-fix | in-change | Only a successful list may hide a world, and no planned test gives the model a failed list after a list that held worlds. | specs/terminal-client/spec.md > Requirement: A world that leaves the list leaves the screen — "WHEN a successful list does not hold a world, the client SHALL hide that world and its tab" | Add `a_failed_list_hides_no_world` to crates/mu-tui/tests/update.rs in task 3.1: after a list of alpha/aria and beta/bryn, send Msg::Listed(Err(..)) and assert both tabs and the focus stay. |  |  | wrong-behaviour |
| R-15 | plan-fit | should-fix | in-change | pfi-1: The add operation of D3 needs the per-world channels and spawn of Portal::start, and neither D3 nor Reuse names a shared function.; pfi-3: A reload connects worlds as connect_at_start does, but the design names no reuse of that server connect, and D3 lists no operation for it. | design.md > D3: The engine registry can change — "`Portal` gets three operations: add, replace and retire." | pfi-1: State in D3 that Portal::start and add run one per-world function that makes the channels, fills the registry entry and spawns the session. Add that row to Reuse.; pfi-3: Name in the design one Portal function that connects a world as the server and logs a refusal, taken from connect_at_start and used by the start and the reload. |  |  | drift |
| R-16 | plan-fit | should-fix | in-change | The settings swap of D4 is a second mapping from WorldSetup to session settings, beside the one in Portal::start, with no shared conversion. | design.md > D4: A session swaps its settings at a connect — "A replace sends the new `WorldSetup` to the session, which holds it." | State in D4 that one conversion of WorldSetup gives the swappable settings, used by the start of a session and by the swap, including the fixed password. |  |  | drift |
| R-17 | plan-edges | suggestion | in-change | The change list of D2 is a diff over unbounded sets of worlds: diff(s, s) is empty, and applying diff(a, b) to a gives b whatever the order of the worlds. | design.md > D2: The store holds the applied set of worlds — "it compares the new set with this set and gives a list of changes" | Add a proptest (workspace crate proptest 1.12) to crates/mu-server/tests/store.rs in task 2.1, after the block at line 380: generate two maps of world id to resolved world, assert diff(a, a) is empty and apply(a, diff(a, b)) == b. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | d72abade489fbf404c59bd53896c45fc866e5bf1 | faf65200a84f493b6420c1a8b3e4095226fff0f694176d9f51cad1db270704ab | bbe7dd60c208 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 7fbf11db75b2ad922e20d8c6b597fdad140c9922 | 04a99bdef62c302c8532466bd26807fc2073b792764e2667c4154ded2defd00a | bbe7dd60c208 | changes-requested | 16 | 0 | 0 | 1 | The first pass stopped at the spec check, so no plan agent ran. The owner asked for the agent pass. |

## Judge

judge: 32 questions, 0.001 USD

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

- plan-approach: D6 counts the late removal of a retired world and a line break, which happen in the mu-core sessions. The watch stream at crates/mu-server/src/service.rs:224 wakes only on a new client part of the store, and D6 does not name the path from the Portal to the stream. No scenario of the change depends on it, so this is not a finding.
- plan-approach: The goal says a new world appears in `mu world list`. That verb reads the directory itself (crates/mu-cli/src/world.rs:49), not the server, so it already shows a new world without a reload. The requirements check the API list instead.
- plan-approach: No goal part or What Changes item states on its own that an unchanged world keeps its session. It is carried by the no-line rule of 'A reload prints each change of a world', the 'SHALL NOT connect any other existing world' of the autoconnect requirement, and the 'SHALL NOT close or change' of the changed-world requirement.
- plan-edges: I1: A reload closes no connected session \| enforced at crates/mu-core/src/session.rs (task 1.2) \| boundary test a_changed_connected_world_stays and a_removed_world_does_not_reconnect
- plan-edges: I2: A bad or unreadable file removes no world \| enforced at crates/mu-core/src/world/dir.rs (task 1.1) \| boundary test an_unreadable_directory_removes_no_world, one directory level only (ped-2)
- plan-edges: I3: One world id has at most one session \| enforced at crates/mu-core/src/portal.rs (task 1.2) \| boundary test a_world_that_comes_back_keeps_one_session; the fake-id side by a_fake_world_stays
- plan-edges: I4: A retired world never connects again \| enforced at crates/mu-core/src/session.rs (task 1.2) \| boundary test a_removed_world_does_not_reconnect and a_removed_waiting_world_leaves; the connecting state has none (ped-3)
- plan-edges: I5: A reload applies its whole list of changes \| enforced at crates/mu-server/src/store.rs (task 2.1, reload task) \| boundary test none; proposal.md lists a caller that goes away as untested
- plan-edges: I6: The output and notices of a reload hold no secret \| enforced at crates/mu-core/src/world/dir.rs (task 1.1) \| boundary test a_bad_login_prints_no_secret
- plan-edges: I7: A change is listed once (idempotent reload) \| enforced at crates/mu-server/src/store.rs applied set (task 2.1) \| boundary test each_kind_of_change_prints_once; server.toml side in ped-8
- plan-edges: I8: Only a change of a value counts \| enforced at crates/mu-server/src/store.rs compare without sources (task 2.1) \| boundary test a_comment_is_no_change; moved value has none (ped-7)
- plan-edges: I9: A write applies no world \| enforced at crates/mu-server/src/store.rs write path (task 2.1) \| boundary test a_write_applies_no_world
- plan-edges: I10: autoconnect acts only on a new world or off to on of a disconnected world \| enforced at crates/mu-server/src/store.rs (task 2.1) \| boundary test autoconnect_turned_on_connects, a_hand_disconnect_stays_down, a_restart_record_gives_no_change
- plan-edges: I11: Only a successful list hides a world \| enforced at crates/mu-tui/src/update.rs (task 3.1) \| boundary test none (ped-9)
- plan-edges: I12: The watch counter changes at each change of the list \| enforced at crates/mu-server/src/service.rs (task 2.1) \| boundary test none (ped-4)
- plan-edges: Probe: the built mu world list on probe directories under the handoff directory reports an unreadable characters directory as `characters: Permission denied` and an unreadable character file at its own path, so the per-world loader must map both to kept ids.
- plan-edges: A missing configuration directory is safe: Store::reload_locked returns read false before any world apply (crates/mu-server/src/store.rs:797).
- plan-edges: Not raised for lack of room: a second reload with the configured fake-id file still present should still exit 1, because the ignored world never joins the applied set; worth a second reload in a_fake_world_stays.
- plan-edges: prior R-1 (BREAKING mark) is fixed: proposal.md now marks the reload change BREAKING; no finding.
- plan-fit: D3 moves the line breaks into the registry map, and D4 has the session publish its line break next to its state. The design should keep one holder of the line break.
- plan-fit: The Reuse row of the new binary tests names only tests/support/mod.rs. A TCP game that counts connections already exists as ScriptedGame::listen in crates/mu-fake-server/src/scripted.rs.
- plan-fit: A `reload` test helper already exists in crates/mu-cli/tests/config_store.rs and crates/mu-cli/tests/client.rs. A new one in world_reload.rs would be a third copy; tests/support is the place for one.
- plan-fit: The library rows of openspec/config.yaml raise no further finding: the design adds no crate, pin or check command.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed 7fbf11db75b2ad922e20d8c6b597fdad140c9922 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A change is listed once"],"**THEN** stdout holds no line that contains `alpha/`"] |  |  |  |  |  | No decision narrows the restart list to server.toml. Each reload then still prints a restart line for every world file that differs from the start, and the scenarios 'A change is listed once' and 'A comment is no change' fail. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload leaves a fake world alone"],"IF a new configured world has the id of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the id and exit with status 1."] |  |  |  |  |  | The row 'A reload leaves a fake world alone' names D2, but D2 never mentions fake worlds. The store does not know the fake ids, which only mu-cli checks at start, so no decision ignores a configured world with a fake id or gives the stderr line and exit status 1. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload adds a world"],"A new world with `autoconnect = true` SHALL connect."] |  |  |  |  |  | The row 'A reload adds a world' names D3 and D5, but neither says that an added world with autoconnect connects. The engine connects only the at_start list that Portal::start fixes. |
| R-5 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload connects a world that turns autoconnect on"],"WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world."] |  |  |  |  |  | The row 'A reload connects a world that turns autoconnect on' names D2 and D4. D2 only compares file values and D4 only holds a new setup until the next connect, so no decision starts that connect. |
| R-6 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A bad character file keeps the world"],"the fake game gets a connection"] |  |  |  |  |  | The scenario of a bad character file asks that the kept world still connects to its game, and its only covering task runs loader tests that cannot start a server, connect or read an exit status. |
| R-7 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: A bad or unreadable file removes no world. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `an_unreadable_directory_removes_no_world`."] |  |  |  |  |  | I2 rests on mapping an error entry at a directory path to the ids under it, and the one planned test reads only an unreadable characters/<game>; the walk also records the error at `characters` itself and at a single character file. |
| R-8 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A removed world leaves when it is not connected"],"the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect"] |  |  |  |  |  | The retire of a world in the state connecting, whose transport is still opening, has no test; the planned tests cover connected, reconnecting and disconnected only, so an open that completes after the retire can bring back a removed world. |
| R-9 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The configuration watch tells that the list changed"],"an add, a removal, a line break, and the late removal of a retired world"] |  |  |  |  |  | No planned test proves that the server sends a new counter on WatchConfig; task 2.1 adds the counter with no test of it, and task 3.1 tests only the client model, so the scenario A new world appears is proven from the counter onward only. |
| R-10 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: Each client gets the notice of a bad world"],"the server SHALL send each attached client a notice that names the file and the field"] |  |  |  |  |  | The scenario An attached client sees a bad world is covered by a test of a later client only; nothing proves that a reload whose only change is a bad world file changes the store hash, nor that a good file clears the notice. |
| R-11 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"`<id>: removed` or `<id>: removed, stays until it disconnects`"] |  |  |  |  |  | The output line `removed, stays until it disconnects` and its boundary at the state connected have no test; each_kind_of_change_prints_once uses disconnected worlds, and the engine tests cannot read stdout. |
| R-12 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"Values are compared without `sources`."] |  |  |  |  |  | D2 compares values without sources, and the only planned no-change test adds a comment; a value that moves to another layer file, the case that sources would break, has no test. |
| R-13 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A second reload lists a changed server file again"],"**THEN** stdout holds a line that contains `server.toml` and `restart`"] |  |  |  |  |  | A world change is listed once and a server.toml change is listed again; the new scenario for the second server.toml line has no named test, and the existing test of that place asserts a world restart line that this change removes. |
| R-14 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: A world that leaves the list leaves the screen"],"WHEN a successful list does not hold a world, the client SHALL hide that world and its tab"] |  |  |  |  |  | Only a successful list may hide a world, and no planned test gives the model a failed list after a list that held worlds. |
| R-15 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D3: The engine registry can change"],"`Portal` gets three operations: add, replace and retire."] |  |  |  |  |  | pfi-1: The add operation of D3 needs the per-world channels and spawn of Portal::start, and neither D3 nor Reuse names a shared function.; pfi-3: A reload connects worlds as connect_at_start does, but the design names no reuse of that server connect, and D3 lists no operation for it. |
| R-16 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D4: A session swaps its settings at a connect"],"A replace sends the new `WorldSetup` to the session, which holds it."] |  |  |  |  |  | The settings swap of D4 is a second mapping from WorldSetup to session settings, beside the one in Portal::start, with no shared conversion. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"it compares the new set with this set and gives a list of changes"] |  |  |  |  |  | The change list of D2 is a diff over unbounded sets of worlds: diff(s, s) is empty, and applying diff(a, b) to a gives b whatever the order of the worlds. |
