---
verdict: approve
phase: plan
reviewed_at: 2026-12-01T15:26:04+00:00
head: 09910650ca215464674f6f740a9e426459f6c195
round: 2
next_id: 21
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
| mu server needs start, stop and restart verbs (#212) | goal | The server verbs find the server by its URL; mu server start starts a background server; Start leaves a running server alone; mu server stop stops the server; mu server restart runs the server again |
| the server should keep flags on a restart (so it can equate to a 'hard' reload) | goal | mu server restart runs the server again; A restart checks before it drops anything |
| I agree with your force / yes, force required | goal | Stop and restart protect live worlds |
| keep `mu server` with no verb as it is now | goal | none |
| I agree, yes it should reconnect them | goal | A restart brings the worlds back |
| I agree on parking handover | goal | mu server restart runs the server again; A restart brings the worlds back |
| start should exit 0 with a message that there's a server already running | goal | Start leaves a running server alone |
| add status | goal | mu server status reports the server; Status says if the server runs this build; The server verbs find the server by its URL |
| restart exit 1 with a message (when no server is running) | goal | mu server restart runs the server again |
| a build id, a build timestamp and how it was built, with vergen-gitcl | goal | Version output; Verbose version output; Status says if the server runs this build |
| `mu server start` starts a server in the background and returns when the server answers. | what-changes | mu server start starts a background server; Start leaves a running server alone; The server verbs find the server by its URL |
| `mu server stop` asks the running server to stop and returns when it is gone. | what-changes | mu server stop stops the server; The server verbs find the server by its URL |
| `mu server restart` asks the running server to run its binary again. The process keeps its id, flags, environment, working directory and log. | what-changes | mu server restart runs the server again; The server verbs find the server by its URL |
| `mu server status` shows if a server runs, with its process id, build, configuration directory and world count, and whether the server runs the same build as your `mu`. | what-changes | mu server status reports the server; Status says if the server runs this build; The server verbs find the server by its URL |
| **BREAKING** `mu version` and `mu --version` add the commit and the commit date to their line. | what-changes | Version output |
| `mu version --verbose` shows the commit, the commit date, the build time, who built it, the profile, the target and the compiler. | what-changes | Verbose version output |
| `stop` and `restart` refuse when a world is not disconnected, unless you give `--force`. | what-changes | Stop and restart protect live worlds |
| After a restart, the worlds that were up connect again, and the worlds that were down stay down. | what-changes | A restart brings the worlds back |
| Before a restart drops anything, the server runs its new command in a check mode. If the check fails, the restart is refused. | what-changes | A restart checks before it drops anything |
| The API gets calls for the status, the stop and the restart. | what-changes | mu server status reports the server; mu server stop stops the server; mu server restart runs the server again; Stop and restart protect live worlds |
| `mu server` with no verb serves in the foreground, as it does now. | what-changes | none |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"a server accepted a restart and did not yet run its command again"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D4 enforces the signal rule inside serve, but D5 runs the exec in mu-cli after serve returned and after the telemetry shutdown of up to 5 s. The tokio handler stays installed, so a SIGTERM in that window is swallowed and the server runs again. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Requirement: A restart checks before it drops anything"],"`mu server restart` SHALL write the reason of the check to stderr and exit 1"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | No decision carries the reason of a failed check from the check child to the CLI. D2 gives the refusal reply only the list of worlds, and D6 does not say that the server captures the child's stderr. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"keep `mu server` with no verb as it is now"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | No delta requirement states that `mu server` with no verb still serves in the foreground, though D1 changes the grammar of `mu server` with a subcommand and args_conflicts_with_subcommands. Only D1 carries the ask. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The restart is an exec of the command name"],"`argv[0]` and not `current_exe` follows a link or a `PATH` entry that an upgrade changed."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D5 picks argv[0] so that a restart follows a link that an upgrade changed. But D8 starts servers as the client does, and start_server spawns current_exe. On Linux that is the resolved target, so a restart of such a server re-runs the old file and not the link. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"**GIVEN** a server accepted a restart and did not yet run its command again"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? blocker 0.69 | I3 is enforced in serve.rs alone, but a restart's window runs on after serve returns: mu-cli shuts the telemetry down with STOP_BOUND and then execs. Tokio keeps its SIGTERM/SIGINT handler installed for the life of the process, so a SIGTERM in that window is swallowed and the exec runs anyway. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Scenario: A signal during a restart"],"**THEN** the server exits with status 0 and does not run again"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | Task 1.3 covers the signal scenario with a unit test of serve in mu-server. That test can only assert the value serve returns. It cannot prove the THEN step: a process exit status of 0 and no second run. The exec is in mu-cli. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The check mode is a hidden flag"],"Before it accepts a restart, the server runs `argv[0]` with its arguments and the hidden flag `--check`, as a child process."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | I5 says one accepted request, but D6 runs the check child before the restart is accepted. While the check runs, a second stop or restart can arrive and be accepted. That makes two accepted requests unless the slot is taken before the check. The planned test does not send a request during the check. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Requirement: A restart checks before it drops anything"],"IF the check fails, THEN the server SHALL keep running unchanged"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The other side of I5 has no test. A request that is refused, either for want of force or because the check failed, must not use up the one slot. If it did, the server could never stop or restart through the API again. No planned test sends a valid request after a refusal to the same server. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: No text from the server reaches the terminal with a control character."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? blocker 0.73 | I4 covers all server text, but its one test is for status. The restart writes the check's reason to stderr. That reason quotes a world file the user wrote, so it can hold ESC. The existing REPORT filter also keeps line break and tab, so reusing it lets those control characters through, against I4 as stated. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/cli-entrypoint/spec.md","Scenario: A build without git data"],"**WHEN** the version line renders with no commit"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | On a build without git, vergen does not leave the variables unset. It fills them with a placeholder (VERGEN_UNAVAILABLE or VERGEN_IDEMPOTENT_OUTPUT in current vergen-lib). A `build_without_git` test that renders an absent commit passes, yet the real line would print the placeholder in place of `(unknown)`. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/cli-entrypoint/spec.md","Scenario: A CI build"],"**WHEN** the build script runs with `CI` set"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The scenario's WHEN is the build script running with CI set. The covering test, `ci_build`, is a unit test in crates/mu-cli/src, so it can only test a formatter given a value. It passes if build.rs never reads CI or never reruns when CI changes. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The world states travel in one environment variable"],"the check child gets it removed. A value that does not parse is ignored with a warning."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? suggestion 0.69 | D7 promises that a MU_RESTART_WORLDS value that does not parse is ignored with a warning, and that the check child does not get the variable. No task tests either one. The edges are an empty value, a line with an unknown state, a line with no separator, and a world id that does not parse. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"AFTER a restart, each world that was not disconnected SHALL connect again"] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | Three of the four world states (Connecting, Connected, Reconnecting) count as not disconnected for the restart record of D7. The restart tests cover only Connected and Disconnected. A world in Reconnecting or Connecting at the stop has no test that it connects again. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D6: The check mode is a hidden flag"],"The check mode loads the configuration, `server.toml`, the fake worlds and the socket directory, then exits."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D6 lists what the check mode loads as a separate path and does not say it runs the load steps of the foreground start in server.rs. ## Reuse has no row for it, so a new load check can be added to the start and missed by the check. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D8: What each verb waits for"],"read \\"no server\\" as the client does: no socket file, or a refused connection."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | D8 has the verbs read 'no server' as the client does, but neither D8 nor ## Reuse names the private `listener` function that holds this rule. The new server_control.rs can then carry a second copy of it. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D8: What each verb waits for"],"`stop` waits until the socket file is gone and it can take the lock."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | `stop` must take the socket lock, but the design does not name the public lock helper of mu-server. A second lock path or open-and-try_lock block in the CLI can drift from the one the server holds. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The server owns the force rule"],"The server reads the world states and refuses without `force`."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The rule 'a world is up when it is not disconnected' is applied twice, by the force refusal (D3, service.rs) and by the record of up worlds at the stop (D7, serve). The design names no shared function, so refusal and reconnect can disagree. |
| R-18 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D10: The size and time of the binary file tell two builds apart"],"At its start, the server reads the size and the modification time of its binary file."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | The file mark is read twice, by the server at its start and by `status` for its own file, and D10 names no single function for it. A difference in unit or path lookup makes one binary read as `different`. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The binary goes away between the check and the exec] \\u2192 The server exits 1 and writes the path."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  | severity? should-fix 0.64 | The mitigation of a binary that goes away before the exec names an exit 1 with the path, but no task builds or tests that path. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The world states travel in one environment variable"],"The exec sets `MU_RESTART_WORLDS` to one line for each world."] | fixed | 09910650ca215464674f6f740a9e426459f6c195 | 1 |  |  | MU_RESTART_WORLDS is a codec over an unbounded domain, any set of world ids each marked up or down. Its encode and decode must round trip, and the example tests pin only a handful of ids. |
