# Design

## Context

See proposal.md for the reason and the scope. These facts come from the current code:

- The server builds each world with `WorldRecipe::setup` in `crates/mu-server/src/host.rs`. The recipe picks `TcpTransport` or `TlsTransport`. It makes a `TelnetFramer` with the character set and the window of the world. It waits for a quiet second before the login, and it reads the password from a `SecretStore` at each connect.
- `built_in_layers` in `crates/mu-core/src/world/builtin.rs` gives the built-in world types from `crates/mu-core/src/world/types/`. The type `tinymux` sets `charset = "iso-8859-1"`. The types `aresmush` and `evennia` keep UTF-8. Each type has the login template `connect {login} {password}`.
- `resolve` in `crates/mu-core/src/world/resolve.rs` turns layers into `ResolvedWorld` values. The tests in `crates/mu-core/tests/world_config.rs` build layers by hand with a small `LayerSource`.
- `EnvSecretStore::with_lookup` in `crates/mu-core/src/secret.rs` takes a closure, so a test can give a password with no change to the environment of the process.
- The framer turns each telnet protocol error into `Inbound::Message` with the name `telnet`. The session records it as a message event.
- A close by the game ends the connection with `Cause::Closed` in `crates/mu-core/src/connection.rs`.
- `.config/nextest.toml` ends a test after 60 seconds. `crates/mu-cli/tests/repo_config.rs` checks the steps of `.github/workflows/ci.yml` and the tasks of `mise.toml`.
- The macOS runner of the `rust` job in `ci.yml` has no Docker engine.

### The spike

This change builds on the telnet-engine spike. Its decision page is `docs/src/content/docs/decisions/telnet-engine.md`, and the spike merged in pull request 32. The part "Using a spike" of the spikes page applies:

1. The design cites the decision page and pull request 32 above.
2. Pull request 32 has no review thread. Its one review comment found the TTABLE prefix of RFC 2066 read with no space. The spike fixed it before the merge, and the production parser has its own test, `charset_request_with_ttable`. The comment does not touch the Dockerfiles that this change copies.
3. Each item under Not tested of the decision page is a non-goal of this change. The list under Non-Goals maps each one.
4. No spike code is copied. The test is new code. The recorder of the spike is an example only.
5. The Dockerfiles, `start.sh` and `redis.conf` of the three families are evidence. The change copies them into `crates/mu-server/tests/games/<family>/`, as files and not as links. The commands of the test come from the scripts in `spikes/telnet-engine/scripts/`.

## Goals / Non-Goals

**Goals:**

- Run each Phase 1 family through the same recipe and the same built-in world type that the server uses.
- If a game cannot run, fail with a message. Never pass in silence.
- Keep `mise run check` free of Docker on Linux and on macOS.

**Non-Goals:**

These are the items under Not tested of the decision page, and what this change does with each one:

- The cause of the TinyMUX stall after `ACCEPTED UTF-8`: a non-goal. The type `tinymux` uses ISO-8859-1, and the test checks that path.
- The cause of `?` for UTF-8 in PennMUSH: a non-goal. PennMUSH is not in this change.
- Prompts with GA or EOR: a non-goal. The default games do not send them.
- MCCP3, TLS, MXP and MSDP: a non-goal. The Evennia test reads MCCP2, because Evennia offers it and the client accepts it. No test checks that compression was on.
- Games with a configuration other than the default, and long sessions: a non-goal.

## Decisions

### D1: The live tests live in `mu-server` and use the recipe of the server

The test file is `crates/mu-server/tests/live_games.rs`. Each test builds its world with `WorldRecipe::new(secrets).setup(world)` and runs it in a `Portal`, as the host does. A defect in the composition of the recipe, such as a wrong character set for a type, then fails the test.

Alternatives:

- A test in `mu-core` that builds the `TelnetFramer` and the `TcpTransport` itself. It copies the recipe, and the copy can drift from the server.
- A test that starts the `mu` binary and a client. It adds the API and the client, which the live tests do not need, and it is slower to debug.

