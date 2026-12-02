# Tasks

## 0. Start

- [x] 0.1 Set #247 to In progress with the milestone of Phase 1, and compare design.md with the code. Make sure that each cited path and name still exists. Verify with `openspec validate world-add --strict`. Covers: none
- [x] 0.2 Read the current documentation of four tools. These are `toml_edit` for the quoting of a string, clap for `requires` and `value_parser`, the proto3 `optional` field in the generated Rust code, and `std::fs::remove_file` on a link. Make sure that D2, D4, D6 and D7 agree with it. Fix the design where they do not. Verify with `openspec validate world-add --strict`. Covers: none

## 1. Core

- [x] 1.1 Add the copy of a `DirSnapshot` with one more file. Add the text of a new game file and of a new character file in `crates/mu-core/src/world/new_files.rs`. Build the text with the `toml` crate, so `mu-core` needs no new dependency. Add the tests `a_game_file_round_trips` (host, port, tls and extends resolve to the same values), `a_character_file_with_a_login_round_trips`, `a_character_file_with_no_login_is_empty` and `a_quote_in_a_value_stays_one_string` in `crates/mu-core/tests/world_config.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-core --locked`. Covers: mu world add writes a new world

## 2. Store and API

- [x] 2.1 Add `AddWorld` and `RemoveWorld` to `crates/mu-proto/proto/mu/v1/portal.proto`. Add `Store::add_world` and `Store::remove_world` in `crates/mu-server/src/store.rs`, with D1, D3 and D5. Add the handlers in `crates/mu-server/src/service.rs` and the calls in `crates/mu-client/src/lib.rs`. Add the tests `the_api_refuses_a_password_without_its_value`, `the_api_refuses_an_empty_type`, `a_world_write_with_no_root_is_refused` and `a_character_write_that_fails_deletes_the_new_game` (a character directory with mode 0500) in `crates/mu-server/tests/store.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-server --locked`. Covers: An add takes no password; A world call needs a configuration directory; An add writes both files or neither; An add or a remove applies only its own world

## 3. Verbs

- [x] 3.1 Move the server start of `client::run` to its own function in `crates/mu-cli/src/client.rs`, and make `mu client` call it. Make sure that the tests of `crates/mu-cli/tests/client.rs` still pass. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: none
- [x] 3.2 Add `mu world add` and `mu world remove` to `crates/mu-cli/src/world.rs`. Add these tests in `crates/mu-cli/tests/world_edit.rs`, one for each scenario of `world-editing`: `a_world_on_a_new_game`, `a_world_with_no_login`, `the_new_world_joins_the_list`, `a_new_game_with_tls_off`, `an_add_after_a_hand_delete`, `an_add_over_a_connected_world_after_a_hand_delete`, `a_file_where_a_directory_goes`, `a_second_character_on_a_game`, `a_game_flag_with_the_same_value`, `a_game_flag_with_another_value`, `a_type_flag_with_another_value`, `a_flag_that_equals_a_value_from_a_type`, `a_bad_port_writes_nothing`, `a_new_game_with_no_type_writes_nothing`, `a_refused_add_makes_no_directory`, `a_line_break_in_the_login_name`, `a_new_game_with_no_host_writes_nothing`, `an_unknown_type_writes_nothing`, `a_bad_global_file_writes_nothing`, `a_bad_id_is_a_usage_error`, `a_character_file_that_exists_is_refused`, `a_character_file_in_another_case_is_refused` (skipped where the file system keeps case), `an_add_of_a_fake_world_is_refused`, `a_password_as_the_secret_is_not_printed`, `a_name_with_no_secret_is_a_usage_error`, `a_secret_with_no_name_is_a_usage_error`, `the_secret_is_not_read`, `a_character_directory_that_refuses_the_write`, `remove_a_disconnected_world`, `remove_a_world_before_its_reload`, `remove_a_world_after_a_hand_delete`, `a_remove_that_cannot_read_the_directory_again`, `remove_a_world_while_the_global_file_is_bad`, `remove_a_connected_world`, `remove_the_last_character_of_a_game`, `remove_a_linked_character_file`, `remove_an_unknown_world`, `remove_a_fake_world`, `another_new_file_waits_for_the_reload`, `a_remove_leaves_the_other_new_files`, `no_server_listens`, `a_missing_directory_is_made`, `no_directory_is_refused` and `an_open_socket_directory_is_refused`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test world_edit --locked`. Covers: mu world add writes a new world; An add reuses an existing game; An add checks the world before it writes; An add refuses a world that exists; An add takes no password; An add writes both files or neither; mu world remove deletes the character file; A remove refuses a world that it cannot remove; An add or a remove applies only its own world; An add or a remove after a hand delete; A call that the server cannot finish exits with status 1; The world verbs start a server; A world call needs a configuration directory; The world verbs reach only a private socket
- [x] 3.3 Add the test `a_world_write_leaves_the_other_worlds` in `crates/mu-cli/tests/world_reload.rs`, and keep `a_write_applies_no_world` as it is. Make sure that both pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: Only a reload or a world write applies the worlds

## 4. Terminal client

- [x] 4.1 Add the tests `a_client_sees_a_new_world` and `a_client_loses_a_removed_world` in `crates/mu-cli/tests/world_edit.rs`. Each one drives `mu client` on a real server and runs the verb. Make sure that the top row follows the add and the remove with no restart. Verify with `cargo nextest run -p mu-cli --test world_edit --locked`. Covers: An attached client follows an add and a remove

## 5. Documentation and checks

- [x] 5.1 Update `docs/src/content/docs/guides/configuration.md` with `mu world add` and `mu world remove`, and the page `docs/src/content/docs/decisions/configuration-ownership.md` with the first API write of a world. Add the two calls to `architecture/model.c4`. Make sure that no page tells the user to write a new world file by hand as the only way. Verify with `mise run docs:check`. Covers: none
- [x] 5.3 Narrow the `--config` sentence of `docs/src/content/docs/guides/configuration.md` and of the `world-config` requirement to the read verbs of `mu world`, because `mu world add` and `mu world remove` write the directory of the server. Make sure that the tests of `crates/mu-cli/tests/world_config.rs`, such as `flag_wins_over_the_environment`, `default_directory`, `directory_under_home`, `empty_mu_config`, `relative_xdg_config_home`, `no_home_directory` and `missing_directory`, still pass. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: The configuration directory
- [x] 5.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Before a pull request, run the implementation review and the suite review.
- After the merge, archive the change and run the tracking audit.
