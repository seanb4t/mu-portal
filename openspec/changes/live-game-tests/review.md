---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T21:31:30+00:00
head: 8ae17c6dd080ed96cdcdc7c1c0f6bf1428719fa4
round: 4
next_id: 29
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
| R-22 | verify | blocker | in-change | Task 6.1 is not done. Nobody has run the integration on macOS with Docker, and gh pr checks has not shown that the games workflow passes on Linux or that the macOS job of ci.yml passes with no Docker. | tasks.md > 6. Integration — "- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running." | Run mise run check and mise run test:games on macOS. Push the branch, confirm with gh pr checks that the games workflow passes on Linux and the macOS ci.yml job passes, then tick task 6.1. |  | severity? should-fix 0.66 | unmet-requirement |
| R-23 | verify | blocker | in-change | Task 6.1 is not done. It is the integration task that pushes the branch and shows the games workflow passing on Linux and the macOS job of ci.yml passing with no Docker; it is more than this review or the archive. | tasks.md > 6. Integration — "- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running. Push the branch, and make sure th" | Run task 6.1: push the branch, confirm with gh pr checks that the games workflow passes on Linux and the macOS ci.yml job passes, then tick the box. |  | severity? should-fix 0.60 | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'A live test fails when Docker is missing' is PARTIAL: The code panics with the family and the step when the build or the start fails (build_image returns the Docker client error as a Result), but no test or recorded verification run shows the No Docker engine scenario. Design I3 accepts Test: none and relies on task 4.3 by hand; that run is not among the verification runs. | review > requirement — "A live test fails when Docker is missing" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'The Build and test page tells how to run the live tests' is PARTIAL: The page holds each named item (mise run test:games, a Docker engine, games.yml, tests/ directories and ignorePaths), but no test reads it; mise run docs:check only builds the site. The repository tests page content elsewhere, e.g. design_rules_cover_spikes in crates/mu-cli/tests/repo_config.rs reads spikes.md. | review > requirement — "The Build and test page tells how to run the live tests" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-24 | verify | should-fix | in-change | covered row 'A refused login fails the test' has no verification run | review > not-run — "A refused login fails the test" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | covered row 'No telnet message in a session' has no verification run | review > not-run — "No telnet message in a session" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | covered row 'The game closes after the quit' has no verification run | review > not-run — "The game closes after the quit" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-27 | blocker | accepted | Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  |
| R-28 | blocker | accepted | Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8bd8c9d75bf1eec86fd42729bedd26b14e9ed3ee | c805367256c64d27c3cdaf1182d17ed71072e1c59e76cd3648a4f80ecb013ee6 | a2dabd46fbbe | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | e9c49f666785b9e273782b48c1bffa74308db9b245d84e821469c9bfd4e288d7 | 51f24708fa1b | changes-requested | 1 | 0 | 0 | 0 |  |
| 3 | plan | check | 63e6cfce25efbbd0c0227c155a14bccaf9c7008d | 85a722db01b47d46be5ea467a7aa1296e068cf289c35dfdb121b515c7f17512d | 51f24708fa1b | approve | 0 | 0 | 0 | 1 |  |
| 4 | implementation | pass | 8ae17c6dd080ed96cdcdc7c1c0f6bf1428719fa4 | f3271b1ae733aa5c6f2b98c56bbe2195164b51b22ea6e71f12feb7dabf3c1e42 | 51f24708fa1b | changes-requested | 7 | 0 | 0 | 19 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | MET | .github/workflows/games.yml:43 — "- run: mise run test:games"; mise.toml:48 — "[tasks."test:games"]"; crates/mu-cli/tests/repo_config.rs:534 — "for (name, workflow) in workflow_files() {"; crates/mu-cli/tests/repo_config.rs:535 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:564 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:520 — "files.len() >= 2," |  | 4 |
| The repository holds an image of each Phase 1 game | MET | crates/mu-server/tests/games/tinymux/Dockerfile:4 — "# renovate: datasource=github-tags depName=brazilofmux/tinymux"; crates/mu-cli/tests/repo_config.rs:1154 — "assert_eq!(game_image_gaps(&entries), none);"; crates/mu-cli/tests/repo_config.rs:1176 — "assert_eq!(pin_gaps(&dockerfile), none, "{family}");" |  | 4 |
| Renovate reads the game images | MET | renovate.json:8 — "ignorePaths replaces the list of the preset :ignoreModulesAndTests, with **/tests/** left out"; crates/mu-cli/tests/repo_config.rs:1247 — "assert_eq!(renovate_gaps(&repo_file("renovate.json")), none);" |  | 4 |
| The live tests are off by default | MET | crates/mu-server/tests/live_games.rs:110 — "#[ignore = "needs Docker: run mise run test:games"]"; crates/mu-cli/tests/repo_config.rs:1604 — "assert_eq!(gaps, none);" |  | 4 |
| One task runs the live tests | MET | mise.toml:50 — "run = "cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games""; .config/nextest.toml:11 — "slow-timeout = { period = "300s", terminate-after = 6 }"; crates/mu-cli/tests/repo_config.rs:1333 — "assert_eq!(test_bound_secs(&nextest, "games"), Some(30 * 60));"; crates/mu-cli/tests/repo_config.rs:1307 — "assert!(runs_the_live_tests(&repo_file("mise.toml")));" |  | 4 |
| A live test fails when Docker is missing | PARTIAL | crates/mu-server/tests/live_games.rs:278 — ".unwrap_or_else(\|error\| panic!("{family}: the image does not build: {error}"));"; crates/mu-server/tests/live_games.rs:293 — ".unwrap_or_else(\|error\| panic!("{family}: the container does not start: {error}"));" | The code panics with the family and the step when the build or the start fails (build_image returns the Docker client error as a Result), but no test or recorded verification run shows the No Docker engine scenario. Design I3 accepts Test: none and relies on task 4.3 by hand; that run is not among the verification runs. | 4 |
| A world of each family logs in to its game | MET | crates/mu-server/tests/live_games.rs:152 — "vec![WorldRecipe::new(secrets).setup(world)],"; crates/mu-server/tests/live_games.rs:170 — "event.kind == EventKind::Line && visible(&event.text).contains(game.room)"; crates/mu-server/tests/live_games.rs:162 — ".wait("the login", Seq(0), \|event\| event.kind == EventKind::Login)" |  | 4 |
| Text reaches the game in the character set of its type | MET | crates/mu-core/src/world/types/tinymux.toml:1 — "charset = "iso-8859-1""; crates/mu-server/tests/live_games.rs:176 — "event.kind == EventKind::Line && visible(&event.text).contains(game.echoed)"; crates/mu-server/tests/live_games.rs:76 — "echoed: "café ? ?? ?"," |  | 4 |
| A live session has no protocol error | MET | crates/mu-core/src/session.rs:1276 — "let text = format!("{name} {}", String::from_utf8_lossy(&body));"; crates/mu-server/tests/live_games.rs:190 — ".filter(\|event\| event.kind == EventKind::Message && event.text.starts_with("telnet "))" |  | 4 |
| The quit command ends the session | MET | crates/mu-core/src/session.rs:526 — "session.down(Cause::Closed, "the game closed the connection", 0);"; crates/mu-server/tests/live_games.rs:182 — "event.kind == EventKind::Disconnected && event.text.starts_with(CLOSED)" |  | 4 |
| CI runs the live tests for the changes that can break them | MET | .github/workflows/games.yml:43 — "- run: mise run test:games"; crates/mu-cli/tests/repo_config.rs:1453 — "assert_eq!(trigger_gaps(&workflow), none);"; crates/mu-cli/tests/repo_config.rs:1502 — "assert_eq!(linux_gaps(&repo_file(GAMES_WORKFLOW)), none);"; crates/mu-cli/tests/repo_config.rs:1532 — "assert_eq!(required_jobs(&ruleset, &repo_file(GAMES_WORKFLOW)), none);" |  | 4 |
| The Build and test page tells how to run the live tests | PARTIAL | docs/src/content/docs/contributing/build.md:58 — "The workflow `.github/workflows/games.yml` runs the same task on Linux."; docs/src/content/docs/contributing/build.md:60 — "If a test fixture holds a package manifest, add its path to `ignorePaths` in `renovate.json`." | The page holds each named item (mise run test:games, a Docker engine, games.yml, tests/ directories and ignorePaths), but no test reads it; mise run docs:check only builds the site. The repository tests page content elsewhere, e.g. design_rules_cover_spikes in crates/mu-cli/tests/repo_config.rs reads spikes.md. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | crates/mu-cli/tests/repo_config.rs: ci_steps_are_tasks | covered | pass | 4 |
| No tool release in the workflow | crates/mu-cli/tests/repo_config.rs: ci_states_no_tool_release | covered | pass | 4 |
| Each family has its Dockerfile | crates/mu-cli/tests/repo_config.rs: game_images_are_present | covered | pass | 4 |
| Each pin is one that Renovate reads | crates/mu-cli/tests/repo_config.rs: game_images_pin_their_releases | covered | pass | 4 |
| No ignore pattern matches a game image | crates/mu-cli/tests/repo_config.rs: renovate_reads_game_images | covered | pass | 4 |
| The choice is stated next to the key | crates/mu-cli/tests/repo_config.rs: renovate_reads_game_images | covered | pass | 4 |
| Each live test is ignored | crates/mu-cli/tests/repo_config.rs: live_tests_are_ignored | covered | pass | 4 |
| The check task needs no Docker | crates/mu-cli/tests/repo_config.rs: live_tests_are_ignored | covered | pass | 4 |
| The task runs the ignored live tests | crates/mu-cli/tests/repo_config.rs: games_task_runs_the_live_tests | covered | pass | 4 |
| The live profile has the longer bound | crates/mu-cli/tests/repo_config.rs: games_profile_has_the_longer_bound | covered | pass | 4 |
| No Docker engine | none | missing | not-run | 4 |
| TinyMUX login | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 4 |
| AresMUSH login | crates/mu-server/tests/live_games.rs: aresmush | covered | pass | 4 |
| Evennia login | crates/mu-server/tests/live_games.rs: evennia | covered | pass | 4 |
| A refused login fails the test | crates/mu-server/tests/live_games.rs: play (the start room after look) | covered | not-run | 4 |
| UTF-8 on AresMUSH and Evennia | crates/mu-server/tests/live_games.rs: aresmush, evennia | covered | pass | 4 |
| ISO-8859-1 on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 4 |
| No telnet message in a session | crates/mu-server/tests/live_games.rs: play (telnet messages assertion) | covered | not-run | 4 |
| The game closes after the quit | crates/mu-server/tests/live_games.rs: play (the close after the quit) | covered | not-run | 4 |
| The triggers of the games workflow | crates/mu-cli/tests/repo_config.rs: games_workflow_triggers | covered | pass | 4 |
| The games workflow runs one task on Linux | crates/mu-cli/tests/repo_config.rs: games_workflow_runs_on_linux | covered | pass | 4 |
| The games workflow blocks no merge | crates/mu-cli/tests/repo_config.rs: games_workflow_is_not_required | covered | pass | 4 |
| The page names the task and its needs | none | missing | not-run | 4 |
| The page states what Renovate reads | none | missing | not-run | 4 |