### D2: The world comes from the built-in type of its family

Each test resolves its world with `resolve` from one source, a small `LayerSource` of the test. `resolve` adds the built-in types itself, and it refuses a source layer with the name of a built-in type. The source of the test gives a game layer that extends the family type, with the host and the mapped port of the container. It also gives a character layer with the login name and the secret reference `env:MU_LIVE_PASSWORD`. The recipe reads the password from `EnvSecretStore::with_lookup`, with a closure that gives only that name. The test changes no environment variable.

Alternatives:

- `ResolvedWorld::with_default_login`, as the engine tests do. It skips the type, so the character set of TinyMUX does not come from its type.
- A configuration directory in a temporary folder and `HostBuilder`. It also tests the file loader, which other tests cover, and it adds the store and the journal.

### D3: testcontainers builds each image from the Dockerfile in the repository

Each test builds its image with the buildable image of testcontainers-rs. The image is the Dockerfile of the family, with its other files in the build context. The tag is `mu-live.invalid/<family>:test`. The `.invalid` name cannot resolve, so if Docker tries to pull the name after a failed start, the pull fails. The test then starts the image with its telnet port 4201 published on a free host port, and reads the mapped port.

The copies change only in their comments and in the default password of Evennia in `start.sh`, which becomes `mu-live-admin`. The pins stay the same as in the spike. D10 makes Renovate read the copies. Renovate names its branch after the dependency, so it moves both copies of a pin in one pull request.

The container stays up only while its test runs. The test publishes the port on `127.0.0.1` only, because the game has a known wizard password. testcontainers has no option of its own for the host address, so the test sets the port binding through `with_host_config_modifier`. The crate enters with `default-features = false` and two features: `aws-lc-rs`, the crypto provider that the workspace already uses for rustls, and `watchdog`, which removes the containers when a signal ends the test run.

Alternatives:

- Shell scripts around `docker build` and `docker run`, called from a mise task. The owner chose testcontainers, and the rule to reuse open source points to it too.
- Prebuilt images from a registry. No game publishes one with a pinned release and a known account.

### D4: A test waits for the banner of its game

A game takes time to start. AresMUSH runs `rake init` first. Task 2.3 read the logs of each container: no family writes a line when its telnet port opens. TinyMUX ends its log with the start of its mail system, AresMUSH with the load of its plugins, and Evennia writes its log to files inside the container. But each family sends a banner at the connect. So the test waits for the banner: it opens TCP and waits for a line of text, with a retry, for at most 5 minutes. The telnet framer of the engine reads the bytes, so telnet offers alone do not count. The port proxy of Docker can take a connect before the game listens and then close it. So a close with no line is a retry, not a failure.

The banner is not enough for Evennia. At its first start it runs its initial setup and then restarts its server once, and a session that connects before the restart loses its login. Its server writes `Evennia Server successfully restarted` to `server/logs/server.log` after the restart. So the Evennia test first runs `grep` on that file in the container, with a retry, then waits for the banner.

Alternatives:

- A fixed wait. It is slow on a fast host and too short on a slow one.
- A wait of testcontainers for a log line. No family writes one when its port opens.
- The reconnect of the world. Then a failed first connect looks like a defect of the engine.

### D5: `#[ignore]` keeps the live tests off by default

Each live test has `#[ignore = "needs Docker: run mise run test:games"]`. The task `test:games` runs:

```sh
cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games
```

A nextest profile `games` in `.config/nextest.toml` ends a test after 30 minutes: a period of 5 minutes, 6 times. The default profile stays at 60 seconds.

If Docker is missing, or a build or a start fails, the test panics with a message that names its family and the step. It does not skip itself.

Alternatives:

