# Design

## Context

`mu server` is one command with flags (`crates/mu-cli/src/server.rs`). `serve` in `crates/mu-server/src/serve.rs` takes the lock of the socket, binds it and serves until a signal. The client already starts a background server (`crates/mu-cli/src/client.rs`). The workspace forbids `unsafe` code. A client that reads a new server instance id clears its world panes and subscribes from 1 (`event-journal`).

## Goals / Non-Goals

**Goals:**

- One process-control surface on the API that all four verbs use.
- A restart that cannot drop sessions for a configuration that the new run rejects.

**Non-Goals:**

- Applying configuration to a live server. That is `world-reload` (#246).
- Passing sockets or session state across the exec (#255).

## Decisions

### D1: The verbs are subcommands of `mu server`

`ServerArgs` gets an optional subcommand, with `args_conflicts_with_subcommands`, as `Cli` does at the top level. With no subcommand, the current foreground path runs. The verbs are clients of the API and use the URL rules of `BootstrapArgs`. A `--socket` flag on the verbs was the other choice. #212 names `--server`.

### D2: Three new API calls

`PortalService` gets `GetServerStatus`, `StopServer` and `RestartServer`. The status holds the process id, the instance id, the version line and the file mark of D10. The configuration directory and the world states come from `ListWorlds`. `StopServer` and `RestartServer` take `force`. A refusal is a reply that lists the worlds that are not disconnected, or the reason of a failed check, so the CLI does not parse an error text. The CLI writes both through the filter of its messages. Sending a signal to the process id was the other choice. A signal cannot carry a refusal or a restart.

### D3: The server owns the force rule

The server reads the world states and refuses without `force`. One function of `mu-server` returns the worlds that are not disconnected. The refusal and the record of D7 both use it. A check in the CLI alone leaves every other API client unguarded.

### D4: One stop path with two endings

`serve` waits for a signal or for an accepted API request, and returns whether to exit or to restart. Both endings run the current graceful stop. `mu-cli` owns the signal listener: a task on the runtime sets a flag, and `serve` stops when the flag is set. `mu-cli` keeps the runtime until after the telemetry shutdown, and reads the flag right before the exec. A set flag turns a restart into an exit. A listener inside `serve` was the other choice. Tokio keeps its handler for the life of the process, so a signal after `serve` returns is lost.

A request takes the one slot before its check starts. A refusal gives the slot back.

### D5: The restart is an exec of the command name

`mu-cli` runs `argv[0]` with the same arguments through `CommandExt::exec`, which is safe Rust. It runs after the telemetry shut down. The process id, environment, working directory and stderr stay. `argv[0]` and not `current_exe` follows a link or a `PATH` entry that an upgrade changed. `start_server` in `client.rs` then spawns the `argv[0]` of the `mu` that starts the server, not `current_exe`, which Linux resolves to the old file. If the exec fails, the server writes the command name and exits 1. A CLI that stops the server and starts a new one was the other choice. It loses the environment and cannot keep a foreground server in its terminal.

### D6: The check mode is a hidden flag

Before it accepts a restart, the server runs `argv[0]` with its arguments and the hidden flag `--check`, as a child process. One function of `server.rs` holds the load steps of the start: the snapshot, `server.toml`, the store, the fake worlds and the socket directory. Both the start and `--check` call it, and `--check` then exits. It takes no lock. The server fails the check itself if the configuration directory that was there at its start is gone, because a first start takes a missing directory as no worlds. The server captures the stderr of the child and returns it in the reply as the reason. It ends a child after 4 seconds, which is below the default `connect_wait`. Running the check inside the old process was the other choice. It cannot find a new binary that rejects the files.

### D7: The world states travel in one environment variable

At the stop, the server records each world as up or down, before it disconnects them. The exec sets `MU_RESTART_WORLDS` to one line for each world. The new run sets `autoconnect` of each named world from that line, before `Portal::start`. The variable is set again at each restart, and the check child gets it removed. A value that does not parse is ignored with a warning. A hidden argument was the other choice, but it changes the arguments at each restart.

### D9: `vergen-gitcl` records the build

A build script of `mu-cli` emits the commit id, the dirty mark, the commit date, the build time, the profile, the target and the compiler as compile-time variables, and one more for `ci` or `local`. `built` was the other choice. It hands over a generated file to include, and its documentation says that the git values are empty on CI. A script of our own breaks the rule to reuse a library. `vergen` honors `SOURCE_DATE_EPOCH`. It gives a value that it cannot read as `VERGEN_UNAVAILABLE`, or as `VERGEN_IDEMPOTENT_OUTPUT`, and `mu` shows both as `unknown`. The profile comes from the `PROFILE` variable of cargo. The build script runs again only for a new commit, a change of itself, or a change of `CI` or `SOURCE_DATE_EPOCH`.

### D10: The size and time of the binary file tell two builds apart

At its start, the server reads the size and the modification time of its binary file. `GetServerStatus` returns them with the version line, and `status` compares them with those of its own file. One function of `mu-cli` reads the mark of the running binary. `status` calls it, and the server start passes its result to `serve`. The commit cannot decide this, because two builds with uncommitted changes share it. A hash of the file was the other choice. It costs time at each start of a large debug binary.

### D8: What each verb waits for

`start` spawns the server as the client does and waits for an answer. `stop` waits until the socket file is gone and it can take the lock. `restart` waits for a new instance id. Each wait is bounded by `connect_wait`. `status`, `start` and `stop` read "no server" as the client does: no socket file, or a refused connection. They call `listener` of `client.rs`, which holds that rule. `stop` retries `mu_server::serve::lock` until it no longer returns `ServeError::Already`.

## Risks / Trade-offs

- [A new binary passes the check and fails later] → No server runs. The log holds the error.
- [The binary goes away between the check and the exec] → The server exits 1 and writes the command name.
- [A world connects between the state read and the stop] → The stop drops it without `--force`. The window is a few milliseconds.
- [The build time and the dirty mark are stale after uncommitted changes] → The guide says so. D10 decides "same build".
- [A restart loses the scrollback] → Accepted until #57.

## Requirement map

| Requirement | Decision |
|---|---|
| The server verbs find the server by its URL | D1 |
| mu server status reports the server | D2, D8 |
| Status says if the server runs this build | D10 |
| Version output | D9 |
| Verbose version output | D9 |
| mu server start starts a background server | D1, D8 |
| Start leaves a running server alone | D2, D8 |
| mu server stop stops the server | D2, D4, D8 |
| Stop and restart protect live worlds | D3 |
| mu server restart runs the server again | D4, D5, D8 |
| A signal wins over a restart | D4 |
| A restart checks before it drops anything | D6 |
| A restart brings the worlds back | D7 |

## Reuse

- The verbs and their output (`crates/mu-cli/src/server_control.rs` (new)) follow `crates/mu-cli/src/config_verb.rs` and call through `crates/mu-cli/src/remote.rs`.
- The background start reuses `start_server`, `listener`, `Found` and the answer wait of `crates/mu-cli/src/client.rs`, which become visible in the crate.
- `stop` reuses the lock of `crates/mu-server/src/serve.rs`.
- The start and the check share one load function of `crates/mu-cli/src/server.rs`.
- The codec of the restart record is tested with `proptest`, as in `crates/mu-cli/src/telemetry/tests.rs`.
- The URL rules come from `crates/mu-cli/src/bootstrap.rs`.
- The one slot, the force rule and the check bound are in `crates/mu-server/src/control.rs` (new).
- The stop path extends `crates/mu-server/src/serve.rs`, and the calls extend `crates/mu-server/src/service.rs` and `crates/mu-proto/proto/mu/v1/portal.proto`.
- The tests (`crates/mu-cli/tests/server_control.rs` (new)) use `crates/mu-cli/tests/support/process.rs`.
- The guide (`docs/src/content/docs/guides/server.md` (new)) follows `docs/src/content/docs/guides/telemetry.md`.
- The build script (`crates/mu-cli/build.rs` (new)) uses `vergen-gitcl`, pinned in `Cargo.toml`, and stands beside `crates/mu-proto/build.rs`.
- The crate allowlist of `crates/mu-cli/tests/workspace_boundary.rs` gets the new dependency.
- `std` gives the exec and the file metadata.

## Invariants

- I1: A restart stops nothing before its check passed. Enforced: `crates/mu-server/src/control.rs` (new). Test: `bad_world_file_refuses_restart`.
- I2: Without `force`, no stop or restart request ends a server with a world that is not disconnected. Enforced: `crates/mu-server/src/control.rs` (new). Test: `stop_with_connected_world`.
- I3: A signal wins over a restart until the exec. Enforced: `crates/mu-cli/src/server.rs`. Test: `signal_during_restart_exits`.
- I4: No text from the server reaches the terminal with a control character other than a line break or a tab, and a status value holds neither. Enforced: `crates/mu-cli/src/lib.rs` for error text and `crates/mu-cli/src/server_control.rs` (new) for status values. Test: `restart_reason_filters_control_characters`.
- I5: A server accepts at most one stop or restart. Enforced: `crates/mu-server/src/control.rs` (new). Test: `second_request_is_refused`.

## Not covered

- A configuration directory that is still there and holds fewer files than at the start, such as an unmounted volume that leaves an empty directory.
- A signal between the last read of the flag and the exec. The window is a few instructions.
- Another server that takes the socket between the release of the lock and the new run. The new run fails with `already serves`.
- A `connect_wait` below 4 seconds with a slow check. The CLI can report no answer while the restart goes on.
- A server that holds the lock and does not answer. The verbs report it and do not kill it.
- A server built before this change. The verbs report the error of the unknown call. No release exists.
- A telemetry exporter that builds in the old run and fails in the new one. The check mode starts no exporter.
- A copy of the same binary with another modification time. `status` says `different`.
- A signature of a build (#257).
- Two `start` commands at the same time. The lock lets one server serve, and the other `start` sees its answer.
