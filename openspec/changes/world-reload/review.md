---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T19:42:39+00:00
head: b4b7a3cc47e89fea9af0636a288c5f3cc101df8a
round: 7
next_id: 24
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
| R-21 | verify | blocker | in-change | A reload whose files are all good exits with status 1 when the server refuses the connect of a new or newly autoconnecting world, such as a login secret whose environment variable is not set. WorldEdit::apply turns the refusal into a notice, and the verb exits 1 on any notice. The requirement says that the exit status is 0 if every file is good, and the proposal says 0 in each case but a bad file or a fake id. The test a_new_world_that_cannot_connect_is_told asserts the status 1 that the spec forbids. | specs/config-store/spec.md > Requirement: mu config reload applies the directory — "If every file is good, the exit status SHALL be 0. If a file is bad, it SHALL be 1." | Choose one rule and make the code, spec and test agree. Option 1: keep the stderr line for a refused connect but exit 0, for example by sending refusals in their own reply field that does not set the exit status, and change a_new_world_that_cannot_connect_is_told to expect 0. Option 2: add the refused connect to the exit rule of the requirement and of proposal.md, and add a scenario for it. |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | A reload whose files are all good exits with status 1 when a new or autoconnect-on world refuses the connect, for example over a missing secret variable or a TLS world. The store turns the refusal into a notice, and the command exits 1 on any notice. The requirement and the proposal give 0 in this case, and D3 only logs a refusal. | crates/mu-server/src/store.rs:829 — "let notice = failed.map(\|error\| Notice::new(&id.to_string(), &error.to_string()));" | Decide which one holds. Either keep the refused connect out of the exit status (warn and log it, but leave `notices` to bad files and fake ids) and change a_new_world_that_cannot_connect_is_told to expect 0, or add the refused connect to the exit status in proposal.md, the config-store requirement and D3. |  | severity? should-fix 0.71 | wrong-behaviour |
| R-23 | verify | blocker | in-change | the requirement 'A changed world takes its settings at the next connect' is PARTIAL: The code produces each scenario, and the open session, the automatic reconnect and the line break are asserted. The AND step of 'A connected world with a new port', that game B gets a connection after a disconnect and a connect, has no assertion: a_changed_connected_world_stays ends before the disconnect, and the_line_break_follows_the_session asserts only the line break. Add an assertion that the new game gets the login after the disconnect and the connect. | review > requirement — "A changed world takes its settings at the next connect" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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
| 6 | implementation | retry | 0b53537105621c89578ad22c1604ed49ed3e4221 | 86c844e0b50fc7dd13c4d4124f1167da65d79da6115c27b8c5acc669053a5048 | a6a287e6d22d | approve | 0 | 0 | 0 | 3 |  |
| 7 | implementation | pass | b4b7a3cc47e89fea9af0636a288c5f3cc101df8a | 9f6c686d39ebaa515e1e2d7f5f4ca45972b9ffc5b294d66e1ce8e43a600d3e60 | a6a287e6d22d | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| mu config reload applies the directory | MET | crates/mu-server/src/service.rs:706 — "let done = self.store.apply(self.portal.clone(), new_world).await;"; crates/mu-server/src/store.rs:1053 — "restart: changed_server_file(&self.start, snapshot),"; crates/mu-cli/src/config_verb.rs:92 — "lines.push_str(&restart_lines(&reply.restart));"; crates/mu-cli/tests/config_store.rs:853 — "(reloaded.status.code(), ids),"; crates/mu-cli/tests/config_store.rs:1000 — "restart.len() == 1 && restart[0].contains("server.toml")," |  | 7 |
| A reload prints each change of a world | MET | crates/mu-cli/src/config_verb.rs:103 — "fn world_lines(worlds: &[proto::WorldChange]) -> String {"; crates/mu-server/src/store.rs:982 — "Some(old) if !old.same_values(world) => {"; crates/mu-cli/tests/world_reload.rs:274 — ""alpha/aria: changed, applies at the next connect".to_owned(),"; crates/mu-cli/tests/world_reload.rs:304 — ""alpha/aria: removed, stays until it disconnects","; crates/mu-cli/tests/world_reload.rs:315 — "assert_eq!(reload_lines(&server).await, Vec::<String>::new());" |  | 7 |
| A bad file keeps the last good world | MET | crates/mu-core/src/world/dir.rs:263 — "self.bad_global"; crates/mu-server/src/store.rs:963 — ".filter(\|id\| !load.keeps(id) && !load.worlds().iter().any(\|world\| world.id == **id))"; crates/mu-cli/tests/world_reload.rs:203 — "connected(&game, 1).await;"; crates/mu-core/tests/world_config.rs:352 — "(vec![], true, true, vec!["global.toml"])"; crates/mu-core/tests/world_config.rs:363 — "(true, vec!["characters/alpha"])" |  | 7 |
| Only mu config reload applies the worlds | MET | crates/mu-server/src/store.rs:1235 — "let (reloaded, _) = self.reload_locked(false).await;"; crates/mu-cli/tests/world_reload.rs:158 — "(Some(0), vec![down("alpha/aria")])," |  | 7 |
| Each client gets the notice of a bad world | MET | crates/mu-server/src/store.rs:1041 — "let part = ClientPart::new(snapshot).with_world_notices(world_notices);"; crates/mu-server/src/store.rs:586 — "let mut notices = self.world_notices.clone();"; crates/mu-tui/src/config.rs:117 — "for notice in &reply.notices {"; crates/mu-cli/tests/world_reload.rs:387 — "bad.0 != start.0"; crates/mu-cli/tests/world_reload.rs:360 — "assert_eq!((after_reload, noticed(&server).await.1), (true, true));" |  | 7 |
| The client follows the list of the worlds after a reload | MET | crates/mu-tui/src/update.rs:1795 — "ClientEvent::ListChanges(count) => {"; crates/mu-tui/src/update.rs:1749 — "if model.listing == Listing::Asked {"; crates/mu-tui/src/update.rs:433 — "let again = model.listing == Listing::AskedBeforeChange;"; crates/mu-client/src/lib.rs:384 — "ClientEvent::ListChanges(message.list_changes),"; crates/mu-server/src/service.rs:271 — "list_changes: *lists.borrow_and_update(),"; crates/mu-tui/tests/update.rs:3690 — "fn a_change_during_a_list_asks_again() {"; crates/mu-tui/tests/app.rs:6116 — "assert_eq!(asked, [Effect::ListWorlds]);"; crates/mu-cli/tests/world_reload.rs:244 — "start < added && added < left && left < line_break," |  | 7 |
| A world that leaves the list leaves the screen | MET | crates/mu-tui/src/model.rs:1092 — "world.gone = !held.contains(world.id.as_str());"; crates/mu-tui/src/model.rs:680 — ".filter(\|(_, world)\| !world.gone)"; crates/mu-tui/src/model.rs:696 — "let after = focus.and_then(\|focus\| self.shown().find(\|(index, _)\| *index > focus));"; crates/mu-tui/src/view.rs:704 — "for (place, (index, world)) in model.shown().enumerate() {"; crates/mu-tui/src/update.rs:1143 — "format!("no world has the focus, so {what}")"; crates/mu-tui/tests/update.rs:3708 — "fn a_removed_world_loses_its_tab_and_focus() {"; crates/mu-tui/tests/update.rs:3759 — "model.focused() == Some("beta/bryn")"; crates/mu-tui/tests/update.rs:3785 — "(model.world_ids(), model.focused()),"; crates/mu-tui/tests/update.rs:3806 — "&& model.focused().is_none()" |  | 7 |
| A reload adds a world | MET | crates/mu-server/src/store.rs:981 — "None => edits.push(WorldEdit::Add(world.clone())),"; crates/mu-core/src/portal.rs:244 — "if autoconnect {"; crates/mu-cli/tests/world_reload.rs:70 — "assert_eq!((waits, game.connects()), (Some(down("beta/ben")), 1));" |  | 7 |
| A changed world takes its settings at the next connect | PARTIAL | crates/mu-core/src/session.rs:871 — "self.take_pending();"; crates/mu-core/src/session.rs:492 — "Step::Request(Some(Request::Replace(settings))) => session.pending = Some(settings),"; crates/mu-core/tests/portal.rs:535 — "(old.lines().last().cloned(), new.lines()),"; crates/mu-core/tests/portal.rs:551 — "assert_eq!(lines, [format!("connect aria {PW}")]);" | The code produces each scenario, and the open session, the automatic reconnect and the line break are asserted. The AND step of 'A connected world with a new port', that game B gets a connection after a disconnect and a connect, has no assertion: a_changed_connected_world_stays ends before the disconnect, and the_line_break_follows_the_session asserts only the line break. Add an assertion that the new game gets the login after the disconnect and the connect. | 7 |
| A reload connects a world that turns autoconnect on | MET | crates/mu-server/src/store.rs:983 — "let connect = !old.autoconnect && world.autoconnect;"; crates/mu-server/src/store.rs:810 — "let connected = if connect && down {"; crates/mu-cli/src/server.rs:268 — "config_store.reserve(args.fake_worlds.iter().map(\|fake\| fake.id.clone()));"; crates/mu-cli/tests/world_reload.rs:104 — "connected(&game, 1).await;"; crates/mu-cli/tests/world_reload.rs:123 — "(vec![down("alpha/aria")], 1)"; crates/mu-cli/tests/world_reload.rs:139 — "(vec![down("alpha/aria")], 0)" |  | 7 |
| A removed world leaves when it is not connected | MET | crates/mu-core/src/session.rs:599 — "if !self.conn.is_connected() && !matches!(self.conn, Conn::Down) {"; crates/mu-core/src/session.rs:752 — "if self.parts.router.is_retired(self.world()) {"; crates/mu-core/src/registry.rs:74 — "let retired = worlds.get(world).is_some_and(\|entry\| entry.retired);"; crates/mu-core/tests/portal.rs:662 — "portal.worlds(),"; crates/mu-core/tests/portal.rs:616 — "(Ok(Retired::Left), vec![])"; crates/mu-core/tests/portal.rs:648 — "vec![(id("alpha/aria"), WorldStatus::of(WorldState::Disconnected))]," |  | 7 |
| A reload leaves a fake world alone | MET | crates/mu-server/src/store.rs:971 — "if self.fake_worlds.contains(&world.id) {"; crates/mu-cli/src/config_verb.rs:97 — "Ok(ExitCode::from(1))"; crates/mu-cli/tests/world_reload.rs:186 — "(Some(1), true)," |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A reload applies a client layer | crates/mu-cli/tests/config_store.rs: a_reload_applies_a_client_layer | covered | pass | 7 |
| A reload with a bad layer | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_layer | covered | pass | 7 |
| A reload applies a new world | crates/mu-cli/tests/config_store.rs: a_reload_applies_a_new_world; crates/mu-cli/tests/world_reload.rs: a_new_world_that_cannot_connect_is_told | covered | pass | 7 |
| A reload with two bad world files | crates/mu-cli/tests/config_store.rs: a_reload_with_two_bad_world_files | covered | pass | 7 |
| A reload with a bad game of two worlds | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_game_of_two_worlds | covered | pass | 7 |
| A reload with two stray files | crates/mu-cli/tests/config_store.rs: a_reload_with_two_stray_files | covered | pass | 7 |
| A reload with a bad world file | crates/mu-cli/tests/config_store.rs: a_reload_with_a_bad_world_file | covered | pass | 7 |
| A reload with a link to nothing in games | crates/mu-cli/tests/config_store.rs: a_reload_with_a_link_to_nothing_in_games | covered | pass | 7 |
| A reload lists a changed server file | crates/mu-cli/tests/config_store.rs: a_reload_lists_a_changed_server_file | covered | pass | 7 |
| A second reload lists a changed server file again | crates/mu-cli/tests/config_store.rs: a_second_reload_lists_a_changed_server_file_again | covered | pass | 7 |
| A reload with no server | crates/mu-cli/tests/config_store.rs: a_reload_with_no_server | covered | pass | 7 |
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 7 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 7 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 7 |
| A bad character file keeps the world | crates/mu-cli/tests/world_reload.rs: a_bad_character_file_keeps_its_connection | covered | pass | 7 |
| A bad file beside a good change | crates/mu-core/tests/world_config.rs: a_bad_character_keeps_its_id | covered | pass | 7 |
| A removed game file | crates/mu-core/tests/world_config.rs: a_removed_game_keeps_its_worlds | covered | pass | 7 |
| A bad global file | crates/mu-core/tests/world_config.rs: a_bad_global_keeps_each_world | covered | pass | 7 |
| An unreadable character directory | crates/mu-core/tests/world_config.rs: an_unreadable_directory_removes_no_world | covered | pass | 7 |
| A saved layout leaves the worlds | crates/mu-cli/tests/world_reload.rs: a_write_applies_no_world | covered | pass | 7 |
| An attached client sees a bad world | crates/mu-cli/tests/world_reload.rs: an_attached_client_gets_the_world_notice | covered | pass | 7 |
| A later client sees a bad world | crates/mu-cli/tests/world_reload.rs: a_later_client_gets_the_world_notice | covered | pass | 7 |
| A good file ends the notice | crates/mu-cli/tests/world_reload.rs: an_attached_client_gets_the_world_notice | covered | pass | 7 |
| A new world appears | crates/mu-tui/tests/app.rs: a_reload_changes_the_tabs; crates/mu-cli/tests/world_reload.rs: the_watch_tells_each_change_of_the_list | covered | pass | 7 |
| A change during a list | crates/mu-tui/tests/update.rs: a_change_during_a_list_asks_again | covered | pass | 7 |
| A removed world leaves | crates/mu-tui/tests/update.rs: a_removed_world_loses_its_tab_and_focus; crates/mu-tui/tests/app.rs: a_reload_changes_the_tabs | covered | pass | 7 |
| A world comes back | crates/mu-tui/tests/update.rs: a_world_that_comes_back_keeps_its_lines | covered | pass | 7 |
| Old events of a removed world | crates/mu-tui/tests/update.rs: old_events_show_no_removed_world | covered | pass | 7 |
| The last world leaves | crates/mu-tui/tests/update.rs: the_last_world_leaves | covered | pass | 7 |
| A new world that connects | crates/mu-cli/tests/world_reload.rs: a_new_world_connects_or_waits | covered | pass | 7 |
| A new world that waits | crates/mu-cli/tests/world_reload.rs: a_new_world_connects_or_waits | covered | pass | 7 |
| A connected world with a new port | crates/mu-core/tests/portal.rs: a_changed_connected_world_stays | partial | pass | 7 |
| An automatic reconnect takes the new port | crates/mu-core/tests/portal.rs: a_reconnect_takes_the_new_setup | covered | pass | 7 |
| The line break of an open session | crates/mu-core/tests/portal.rs: the_line_break_follows_the_session | covered | pass | 7 |
| Autoconnect turns on | crates/mu-cli/tests/world_reload.rs: autoconnect_turned_on_connects | covered | pass | 7 |
| A world that the user disconnected | crates/mu-cli/tests/world_reload.rs: a_hand_disconnect_stays_down | covered | pass | 7 |
| A restart record does not hide the file value | crates/mu-cli/tests/world_reload.rs: a_restart_record_gives_no_change | covered | pass | 7 |
| A removed disconnected world | crates/mu-core/tests/portal.rs: a_removed_disconnected_world_is_unknown | covered | pass | 7 |
| A removed connected world | crates/mu-core/tests/portal.rs: a_removed_world_does_not_reconnect | covered | pass | 7 |
| A removed world that waits to reconnect | crates/mu-core/tests/portal.rs: a_removed_waiting_world_leaves | covered | pass | 7 |
| A world comes back before it leaves | crates/mu-core/tests/portal.rs: a_world_that_comes_back_keeps_one_session | covered | pass | 7 |
| A configured world with a fake id | crates/mu-cli/tests/world_reload.rs: a_fake_world_stays | covered | pass | 7 |