- A cargo feature. `mise run lint` uses `--all-features` and compiles the tests. But `mise run test` does not list them as skipped, so a reader does not see them.
- An environment variable that makes the test return early. A test that returns early reports a pass with no game, which the spec forbids.

### D6: One script for each family, and four checks

Each test subscribes to the events of its world from the first sequence, connects the world and runs the script of its family:

| Family | Account | Script after the login | Line back |
|---|---|---|---|
| TinyMUX | `wizard` / `potrzebie` | `look`, `think Plain text, then UTF-8: café ✓ 日本 😀`, `QUIT` | holds `café ? ?? ?` |
| AresMUSH | `Headwiz` / `change_me!` | `tos/agree`, `look`, `emit Plain text, then UTF-8: café ✓ 日本 😀`, `quit` | holds `café ✓ 日本 😀` |
| Evennia | `admin` / `mu-live-admin` | `look`, `say Plain text, then UTF-8: café ✓ 日本 😀`, `quit` | holds `café ✓ 日本 😀` |

The test checks five things, each with a bound of 60 seconds on the real clock:

1. A login event comes. The event records the login line of the client. It does not prove that the game took the login.
2. The script waits for the answer of the login before it sends the next command: the start room on TinyMUX and Evennia, and the terms of service on AresMUSH. A game refuses commands until it checked the password, and AresMUSH checks it slowly. A game also shows the start room by itself, so each command of the script waits for the end of its answer.
3. After `look`, a line names the start room of the game. A game shows that room only to a player who logged in, so this check proves the login. Task 2.3 found these rooms by hand: `Auxiliary Room(#11RF)` on TinyMUX, `Welcome Room` on AresMUSH and `Limbo(#2)` on Evennia. Before a login, TinyMUX and Evennia answer `look` with the connect screen, and AresMUSH with `You must be logged in`.
4. After the text line, a line holds the text of the table.
5. After the quit, a disconnected event comes with the cause that the game closed the connection.

At the end, the test checks that no event of the world is a message of the side protocol `telnet`. A failed check prints the last 50 events of the world, so the cause shows in the log of CI.

For TinyMUX the client sends each character outside ISO-8859-1 as `?`. `日本` is two characters, so it goes as `??`.

### D7: A workflow of its own runs the live tests

`.github/workflows/games.yml` has one job on `ubuntu-latest`. Its steps are the checkout, `jdx/mise-action`, `Swatinem/rust-cache` and `mise run test:games`, with the same pinned actions as `ci.yml`. It runs at three times:

- For a pull request that changes one of the paths below.
- Every Monday at 06:00 UTC.
- At a start by hand.

The paths of the pull request filter are the files whose change most likely breaks a live game. The weekly run catches a change to another file, such as the journal or the secret store. The paths are these:

- `crates/mu-server/tests/games/**`
- `crates/mu-server/tests/live_games.rs`
- `crates/mu-server/src/host.rs`
- `crates/mu-core/src/telnet/**`
- `crates/mu-core/src/telnet.rs`
- `crates/mu-core/src/framer.rs`
- `crates/mu-core/src/world/types/**`
- `crates/mu-core/src/world/builtin.rs`
- `crates/mu-core/src/world/resolve.rs`
- `crates/mu-core/src/session.rs`
- `crates/mu-core/src/connection.rs`
- `crates/mu-core/src/transport.rs`
- `crates/mu-core/src/portal.rs`
- `Cargo.lock`
- `mise.toml`
- `.config/nextest.toml`
- `.github/workflows/games.yml`

The ruleset of `main` does not require it. A required check with a path filter blocks each pull request that does not run it.

Alternatives:

- A job in `ci.yml`. The `ci-ok` job must need every other job, so a failure of a game blocks each merge.
- No path filter. Then each pull request builds three images.

### D8: The repository tests read each workflow and the new files

`crates/mu-cli/tests/repo_config.rs` holds the tests of the files of the repository. This change extends it:

