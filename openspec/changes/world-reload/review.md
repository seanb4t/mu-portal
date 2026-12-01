---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T18:53:17+00:00
head: 1be30f9b26d6b06f2da93d001806223e1c1d7eb3
round: 5
next_id: 21
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-18 | verify | blocker | in-change | When the last world leaves, the focus becomes None. If the user then types in the editor of no world and the world comes back, set_focus copies that loose text over the kept editor text of the returning world, so the requirement to keep and show the editor text of a returning world fails on that input. No scenario or Not covered entry names this input. | specs/terminal-client/spec.md > Requirement: A world that leaves the list leaves the screen — "It SHALL keep the lines, the editor text and the history of the world, and SHALL show them if a later list holds the wor" | In Model::set_focus, move a loose editor text into a world editor only when that editor is empty, or append it, so a returning world keeps its draft. Add a test in crates/mu-tui/tests/update.rs: a world with editor text leaves as the last world, text is typed with no focus, the world comes back, and its editor text is still there. |  | severity? should-fix 0.60 | wrong-behaviour |
| R-20 | verify | blocker | in-change | the requirement 'A removed world leaves when it is not connected' is PARTIAL: The code produces each scenario, and the connected, waiting, connecting and come-back cases are asserted. The only test of 'A removed disconnected world' does not assert that ListWorlds no longer holds the world: its UnknownWorld error is also what a listed retired world gives (ver-1). | review > requirement — "A removed world leaves when it is not connected" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | a_removed_disconnected_world_is_unknown is the only test of the scenario 'A removed disconnected world', and it cannot fail if the world stays listed. It asserts Retired::Left and a Connect error of UnknownWorld, but the session refuses a connect of a listed retired world with the same UnknownWorld error, and retire answers Left whether or not the entry left. If settle() no longer ran after a Retire request, ListWorlds would still hold alpha/aria and the test would pass. | crates/mu-core/tests/portal.rs:635 — "(retired, portal.connect(&id("alpha/aria")).await)," | Add portal.worlds() to the assertion of a_removed_disconnected_world_is_unknown and expect vec![], as a_removed_waiting_world_leaves does. |  |  | false-test |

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
| 5 | implementation | pass | 1be30f9b26d6b06f2da93d001806223e1c1d7eb3 | 86c844e0b50fc7dd13c4d4124f1167da65d79da6115c27b8c5acc669053a5048 | a6a287e6d22d | changes-requested | 3 | 0 | 0 | 15 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| mu config reload applies the directory | MET | crates/mu-server/src/store.rs:1032 — "restart: changed_server_file(&self.start, snapshot),"; crates/mu-server/src/store.rs:1380 — "(before.server_file() != after.server_file())"; crates/mu-cli/src/config_verb.rs:94 — "if reply.notices.is_empty() {"; crates/mu-cli/tests/config_store.rs:853 — "(reloaded.status.code(), ids),"; crates/mu-cli/tests/config_store.rs:1000 — "restart.len() == 1 && restart[0].contains("server.toml")," |  | 5 |
| A reload prints each change of a world | MET | crates/mu-cli/src/config_verb.rs:118 — "let _ = writeln!(text, "{}: {what}", filter(&change.world, &STORE));"; crates/mu-server/src/store.rs:961 — "Some(old) if !old.same_values(world) => {"; crates/mu-core/src/world/mod.rs:490 — "sources: _,"; crates/mu-cli/tests/world_reload.rs:251 — ""alpha/aria: changed, applies at the next connect".to_owned(),"; crates/mu-cli/tests/world_reload.rs:281 — ""alpha/aria: removed, stays until it disconnects","; crates/mu-cli/tests/world_reload.rs:292 — "assert_eq!(reload_lines(&server).await, Vec::<String>::new());" |  | 5 |
| A bad file keeps the last good world | MET | crates/mu-core/src/world/dir.rs:264 — "self.bad_global"; crates/mu-core/src/world/dir.rs:265 — "\|\| self.snapshot.get(&file).is_some()"; crates/mu-server/src/store.rs:942 — ".filter(\|id\| !load.keeps(id) && !load.worlds().iter().any(\|world\| world.id == **id))"; crates/mu-cli/tests/world_reload.rs:178 — "assert_eq!(reloaded.status.code(), Some(1), "{}", stderr(&reloaded));"; crates/mu-core/tests/world_config.rs:352 — "(vec![], true, true, vec!["global.toml"])"; crates/mu-core/tests/world_config.rs:333 — "(vec![], true, vec!["characters/alpha/aria.toml"])" |  | 5 |
| Only mu config reload applies the worlds | MET | crates/mu-server/src/store.rs:896 — "self.reload_locked(false).await.0"; crates/mu-server/src/service.rs:706 — "let done = self.store.apply(self.portal.clone(), new_world).await;"; crates/mu-cli/tests/world_reload.rs:135 — "(Some(0), vec![down("alpha/aria")])," |  | 5 |
| Each client gets the notice of a bad world | MET | crates/mu-server/src/store.rs:1020 — "let part = ClientPart::new(snapshot).with_world_notices(world_notices);"; crates/mu-server/src/store.rs:435 — "self.store_hash = digest(&framed(entries.chain(self.noticed())));"; crates/mu-server/src/store.rs:586 — "let mut notices = self.world_notices.clone();"; crates/mu-cli/tests/world_reload.rs:364 — "bad.0 != start.0"; crates/mu-cli/tests/world_reload.rs:337 — "assert_eq!((after_reload, noticed(&server).await.1), (true, true));" |  | 5 |
| The client follows the list of the worlds after a reload | MET | crates/mu-tui/src/update.rs:1793 — "ClientEvent::ListChanges(count) => {"; crates/mu-tui/src/update.rs:1748 — "model.listing = Listing::AskedBeforeChange;"; crates/mu-tui/src/update.rs:433 — "let again = model.listing == Listing::AskedBeforeChange;"; crates/mu-core/src/portal.rs:238 — "self.router.changed();"; crates/mu-server/src/service.rs:271 — "list_changes: *lists.borrow_and_update(),"; crates/mu-tui/tests/update.rs:3690 — "fn a_change_during_a_list_asks_again() {"; crates/mu-tui/tests/app.rs:6111 — "fn a_reload_changes_the_tabs() {"; crates/mu-cli/tests/world_reload.rs:221 — "start < added && added < left && left < line_break," |  | 5 |
| A world that leaves the list leaves the screen | MET | crates/mu-tui/src/model.rs:1074 — "world.gone = !held.contains(world.id.as_str());"; crates/mu-tui/src/model.rs:695 — "let after = focus.and_then(\|focus\| self.shown().find(\|(index, _)\| *index > focus));"; crates/mu-tui/src/view.rs:704 — "for (place, (index, world)) in model.shown().enumerate() {"; crates/mu-tui/src/update.rs:1616 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/tests/update.rs:3708 — "fn a_removed_world_loses_its_tab_and_focus() {"; crates/mu-tui/tests/update.rs:3727 — "fn a_world_that_comes_back_keeps_its_lines() {"; crates/mu-tui/tests/update.rs:3745 — "fn old_events_show_no_removed_world() {"; crates/mu-tui/tests/update.rs:3766 — "fn the_last_world_leaves() {" |  | 5 |
| A reload adds a world | MET | crates/mu-server/src/store.rs:960 — "None => edits.push(WorldEdit::Add(world.clone())),"; crates/mu-core/src/portal.rs:240 — "self.connect_as_server(&world).await;"; crates/mu-cli/tests/world_reload.rs:70 — "assert_eq!((waits, game.connects()), (Some(down("beta/ben")), 1));" |  | 5 |
| A changed world takes its settings at the next connect | MET | crates/mu-core/src/session.rs:491 — "Step::Request(Some(Request::Replace(settings))) => session.pending = Some(settings),"; crates/mu-core/src/session.rs:872 — "self.take_pending();"; crates/mu-server/src/service.rs:491 — ".map(\|(id, status)\| convert::world(&id, status, self.portal.line_break(&id).as_ref()))"; crates/mu-core/tests/portal.rs:527 — "(Some("one".to_owned()), Vec::<String>::new())"; crates/mu-core/tests/portal.rs:541 — "assert_eq!(lines, [format!("connect aria {PW}")]);"; crates/mu-core/tests/portal.rs:562 — "(Some("%r".to_owned()), Some("%n".to_owned()))" |  | 5 |
| A reload connects a world that turns autoconnect on | MET | crates/mu-server/src/store.rs:962 — "let connect = !old.autoconnect && world.autoconnect;"; crates/mu-server/src/store.rs:805 — "if connect && down {"; crates/mu-cli/tests/world_reload.rs:81 — "connected(&game, 1).await;"; crates/mu-cli/tests/world_reload.rs:100 — "(vec![down("alpha/aria")], 1)"; crates/mu-cli/tests/world_reload.rs:116 — "(vec![down("alpha/aria")], 0)" |  | 5 |
| A removed world leaves when it is not connected | PARTIAL | crates/mu-core/src/session.rs:568 — "if self.parts.router.leave(self.world()) {"; crates/mu-core/src/session.rs:754 — "if self.parts.router.is_retired(self.world()) {"; crates/mu-core/tests/portal.rs:590 — "(portal.retire(&id("alpha/aria")).await, portal.worlds()),"; crates/mu-core/tests/portal.rs:635 — "(retired, portal.connect(&id("alpha/aria")).await)," | The code produces each scenario, and the connected, waiting, connecting and come-back cases are asserted. The only test of 'A removed disconnected world' does not assert that ListWorlds no longer holds the world: its UnknownWorld error is also what a listed retired world gives (ver-1). | 5 |
| A reload leaves a fake world alone | MET | crates/mu-server/src/store.rs:950 — "if self.fake_worlds.contains(&world.id) {"; crates/mu-cli/src/config_verb.rs:97 — "Ok(ExitCode::from(1))"; crates/mu-cli/tests/world_reload.rs:163 — "(Some(1), true)," |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A reload applies a client layer | crates/mu-cli/tests/config_store.rs: a_reload_applies_a_client_layer | covered | pass | 5 |
| A reload with a bad layer | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_layer | covered | pass | 5 |
| A reload applies a new world | crates/mu-cli/tests/config_store.rs: a_reload_applies_a_new_world; crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A reload with two bad world files | crates/mu-cli/tests/config_store.rs: a_reload_with_two_bad_world_files | covered | pass | 5 |
| A reload with a bad game of two worlds | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_game_of_two_worlds | covered | pass | 5 |
| A reload with two stray files | crates/mu-cli/tests/config_store.rs: a_reload_with_two_stray_files | covered | pass | 5 |
| A reload with a bad world file | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_world_file | covered | pass | 5 |
| A reload with a link to nothing in games | crates/mu-cli/tests/config_store.rs: a_reload_with_a_link_to_nothing_in_games | covered | pass | 5 |
| A reload lists a changed server file | crates/mu-cli/tests/config_store.rs: a_reload_lists_a_changed_server_file | covered | pass | 5 |
| A second reload lists a changed server file again | crates/mu-cli/tests/config_store.rs: a_second_reload_lists_a_changed_server_file_again | covered | pass | 5 |
| A reload with no server | crates/mu-cli/tests/config_store.rs: a_reload_with_no_server | covered | pass | 5 |
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 5 |
| A bad character file keeps the world | crates/mu-cli/tests/world_reload.rs: a_bad_character_file_keeps_its_connection | covered | pass | 5 |
| A bad file beside a good change | crates/mu-core/tests/world_config.rs: a_bad_character_keeps_its_id; crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_world_file | covered | pass | 5 |
| A removed game file | crates/mu-core/tests/world_config.rs: a_removed_game_keeps_its_worlds | covered | pass | 5 |
| A bad global file | crates/mu-core/tests/world_config.rs: a_bad_global_keeps_each_world | covered | pass | 5 |
| An unreadable character directory | crates/mu-core/tests/world_config.rs: an_unreadable_directory_removes_no_world | covered | pass | 5 |
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 5 |
| An attached client sees a bad world | crates/mu-cli/tests/world_reload.rs: an_attached_client_gets_the_world_notice | covered | pass | 5 |
| A later client sees a bad world | crates/mu-cli/tests/world_reload.rs: a_later_client_gets_the_world_notice | covered | pass | 5 |
| A good file ends the notice | crates/mu-cli/tests/world_reload.rs: an_attached_client_gets_the_world_notice | covered | pass | 5 |
| A new world appears | crates/mu-tui/tests/app.rs: a_reload_changes_the_tabs; crates/mu-cli/tests/world_reload.rs: the_watch_tells_each_change_of_the_list | covered | pass | 5 |
| A change during a list | crates/mu-tui/tests/update.rs: a_change_during_a_list_asks_again | covered | pass | 5 |
| A removed world leaves | crates/mu-tui/tests/update.rs: a_removed_world_loses_its_tab_and_focus; crates/mu-tui/tests/app.rs: a_reload_changes_the_tabs | covered | pass | 5 |
| A world comes back | crates/mu-tui/tests/update.rs: a_world_that_comes_back_keeps_its_lines | covered | pass | 5 |
| Old events of a removed world | crates/mu-tui/tests/update.rs: old_events_show_no_removed_world | covered | pass | 5 |
| The last world leaves | crates/mu-tui/tests/update.rs: the_last_world_leaves | covered | pass | 5 |
| A new world that connects | crates/mu-cli/tests/world_reload.rs: a_new_world_connects_or_waits | covered | pass | 5 |
| A new world that waits | crates/mu-cli/tests/world_reload.rs: a_new_world_connects_or_waits | covered | pass | 5 |
| A connected world with a new port | crates/mu-core/tests/portal.rs: a_changed_connected_world_stays; the_line_break_follows_the_session | covered | pass | 5 |
| An automatic reconnect takes the new port | crates/mu-core/tests/portal.rs: a_reconnect_takes_the_new_setup | covered | pass | 5 |
| The line break of an open session | crates/mu-core/tests/portal.rs: the_line_break_follows_the_session | covered | pass | 5 |
| Autoconnect turns on | crates/mu-cli/tests/world_reload.rs: autoconnect_turned_on_connects | covered | pass | 5 |
| A world that the user disconnected | crates/mu-cli/tests/world_reload.rs: a_hand_disconnect_stays_down | covered | pass | 5 |
| A restart record does not hide the file value | crates/mu-cli/tests/world_reload.rs: a_restart_record_gives_no_change | covered | pass | 5 |
| A removed disconnected world | crates/mu-core/tests/portal.rs: a_removed_disconnected_world_is_unknown | partial | pass | 5 |
| A removed connected world | crates/mu-core/tests/portal.rs: a_removed_world_does_not_reconnect | covered | pass | 5 |
| A removed world that waits to reconnect | crates/mu-core/tests/portal.rs: a_removed_waiting_world_leaves | covered | pass | 5 |
| A world comes back before it leaves | crates/mu-core/tests/portal.rs: a_world_that_comes_back_keeps_one_session | covered | pass | 5 |
| A configured world with a fake id | crates/mu-cli/tests/world_reload.rs: a_fake_world_stays | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate world-reload --strict`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_applies_a_client_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_applies_a_new_world)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_lists_a_changed_server_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_game_of_two_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_world_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_link_to_nothing_in_games)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_two_bad_world_files)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_two_stray_files)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_second_reload_lists_a_changed_server_file_again)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_bad_character_file_keeps_its_connection)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_comment_is_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_fake_world_stays)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_hand_disconnect_stays_down)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_later_client_gets_the_world_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_connects_or_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_restart_record_gives_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_write_applies_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=an_attached_client_gets_the_world_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=autoconnect_turned_on_connects)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_kind_of_change_prints_once)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=the_watch_tells_each_change_of_the_list)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_changed_connected_world_stays)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_reconnect_takes_the_new_setup)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_disconnected_world_is_unknown)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_waiting_world_leaves)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_world_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_world_that_comes_back_keeps_one_session)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_line_break_follows_the_session)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_bad_character_keeps_its_id)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_bad_global_keeps_each_world)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_removed_game_keeps_its_worlds)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=an_unreadable_directory_removes_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reload_changes_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_during_a_list_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_removed_world_loses_its_tab_and_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_world_that_comes_back_keeps_its_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=old_events_show_no_removed_world)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_world_leaves)'`

