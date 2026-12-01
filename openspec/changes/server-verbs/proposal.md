# Proposal

## Why

You cannot stop or restart the server from the `mu` binary. A server that the client started in the background has no off switch, so you must find the process and kill it by hand. GitHub issue #212 tracks this change.

## What Changes

- `mu server start` starts a server in the background and returns when the server answers.
- `mu server stop` asks the running server to stop and returns when it is gone.
- `mu server restart` asks the running server to run its binary again. The process keeps its id, flags, environment, working directory and log.
- `mu server status` shows if a server runs, with its process id, build, configuration directory and world count, and whether the server runs the same build as your `mu`.
- **BREAKING** `mu version` and `mu --version` add the commit and the commit date to their line.
- `mu version --verbose` shows the commit, the commit date, the build time, who built it, the profile, the target and the compiler.
- `stop` and `restart` refuse when a world is not disconnected, unless you give `--force`.
- After a restart, the worlds that were up connect again, and the worlds that were down stay down.
- Before a restart drops anything, the server runs its new command in a check mode. If the check fails, the restart is refused.
- The API gets calls for the status, the stop and the restart.
- `mu server` with no verb serves in the foreground, as it does now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `server-process`: new requirements for the four verbs, the protection of live worlds and the restart.
- `cli-entrypoint`: the version line gets the build, and `mu version` gets `--verbose`.

## Impact

- `crates/mu-proto`: new calls in `PortalService`.
- `crates/mu-server`: the calls, and a stop that the API can start.
- `crates/mu-cli`: the verbs, the check mode, the exec, the worlds to connect after it, and a build script for the build information.
- `docs`: a new guide for the server, links from the client, configuration and telemetry guides, and the architecture model.
- One new build dependency: `vergen-gitcl`. A build reads git through the `git` command.

## Choices the owner will notice

- `start`, `stop`, `restart` and `status` find the server by `--server`, then `MU_SERVER`, then the default socket. `MU_SOCKET` and `--socket` do not count for them.
- A server flag before a verb is a usage error. For example, `mu server --socket s.sock stop` fails with status 2.
- `start` takes `--config` and passes it to the new server. The new server writes to `server.log` next to its socket.
- `start` with a server already running exits 0 and says so. If you gave `--config`, the message also says that it was not applied.
- `stop` with no server exits 0. `restart` with no server exits 1.
- `status` exits 0 for a running server, 3 for no server and 1 for any other fault.
- The refusal without `--force` names each world that is not disconnected. A world that waits to reconnect counts.
- `restart` takes no server flags. It keeps the flags of the running server.
- `restart` keeps the environment, so a changed password variable needs `stop` and then `start`.
- `restart` runs the command name of the running server, so an upgrade at the same path or link takes effect.
- A SIGTERM or SIGINT that arrives during a restart stops the server, and it does not start again.
- The check before a restart has 4 seconds. A slower one refuses the restart.
- A restart is also refused if the configuration directory of the running server is gone.
- A server that `start` or the client starts runs the command name of that `mu`, not its resolved file.
- `start`, `stop` and `restart` wait at most the `connect_wait` of the server URL for each step. The default is 5 seconds.
- The version line is `mu <version> (<short commit> <commit date>)`. `-dirty` follows the commit of a build with uncommitted changes. Without git it is `mu <version> (unknown)`.
- "Same" or "different" compares the size and the modification time of the two binary files. A copy that changed the time counts as different.
- The build time and the `-dirty` mark can be stale after uncommitted changes, because the build script runs again only for a new commit.
- `by` says `ci` if the variable `CI` was set at the build, else `local`.
- Untested: an upgrade that really changes the binary. The tests replace the file at the command path.

## Differences from the convention of the field

- `restart` with no server fails. Most service managers start one.
- `stop` and `restart` need `--force` when worlds are up. Most service managers do not ask.
- `restart` re-uses the old environment. A service manager reads its unit again.
- The build information is as in `rustc` and `cargo`. They use `-vV`, and `mu` uses `version --verbose`.

## Not in this change

- Applying changed world files to a running server (#246, #174).
- Keeping game connections open across a restart (#255).
- A `doctor` verb (#256).
- Keeping the scrollback across a restart (#57).
- Killing a server that does not answer.
- Signing the builds (#257).