- `ci_steps_are_tasks` and `ci_states_no_tool_release` read each file in `.github/workflows/`, not only `ci.yml`.
- New tests check the pins of the Dockerfiles, the ignore patterns of Renovate, the task, the profile and the triggers of the games workflow. The tasks name each test.
- No test checks the tests themselves: that the game images exist, that each live test is ignored, or that a live test fails with no Docker engine. The owner's rule is no tests for tests. A reader checks these in review, and task 4.3 runs them by hand.
- Each new check is a function over the text of its file, so a test can give it failing inputs. Each task names the failing inputs of its check.

### D9: The Build and test page tells how to run the live tests

`docs/src/content/docs/contributing/build.md` gets a part "Test against real games". It names the task, the need for a Docker engine, the time of the first build and the workflow. It also says that Renovate reads `tests/` directories, and that a fixture with a manifest gets an entry in `ignorePaths`. It names no version and no issue.

### D10: Renovate reads the `tests/` directories

`renovate.json` extends `config:best-practices`, which takes the preset `:ignoreModulesAndTests`. That preset puts `**/tests/**` in `ignorePaths`, so Renovate skips the game images. `renovate.json` gets its own `ignorePaths`: the list of the preset with `**/tests/**` left out. A key of the repository replaces the list of the preset, so the other entries stay. A `description` next to the key says why. Task 1.1 reads the current list of the preset before the copy.

Alternatives:

- Move the images out of `tests/`. The owner refused this, because the images serve only the tests.
- A custom manager with a regex for each Dockerfile. It copies the work of the Dockerfile manager, and the ignore rule still applies to it.

## Risks / Trade-offs

- [A game changes its output, and a check fails, but the client has no defect] → The checks look for a part of a line, not a whole line. The failure prints the events, so the reader can tell a change of the game from a defect.
- [The AresMUSH build is slow and can fail on the network] → Docker keeps the layers between runs on one host. In CI, a failed build fails the job with the build log, and a run by hand repeats it.
- [Renovate moves the two copies of a pin apart] → The dependency names are the same in both copies, so Renovate moves both in one pull request. At the deletion of the spike crate, review checks this.
- [Renovate proposes updates for a fixture manifest under a `tests/` directory] → The fixture workspace under `crates/mu-cli/tests/fixtures/` holds such manifests, so `ignorePaths` names that directory. The description in `renovate.json` and the Build and test page say to add an entry for a new one.
- [The weekly run fails, and no one reads it] → GitHub sends a mail to the owner for a failed scheduled run. This change adds no other alert.
- [testcontainers needs an unmaintained tar crate] → `deny.toml` ignores only that advisory, RUSTSEC-2026-0440, with a reason. The crate is a dev-dependency only. Follow-up issue #369 removes the exception after an upstream release.
- [A known password opens a game on the host] → The port is published only while the test runs, and on `127.0.0.1` only.

## Requirement map

| Requirement | Decision |
|---|---|
| The repository holds an image of each Phase 1 game | D3, D8 |
| The live tests are off by default | D5, D8 |
| One task runs the live tests | D5, D8 |
| A live test fails when Docker is missing | D4, D5 |
| A world of each family logs in to its game | D1, D2, D4, D6 |
| Text reaches the game in the character set of its type | D2, D6 |
| A live session has no protocol error | D6 |
| The quit command ends the session | D6 |
| CI runs the live tests for the changes that can break them | D7, D8 |
| CI runs the tasks | D7, D8 |
| Renovate reads the game images | D10, D8 |
| The Build and test page tells how to run the live tests | D9 |

## Reuse