## Dropped

None.

## Lens notes

- verify: The scenarios of 'A bad file keeps the last good world' other than the bad character file are proven at the loader (WorldLoad::of and keeps) and not on the binary; the glue in store.rs world_edits (lines 940-966) is short and is exercised on the binary by a_reload_with_a_bad_world_file and a_bad_character_file_keeps_its_connection.
- verify: The notice scenarios name the screen; the tests assert the server side (store hash and client reply notices), which the requirement text names. The display of reply notices is earlier, tested client behaviour.
- verify: WorldLoad::of runs twice for each reload call, in reload_from and in world_edits. It has no effect on a result.
- verify: D6 and D8 match the code: Registry::changed raises the watch counter on an add and on a late leave, watch_stream sends on a change of the client part or the counter, and Model::shown filters gone worlds for the tabs, focus moves and world arguments.
- verify: old_events_show_no_removed_world covers an event of a removed world that the model already holds. If the first replayed event of a removed world comes after the first list ends, Model::world adds it as shown, and on_event asks for a list whose reply hides it. So the tab shows until that reply.
- verify: Verification runs: all 7 recorded runs exited 0, including cargo nextest run -p mu-tui --locked and cargo nextest run -p mu-cli --test world_reload --locked.
- verify: The engine tests of a changed world call Portal::replace, while a reload calls Portal::add on a listed world (store.rs:801). Both end in Entry::take (registry.rs:24), so the tests run the same swap, but no binary test changes a connected world.
- verify: After a disconnect and before the next connect, ListWorlds already gives the new line break, because a session with no connection takes the waiting settings at once (session.rs:564-573), as D4 decides. The scenario 'The line break of an open session' checks only the open session and the state after the connect, so this is no finding.
- verify: a_fake_world_stays asserts one alpha/aria in ListWorlds, which the scenario names. It cannot tell an ignored world from a fake world that took the configured settings. The code skips the world before any edit (store.rs:950-957).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed 7fbf11db75b2ad922e20d8c6b597fdad140c9922 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes mu config reload reads the directory again and proposal.md marks nothing BREAKING |
| R-2 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A change is listed once"],"**THEN** stdout holds no line that contains `alpha/`"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | No decision narrows the restart list to server.toml. Each reload then still prints a restart line for every world file that differs from the start, and the scenarios 'A change is listed once' and 'A comment is no change' fail. |
| R-3 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload leaves a fake world alone"],"IF a new configured world has the id of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the id and exit with status 1."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload leaves a fake world alone' names D2, but D2 never mentions fake worlds. The store does not know the fake ids, which only mu-cli checks at start, so no decision ignores a configured world with a fake id or gives the stderr line and exit status 1. |
| R-4 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload adds a world"],"A new world with `autoconnect = true` SHALL connect."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload adds a world' names D3 and D5, but neither says that an added world with autoconnect connects. The engine connects only the at_start list that Portal::start fixes. |
| R-5 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload connects a world that turns autoconnect on"],"WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The row 'A reload connects a world that turns autoconnect on' names D2 and D4. D2 only compares file values and D4 only holds a new setup until the next connect, so no decision starts that connect. |
| R-6 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A bad character file keeps the world"],"the fake game gets a connection"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The scenario of a bad character file asks that the kept world still connects to its game, and its only covering task runs loader tests that cannot start a server, connect or read an exit status. |
| R-7 | 2 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: A bad or unreadable file removes no world. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `an_unreadable_directory_removes_no_world`."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | I2 rests on mapping an error entry at a directory path to the ids under it, and the one planned test reads only an unreadable characters/<game>; the walk also records the error at `characters` itself and at a single character file. |
| R-8 | 2 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A removed world leaves when it is not connected"],"the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The retire of a world in the state connecting, whose transport is still opening, has no test; the planned tests cover connected, reconnecting and disconnected only, so an open that completes after the retire can bring back a removed world. |
| R-9 | 2 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The configuration watch tells that the list changed"],"an add, a removal, a line break, and the late removal of a retired world"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | No planned test proves that the server sends a new counter on WatchConfig; task 2.1 adds the counter with no test of it, and task 3.1 tests only the client model, so the scenario A new world appears is proven from the counter onward only. |
| R-10 | 2 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: Each client gets the notice of a bad world"],"the server SHALL send each attached client a notice that names the file and the field"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The scenario An attached client sees a bad world is covered by a test of a later client only; nothing proves that a reload whose only change is a bad world file changes the store hash, nor that a good file clears the notice. |
| R-11 | 2 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"`<id>: removed` or `<id>: removed, stays until it disconnects`"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The output line `removed, stays until it disconnects` and its boundary at the state connected have no test; each_kind_of_change_prints_once uses disconnected worlds, and the engine tests cannot read stdout. |
| R-12 | 2 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"Values are compared without `sources`."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | D2 compares values without sources, and the only planned no-change test adds a comment; a value that moves to another layer file, the case that sources would break, has no test. |
| R-13 | 2 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A second reload lists a changed server file again"],"**THEN** stdout holds a line that contains `server.toml` and `restart`"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | A world change is listed once and a server.toml change is listed again; the new scenario for the second server.toml line has no named test, and the existing test of that place asserts a world restart line that this change removes. |
| R-14 | 2 | 5 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: A world that leaves the list leaves the screen"],"WHEN a successful list does not hold a world, the client SHALL hide that world and its tab"] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | Only a successful list may hide a world, and no planned test gives the model a failed list after a list that held worlds. |
| R-15 | 2 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D3: The engine registry can change"],"`Portal` gets three operations: add, replace and retire."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | pfi-1: The add operation of D3 needs the per-world channels and spawn of Portal::start, and neither D3 nor Reuse names a shared function.; pfi-3: A reload connects worlds as connect_at_start does, but the design names no reuse of that server connect, and D3 lists no operation for it. |
| R-16 | 2 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D4: A session swaps its settings at a connect"],"A replace sends the new `WorldSetup` to the session, which holds it."] | resolved | resolved in round 5 from fixed 0f504affc8eb0d8eebad66df425af702c65ec13d | 2 |  |  | The settings swap of D4 is a second mapping from WorldSetup to session settings, beside the one in Portal::start, with no shared conversion. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: The store holds the applied set of worlds"],"it compares the new set with this set and gives a list of changes"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/271; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The change list of D2 is a diff over unbounded sets of worlds: diff(s, s) is empty, and applying diff(a, b) to a gives b whatever the order of the worlds. |
| R-18 | 5 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: A world that leaves the list leaves the screen"],"It SHALL keep the lines, the editor text and the history of the world, and SHALL show them if a later list holds the world again."] | fixed | 0b8a0e7313276e68cee6e42228a852adc1c34aa1 | 5 |  | severity? should-fix 0.60 | When the last world leaves, the focus becomes None. If the user then types in the editor of no world and the world comes back, set_focus copies that loose text over the kept editor text of the returning world, so the requirement to keep and show the editor text of a returning world fails on that input. No scenario or Not covered entry names this input. |
| R-19 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/portal.rs",635] | fixed | e097fccb2e6a235fc67cdc47670f534e008c52a8 | 5 |  |  | a_removed_disconnected_world_is_unknown is the only test of the scenario 'A removed disconnected world', and it cannot fail if the world stays listed. It asserts Retired::Left and a Connect error of UnknownWorld, but the session refuses a connect of a listed retired world with the same UnknownWorld error, and retire answers Left whether or not the entry left. If settle() no longer ran after a Retire request, ListWorlds would still hold alpha/aria and the test would pass. |
| R-20 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A removed world leaves when it is not connected"] | fixed | e097fccb2e6a235fc67cdc47670f534e008c52a8 | 5 |  |  | the requirement 'A removed world leaves when it is not connected' is PARTIAL: The code produces each scenario, and the connected, waiting, connecting and come-back cases are asserted. The only test of 'A removed disconnected world' does not assert that ListWorlds no longer holds the world: its UnknownWorld error is also what a listed retired world gives (ver-1). |

