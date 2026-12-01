# Tasks

## 0. Start

- [x] 0.1 After #232 merges, rebase on `main`, set #246 to In progress, and compare design.md with the code. Make sure that each cited path and name still exists. Verify with `openspec validate world-reload --strict`. Covers: none

## 1. Loader and engine

- [x] 1.1 Add the per-world result in `crates/mu-core/src/world/dir.rs`, with the tests `a_bad_character_keeps_its_id`, `a_removed_game_keeps_its_worlds`, `a_bad_global_keeps_each_world`, `an_unreadable_directory_removes_no_world`, `an_unreadable_characters_directory_keeps_each_world` (`characters` at mode 000), `an_unreadable_character_file_keeps_its_world` (`characters/alpha/aria.toml` at mode 000), `a_prefix_sibling_does_not_keep_a_removed_world` (an unreadable `characters/al` beside a removed `characters/alpha/aria.toml`) and `a_bad_login_prints_no_secret` in `crates/mu-core/tests/world_config.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-core --locked`. Covers: A bad file keeps the last good world
- [x] 1.2 Make the registry of `Portal` changeable, with add, replace and retire, and add the held setup and the retire mark to the session. Add the tests `a_changed_connected_world_stays`, `a_reconnect_takes_the_new_setup`, `the_line_break_follows_the_session`, `a_removed_world_does_not_reconnect`, `a_removed_waiting_world_leaves`, `a_removed_connecting_world_leaves` (a transport held open, then released: no entry and no open stream), `a_world_that_comes_back_keeps_one_session` and `a_removed_disconnected_world_is_unknown` in `crates/mu-core/tests/portal.rs`. Make sure that they pass with a paused clock. Verify with `cargo nextest run -p mu-core --locked`. Covers: A changed world takes its settings at the next connect; A removed world leaves when it is not connected

## 2. Server, schema and verb

- [x] 2.1 Add the world changes to `ReloadConfigResponse` and the counter to `WatchConfigResponse`. Hold the applied set in the store, apply the changes under the reload lock in a task, and pass the setup function from `mu-cli`. Add the tests `a_new_world_connects_or_waits`, `autoconnect_turned_on_connects`, `a_hand_disconnect_stays_down`, `a_restart_record_gives_no_change`, `a_write_applies_no_world`, `a_fake_world_stays` (with a second reload), `a_bad_character_file_keeps_its_connection` (reload exits 1, then a connect reaches the fake game) and `the_watch_tells_each_change_of_the_list` (an add, the late removal of a retired world, a new line break) in `crates/mu-cli/tests/world_reload.rs`. Move the `reload` helper to `crates/mu-cli/tests/support/mod.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: mu config reload applies the directory; A reload adds a world; A reload connects a world that turns autoconnect on; Only mu config reload applies the worlds; A reload leaves a fake world alone; A bad file keeps the last good world; The client follows the list of the worlds after a reload
- [x] 2.2 Print the change lines in `crates/mu-cli/src/config_verb.rs`, and add the world notices to the client part. Update the reload tests of `crates/mu-cli/tests/config_store.rs`, and replace `a_second_reload_lists_the_world_change_again` with `a_second_reload_lists_a_changed_server_file_again` (change `server.toml` and a world, reload twice). Add `each_kind_of_change_prints_once`, `a_connected_removal_prints_that_it_stays` (one connected and one reconnecting world), `a_comment_is_no_change`, `a_moved_value_is_no_change` (`columns` from a character file to its game file), `a_later_client_gets_the_world_notice` and `an_attached_client_gets_the_world_notice` (a new hash and the notice, then a good file and no notice) in `crates/mu-cli/tests/world_reload.rs`. In `crates/mu-server/tests/store.rs`, update `a_reload_with_no_engine_lists_no_world`, and replace `a_second_reload_lists_the_world_change_again` the same way. Make sure that they pass. Verify with `cargo nextest run -p mu-cli -p mu-server --locked`. Covers: A reload prints each change of a world; Each client gets the notice of a bad world; mu config reload applies the directory

## 3. Terminal client

- [x] 3.1 Turn the counter into a client event, ask for the list again, and hide a world that left it. Add the tests `a_change_during_a_list_asks_again`, `a_removed_world_loses_its_tab_and_focus`, `a_world_that_comes_back_keeps_its_lines`, `old_events_show_no_removed_world`, `a_failed_list_hides_no_world` and `the_last_world_leaves` in `crates/mu-tui/tests/update.rs`, and `a_reload_changes_the_tabs` in `crates/mu-tui/tests/app.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The client follows the list of the worlds after a reload; A world that leaves the list leaves the screen

## 4. Documentation and checks

- [x] 4.1 Update `docs/src/content/docs/guides/configuration.md`, `client.md` and `server.md`, the page `docs/src/content/docs/decisions/configuration-ownership.md`, the page `server-and-clients.mdx`, and `architecture/model.c4` and `views.c4`. Make sure that no page says that a world applies only at restart. Verify with `mise run docs:check`. Covers: none
- [x] 4.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Before a pull request, run the implementation review and the suite review.
- After the merge, archive the change and run the tracking audit.