- `crates/mu-server/tests/live_games.rs` (new) uses `WorldRecipe::setup` in `crates/mu-server/src/host.rs`, `resolve` in `crates/mu-core/src/world/resolve.rs` and `built_in_layers` in `crates/mu-core/src/world/builtin.rs`. Its small `LayerSource` follows `Layers` in `crates/mu-core/tests/world_config.rs`. Its waits for events follow `wait_event` in `crates/mu-core/tests/support/mod.rs`, with the real clock and a bound of 60 seconds. The test does not include that module, because it imports `mu_fake_server`, and `mu-server` has no dev edge to that crate.
- `crates/mu-server/tests/games/tinymux/Dockerfile` (new) and `crates/mu-server/tests/games/tinymux/start.sh` (new) are copies of `spikes/telnet-engine/servers/tinymux/Dockerfile` and `spikes/telnet-engine/servers/tinymux/start.sh`.
- `crates/mu-server/tests/games/aresmush/Dockerfile` (new), `crates/mu-server/tests/games/aresmush/start.sh` (new) and `crates/mu-server/tests/games/aresmush/redis.conf` (new) are copies of `spikes/telnet-engine/servers/aresmush/Dockerfile`, `spikes/telnet-engine/servers/aresmush/start.sh` and `spikes/telnet-engine/servers/aresmush/redis.conf`.
- `crates/mu-server/tests/games/evennia/Dockerfile` (new) and `crates/mu-server/tests/games/evennia/start.sh` (new) are copies of `spikes/telnet-engine/servers/evennia/Dockerfile` and `spikes/telnet-engine/servers/evennia/start.sh`.
- `.github/workflows/games.yml` (new) follows the `rust` job of `.github/workflows/ci.yml`.
- The task `test:games` in `mise.toml` follows the task `test`. The profile in `.config/nextest.toml` follows its default profile.
- The new checks in `crates/mu-cli/tests/repo_config.rs` follow `ci_steps_are_tasks` and `ruleset_requires_ci_ok` there.
- The own `ignorePaths` of `renovate.json` follows the list of the Renovate preset `:ignoreModulesAndTests`, with the pattern for test directories left out. Its `description` follows the descriptions of the custom managers in `renovate.json`.
- The library testcontainers-rs starts and builds the containers. It enters through `Cargo.toml` and the allowlist in `crates/mu-cli/tests/workspace_boundary.rs`.

No new trait and no new implementation of a trait. The tests use `TcpTransport`, which already runs the contract tests of `Transport`.

## Invariants

- I1: No file in `crates/` includes or links a file of `spikes/`. The game files are copies. Enforced: `crates/mu-cli/tests/workspace_boundary.rs`. Test: the boundary test of that file.
- I2: `mise run test` and `mise run check` run no live test. Enforced: `crates/mu-server/tests/live_games.rs`. Test: none, because no test checks the tests. The macOS job of `ci.yml` has no Docker, so a live test that is not ignored fails it.
- I3: If its game did not run, a live test does not pass. Enforced: `crates/mu-server/tests/live_games.rs`. Test: none: a test of it needs a host with no Docker. Task 4.3 runs the task by hand with Docker stopped.
- I4: Each `run` step of each workflow is one `mise` task. Enforced: `crates/mu-cli/tests/repo_config.rs`. Test: `ci_steps_are_tasks`.
- I5: The ruleset of `main` requires no job of the games workflow. Enforced: `.github/rulesets/main.json`. Test: `games_workflow_is_not_required` in `crates/mu-cli/tests/repo_config.rs`.
- I6: No ignore pattern of Renovate matches a game Dockerfile. Enforced: `renovate.json`. Test: `renovate_reads_game_images` in `crates/mu-cli/tests/repo_config.rs`.

## Not covered

- PennMUSH and RhostMUSH, as the proposal says. A change in their images shows only by hand.
- A defect that shows only after more than the script, such as a stall after an hour, or a keepalive. The script is short.
- macOS in CI. The live tests run on macOS by hand only.
- A check that MCCP2 was on in the Evennia session. The events of the portal do not show compression. If the inflate fails, the Evennia test reads no line. But if Evennia stops its offer of MCCP2, the test still passes.
- The exact text of each line from the game. The checks look for a part of one line, so a game can change its other text.
