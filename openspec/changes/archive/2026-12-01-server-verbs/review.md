---
verdict: approve
phase: implementation
reviewed_at: 2026-12-01T16:14:00+00:00
head: 841bfc430aa4bd08b4b9eda49c40d46107a0b585
round: 5
next_id: 25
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 97f912765d1a49997b2432f7c570db1fc6f30a90 | e01ddf7759177e46a9243acb29cc0ff8d36e5d2c6d8712609ed7cc4904ec9b67 | b3adea689f77 | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 09910650ca215464674f6f740a9e426459f6c195 | d5de7ee2a6e4356322fc0e9001bac564e0876790cea17e724c7e43ddde0f87a9 | 55948f1ae18d | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | f9bc1d57e1ac1ee3d8994ec9276457f35e20fc39 | e3f0a95cf1787a7a92cea375fdcaf3e8e8f358fb699c2fe87338afc27e34200c | 55948f1ae18d | changes-requested | 4 | 0 | 0 | 20 |  |
| 4 | implementation | retry | 38b0bcafadb679e919093c6fe1a5d1c0c6b53e2d | 65a0ed88dfd0e95db19f44883323685a3b4b870e84158da188c2137a79ecb8af | 55948f1ae18d | approve | 0 | 0 | 0 | 4 |  |
| 5 | implementation | pass | 841bfc430aa4bd08b4b9eda49c40d46107a0b585 | cd68a09b302a187c7049b82ab3ce5872e9194ae4d0943d398af697cbab5af984 | 3a3869765bad | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Version output | MET | crates/mu-cli/src/build_info.rs:37 — "value.filter(\|value\| !value.is_empty() && !PLACEHOLDERS.contains(value))"; crates/mu-cli/src/build_info.rs:49 — "return format!("{version} (unknown)");"; crates/mu-cli/src/build_info.rs:53 — "Some(date) => format!("{version} ({commit}{dirty} {date})"),"; crates/mu-cli/src/lib.rs:69 — "version = build_info::version_line(),"; crates/mu-cli/src/lib.rs:128 — "Some(Verb::Version(_)) => print("version", &Cli::command().render_long_version()),"; crates/mu-cli/build.rs:21 — ".sha(true)"; crates/mu-cli/src/build_info.rs:138 — "assert_eq!(build.line("1.2.3"), "1.2.3 (abc1234-dirty 2026-12-01)");"; crates/mu-cli/src/build_info.rs:154 — "assert_eq!(build.line("1.2.3"), "1.2.3 (unknown)", "{value:?}");"; crates/mu-cli/tests/cli.rs:83 — "assert!(line.starts_with(start) && line.ends_with(")\\n"), "{line:?}");"; crates/mu-cli/tests/cli.rs:91 — "assert_eq!(flag.stdout, mu(&["version"]).stdout);" |  | 5 |
| Verbose version output | MET | crates/mu-cli/build.rs:7 — "println!("cargo:rerun-if-env-changed=CI");"; crates/mu-cli/build.rs:13 — "println!("cargo:rustc-env=MU_BUILT_BY={by}");"; crates/mu-cli/src/build_info.rs:81 — "let _ = writeln!(text, "{label:<13}{}", value.unwrap_or("unknown"));"; crates/mu-cli/src/build_info.rs:97 — "format!("mu {}\\n{}", env!("CARGO_PKG_VERSION"), THIS.details())"; crates/mu-cli/src/lib.rs:127 — "Some(Verb::Version(args)) if args.verbose => print("version", &build_info::verbose()),"; crates/mu-cli/tests/cli.rs:123 — "assert_eq!(facts["by"], by);"; crates/mu-cli/src/build_info.rs:158 — "details.lines().all(\|line\| line.ends_with(" unknown"))," |  | 5 |
| The server verbs find the server by its URL | MET | crates/mu-cli/src/bootstrap.rs:65 — "let socket = SocketArgs::default().resolve();"; crates/mu-cli/src/lib.rs:93 — "#[command(args_conflicts_with_subcommands = true)]"; crates/mu-cli/src/server.rs:84 — "if let Some(action) = &args.action {"; crates/mu-cli/tests/server_control.rs:236 — "exits(&output, 3);"; crates/mu-cli/tests/server_control.rs:250 — "exits(&output, 2);" |  | 5 |
| mu server status reports the server | MET | crates/mu-cli/src/server_control.rs:320 — "&format!("not running on {socket}\\n"),"; crates/mu-cli/src/server_control.rs:283 — "let one_line = \|text: &str\| filter(text, &STORE);"; crates/mu-cli/tests/server_control.rs:278 — ""2 connected of 2".to_owned(),"; crates/mu-cli/tests/server_control.rs:318 — "assert!(stderr(&output).contains(&socket.display().to_string()));" |  | 5 |
| Status says if the server runs this build | MET | crates/mu-cli/src/server_control.rs:286 — "let build = if theirs == (0, 0) \|\| mark == (0, 0) {"; crates/mu-cli/src/build_info.rs:104 — "std::env::current_exe()"; crates/mu-cli/tests/server_control.rs:342 — "stdout(&output).contains("build:   different"),"; crates/mu-cli/src/server_control.rs:358 — "assert!(text.contains("build:   unknown"), "{text}");" |  | 5 |
| mu server start starts a background server | MET | crates/mu-cli/src/server_control.rs:136 — "let mut child = start_server(&target.socket, &log, config)?;"; crates/mu-cli/src/server_control.rs:157 — ".map_err(\|error\| format!("{error}; read {}", log.display()))?;"; crates/mu-cli/tests/server_control.rs:362 — "assert!(log.exists());"; crates/mu-cli/tests/server_control.rs:387 — "stderr(&output).contains(&log.display().to_string())," |  | 5 |
| Start leaves a running server alone | MET | crates/mu-cli/src/server_control.rs:124 — ""; --config was not applied""; crates/mu-cli/tests/server_control.rs:400 — "assert!(text.contains("already running"), "{text}");"; crates/mu-cli/tests/server_control.rs:411 — "assert!(text.contains("--config was not applied"), "{text}");" |  | 5 |
| mu server stop stops the server | MET | crates/mu-cli/src/server_control.rs:207 — "until(target.wait, async \|\| released(&target.socket))"; crates/mu-server/src/serve.rs:159 — "Some(Kind::Stop) \| None => Ending::Exit,"; crates/mu-cli/tests/server_control.rs:421 — "assert!(server.wait_exit().await.success());"; crates/mu-cli/tests/server_control.rs:430 — "assert!(stdout(&output).contains("no server"));" |  | 5 |
| Stop and restart protect live worlds | MET | crates/mu-server/src/control.rs:65 — ".filter(\|(_, state)\| *state != WorldState::Disconnected)"; crates/mu-server/src/control.rs:136 — "if self.taken.swap(true, Ordering::AcqRel) {"; crates/mu-cli/src/server_control.rs:168 — ""these worlds are not disconnected: {}. Use --force to end their sessions","; crates/mu-server/src/control.rs:263 — "assert_eq!(second, Err(Busy));"; crates/mu-cli/tests/server_control.rs:445 — "Some(WorldState::WORLD_STATE_CONNECTED)" |  | 5 |
| mu server restart runs the server again | MET | crates/mu-cli/src/server.rs:418 — "let error = Command::new(&program)"; crates/mu-cli/src/client.rs:214 — "let program = std::env::args_os()"; crates/mu-cli/src/server_control.rs:229 — "return Err(format!("no server runs on {socket}. Use `mu server start`"));"; crates/mu-cli/tests/server_control.rs:592 — "assert_eq!(new_process, process);"; crates/mu-cli/tests/server_control.rs:713 — "assert_eq!(server.wait_exit().await.code(), Some(1));" |  | 5 |
| A signal wins over a restart | MET | crates/mu-cli/src/server.rs:117 — "Ok(served) => match next(served.ending, *served.signalled.borrow()) {"; crates/mu-cli/src/server.rs:410 — "Ending::Restart(worlds) if !signalled => Next::RunAgain(restart::encode(&worlds)),"; crates/mu-cli/tests/server_control.rs:704 — "assert!(server.wait_exit().await.success());"; crates/mu-cli/tests/server_control.rs:705 — "assert_eq!(serving_lines(&server).await, 1);" |  | 5 |
| A restart checks before it drops anything | MET | crates/mu-server/src/control.rs:173 — "let checked = tokio::time::timeout(CHECK_BOUND, (self.preflight)()).await;"; crates/mu-cli/src/server.rs:371 — "if let Some(dir) = found_dir.filter(\|dir\| !dir.is_dir()) {"; crates/mu-cli/src/server.rs:96 — "if args.check {"; crates/mu-cli/tests/server_control.rs:503 — "assert_eq!(instance(server.socket()).await.0, before);"; crates/mu-cli/tests/server_control.rs:581 — "assert!(text.contains("4 seconds"), "{text}");"; crates/mu-cli/tests/server_control.rs:556 — "assert!(!output.stderr.contains(&0x1b), "{:?}", stderr(&output));" |  | 5 |
| A restart brings the worlds back | MET | crates/mu-server/src/control.rs:65 — ".filter(\|(_, state)\| *state != WorldState::Disconnected)"; crates/mu-server/src/serve.rs:157 — "Ending::Restart(records(&worlds))"; crates/mu-cli/src/server.rs:420 — ".env(RESTART_ENV, record)"; crates/mu-cli/src/server.rs:262 — "world.autoconnect = *up;"; crates/mu-cli/src/server.rs:308 — "&format_args!("{RESTART_ENV}: {error}, so each world follows its autoconnect"),"; crates/mu-cli/tests/server_control.rs:734 — "game.accepts(2).await;"; crates/mu-cli/tests/server_control.rs:757 — "Some(WorldState::WORLD_STATE_DISCONNECTED)"; crates/mu-cli/tests/server_control.rs:789 — "assert_eq!(worlds.map(\|worlds\| worlds.len()), Ok(0));"; crates/mu-cli/tests/server_control.rs:828 — ".any(\|line\| line.contains("MU_RESTART_WORLDS")),"; crates/mu-cli/src/restart.rs:76 — "prop_assert_eq!(decode(&encode(&listed)), Ok(worlds));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Version verb | crates/mu-cli/tests/cli.rs: version_verb | covered | pass | 5 |
| Version flag | crates/mu-cli/tests/cli.rs: version_flag_matches_verb | covered | pass | 5 |
| A build with uncommitted changes | crates/mu-cli/src/build_info.rs: tests::dirty_build_line | covered | pass | 5 |
| A build without git data | crates/mu-cli/src/build_info.rs: tests::build_without_git | covered | pass | 5 |
| The verbose lines | crates/mu-cli/tests/cli.rs: version_verbose_labels | covered | pass | 5 |
| A CI build | crates/mu-cli/tests/cli.rs: version_verbose_labels | covered | pass | 5 |
| The server flag names the server | crates/mu-cli/tests/server_control.rs: server_flag_names_server | covered | pass | 5 |
| The socket variable does not count | crates/mu-cli/tests/server_control.rs: socket_variable_does_not_count | covered | pass | 5 |
| No verb serves in the foreground | crates/mu-cli/tests/server_control.rs: no_verb_serves_in_foreground | covered | pass | 5 |
| A flag before a verb | crates/mu-cli/tests/server_control.rs: flag_before_verb | covered | pass | 5 |
| A running server | crates/mu-cli/tests/server_control.rs: status_of_running_server | covered | pass | 5 |
| No server | crates/mu-cli/tests/server_control.rs: status_with_no_server | covered | pass | 5 |
| A stale socket file | crates/mu-cli/tests/server_control.rs: status_with_stale_socket | covered | pass | 5 |
| A listener that does not answer | crates/mu-cli/tests/server_control.rs: status_with_silent_listener | covered | pass | 5 |
| The same binary | crates/mu-cli/tests/server_control.rs: status_same_build | covered | pass | 5 |
| A file that cannot be read | crates/mu-cli/src/server_control.rs: unreadable_mark_is_unknown | covered | pass | 5 |
| A newer binary | crates/mu-cli/tests/server_control.rs: status_different_build | covered | pass | 5 |
| Start with no server | crates/mu-cli/tests/server_control.rs: start_with_no_server | covered | pass | 5 |
| Start with a configuration directory | crates/mu-cli/tests/server_control.rs: start_with_config_directory | covered | pass | 5 |
| The new server cannot start | crates/mu-cli/tests/server_control.rs: start_of_bad_server | covered | pass | 5 |
| A server is already running | crates/mu-cli/tests/server_control.rs: start_when_running | covered | pass | 5 |
| A flag that is not applied | crates/mu-cli/tests/server_control.rs: start_flag_not_applied | covered | pass | 5 |
| Stop a running server | crates/mu-cli/tests/server_control.rs: stop_running_server | covered | pass | 5 |
| Stop with no server | crates/mu-cli/tests/server_control.rs: stop_with_no_server | covered | pass | 5 |
| Stop with a connected world | crates/mu-cli/tests/server_control.rs: stop_with_connected_world | covered | pass | 5 |
| Restart with a connected world | crates/mu-cli/tests/server_control.rs: restart_with_connected_world | covered | pass | 5 |
| A world that waits to reconnect | crates/mu-cli/tests/server_control.rs: stop_with_waiting_world | covered | pass | 5 |
| A second request during a restart check | crates/mu-server/src/control.rs: second_request_is_refused | covered | pass | 5 |
| Stop with force | crates/mu-cli/tests/server_control.rs: stop_with_force | covered | pass | 5 |
| A restart keeps the process and the flags | crates/mu-cli/tests/server_control.rs: restart_keeps_process_and_flags | covered | pass | 5 |
| A restart reads the configuration again | crates/mu-cli/tests/server_control.rs: restart_reads_configuration | covered | pass | 5 |
| Restart with no server | crates/mu-cli/tests/server_control.rs: restart_with_no_server | covered | pass | 5 |
| A started server follows its link | crates/mu-cli/tests/server_control.rs: restart_follows_the_link_of_a_started_server | covered | pass | 5 |
| The command is gone after the check | crates/mu-cli/tests/server_control.rs: missing_binary_after_check_exits | covered | pass | 5 |
| A signal during a restart | crates/mu-cli/tests/server_control.rs: signal_during_restart_exits | covered | pass | 5 |
| A bad world file refuses the restart | crates/mu-cli/tests/server_control.rs: bad_world_file_refuses_restart | covered | pass | 5 |
| A bad program at the command path refuses the restart | crates/mu-cli/tests/server_control.rs: bad_program_refuses_restart | covered | pass | 5 |
| A check that does not end | crates/mu-cli/tests/server_control.rs: hung_check_is_refused | covered | pass | 5 |
| The configuration directory is gone | crates/mu-cli/tests/server_control.rs: missing_config_directory_refuses_restart | covered | pass | 5 |
| A restart after a refused one | crates/mu-cli/tests/server_control.rs: bad_world_file_refuses_restart | covered | pass | 5 |
| A reason with control characters | crates/mu-cli/tests/server_control.rs: restart_reason_filters_control_characters | covered | pass | 5 |
| The check opens nothing | crates/mu-cli/tests/server_control.rs: check_opens_nothing | covered | pass | 5 |
| A world connected by hand comes back | crates/mu-cli/tests/server_control.rs: hand_connected_world_comes_back | covered | pass | 5 |
| A world that waits comes back | crates/mu-cli/tests/server_control.rs: waiting_world_comes_back | covered | pass | 5 |
| A world disconnected by hand stays down | crates/mu-cli/tests/server_control.rs: disconnected_world_stays_down | covered | pass | 5 |
| A new world follows autoconnect | crates/mu-cli/tests/server_control.rs: new_world_follows_autoconnect | covered | pass | 5 |
| A bad record | crates/mu-cli/tests/server_control.rs: bad_restart_record_warns | covered | pass | 5 |
| A removed world | crates/mu-cli/tests/server_control.rs: removed_world_is_ignored | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate server-verbs --strict`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=build_info::tests::build_without_git)'`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=build_info::tests::dirty_build_line)'`
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=server_control::tests::unreadable_mark_is_unknown)'`
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(=version_flag_matches_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(=version_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(=version_verbose_labels)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=bad_program_refuses_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=bad_restart_record_warns)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=bad_world_file_refuses_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=check_opens_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=disconnected_world_stays_down)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=flag_before_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=hand_connected_world_comes_back)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=hung_check_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=missing_binary_after_check_exits)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=missing_config_directory_refuses_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=new_world_follows_autoconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=no_verb_serves_in_foreground)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=removed_world_is_ignored)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_follows_the_link_of_a_started_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_keeps_process_and_flags)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_reads_configuration)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_reason_filters_control_characters)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_with_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=restart_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=server_flag_names_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=signal_during_restart_exits)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=socket_variable_does_not_count)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=start_flag_not_applied)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=start_of_bad_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=start_when_running)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=start_with_config_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=start_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_different_build)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_of_running_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_same_build)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_with_silent_listener)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_with_stale_socket)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_running_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_with_connected_world)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_with_force)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_with_no_server)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=stop_with_waiting_world)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=waiting_world_comes_back)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=control::tests::second_request_is_refused)'`