### Not run

- No Docker engine: No test runs the no-Docker path (I3 says Test: none), and no verification run records task 4.3 with Docker stopped. The code panics with the family and the step at each failure point.
- A refused login fails the test: The wait for a Line event holding the start room, bounded by 60 seconds, panics when no such line comes; the wrong-password mutation of task 3.4 has no recorded run.
- No telnet message in a session: no verification run names this row
- The game closes after the quit: no verification run names this row
- The page names the task and its needs: build.md holds the text, but no test reads the page; mise run docs:check only builds the site.
- The page states what Renovate reads: build.md holds the text, but no test reads the page; mise run docs:check only builds the site.

## Verification runs

- exit 0: `openspec validate live-game-tests --strict`
- exit 0: `mise run deny`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(/game_images/)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_game_images)'`
- exit 0: `mise run lint`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=live_tests_are_ignored)'`
- exit 0: `mise run test:games`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `mise run lint:actions`
- exit 0: `mise run test`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_are_present)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_pin_their_releases)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_profile_has_the_longer_bound)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_task_runs_the_live_tests)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_is_not_required)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_runs_on_linux)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_triggers)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=live_tests_are_ignored)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_game_images)'`

## Dropped

None.

## Lens notes

- verify: CI runs the tasks: workflow_files() reads every .yml or .yaml file in .github/workflows/ (now ci.yml and games.yml) and asserts that there are at least two. ci_steps_are_tasks and ci_states_no_tool_release loop over each file. Each checks its rule on failing inputs (a joined command, a semicolon, a non-mise command, an undefined task, mise exec, a two-line step, and the full, short and embedded release forms). The verification run of repo_config passed.
- verify: games.yml matches D7: one ubuntu-latest job; checkout, mise-action and rust-cache at the same SHAs as ci.yml; one run step, mise run test:games; the paths of the D7 list; cron 0 6 * * 1; and workflow_dispatch. mise.toml defines the task test:games. I4 is enforced in repo_config.rs by ci_steps_are_tasks.
- verify: unlisted-edge: renovate_gaps matches ignorePaths with wildmatch, which has no brace expansion. A pattern such as **/{test,tests}/** would match the game Dockerfiles in Renovate (minimatch) and pass the test. The current list has no brace pattern, so no requirement gives a wrong result today.
- verify: Task 4.3 asks to record the no-Docker runs in the pull request. No record is readable from the inputs of this review, so the No Docker engine scenario rests on the code alone.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Build and test page gets a part on the live tests: what they need and how to run them."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.86 | The What Changes item for the Build and test page has no requirement in the delta specs. Only D9 and task 5.1 carry it, so no scenario states what the page must hold. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/live-games/spec.md","Requirement: The repository holds an image of each Phase 1 game"],"The release of each game SHALL be an argument with a comment that Renovate reads."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.64 | Renovate skips the new Dockerfiles: config:best-practices extends config:recommended, whose :ignoreModulesAndTests preset sets ignorePaths with **/tests/**, and crates/mu-server/tests/games/ matches it. |
| R-3 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The world comes from the built-in type of its family"],"Each test resolves its world with `resolve` from two sources: `built_in_layers()` and a small `LayerSource` of the test."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | D2 passes built_in_layers() to resolve as a source. resolve already adds the built-in types itself and refuses a source layer that has the name of a built-in type, so the world never resolves. |
| R-4 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"Renovate reads both copies and moves them in one pull request, because the dependency names are the same."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? blocker 0.62 | pap-3: renovate.json extends config:best-practices. That preset includes config:recommended, whose :ignoreModulesAndTests puts **/tests/** in ignorePaths. Renovate therefore skips crates/mu-server/tests/games/*/Dockerfile. D3, the risk mitigation and the requirement all assume that Renovate reads these pins.; pfi-1: The copied game Dockerfiles repeat the spike pins, and D3 relies on Renovate's same-name behaviour. The repository's own precedent for paired pins is a packageRule groupName plus a comparing test. |
| R-5 | 1 | 4 | should-fix | in-change | false-test | ["path","crates/mu-core/src/session.rs",1068] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The session records the login event when the client writes the login line, not when the game accepts it. A game can also answer look before a login (the unconnected look of Evennia shows the connection screen). Checks 1 and 2 of D6 then hold for a refused login, and the wrong-password mutation of task 3.4 does not fail where it says. |
| R-6 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each family has its Dockerfile"],"the list is exactly `aresmush`, `evennia` and `tinymux`, and each one holds a `Dockerfile`"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | scope? beyond-scope 0.65 | game_images_are_present has no failing input for its exact list. Nothing shows that it fails for a fourth directory, such as a copied pennmush, or for a family directory with no Dockerfile. |
| R-7 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Evennia login"],"a login event comes within 60 seconds, and the game answers `look` with at least one line"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The login checks pass with a refused login. The Login event is the client's own login line, and Evennia's login screen answers look. Task 3.4's wrong-password mutation will not fail at the look check. |
| R-8 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The live profile has the longer bound"],"a test of that profile ends after 30 minutes, and the default profile keeps its bound of 60 seconds"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? blocker 0.65 | games_profile_has_the_longer_bound has no failing input. A profile with slow-timeout = "30m" or with no terminate-after never ends a test in nextest, and a check on period alone passes it. |
| R-9 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The task runs the ignored live tests"],"its one command runs the tests of the live test file of `mu-server` with the ignored tests only and the live profile"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_task_runs_the_live_tests has no failing input. A command without --test live_games, with --run-ignored all, or without --profile games would still pass a check that looks for one flag. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The triggers of the games workflow"],"it runs on a pull request that changes one of these paths: the game images, the telnet code of `mu-core`, the built-in world types and the recipe of the server"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_triggers has no failing input. A missing path, a path that matches no file, paths-ignore for paths, no schedule or no workflow_dispatch could each pass unseen. |
| R-11 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The games workflow runs one task on Linux"],"each job runs on Linux, and its one `run` step is `mise run test:games`"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_runs_on_linux has no failing input. Nothing shows that it rejects runs-on: macos-latest, runs-on from a matrix, a second run step, or a job with no run step. |
| R-12 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The games workflow blocks no merge"],"no required check is the name of a job of `.github/workflows/games.yml`"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | games_workflow_is_not_required has no failing input. GitHub reports a job's name, not its id, so a games job with name: ci-ok matches the one required context and must make the check fail. |
| R-13 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each live test is ignored"],"each one has an `ignore` attribute whose reason names Docker"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | live_tests_are_ignored passes with nothing to check when it finds no test function, for example when it looks for #[test] and the live tests use #[tokio::test] like every async test of mu-server. |
| R-14 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each pin is one that Renovate reads"],"the argument that holds the release of the game follows a `# renovate:` comment that names its datasource and its package"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | game_images_pin_their_releases tests only a missing comment. The customManagers:dockerfileVersions regex also needs depName= and an ARG named *_VERSION right after the comment, and no planned input breaks those. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"The Dockerfiles change only in their comments and in the default password of Evennia"] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | scope? deviates-design 0.70 | D3 puts the default password of Evennia in the Dockerfile, but start.sh of the spike holds it. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["proposal.md","Where this differs from the convention of the field"],"These tests use `#[ignore]` with a reason instead, so that `mise run lint` still compiles them with the rest of the workspace."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | The proposal rejects a cargo feature so that lint still compiles the tests. The lint task uses --all-features, so a feature would compile them too, and D5 says so itself. |
| R-17 | 1 | 4 | suggestion | in-change |  | ["artifact",["specs/live-games/spec.md","Requirement: CI runs the live tests for the changes that can break them"],"It SHALL run for a pull request that changes a file that the live tests depend on."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.75 | The live tests depend on files that the path filter of D7 leaves out, and Not covered does not list them. A Renovate update of testcontainers (Cargo.toml, Cargo.lock) or a change to the session, which records the login and the disconnect, runs no live test until the weekly run. |
| R-18 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"Task 1.2 reads the documentation for this."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  |  | D3 says task 1.2 reads the documentation on a port on 127.0.0.1. Task 1.1 reads it, and task 1.2 adds the dependency. |
| R-19 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D4: A test waits for its game with a log line"],"Task 1.3 finds that line for each family in the logs of its container."] | resolved | resolved in round 4 from fixed 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | 1 |  | severity? should-fix 0.80 | D4 names a task 1.3 to find the log line, but tasks.md has no task 1.3. Task 2.2 does that work. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"Its waits for events follow `wait_event` in `crates/mu-core/tests/support/mod.rs`, with the real clock."] | refuted | The mu-core test support imports mu_fake_server, so a #[path] include in mu-server needs a new dev edge to mu-fake-server for one helper. The live test keeps its own short wait on the real clock. |  |  |  | Reuse says the live test waits 'follow wait_event' with the real clock, which writes a second copy of that helper. The repository already includes the mu-core support module with #[path] in another crate. |
| R-21 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"citation design.md `**/tests/**` ## Reuse names a glob; name each path"] | resolved | resolved in round 3 from fixed 63e6cfce25efbbd0c0227c155a14bccaf9c7008d | 2 |  |  | spec_check.py: citation design.md `**/tests/**` ## Reuse names a glob; name each path |
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Integration"],"- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running."] | fixed | fcdac016fe913d79180dfde4091b2d2c03152667 | 4 |  | severity? should-fix 0.66 | Task 6.1 is not done. Nobody has run the integration on macOS with Docker, and gh pr checks has not shown that the games workflow passes on Linux or that the macOS job of ci.yml passes with no Docker. |
| R-23 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Integration"],"- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running. Push the branch, and make sure that the games workflow runs on the pull request"] | duplicate | R-22 |  | operator override | severity? should-fix 0.60 | Task 6.1 is not done. It is the integration task that pushes the branch and shows the games workflow passing on Linux and the macOS job of ci.yml passing with no Docker; it is more than this review or the archive. |
| R-24 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A refused login fails the test"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'A refused login fails the test' has no verification run |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"No telnet message in a session"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'No telnet message in a session' has no verification run |
| R-26 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The game closes after the quit"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'The game closes after the quit' has no verification run |
| R-27 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A live test fails when Docker is missing"] | accepted | ticket: none; reason: Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  | operator override |  | the requirement 'A live test fails when Docker is missing' is PARTIAL: The code panics with the family and the step when the build or the start fails (build_image returns the Docker client error as a Result), but no test or recorded verification run shows the No Docker engine scenario. Design I3 accepts Test: none and relies on task 4.3 by hand; that run is not among the verification runs. |
| R-28 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The Build and test page tells how to run the live tests"] | accepted | ticket: none; reason: Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  | operator override |  | the requirement 'The Build and test page tells how to run the live tests' is PARTIAL: The page holds each named item (mise run test:games, a Docker engine, games.yml, tests/ directories and ignorePaths), but no test reads it; mise run docs:check only builds the site. The repository tests page content elsewhere, e.g. design_rules_cover_spikes in crates/mu-cli/tests/repo_config.rs reads spikes.md. |

