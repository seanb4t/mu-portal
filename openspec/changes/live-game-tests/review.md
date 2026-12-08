---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-08T20:36:09+00:00
head: 0ae6d6e0d77826ead5f41832d6a59c242130fbcd
round: 2
next_id: 22
lenses:
  spec-lint: blocked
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
| Ok, what's next? (the next Phase 1 item, issue #82: live tests against real games) | goal | A world of each family logs in to its game; Text reaches the game in the character set of its type; A live session has no protocol error; The quit command ends the session |
| 1: your game choices are fine. (the three Phase 1 games: TinyMUX, AresMUSH and Evennia) | goal | The repository holds an image of each Phase 1 game; A world of each family logs in to its game |
| 2: yes, test containers (testcontainers-rs, off by default, so mise run check needs no Docker) | goal | The live tests are off by default; One task runs the live tests; A live test fails when Docker is missing |
| 3: yes (a separate job for changes to the game images, the telnet code and the image pins, plus once a week) | goal | CI runs the live tests for the changes that can break them; CI runs the tasks |
| The repository gets a game image for each of the three Phase 1 families: TinyMUX, AresMUSH and Evennia. Each image is a Dockerfile in the tests of `mu-server`. Each one starts from the Dockerfile of the telnet spike, with the same pins. | what-changes | The repository holds an image of each Phase 1 game |
| A new test file in `mu-server` starts each game in a container through testcontainers-rs. It builds the world from the built-in world type of that family and connects it with the recipe that the server uses. It logs in, sends a short script and reads the replies. | what-changes | A world of each family logs in to its game; Text reaches the game in the character set of its type; A live session has no protocol error; The quit command ends the session; A live test fails when Docker is missing |
| The live tests are off by default. `mise run check` and `mise run test` skip them and need no Docker. A new task, `mise run test:games`, runs them. | what-changes | The live tests are off by default; One task runs the live tests |
| A new workflow, `.github/workflows/games.yml`, runs `mise run test:games` on Linux. It runs for a pull request that changes a game image, the telnet code of `mu-core`, the built-in world types or the live tests. It also runs once a week. You can also start it by hand. | what-changes | CI runs the live tests for the changes that can break them; CI runs the tasks |
| The Build and test page gets a part on the live tests: what they need and how to run them. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-21 | spec-lint | blocker | in-change | spec_check.py: citation design.md `**/tests/**` ## Reuse names a glob; name each path | review > spec-check — "citation design.md `**/tests/**` ## Reuse names a glob; name each path" | fix the artifact so that the rule citation passes |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8bd8c9d75bf1eec86fd42729bedd26b14e9ed3ee | c805367256c64d27c3cdaf1182d17ed71072e1c59e76cd3648a4f80ecb013ee6 | a2dabd46fbbe | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | e9c49f666785b9e273782b48c1bffa74308db9b245d84e821469c9bfd4e288d7 | 51f24708fa1b | changes-requested | 1 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Build and test page gets a part on the live tests: what they need and how to run them."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.86 | The What Changes item for the Build and test page has no requirement in the delta specs. Only D9 and task 5.1 carry it, so no scenario states what the page must hold. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/live-games/spec.md","Requirement: The repository holds an image of each Phase 1 game"],"The release of each game SHALL be an argument with a comment that Renovate reads."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.64 | Renovate skips the new Dockerfiles: config:best-practices extends config:recommended, whose :ignoreModulesAndTests preset sets ignorePaths with **/tests/**, and crates/mu-server/tests/games/ matches it. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The world comes from the built-in type of its family"],"Each test resolves its world with `resolve` from two sources: `built_in_layers()` and a small `LayerSource` of the test."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | D2 passes built_in_layers() to resolve as a source. resolve already adds the built-in types itself and refuses a source layer that has the name of a built-in type, so the world never resolves. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"Renovate reads both copies and moves them in one pull request, because the dependency names are the same."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? blocker 0.62 | pap-3: renovate.json extends config:best-practices. That preset includes config:recommended, whose :ignoreModulesAndTests puts **/tests/** in ignorePaths. Renovate therefore skips crates/mu-server/tests/games/*/Dockerfile. D3, the risk mitigation and the requirement all assume that Renovate reads these pins.; pfi-1: The copied game Dockerfiles repeat the spike pins, and D3 relies on Renovate's same-name behaviour. The repository's own precedent for paired pins is a packageRule groupName plus a comparing test. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-core/src/session.rs",1068] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The session records the login event when the client writes the login line, not when the game accepts it. A game can also answer look before a login (the unconnected look of Evennia shows the connection screen). Checks 1 and 2 of D6 then hold for a refused login, and the wrong-password mutation of task 3.4 does not fail where it says. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each family has its Dockerfile"],"the list is exactly `aresmush`, `evennia` and `tinymux`, and each one holds a `Dockerfile`"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | scope? beyond-scope 0.65 | game_images_are_present has no failing input for its exact list. Nothing shows that it fails for a fourth directory, such as a copied pennmush, or for a family directory with no Dockerfile. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Evennia login"],"a login event comes within 60 seconds, and the game answers `look` with at least one line"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The login checks pass with a refused login. The Login event is the client's own login line, and Evennia's login screen answers look. Task 3.4's wrong-password mutation will not fail at the look check. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The live profile has the longer bound"],"a test of that profile ends after 30 minutes, and the default profile keeps its bound of 60 seconds"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? blocker 0.65 | games_profile_has_the_longer_bound has no failing input. A profile with slow-timeout = "30m" or with no terminate-after never ends a test in nextest, and a check on period alone passes it. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The task runs the ignored live tests"],"its one command runs the tests of the live test file of `mu-server` with the ignored tests only and the live profile"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_task_runs_the_live_tests has no failing input. A command without --test live_games, with --run-ignored all, or without --profile games would still pass a check that looks for one flag. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The triggers of the games workflow"],"it runs on a pull request that changes one of these paths: the game images, the telnet code of `mu-core`, the built-in world types and the recipe of the server"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_triggers has no failing input. A missing path, a path that matches no file, paths-ignore for paths, no schedule or no workflow_dispatch could each pass unseen. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The games workflow runs one task on Linux"],"each job runs on Linux, and its one `run` step is `mise run test:games`"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_runs_on_linux has no failing input. Nothing shows that it rejects runs-on: macos-latest, runs-on from a matrix, a second run step, or a job with no run step. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The games workflow blocks no merge"],"no required check is the name of a job of `.github/workflows/games.yml`"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_is_not_required has no failing input. GitHub reports a job's name, not its id, so a games job with name: ci-ok matches the one required context and must make the check fail. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each live test is ignored"],"each one has an `ignore` attribute whose reason names Docker"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | live_tests_are_ignored passes with nothing to check when it finds no test function, for example when it looks for #[test] and the live tests use #[tokio::test] like every async test of mu-server. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each pin is one that Renovate reads"],"the argument that holds the release of the game follows a `# renovate:` comment that names its datasource and its package"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | game_images_pin_their_releases tests only a missing comment. The customManagers:dockerfileVersions regex also needs depName= and an ARG named *_VERSION right after the comment, and no planned input breaks those. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"The Dockerfiles change only in their comments and in the default password of Evennia"] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | scope? deviates-design 0.70 | D3 puts the default password of Evennia in the Dockerfile, but start.sh of the spike holds it. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Where this differs from the convention of the field"],"These tests use `#[ignore]` with a reason instead, so that `mise run lint` still compiles them with the rest of the workspace."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The proposal rejects a cargo feature so that lint still compiles the tests. The lint task uses --all-features, so a feature would compile them too, and D5 says so itself. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/live-games/spec.md","Requirement: CI runs the live tests for the changes that can break them"],"It SHALL run for a pull request that changes a file that the live tests depend on."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.75 | The live tests depend on files that the path filter of D7 leaves out, and Not covered does not list them. A Renovate update of testcontainers (Cargo.toml, Cargo.lock) or a change to the session, which records the login and the disconnect, runs no live test until the weekly run. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"Task 1.2 reads the documentation for this."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | D3 says task 1.2 reads the documentation on a port on 127.0.0.1. Task 1.1 reads it, and task 1.2 adds the dependency. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: A test waits for its game with a log line"],"Task 1.3 finds that line for each family in the logs of its container."] | fixed | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.80 | D4 names a task 1.3 to find the log line, but tasks.md has no task 1.3. Task 2.2 does that work. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"Its waits for events follow `wait_event` in `crates/mu-core/tests/support/mod.rs`, with the real clock."] | refuted | The mu-core test support imports mu_fake_server, so a #[path] include in mu-server needs a new dev edge to mu-fake-server for one helper. The live test keeps its own short wait on the real clock. |  |  |  | Reuse says the live test waits 'follow wait_event' with the real clock, which writes a second copy of that helper. The repository already includes the mu-core support module with #[path] in another crate. |
| R-21 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `**/tests/**` ## Reuse names a glob; name each path"] |  |  |  |  |  | spec_check.py: citation design.md `**/tests/**` ## Reuse names a glob; name each path |