## Reviewed files

| path | content |
|---|---|
| architecture/model.c4 | 34e0155be4a3972bd53f46c6fdf903888bd0845e |
| architecture/views.c4 | 5165776b5057c8f3ea3b4b6c290a1053641a575a |
| crates/mu-cli/src/config_verb.rs | db79d3f28e3d57729c8e5eee19da7b8578547ac5 |
| crates/mu-cli/src/server.rs | 176409d381ef07efb4f4ffba8f39ca9b8ecf260d |
| crates/mu-cli/tests/client.rs | 6ec86127c1078fbcc7f7129c588343fd9393b867 |
| crates/mu-cli/tests/config_store.rs | 656ee4b42835d0f6ddbeaae12bfb0d54ffa5f61e |
| crates/mu-cli/tests/support/mod.rs | 64b31fc89a893d0e627006fb3e2fafcfc2a18962 |
| crates/mu-cli/tests/world_reload.rs | bcefc147f964bf6840db16f0e9c54b04b7e3d444 |
| crates/mu-client/src/lib.rs | 79fe02b484f3952879787db4a39ebc87407495d8 |
| crates/mu-core/src/lib.rs | cf48a95eb8d1c24671aa5f84f4ce3b3f233dddc4 |
| crates/mu-core/src/portal.rs | 7e066a47f708410c66c473b92b7b9815c37a9b45 |
| crates/mu-core/src/registry.rs | 9bc07946678b0f96ccff98a1509566df4da051fd |
| crates/mu-core/src/session.rs | 2f8b8b0c287782fa0550c620e80120bacce7e9c1 |
| crates/mu-core/src/world/dir.rs | 16ce9ef7cc4019a362083a79fb007182f5272a49 |
| crates/mu-core/src/world/mod.rs | 446e4c97ae92ac3203ba02d47df2c8793e7d71c6 |
| crates/mu-core/tests/portal.rs | cc4e9921082eda000104ca4d3401d0099f9a4724 |
| crates/mu-core/tests/world_config.rs | 725c68b228173d586946612c885bc7ef5fce02c5 |
| crates/mu-proto/proto/mu/v1/portal.proto | e685588da842d0e01b262d527c1e9868dc091521 |
| crates/mu-server/src/lib.rs | f52a77c35315c90c31eedc61bc95f6fe4950945a |
| crates/mu-server/src/serve.rs | ae987e683d808da9e3d460d56061ddb7496ba8da |
| crates/mu-server/src/service.rs | 6ff1f238e323b4c06e2117b266ada898f01f98ff |
| crates/mu-server/src/store.rs | d4d88721c8de8c0940756cc95009c84e42a8f899 |
| crates/mu-server/tests/config_api.rs | 85588ef0a932ddb29acc44f01b6d6fb550331c81 |
| crates/mu-server/tests/store.rs | 1619cbca5d29fd38fc371181506bb49f0221105d |
| crates/mu-tui/src/model.rs | 071b149c2bd4043ef2ed6ae2e49689610c72b142 |
| crates/mu-tui/src/update.rs | 2d618ae6f7a437014e81707becb74b65acb98f7e |
| crates/mu-tui/src/view.rs | 3fb043a7d973240f2041ad34ec4d2fd9b27a2e3c |
| crates/mu-tui/tests/app.rs | 6a4fbec81bda9798c68fed1ff99c90aa3c066f0e |
| crates/mu-tui/tests/update.rs | db3d9e3698ed47567b3b0b8965ffa491732619d4 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 567bda367c3f11a364892bfde25c1aefd6459f35 |
| docs/src/content/docs/decisions/configuration-ownership.md | 17a7cfd324a499850225888959c8640c2a0d1dad |
| docs/src/content/docs/guides/client.md | a58f5efa763f1dd6caed565ad9517458387c0f6b |
| docs/src/content/docs/guides/configuration.md | 73be97666c5af15653ddd3801e18177991f2ae0a |
| docs/src/content/docs/guides/server.md | d781f1b026bb2a8ddbff982acca3bb7b2a6e17f3 |
| openspec/changes/world-reload/.openspec.yaml | 181a81d01bf124de39d706bf70c3cd0849bcc7ce |
| openspec/changes/world-reload/clarify.md | 25107d4eefd8630f01aab76d3dfdcd3dcaae187c |
| openspec/changes/world-reload/design.md | 64ef6d6d9f9aca9e533a0a7d5a1df35b2f9f5dfb |
| openspec/changes/world-reload/proposal.md | 0db8a15742f3347b3a0fe1e3494977daffa87ec3 |
| openspec/changes/world-reload/specs/config-store/spec.md | df0f7b627e25923a5bee718b732e28c1f6e18efd |
| openspec/changes/world-reload/specs/terminal-client/spec.md | 9d00b078342625bc2ae72383e50ffb6a08a5ece4 |
| openspec/changes/world-reload/specs/world-sessions/spec.md | 2fdc42c263e1858a7f100135aeba7e4d109499d0 |
| openspec/changes/world-reload/tasks.md | sha256:2949df307fdb933a4c68594f70a4648567bbf5d22419a050dfa3bcaa228a04d8 |
| openspec/review.json | absent |

## Plan review (2026-12-01)

Verdict approve at head aff883867143a34ba63a1c9a7b1bc8d2f8055858.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