## Dropped

None.

## Lens notes

- verify: The vergen-gitcl 10.1.0 builder was read at its source: sha(true) asks for the short id, dirty(false) enables VERGEN_GIT_DIRTY without untracked files, and the vcs_info fallback is off by default, so a build without git gets a placeholder for every git value and shows (unknown).
- verify: The placeholders of build_info.rs, VERGEN_UNAVAILABLE and VERGEN_IDEMPOTENT_OUTPUT, are the two of vergen-lib-10.1.0/src/constants.rs.
- verify: The names that build_info.rs reads with option_env! match the keys vergen emits and the two that build.rs emits (MU_BUILT_BY, MU_PROFILE). No integration test asserts that the real binary shows a commit and not (unknown) in a git checkout; the scenarios ask only for the shape, so this is no finding.
- verify: The verification runs record no CI build, so the ci branch of A CI build was not run in a recorded run; whether CI was set in the local run is unknown.
- verify: All named tests ran in the passed runs `cargo nextest run -p mu-cli --locked`, `cargo nextest run -p mu-server --locked` and `cargo nextest run -p mu-cli --test server_control --locked` (verification-runs.txt, 0 failed).
- verify: Decisions D1, D2, D3, D4, D5, D6, D8 and D10 and invariants I1 to I5 match the code at head: up_worlds is the one shared function, the Claim gives the slot back on drop, the signal flag is read after the telemetry shutdown, and preflight kills the child on the 4 second bound.
- verify: unreadable_mark_is_unknown feeds a zero mark for both binaries. A version of the code that tested only one side would still pass it. The code at head tests either side, so this is no finding.
- verify: restart_reason_filters_control_characters: the check child already filters its own error through report_to in lib.rs, the same function that the CLI uses. The test therefore proves the end-to-end THEN and the lib.rs filter together, not the CLI filter on its own.
- verify: waiting_world_comes_back asserts state_of(...) != Some(DISCONNECTED); state_of returns None when the world is missing or list_worlds fails, so that case also passes. A broken record still fails the test (the world lists as disconnected), so no finding; asserting Some(CONNECTING or RECONNECTING) would close it.
- verify: The record is applied to configured and fake worlds alike (as_before at crates/mu-cli/src/server.rs:266 and :283); worlds absent from the record keep their autoconnect, and record entries with no configured world are never read, which gives the new-world and removed-world rules.
- verify: All six verification runs exited 0, including cargo nextest run -p mu-cli --test server_control --locked and cargo nextest run -p mu-cli --locked, which hold the batch's integration and unit tests.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"a server accepted a restart and did not yet run its command again"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D4 enforces the signal rule inside serve, but D5 runs the exec in mu-cli after serve returned and after the telemetry shutdown of up to 5 s. The tokio handler stays installed, so a SIGTERM in that window is swallowed and the server runs again. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Requirement: A restart checks before it drops anything"],"`mu server restart` SHALL write the reason of the check to stderr and exit 1"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | No decision carries the reason of a failed check from the check child to the CLI. D2 gives the refusal reply only the list of worlds, and D6 does not say that the server captures the child's stderr. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"keep `mu server` with no verb as it is now"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | No delta requirement states that `mu server` with no verb still serves in the foreground, though D1 changes the grammar of `mu server` with a subcommand and args_conflicts_with_subcommands. Only D1 carries the ask. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The restart is an exec of the command name"],"`argv[0]` and not `current_exe` follows a link or a `PATH` entry that an upgrade changed."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D5 picks argv[0] so that a restart follows a link that an upgrade changed. But D8 starts servers as the client does, and start_server spawns current_exe. On Linux that is the resolved target, so a restart of such a server re-runs the old file and not the link. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"**GIVEN** a server accepted a restart and did not yet run its command again"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? blocker 0.69 | I3 is enforced in serve.rs alone, but a restart's window runs on after serve returns: mu-cli shuts the telemetry down with STOP_BOUND and then execs. Tokio keeps its SIGTERM/SIGINT handler installed for the life of the process, so a SIGTERM in that window is swallowed and the exec runs anyway. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"**THEN** the server exits with status 0 and does not run again"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | Task 1.3 covers the signal scenario with a unit test of serve in mu-server. That test can only assert the value serve returns. It cannot prove the THEN step: a process exit status of 0 and no second run. The exec is in mu-cli. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The check mode is a hidden flag"],"Before it accepts a restart, the server runs `argv[0]` with its arguments and the hidden flag `--check`, as a child process."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | I5 says one accepted request, but D6 runs the check child before the restart is accepted. While the check runs, a second stop or restart can arrive and be accepted. That makes two accepted requests unless the slot is taken before the check. The planned test does not send a request during the check. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Requirement: A restart checks before it drops anything"],"IF the check fails, THEN the server SHALL keep running unchanged"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The other side of I5 has no test. A request that is refused, either for want of force or because the check failed, must not use up the one slot. If it did, the server could never stop or restart through the API again. No planned test sends a valid request after a refusal to the same server. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: No text from the server reaches the terminal with a control character."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? blocker 0.73 | I4 covers all server text, but its one test is for status. The restart writes the check's reason to stderr. That reason quotes a world file the user wrote, so it can hold ESC. The existing REPORT filter also keeps line break and tab, so reusing it lets those control characters through, against I4 as stated. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/cli-entrypoint/spec.md","Scenario: A build without git data"],"**WHEN** the version line renders with no commit"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | On a build without git, vergen does not leave the variables unset. It fills them with a placeholder (VERGEN_UNAVAILABLE or VERGEN_IDEMPOTENT_OUTPUT in current vergen-lib). A `build_without_git` test that renders an absent commit passes, yet the real line would print the placeholder in place of `(unknown)`. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/cli-entrypoint/spec.md","Scenario: A CI build"],"**WHEN** the build script runs with `CI` set"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The scenario's WHEN is the build script running with CI set. The covering test, `ci_build`, is a unit test in crates/mu-cli/src, so it can only test a formatter given a value. It passes if build.rs never reads CI or never reruns when CI changes. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The world states travel in one environment variable"],"the check child gets it removed. A value that does not parse is ignored with a warning."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? suggestion 0.69 | D7 promises that a MU_RESTART_WORLDS value that does not parse is ignored with a warning, and that the check child does not get the variable. No task tests either one. The edges are an empty value, a line with an unknown state, a line with no separator, and a world id that does not parse. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"AFTER a restart, each world that was not disconnected SHALL connect again"] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | Three of the four world states (Connecting, Connected, Reconnecting) count as not disconnected for the restart record of D7. The restart tests cover only Connected and Disconnected. A world in Reconnecting or Connecting at the stop has no test that it connects again. |
| R-14 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D6: The check mode is a hidden flag"],"The check mode loads the configuration, `server.toml`, the fake worlds and the socket directory, then exits."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D6 lists what the check mode loads as a separate path and does not say it runs the load steps of the foreground start in server.rs. ## Reuse has no row for it, so a new load check can be added to the start and missed by the check. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D8: What each verb waits for"],"read \\"no server\\" as the client does: no socket file, or a refused connection."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D8 has the verbs read 'no server' as the client does, but neither D8 nor ## Reuse names the private `listener` function that holds this rule. The new server_control.rs can then carry a second copy of it. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D8: What each verb waits for"],"`stop` waits until the socket file is gone and it can take the lock."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | `stop` must take the socket lock, but the design does not name the public lock helper of mu-server. A second lock path or open-and-try_lock block in the CLI can drift from the one the server holds. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The server owns the force rule"],"The server reads the world states and refuses without `force`."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The rule 'a world is up when it is not disconnected' is applied twice, by the force refusal (D3, service.rs) and by the record of up worlds at the stop (D7, serve). The design names no shared function, so refusal and reconnect can disagree. |
| R-18 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D10: The size and time of the binary file tell two builds apart"],"At its start, the server reads the size and the modification time of its binary file."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The file mark is read twice, by the server at its start and by `status` for its own file, and D10 names no single function for it. A difference in unit or path lookup makes one binary read as `different`. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The binary goes away between the check and the exec] \\u2192 The server exits 1 and writes the path."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? should-fix 0.64 | The mitigation of a binary that goes away before the exec names an exit 1 with the path, but no task builds or tests that path. |
| R-20 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The world states travel in one environment variable"],"The exec sets `MU_RESTART_WORLDS` to one line for each world."] | resolved | resolved in round 3 from fixed 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | MU_RESTART_WORLDS is a codec over an unbounded domain, any set of world ids each marked up or down. Its encode and decode must round trip, and the example tests pin only a handful of ids. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Documentation and checks"],"- [ ] 4.1 Write the guide `docs/src/content/docs/guides/server.md` with the verbs, `--force`, the exit statuses, the build lines"] | resolved | resolved in round 4 from fixed ab201adf075d1a90a25cf52b422e3d44270b4e90 | 3 |  | severity? should-fix 0.70 | Task 4.1 is not done: apply.json lists it as not done, and docs/src/content/docs/guides/server.md does not exist at head. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Documentation and checks"],"- [ ] 4.2 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed ab201adf075d1a90a25cf52b422e3d44270b4e90 | 3 |  | severity? should-fix 0.78 | ver-1.2: Task 4.2 is not done: apply.json lists it as not done. Its step is a run of every check, not this review or the archive.; ver-2.2: Task 4.2 is not done: its box is open in tasks.md. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. Documentation and checks"],"- [ ] 4.1 Write the guide `docs/src/content/docs/guides/server.md` with the verbs, `--force`, the exit statuses"] | resolved | resolved in round 4 from fixed ab201adf075d1a90a25cf52b422e3d44270b4e90 | 3 |  |  | Task 4.1 is not done: the guide docs/src/content/docs/guides/server.md does not exist at head. |
| R-24 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: No text from the server reaches the terminal with a control character other than a line break or a tab"] | resolved | resolved in round 4 from fixed ab201adf075d1a90a25cf52b422e3d44270b4e90 | 3 |  | severity? should-fix 0.67 | I4 names server_control.rs as its Enforced path, but that file filters only the status values. The refusal and the check reason reach stderr unfiltered from server_control.rs and are filtered by report in lib.rs. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 96b00043340c6bcfc5b0bc991ddace7fefd22627 |
| Cargo.toml | c3809f3bc96b0c95c0acf08f6959fd8fc54aece1 |
| architecture/model.c4 | 2d90ef37d4f90cf477a4f744f7fe082886cc6d0a |
| architecture/views.c4 | b52df574604a598ed050c526cd458d10ff54fef1 |
| crates/mu-cli/Cargo.toml | 0abdf3c543780cff3f48dfd0307773e6c7ccea74 |
| crates/mu-cli/build.rs | 9844ccb1ee97e008c88fec607628f014e717a04e |
| crates/mu-cli/src/build_info.rs | b32f73834a7dfa9b0109b41d09f394ab66f4d582 |
| crates/mu-cli/src/client.rs | 10b17e5e416dd3501935782689e37530348ce4c2 |
| crates/mu-cli/src/lib.rs | 1ea694b3e6fb45430e92c421aab505b063aef583 |
| crates/mu-cli/src/remote.rs | 86a7534e08fde9913164241a8d5212276b266781 |
| crates/mu-cli/src/restart.rs | 2325f96d534b787b7d93bdc49f27d9c52f537433 |
| crates/mu-cli/src/server.rs | 94c8a6ace5903edf3034ed761fcb3368e57280d6 |
| crates/mu-cli/src/server_control.rs | df7f077ab579d161bcb23f17aaa382311e71c665 |
| crates/mu-cli/tests/cli.rs | 424e97ffb00474657c5d8e0cb6f1b2911048a7fa |
| crates/mu-cli/tests/server_control.rs | 1dee48cae02748c148487512790b9edaf89c00a4 |
| crates/mu-cli/tests/support/process.rs | d43416cf0b80706f58ed7f6dfec9b3ad8b14b21a |
| crates/mu-cli/tests/workspace_boundary.rs | d13f2eb4bd3b4b8432363b63813c2c65efe7bbcf |
| crates/mu-client/src/lib.rs | 1aac2fc7895bf27377568fd1730f472df3087180 |
| crates/mu-proto/proto/mu/v1/portal.proto | 19724a36b5353c51dfb2e1a804ba292702977aa7 |
| crates/mu-server/src/control.rs | 1cee7c836b75088e37e69998a8f62103741693f9 |
| crates/mu-server/src/lib.rs | f2b1899a45539bae9aeffd3580a78f349a9aea0f |
| crates/mu-server/src/serve.rs | 96ee956c734d7f4d807448ce2b71eb43af38244d |
| crates/mu-server/src/service.rs | 24609382098abef9e0bbb333125bc64f38996905 |
| deny.toml | ef200c414d27a348b1d5857d156b751488a77b32 |
| docs/src/content/docs/guides/client.md | 4cf0866a81581649c4e8418ff13a5fd690475132 |
| docs/src/content/docs/guides/configuration.md | 021e838333d570016dc7d67f461212d90556c34f |
| docs/src/content/docs/guides/server.md | 55da3d59a99ace84d91e4287689188dd1ab6a4d2 |
| docs/src/content/docs/guides/telemetry.md | 13ce2b851e46440f7d5400f586481b3eb754c61b |
| openspec/changes/server-verbs/.openspec.yaml | 11fb20ade5bc4990180ecccd8274ee137daa9b54 |
| openspec/changes/server-verbs/clarify.md | 739383c7b86158be0cff360694f13756e07428c6 |
| openspec/changes/server-verbs/design.md | 04764b22c9f6557b415fb5963144dea583cec89a |
| openspec/changes/server-verbs/proposal.md | 7dfe91cb883046f512a8ca0610cec09cac42f8af |
| openspec/changes/server-verbs/specs/cli-entrypoint/spec.md | 15e1f6d978f91d8027e61e5fe91ec2715d4dc51f |
| openspec/changes/server-verbs/specs/server-process/spec.md | 1a714610d11c6b7b1ec34cc8d873cbf9886e8669 |
| openspec/changes/server-verbs/tasks.md | sha256:e4be575e347a03ec0857df5a04f0464798fc3b44440f80610c3f28b9334ba66b |
| openspec/review.json | absent |

## Plan review (2026-12-01)

Verdict approve at head 09910650ca215464674f6f740a9e426459f6c195.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