### Not run

None.

## Verification runs

- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate world-reload --strict`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_applies_a_client_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_applies_a_new_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_that_cannot_connect_is_told)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_two_bad_world_files)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_game_of_two_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_two_stray_files)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_bad_world_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_a_link_to_nothing_in_games)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_lists_a_changed_server_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_second_reload_lists_a_changed_server_file_again)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_reload_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_kind_of_change_prints_once)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_comment_is_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_bad_character_file_keeps_its_connection)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_bad_character_keeps_its_id)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_removed_game_keeps_its_worlds)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=a_bad_global_keeps_each_world)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=an_unreadable_directory_removes_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_write_applies_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=an_attached_client_gets_the_world_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_later_client_gets_the_world_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_reload_changes_the_tabs)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=the_watch_tells_each_change_of_the_list)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_during_a_list_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_removed_world_loses_its_tab_and_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_world_that_comes_back_keeps_its_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=old_events_show_no_removed_world)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_world_leaves)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_connects_or_waits)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_changed_connected_world_stays)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_reconnect_takes_the_new_setup)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_line_break_follows_the_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=autoconnect_turned_on_connects)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_hand_disconnect_stays_down)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_restart_record_gives_no_change)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_disconnected_world_is_unknown)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_world_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_removed_waiting_world_leaves)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_world_that_comes_back_keeps_one_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_fake_world_stays)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a good new world, or one whose autoconnect turns on, whose connect the server refuses (a secret variable that is not set). No scenario covers it and Not covered does not list it. It gives exit 1 against the stated exit rule: ver-1.
- verify: Four scenarios of 'A bad file keeps the last good world' are asserted at the loader (WorldLoad), not on the binary. Store::world_edits is a direct map from WorldLoad::keeps and WorldLoad::worlds, and binary tests prove the keep and add paths.
- verify: The rows that say 'the screen shows' are asserted on the client configuration reply. The terminal client shows each notice of that reply, which client.rs proves for a layer notice.
- verify: I5 states 'Test: none' with a reason, and proposal.md lists the caller that goes away as untested. The task of Store::apply enforces it at crates/mu-server/src/store.rs:921.
- verify: Every task of apply.json is done, and the 7 verification runs passed.
- verify: unlisted-edge: after the first list has ended, a journal event of a removed world that the model never held (for example a late replay at attach) inserts the world as shown in Model::world and asks for a list; the tab shows until that reply hides it. The THEN of 'Old events of a removed world' holds after the reply, and old_events_show_no_removed_world covers only a world that the model held before the list.
- verify: A failed list sets model.list_changes to 0 so that the next watch message asks again; a server whose counter is still 0 sends no message that differs, so the list waits for a later change, a reset or Alt+R. No scenario of this batch names that input.
- verify: The prior row R-19 is fixed: a_removed_disconnected_world_is_unknown now asserts that portal.worlds() is empty (crates/mu-core/tests/portal.rs:662).
- verify: Invariants I1, I3 and I4 are enforced at the paths that design.md names (session.rs take_pending, is_retired in connect and after_drop, and the add under the registry write lock in portal.rs), and each named test exists.
- verify: unlisted-edge: an autoconnect-on change of a world that is in the state reconnecting does not start a connect, which the requirement allows because it names only a disconnected world.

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
| R-18 | 5 | 6 | blocker | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: A world that leaves the list leaves the screen"],"It SHALL keep the lines, the editor text and the history of the world, and SHALL show them if a later list holds the world again."] | resolved | resolved in round 6 from fixed 0b8a0e7313276e68cee6e42228a852adc1c34aa1 | 5 |  | severity? should-fix 0.60 | When the last world leaves, the focus becomes None. If the user then types in the editor of no world and the world comes back, set_focus copies that loose text over the kept editor text of the returning world, so the requirement to keep and show the editor text of a returning world fails on that input. No scenario or Not covered entry names this input. |
| R-19 | 5 | 6 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/portal.rs",635] | resolved | resolved in round 6 from fixed e097fccb2e6a235fc67cdc47670f534e008c52a8 | 5 |  |  | a_removed_disconnected_world_is_unknown is the only test of the scenario 'A removed disconnected world', and it cannot fail if the world stays listed. It asserts Retired::Left and a Connect error of UnknownWorld, but the session refuses a connect of a listed retired world with the same UnknownWorld error, and retire answers Left whether or not the entry left. If settle() no longer ran after a Retire request, ListWorlds would still hold alpha/aria and the test would pass. |
| R-20 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A removed world leaves when it is not connected"] | resolved | resolved in round 6 from fixed e097fccb2e6a235fc67cdc47670f534e008c52a8 | 5 |  |  | the requirement 'A removed world leaves when it is not connected' is PARTIAL: The code produces each scenario, and the connected, waiting, connecting and come-back cases are asserted. The only test of 'A removed disconnected world' does not assert that ListWorlds no longer holds the world: its UnknownWorld error is also what a listed retired world gives (ver-1). |
| R-21 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: mu config reload applies the directory"],"If every file is good, the exit status SHALL be 0. If a file is bad, it SHALL be 1."] | fixed | 91ad730ec5d6c2b5f485d34598e3ea13af59d9ac | 7 |  |  | A reload whose files are all good exits with status 1 when the server refuses the connect of a new or newly autoconnecting world, such as a login secret whose environment variable is not set. WorldEdit::apply turns the refusal into a notice, and the verb exits 1 on any notice. The requirement says that the exit status is 0 if every file is good, and the proposal says 0 in each case but a bad file or a fake id. The test a_new_world_that_cannot_connect_is_told asserts the status 1 that the spec forbids. |
| R-22 | 7 | 7 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",829] | fixed | 91ad730ec5d6c2b5f485d34598e3ea13af59d9ac | 7 |  | severity? should-fix 0.71 | A reload whose files are all good exits with status 1 when a new or autoconnect-on world refuses the connect, for example over a missing secret variable or a TLS world. The store turns the refusal into a notice, and the command exits 1 on any notice. The requirement and the proposal give 0 in this case, and D3 only logs a refusal. |
| R-23 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A changed world takes its settings at the next connect"] | fixed | 91ad730ec5d6c2b5f485d34598e3ea13af59d9ac | 7 |  |  | the requirement 'A changed world takes its settings at the next connect' is PARTIAL: The code produces each scenario, and the open session, the automatic reconnect and the line break are asserted. The AND step of 'A connected world with a new port', that game B gets a connection after a disconnect and a connect, has no assertion: a_changed_connected_world_stays ends before the disconnect, and the_line_break_follows_the_session asserts only the line break. Add an assertion that the new game gets the login after the disconnect and the connect. |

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
| crates/mu-cli/tests/world_reload.rs | ca9fc8ef892273140a44c54e4d27bd65b55158d8 |
| crates/mu-client/src/lib.rs | e86644f730709fc64b9f233483cf8da415077143 |
| crates/mu-core/src/lib.rs | cf48a95eb8d1c24671aa5f84f4ce3b3f233dddc4 |
| crates/mu-core/src/portal.rs | 96997b7804c86d65b9de1a07970aaeaf2fef88e5 |
| crates/mu-core/src/registry.rs | a436ae87ab06ab035dfe8839f48c36c26e62acc7 |
| crates/mu-core/src/session.rs | b50ec80f2a89ccb1a559360b4afc4bcc509a8db9 |
| crates/mu-core/src/world/dir.rs | 8bd86145b4a4db97f64b97b8ae8908fcfc888d3f |
| crates/mu-core/src/world/mod.rs | 446e4c97ae92ac3203ba02d47df2c8793e7d71c6 |
| crates/mu-core/tests/portal.rs | 848554d86bbd5cde1d0eec9d688e3e43d26f3e84 |
| crates/mu-core/tests/world_config.rs | 725c68b228173d586946612c885bc7ef5fce02c5 |
| crates/mu-proto/proto/mu/v1/portal.proto | 40f9d0fd123f8f3f7e556d6ca583a4d65b72bfa6 |
| crates/mu-server/src/lib.rs | f52a77c35315c90c31eedc61bc95f6fe4950945a |
| crates/mu-server/src/serve.rs | b1c3eed1e5bc5a1c38a198f1b163c4f10298d90b |
| crates/mu-server/src/service.rs | 6ff1f238e323b4c06e2117b266ada898f01f98ff |
| crates/mu-server/src/store.rs | 51d90f162deb0a9396b36b5cb08fbdb134028d32 |
| crates/mu-server/tests/config_api.rs | 85588ef0a932ddb29acc44f01b6d6fb550331c81 |
| crates/mu-server/tests/store.rs | 1619cbca5d29fd38fc371181506bb49f0221105d |
| crates/mu-tui/src/model.rs | 34bc9a17ccfa0f31f106532de8a504dd05beed18 |
| crates/mu-tui/src/update.rs | 9b2abecd4a5a3f9140932d9444e01357c1034e32 |
| crates/mu-tui/src/view.rs | 3fb043a7d973240f2041ad34ec4d2fd9b27a2e3c |
| crates/mu-tui/tests/app.rs | 6a4fbec81bda9798c68fed1ff99c90aa3c066f0e |
| crates/mu-tui/tests/update.rs | cdaf2246f01ec072c3a2f4488541d198e8df7764 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 567bda367c3f11a364892bfde25c1aefd6459f35 |
| docs/src/content/docs/decisions/configuration-ownership.md | 17a7cfd324a499850225888959c8640c2a0d1dad |
| docs/src/content/docs/guides/client.md | 24e427b3fa900b3abec478052bf63bc701911531 |
| docs/src/content/docs/guides/configuration.md | ecc92c5d0a9c15d8aebcb0e3a74b89fce566a0fb |
| docs/src/content/docs/guides/first-run.md | 364fc5fdbcf46bae26bb30253f4cf855340a4a53 |
| docs/src/content/docs/guides/server.md | d781f1b026bb2a8ddbff982acca3bb7b2a6e17f3 |
| docs/src/content/docs/index.md | a05cf15ddae55c49f9daa140e1f06c0c711534bd |
| openspec/changes/world-reload/.openspec.yaml | 181a81d01bf124de39d706bf70c3cd0849bcc7ce |
| openspec/changes/world-reload/clarify.md | 25107d4eefd8630f01aab76d3dfdcd3dcaae187c |
| openspec/changes/world-reload/design.md | 64ef6d6d9f9aca9e533a0a7d5a1df35b2f9f5dfb |
| openspec/changes/world-reload/proposal.md | 0db8a15742f3347b3a0fe1e3494977daffa87ec3 |
| openspec/changes/world-reload/specs/config-store/spec.md | df0f7b627e25923a5bee718b732e28c1f6e18efd |
| openspec/changes/world-reload/specs/terminal-client/spec.md | 9d00b078342625bc2ae72383e50ffb6a08a5ece4 |
| openspec/changes/world-reload/specs/world-sessions/spec.md | 2fdc42c263e1858a7f100135aeba7e4d109499d0 |
| openspec/changes/world-reload/tasks.md | sha256:2b022597148cbf61cf95457cea19b8a36858f5d8a7e71446a155126987c4f7ed |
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
