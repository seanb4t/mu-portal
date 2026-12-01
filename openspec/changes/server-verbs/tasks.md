# Tasks

Test names are in `crates/mu-cli/tests/server_control.rs` unless a task names another file.

## 0. Build information

- [x] 0.1 Read the current documentation of `vergen-gitcl`: its features, its rerun triggers and its values without git. Make sure that D9 agrees with it, and correct design.md if not. Verify with `openspec validate server-verbs --strict`. Covers: none
- [x] 0.2 Add `vergen-gitcl` to `Cargo.toml` and the crate allowlist, and add the build script. Make sure that the license and boundary checks pass. Verify with `mise run check`. Covers: none
- [x] 0.3 Change the version line and add `version --verbose`. Update the version tests in `crates/mu-cli/tests/cli.rs`, and add `version_verbose_labels` there and the unit tests `dirty_build_line` and `build_without_git` in `crates/mu-cli/src`. `build_without_git` feeds no value, an empty value and each placeholder of the pinned `vergen`, for the line and for each verbose field. `version_verbose_labels` asserts that `by` is `ci` exactly when `CI` was set at the compile. The build script asks cargo to run again when `CI` changes. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --locked`. Covers: Version output; Verbose version output

## 1. API and server

- [x] 1.1 Read the current documentation of `std::os::unix::process::CommandExt::exec`, of the tokio signal handlers across an exec and of clap `args_conflicts_with_subcommands` on a subcommand. Make sure that D1, D4 and D5 agree with it, and correct design.md if not. Verify with `openspec validate server-verbs --strict`. Covers: none
- [x] 1.2 Add `GetServerStatus`, `StopServer` and `RestartServer` to the schema and the service, with the force rule, the one slot and one shared function for the worlds that are not disconnected. A request takes the slot before its check, and a refusal gives it back. Add the tests `second_request_is_refused` (with a stop while a check still runs), `refused_request_keeps_the_slot` and `only_disconnected_records_down` over `WorldState::ALL`. Make sure that it passes. Verify with `cargo nextest run -p mu-server --locked`. Covers: Stop and restart protect live worlds
- [x] 1.3 Make `serve` return exit or restart with the world states, with the preflight closure and its 4 second bound. Make sure that the tests of the crate pass. Verify with `cargo nextest run -p mu-server --locked`. Covers: mu server restart runs the server again

## 2. Verbs

- [x] 2.1 Add the subcommands and `status`, with `listener` of `client.rs` and one function for the file mark. Add the tests `no_verb_serves_in_foreground`, `server_flag_names_server`, `socket_variable_does_not_count`, `flag_before_verb`, `status_of_running_server`, `status_with_no_server`, `status_with_stale_socket`, `status_with_silent_listener`, `status_filters_control_characters` (a unit test in `crates/mu-cli/src/server_control.rs`), `status_same_build` and `status_different_build`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: The server verbs find the server by its URL; mu server status reports the server; Status says if the server runs this build
- [x] 2.2 Add `start`. Add the tests `start_with_no_server`, `start_with_config_directory`, `start_of_bad_server`, `start_when_running` and `start_flag_not_applied`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: mu server start starts a background server; Start leaves a running server alone
- [x] 2.3 Add `stop`, which waits with `mu_server::serve::lock`. Add the tests `stop_running_server`, `stop_with_no_server`, `stop_with_connected_world`, `stop_with_waiting_world` and `stop_with_force`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: mu server stop stops the server; Stop and restart protect live worlds

## 3. Restart

- [x] 3.1 Add the hidden `--check` mode on the load function of the start, and its child process, which gets `MU_RESTART_WORLDS` removed. Add the tests `check_opens_nothing`, `bad_world_file_refuses_restart` (then repair the file and restart), `bad_program_refuses_restart`, `hung_check_is_refused` (the program blocks on a read, with no sleep) and `restart_reason_filters_control_characters`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: A restart checks before it drops anything
- [x] 3.2 Add `restart`, the exec, the signal flag that `mu-cli` owns, and `start_server` on `argv[0]`. Add the unit test `signal_beats_restart` in `crates/mu-cli/src/server.rs` for the decision before the exec. Add the tests `restart_keeps_process_and_flags`, `restart_reads_configuration`, `restart_with_connected_world`, `restart_with_no_server`, `restart_follows_the_link_of_a_started_server`, `signal_during_restart_exits` and `missing_binary_after_check_exits`. The last two hold the window with a telemetry collector that never answers, and wait for the socket file to go. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: mu server restart runs the server again; Stop and restart protect live worlds; A signal wins over a restart
- [x] 3.3 Carry the world states in `MU_RESTART_WORLDS`. Add the tests `hand_connected_world_comes_back`, `disconnected_world_stays_down`, `new_world_follows_autoconnect`, `removed_world_is_ignored` and `waiting_world_comes_back`, the test `bad_restart_record_warns`, and in `crates/mu-cli/src/restart.rs` the unit test `restart_worlds_bad_values` (an unknown state, no separator, a bad world id, and an empty record, which names no world and is not bad) and the property test `restart_worlds_round_trip`. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: A restart brings the worlds back

## 4. Documentation and checks

- [x] 4.1 Write the guide `docs/src/content/docs/guides/server.md` with the verbs, `--force`, the exit statuses, the build lines and what a restart keeps and loses. Make sure that the site builds. Verify with `mise run docs:check`. Covers: none
- [x] 4.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none
