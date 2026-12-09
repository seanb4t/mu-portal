# Proposal

## Why

No test connects the engine to a real game. Each claim of the telnet engine rests on bytes that we wrote by hand and on six transcripts that the spike recorded once. When a game changes, or a game refuses a reply of the client, the problem shows only when the owner connects by hand. Issue #82 tracks this gap. It is item 7 of the Phase 1 close-out, and the acceptance in #340 comes after it.

## What Changes

- The repository gets a game image for each of the three Phase 1 families: TinyMUX, AresMUSH and Evennia. Each image is a Dockerfile in the tests of `mu-server`. Each one starts from the Dockerfile of the telnet spike, with the same pins.
- A new test file in `mu-server` starts each game in a container through testcontainers-rs. It builds the world from the built-in world type of that family and connects it with the recipe that the server uses. It logs in, sends a short script and reads the replies.
- The live tests are off by default. `mise run check` and `mise run test` skip them and need no Docker. A new task, `mise run test:games`, runs them.
- A new workflow, `.github/workflows/games.yml`, runs `mise run test:games` on Linux. It runs for a pull request that changes a game image, the telnet code of `mu-core`, the built-in world types or the live tests. It also runs once a week. You can also start it by hand.
- `renovate.json` stops ignoring `tests/` directories, so Renovate reads the pins of the game images. A description in `renovate.json` and the Build and test page state this choice.
- The Build and test page gets a part on the live tests: what they need and how to run them.

## Capabilities

### New Capabilities

- `live-games`: the tests that connect the engine to real games in containers. The capability states what each test proves for each family, and how a contributor and CI run the tests.

### Modified Capabilities

- `developer-workflow`: the requirement "CI runs the tasks" covers each workflow file, not only `ci.yml`, so the new workflow also runs only `mise` tasks.

## Choices the owner will notice

- The task name is `test:games`. It needs a running Docker engine. On macOS that is Docker Desktop, OrbStack or colima. With no engine, each live test fails with an error that says so. It does not pass in silence.
- The tests build each image from source on the first run. The AresMUSH image takes several minutes. Docker keeps the layers, so later runs are fast.
- Each live test has a bound of 30 minutes, which covers the image build. Each wait for a reply from the game has a bound of 60 seconds.
- The tests log in with the default accounts of each game: `wizard` on TinyMUX, `Headwiz` on AresMUSH and `admin` on Evennia. These passwords are in the repository, as they are in the spike. The container port is published on a random port of `127.0.0.1`, for the time of the test only.
- `deny.toml` ignores one advisory, RUSTSEC-2026-0440. testcontainers needs `astral-tokio-tar`, which is unmaintained, and no release drops it yet. The crate reaches only a dev-dependency. Issue #369 removes the exception after an upstream release.
- The games workflow is not a required check. The `ci-ok` job does not need it, so a failure of a live test does not block a merge. A failure shows on the pull request and in the weekly run.
- The workflow runs on Linux only. The macOS runners of GitHub have no Docker engine.
- Renovate reads each `tests/` directory of the repository. Today no such directory holds a package file other than the game images. If a test fixture holds a manifest later, Renovate proposes updates for it, and the fix is one more entry in `ignorePaths`. The Build and test page says so.

## Not in this change

- PennMUSH and RhostMUSH. Their Dockerfiles stay in the spike. Renovate still moves the RhostMUSH commit, and no test runs against it.
- New transcripts. The six recorded transcripts stay as they are, and the live tests record nothing.
- TLS against a real game, MCCP3, MXP, MSDP, and prompts with GA or EOR.
- Games with a configuration other than the default, and long sessions.
- A fix of the TinyMUX stall after the client accepts UTF-8. The TinyMUX world type uses ISO-8859-1, and the test checks that.
- The deletion of the telnet spike crate.

## Where this differs from the convention of the field

- Most projects that use testcontainers pull a published image. These tests build each image from a Dockerfile in the repository, because no game publishes an image with a pinned version and a known account.
- A Rust test that needs an outside service is often behind a cargo feature. These tests use `#[ignore]` with a reason instead, so that `mise run test` lists each one as skipped and a reader sees it.

## Impact

- New files: `crates/mu-server/tests/live_games.rs`, and `crates/mu-server/tests/games/<family>/` for each of the three families.
- `Cargo.toml`: `testcontainers` in `[workspace.dependencies]`, and a dev-dependency of `mu-server`. `deny.toml`: one advisory exception for its tar crate. `ALLOWED_CRATES` in `crates/mu-cli/tests/workspace_boundary.rs` names it for `mu-server`.
- `mise.toml`: the task `test:games`. `.config/nextest.toml`: a profile with the longer bound of the live tests.
- `.github/workflows/games.yml`: the new workflow. `crates/mu-cli/tests/repo_config.rs`: the workflow checks read each workflow file.
- `renovate.json`: its own `ignorePaths`, with a description of the choice.
- `docs/src/content/docs/contributing/build.md`: a part on the live tests and on what Renovate reads.
- No change to the code of `mu-core`, `mu-server` or the `mu` binary.