## Reviewed files

| path | content |
|---|---|
| .config/nextest.toml | c47358f652863a2db2ee6546f09065a106fd4565 |
| .github/workflows/games.yml | 0934b3c66d0b5977b5f1122f5972cb03c4b7b5ea |
| Cargo.lock | bd7c7a10017260b7bfff08f37e1efd1886496f20 |
| Cargo.toml | 6e5cdaeaf5477fbdec79d2a7d43b2897583748b5 |
| crates/mu-cli/Cargo.toml | ae092812d531bfbb38bbf5b2a35cc1662d3be63d |
| crates/mu-cli/tests/repo_config.rs | 03edb6bb2c8166bf4d9160ce65549273cb50978f |
| crates/mu-cli/tests/workspace_boundary.rs | 0eae415b4f5a98a4ee3806b09c468e70fe8b1b2b |
| crates/mu-server/Cargo.toml | 10b9f81fe9ffd93fac97dc47ebd1ac4000cbb63f |
| crates/mu-server/tests/games/aresmush/Dockerfile | 85cc98b1d43a415296a5a39a8ffa836ae1b7b662 |
| crates/mu-server/tests/games/aresmush/redis.conf | 5d6ca63ec167ce9f6c647c3fbb5331ffe14af590 |
| crates/mu-server/tests/games/aresmush/start.sh | 96386f823f5fb58c67a7c6702d681c1e8e9fc06f |
| crates/mu-server/tests/games/evennia/Dockerfile | c199ead3bd8ad00385e0281dab87ace690116b40 |
| crates/mu-server/tests/games/evennia/start.sh | 2636c7d8e67963137fada2f18697d5dc11b25b35 |
| crates/mu-server/tests/games/tinymux/Dockerfile | a44a13a2673ff90342528ee50b4a55ab3523d4a7 |
| crates/mu-server/tests/games/tinymux/start.sh | d2b093321857b4a18b115725f3b2575995c9b6cf |
| crates/mu-server/tests/live_games.rs | 694f34ee48c3c3b3e1bf6d3c506409964f53fbb5 |
| deny.toml | 87f77d02d16f02b3423593cfd9d023e419847c03 |
| docs/src/content/docs/contributing/build.md | c878280392545b7da240d5c4db93734553105e5a |
| mise.toml | 410ff13dd20e746c8fac9b63df75e9f7ab49d7fe |
| openspec/changes/live-game-tests/.openspec.yaml | 2c274af319950063867f63d8f4d2dd097379c424 |
| openspec/changes/live-game-tests/clarify.md | 0fdbd82939f9553ea999ac5205d0808e755f33e6 |
| openspec/changes/live-game-tests/design.md | f26f5f8d4c366fcb655c9fc047a1d10192100cb8 |
| openspec/changes/live-game-tests/proposal.md | 704dc6db3a589d9f7e73fd45c385fdf694a733c6 |
| openspec/changes/live-game-tests/specs/developer-workflow/spec.md | d79c351d1b3902cc717da50098837e2708646ef4 |
| openspec/changes/live-game-tests/specs/live-games/spec.md | 64312a4b2edee5cb8cfe81ff1e3d39e64795c57b |
| openspec/changes/live-game-tests/tasks.md | sha256:d0e1a8ffbd5e1c8ada36cbe91a9909a8673b07f9f67e2505e45df7473db62756 |
| openspec/review.json | absent |
| renovate.json | 7b7c29df85bc272be3383f7d040aaf39d2b9eab5 |

## Plan review (2026-12-08)

Verdict approve at head 63e6cfce25efbbd0c0227c155a14bccaf9c7008d.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
