---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-08T22:55:48+00:00
head: 8a23e35dbf1ddb732448c5d2432ff0b635f9bee2
round: 5
next_id: 38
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
| R-33 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "DOCKER_HOST=unix:///nonexistent/docker.sock mise run test:games" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-34 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_are_present)'" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-35 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=live_tests_are_ignored)'" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-36 | verify | blocker | in-change | the requirement 'The repository holds an image of each Phase 1 game' is PARTIAL: Each pin is one that Renovate reads is met and tested. For Each family has its Dockerfile, the directories at head are exactly aresmush, evennia and tinymux, each with a Dockerfile, but no test asserts the exact list: game_families lists what is there, and the project rule forbids a fixture-existence test. | review > requirement — "The repository holds an image of each Phase 1 game" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | blocker | in-change | the requirement 'The live tests are off by default' is PARTIAL: The check task needs no Docker holds: the macOS job runs mise run check with no Docker and gh pr checks 371 passed. Each live test is ignored holds on a read of lines 123, 129 and 135, but no test asserts that each ignore reason names Docker; the project rule forbids that test. | review > requirement — "The live tests are off by default" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | D3 fixes the image tag as mu-live/<family>:test, but the test builds the image as mu-live.invalid/<family>:test, and design.md records no deviation. | design.md > D3: testcontainers builds each image from the Dockerfile in the repository — "The tag is `mu-live/<family>:test`." | Write the mu-live.invalid/<family>:test tag and its reason (a pull of the name after a failed start cannot resolve) into D3, or build the image with the tag that D3 names. |  |  | drift |
| R-30 | verify | should-fix | in-change | D3 lets testcontainers enter with default-features = false and the one feature aws-lc-rs, but Cargo.toml also turns on the feature watchdog, and design.md records no deviation. | design.md > D3: testcontainers builds each image from the Dockerfile in the repository — "The crate enters with `default-features = false` and the feature `aws-lc-rs`, the crypto provider that the workspace alr" | Name the feature watchdog and its reason in D3, or remove it from the testcontainers entry in Cargo.toml. |  |  | drift |
| R-31 | verify | should-fix | in-change | covered row 'The check task needs no Docker' has no verification run | review > not-run — "The check task needs no Docker" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | covered row 'No Docker engine' has no verification run | review > not-run — "No Docker engine" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-28 | verify | blocker | the requirement 'The Build and test page tells how to run the live tests' is PARTIAL: The page at head holds each item of both scenarios, but no test reads it: mise run docs:check only builds the site, and the project rule forbids a test of documentation prose. | review > requirement — "The Build and test page tells how to run the live tests" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-27 | blocker | accepted | Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  |
| R-28 | blocker | accepted | Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  |
| R-31 | should-fix | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-32 | should-fix | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-33 | blocker | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-34 | blocker | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-35 | blocker | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-36 | blocker | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |
| R-37 | blocker | accepted | Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 8bd8c9d75bf1eec86fd42729bedd26b14e9ed3ee | c805367256c64d27c3cdaf1182d17ed71072e1c59e76cd3648a4f80ecb013ee6 | a2dabd46fbbe | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 0ae6d6e0d77826ead5f41832d6a59c242130fbcd | e9c49f666785b9e273782b48c1bffa74308db9b245d84e821469c9bfd4e288d7 | 51f24708fa1b | changes-requested | 1 | 0 | 0 | 0 |  |
| 3 | plan | check | 63e6cfce25efbbd0c0227c155a14bccaf9c7008d | 85a722db01b47d46be5ea467a7aa1296e068cf289c35dfdb121b515c7f17512d | 51f24708fa1b | approve | 0 | 0 | 0 | 1 |  |
| 4 | implementation | pass | 8ae17c6dd080ed96cdcdc7c1c0f6bf1428719fa4 | f3271b1ae733aa5c6f2b98c56bbe2195164b51b22ea6e71f12feb7dabf3c1e42 | 51f24708fa1b | changes-requested | 7 | 0 | 0 | 19 |  |
| 5 | implementation | pass | 8a23e35dbf1ddb732448c5d2432ff0b635f9bee2 | ac8362f07a467493fdd9d596f2a194c7de7b5820365044712314344b604be6ff | 6ba2895432a3 | changes-requested | 9 | 1 | 0 | 1 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| CI runs the tasks | MET | crates/mu-cli/tests/repo_config.rs:56 — "let task = run.strip_prefix("mise run ");"; crates/mu-cli/tests/repo_config.rs:57 — "if !task.is_some_and(\|task\| tasks.contains(task)) {"; crates/mu-cli/tests/repo_config.rs:95 — "let before = start > 0 && (digit_at(start - 1) \|\| bytes[start - 1] == b'.');"; crates/mu-cli/tests/repo_config.rs:107 — "let short = (parts.len() == 3).then(\|\| parts[..2].join("."));"; crates/mu-cli/tests/repo_config.rs:546 — "for (name, workflow) in workflow_files() {"; crates/mu-cli/tests/repo_config.rs:547 — "assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:576 — "assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");"; crates/mu-cli/tests/repo_config.rs:594 — "assert_eq!(releases_in_workflow("uses: x@abc # v12.12.0", &found), none);"; .github/workflows/games.yml:47 — "- run: mise run test:games" |  | 5 |
| The repository holds an image of each Phase 1 game | PARTIAL | crates/mu-server/tests/games/tinymux/Dockerfile:5 — "ARG TINYMUX_VERSION=Build-2.14.0.11"; crates/mu-server/tests/games/evennia/Dockerfile:4 — "# renovate: datasource=pypi depName=evennia"; crates/mu-cli/tests/repo_config.rs:1142 — "assert_eq!(pin_gaps(&dockerfile), none, "{family}");" | Each pin is one that Renovate reads is met and tested. For Each family has its Dockerfile, the directories at head are exactly aresmush, evennia and tinymux, each with a Dockerfile, but no test asserts the exact list: game_families lists what is there, and the project rule forbids a fixture-existence test. | 5 |
| Renovate reads the game images | MET | renovate.json:8 — "ignorePaths replaces the list of the preset :ignoreModulesAndTests, with **/tests/** left out"; crates/mu-cli/tests/repo_config.rs:1192 — "if path.contains(pattern) \|\| glob.matches(&path) {"; crates/mu-cli/tests/repo_config.rs:1215 — "assert_eq!(renovate_gaps(&repo_file("renovate.json"), &families), none);" |  | 5 |
| The live tests are off by default | PARTIAL | crates/mu-server/tests/live_games.rs:123 — "#[ignore = "needs Docker: run mise run test:games"]"; .github/workflows/ci.yml:24 — "os: [ubuntu-latest, macos-latest]" | The check task needs no Docker holds: the macOS job runs mise run check with no Docker and gh pr checks 371 passed. Each live test is ignored holds on a read of lines 123, 129 and 135, but no test asserts that each ignore reason names Docker; the project rule forbids that test. | 5 |
| One task runs the live tests | MET | mise.toml:50 — "run = "cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games""; .config/nextest.toml:11 — "slow-timeout = { period = "300s", terminate-after = 6 }"; crates/mu-cli/tests/repo_config.rs:1285 — "assert!(runs_the_live_tests(&repo_file("mise.toml")));"; crates/mu-cli/tests/repo_config.rs:1318 — "assert_eq!(test_bound_secs(&nextest, "games"), Some(30 * 60));" |  | 5 |
| A live test fails when Docker is missing | MET | crates/mu-server/tests/live_games.rs:305 — ".unwrap_or_else(\|error\| panic!("{family}: the image does not build: {error}"));"; crates/mu-server/tests/live_games.rs:320 — ".unwrap_or_else(\|error\| panic!("{family}: the container does not start: {error}"));"; crates/mu-server/tests/live_games.rs:125 — "play(&TINYMUX).await;" |  | 5 |
| A world of each family logs in to its game | MET | crates/mu-server/tests/live_games.rs:156 — "let mut worlds = resolve(&[&Layers(layers(game, port))])"; crates/mu-server/tests/live_games.rs:168 — "vec![WorldRecipe::new(secrets).setup(world)],"; crates/mu-server/tests/live_games.rs:189 — ".wait("the answer to the login", login.seq, shows(game.logged_in))"; crates/mu-server/tests/live_games.rs:197 — ".wait("the start room after look", look, shows(game.room))" |  | 5 |
| Text reaches the game in the character set of its type | MET | crates/mu-server/tests/live_games.rs:86 — "echoed: "café ? ?? ?","; crates/mu-server/tests/live_games.rs:202 — "event.kind == EventKind::Line && visible(&event.text).contains(game.echoed)" |  | 5 |
| A live session has no protocol error | MET | crates/mu-core/src/framer.rs:416 — "name: "telnet".to_owned(),"; crates/mu-server/tests/live_games.rs:216 — ".filter(\|event\| event.kind == EventKind::Message && event.text.starts_with("telnet "))"; crates/mu-server/tests/live_games.rs:219 — "telnet.is_empty()," |  | 5 |
| The quit command ends the session | MET | crates/mu-core/src/session.rs:526 — "session.down(Cause::Closed, "the game closed the connection", 0);"; crates/mu-server/tests/live_games.rs:208 — "event.kind == EventKind::Disconnected && event.text.starts_with(CLOSED)" |  | 5 |
| CI runs the live tests for the changes that can break them | MET | .github/workflows/games.yml:47 — "- run: mise run test:games"; .github/workflows/games.yml:28 — "- cron: "0 6 * * 1""; crates/mu-cli/tests/repo_config.rs:1446 — "assert_eq!(trigger_gaps(&workflow), none);"; crates/mu-cli/tests/repo_config.rs:1495 — "assert_eq!(linux_gaps(&repo_file(GAMES_WORKFLOW)), none);"; crates/mu-cli/tests/repo_config.rs:1540 — "assert_eq!(required_jobs(&ruleset, &repo_file(GAMES_WORKFLOW)), none);" |  | 5 |
| The Build and test page tells how to run the live tests | PARTIAL | docs/src/content/docs/contributing/build.md:53 — "mise run test:games"; docs/src/content/docs/contributing/build.md:60 — "If a test fixture holds a package manifest, add its path to `ignorePaths` in `renovate.json`." | The page at head holds each item of both scenarios, but no test reads it: mise run docs:check only builds the site, and the project rule forbids a test of documentation prose. | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Workflow steps | crates/mu-cli/tests/repo_config.rs: ci_steps_are_tasks | covered | pass | 5 |
| No tool release in the workflow | crates/mu-cli/tests/repo_config.rs: ci_states_no_tool_release | covered | pass | 5 |
| Each family has its Dockerfile | crates/mu-cli/tests/repo_config.rs: game_images_pin_their_releases | partial | pass | 5 |
| Each pin is one that Renovate reads | crates/mu-cli/tests/repo_config.rs: game_images_pin_their_releases | covered | pass | 5 |
| No ignore pattern matches a game image | crates/mu-cli/tests/repo_config.rs: renovate_reads_game_images | covered | pass | 5 |
| The choice is stated next to the key | crates/mu-cli/tests/repo_config.rs: renovate_reads_game_images | covered | pass | 5 |
| Each live test is ignored | .github/workflows/ci.yml: rust (macos-latest) mise run check, recorded by gh pr checks 371 | partial | not-run | 5 |
| The check task needs no Docker | .github/workflows/ci.yml: rust (macos-latest) mise run check, recorded by gh pr checks 371 | covered | not-run | 5 |
| The task runs the ignored live tests | crates/mu-cli/tests/repo_config.rs: games_task_runs_the_live_tests | covered | pass | 5 |
| The live profile has the longer bound | crates/mu-cli/tests/repo_config.rs: games_profile_has_the_longer_bound | covered | pass | 5 |
| No Docker engine | crates/mu-server/tests/live_games.rs: tinymux, aresmush, evennia, run with DOCKER_HOST=unix:///nonexistent/docker.sock (exit 100) | covered | not-run | 5 |
| TinyMUX login | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 5 |
| AresMUSH login | crates/mu-server/tests/live_games.rs: aresmush | covered | pass | 5 |
| Evennia login | crates/mu-server/tests/live_games.rs: evennia | covered | pass | 5 |
| A refused login fails the test | crates/mu-server/tests/live_games.rs: evennia (wait for the start room after the login) | covered | pass | 5 |
| UTF-8 on AresMUSH and Evennia | crates/mu-server/tests/live_games.rs: aresmush, evennia | covered | pass | 5 |
| ISO-8859-1 on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 5 |
| No telnet message in a session | crates/mu-server/tests/live_games.rs: tinymux, aresmush, evennia (play) | covered | pass | 5 |
| The game closes after the quit | crates/mu-server/tests/live_games.rs: tinymux, aresmush, evennia (play) | covered | pass | 5 |
| The triggers of the games workflow | crates/mu-cli/tests/repo_config.rs: games_workflow_triggers | covered | pass | 5 |
| The games workflow runs one task on Linux | crates/mu-cli/tests/repo_config.rs: games_workflow_runs_on_linux | covered | pass | 5 |
| The games workflow blocks no merge | crates/mu-cli/tests/repo_config.rs: games_workflow_is_not_required | covered | pass | 5 |
| The page names the task and its needs | none: mise run docs:check builds the site only | missing | not-run | 5 |
| The page states what Renovate reads | none: mise run docs:check builds the site only | missing | not-run | 5 |

### Not run

- Each live test is ignored: A macOS run with no Docker passes, so no live test runs there, but no test asserts that each ignore reason names Docker. The project rule forbids a test of the tests; the run of live_tests_are_ignored names a test that no longer exists.
- The check task needs no Docker: no verification run names rust mise run check
- No Docker engine: no verification run names run with DOCKER_HOST=unix:///nonexistent/docker.sock
- The page names the task and its needs: No test reads the page. The project rule forbids a test of documentation prose; review read that build.md names mise run test:games, a Docker engine and .github/workflows/games.yml.
- The page states what Renovate reads: No test reads the page. The project rule forbids a test of documentation prose; review read that build.md states that Renovate reads tests/ directories and that a fixture manifest gets an ignorePaths entry.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(/game_images/)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_game_images)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `gh pr checks 371`
- exit 0: `mise run deny`
- exit 0: `mise run docs:check`
- exit 0: `mise run lint:actions`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `mise run lint`
- exit 0: `mise run test:games`
- exit 0: `mise run test`
- exit 0: `openspec validate live-game-tests --strict`
- exit 100: `DOCKER_HOST=unix:///nonexistent/docker.sock mise run test:games`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_steps_are_tasks)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_states_no_tool_release)'`
- exit 1: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_are_present)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_pin_their_releases)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=renovate_reads_game_images)'`
- exit 1: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=live_tests_are_ignored)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_task_runs_the_live_tests)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_profile_has_the_longer_bound)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_triggers)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_runs_on_linux)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_is_not_required)'`

## Dropped

None.

## Lens notes

- verify: All 14 tasks of apply.json are done. Task 6.1, the subject of R-22, is now ticked, and the run of gh pr checks 371 passed, so R-22 is not raised again.
- verify: Failed runs 19 and 22 name game_images_are_present and live_tests_are_ignored. Neither test exists at head: D8 removed them under the rule of no tests for tests, so nextest matched nothing. They do not bear on this batch.
- verify: Failed run 16 (DOCKER_HOST at a missing socket) is the expected failure of task 4.3 and of scenario No Docker engine, which another batch grades.
- verify: Invariant I4 holds: ci_steps_are_tasks exists in crates/mu-cli/tests/repo_config.rs and applies steps_that_are_not_tasks to every workflow file.
- verify: workflow_files asserts that ci.yml and games.yml are both read, so the per-file loops of ci_steps_are_tasks and ci_states_no_tool_release cannot pass vacuously on an empty directory.
- verify: The failed runs of game_images_are_present and live_tests_are_ignored name tests that are not in crates/mu-cli/tests/repo_config.rs at head. Task 2.1 and D8 drop such tests by the project rule that no test checks the tests, so the failures come from the stale run list, not from the change.
- verify: The failed run DOCKER_HOST=unix:///nonexistent/docker.sock mise run test:games (exit 100, a test failure in nextest) is the expected outcome of the scenario No Docker engine. Its output is not in the record; the message text comes from live_games.rs line 305 and line 320, which name the family and the step.
- verify: The three grades below MET rest on scenarios that the project context of openspec/config.yaml puts out of reach of a test: fixture existence, ignore attributes and documentation prose. The code at head meets each of them on a read; the operator decides whether the rule or the spec governs.
- verify: renovate_reads_game_images asserts only that a list with **/tests/** gives some gap, where the scenario says it matches each game Dockerfile. renovate_gaps loops over each family, so the loss is small.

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
| R-22 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Integration"],"- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running."] | resolved | resolved in round 5 from fixed fcdac016fe913d79180dfde4091b2d2c03152667 | 4 |  | severity? should-fix 0.66 | Task 6.1 is not done. Nobody has run the integration on macOS with Docker, and gh pr checks has not shown that the games workflow passes on Linux or that the macOS job of ci.yml passes with no Docker. |
| R-23 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Integration"],"- [ ] 6.1 Run `mise run check` and `mise run test:games` on macOS with Docker running. Push the branch, and make sure that the games workflow runs on the pull request"] | duplicate | R-22 |  | operator override | severity? should-fix 0.60 | Task 6.1 is not done. It is the integration task that pushes the branch and shows the games workflow passing on Linux and the macOS job of ci.yml passing with no Docker; it is more than this review or the archive. |
| R-24 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A refused login fails the test"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'A refused login fails the test' has no verification run |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"No telnet message in a session"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'No telnet message in a session' has no verification run |
| R-26 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The game closes after the quit"] | refuted | The rows cite play, the function that the tests tinymux, aresmush and evennia each call. Each of those tests ran alone at head and passed. |  |  |  | covered row 'The game closes after the quit' has no verification run |
| R-27 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A live test fails when Docker is missing"] | accepted | ticket: none; reason: Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  | operator override |  | the requirement 'A live test fails when Docker is missing' is PARTIAL: The code panics with the family and the step when the build or the start fails (build_image returns the Docker client error as a Result), but no test or recorded verification run shows the No Docker engine scenario. Design I3 accepts Test: none and relies on task 4.3 by hand; that run is not among the verification runs. |
| R-28 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The Build and test page tells how to run the live tests"] | accepted | ticket: none; reason: Owner rule: no tests for tests and no tests of docs. Review and the run by hand of task 4.3 cover these requirements. |  | operator override |  | the requirement 'The Build and test page tells how to run the live tests' is PARTIAL: The page holds each named item (mise run test:games, a Docker engine, games.yml, tests/ directories and ignorePaths), but no test reads it; mise run docs:check only builds the site. The repository tests page content elsewhere, e.g. design_rules_cover_spikes in crates/mu-cli/tests/repo_config.rs reads spikes.md. |
| R-29 | 5 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"The tag is `mu-live/<family>:test`."] | fixed | 49137eeb22217106ed059a6cc4e79e8fb65c5527 | 5 |  |  | D3 fixes the image tag as mu-live/<family>:test, but the test builds the image as mu-live.invalid/<family>:test, and design.md records no deviation. |
| R-30 | 5 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D3: testcontainers builds each image from the Dockerfile in the repository"],"The crate enters with `default-features = false` and the feature `aws-lc-rs`, the crypto provider that the workspace already uses for rustls."] | fixed | 49137eeb22217106ed059a6cc4e79e8fb65c5527 | 5 |  |  | D3 lets testcontainers enter with default-features = false and the one feature aws-lc-rs, but Cargo.toml also turns on the feature watchdog, and design.md records no deviation. |
| R-31 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The check task needs no Docker"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |  |  | covered row 'The check task needs no Docker' has no verification run |
| R-32 | 5 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"No Docker engine"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  |  |  | covered row 'No Docker engine' has no verification run |
| R-33 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"DOCKER_HOST=unix:///nonexistent/docker.sock mise run test:games"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-34 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_are_present)'"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-35 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=live_tests_are_ignored)'"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-36 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The repository holds an image of each Phase 1 game"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  | operator override |  | the requirement 'The repository holds an image of each Phase 1 game' is PARTIAL: Each pin is one that Renovate reads is met and tested. For Each family has its Dockerfile, the directories at head are exactly aresmush, evennia and tinymux, each with a Dockerfile, but no test asserts the exact list: game_families lists what is there, and the project rule forbids a fixture-existence test. |
| R-37 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The live tests are off by default"] | accepted | ticket: none; reason: Owner rule: no test checks the tests, their fixtures, their ignore marks, a run with no Docker engine, or the prose of a docs page (openspec/config.yaml context). The two failed runs name tests that this rule removed, and the run with no Docker fails on purpose; review alone covers these scenarios. |  | operator override |  | the requirement 'The live tests are off by default' is PARTIAL: The check task needs no Docker holds: the macOS job runs mise run check with no Docker and gh pr checks 371 passed. Each live test is ignored holds on a read of lines 123, 129 and 135, but no test asserts that each ignore reason names Docker; the project rule forbids that test. |

## Reviewed files

| path | content |
|---|---|
| .config/nextest.toml | c47358f652863a2db2ee6546f09065a106fd4565 |
| .github/workflows/games.yml | 814e807582e770d71d550affbbf174497525ed3f |
| Cargo.lock | b8ae63ca90a880e7ec7c8ed0d120932c13c8040d |
| Cargo.toml | a15c7d2b3f1bbb58b501525fa0e19e5e8f0a3945 |
| crates/mu-cli/Cargo.toml | 7f80a64b6a8bd4fff7a756561f646bb31c4a6dae |
| crates/mu-cli/tests/repo_config.rs | a662e7a0ec6ed900b3662b145356e4bdedd07655 |
| crates/mu-cli/tests/workspace_boundary.rs | 0eae415b4f5a98a4ee3806b09c468e70fe8b1b2b |
| crates/mu-server/Cargo.toml | 10b9f81fe9ffd93fac97dc47ebd1ac4000cbb63f |
| crates/mu-server/tests/games/aresmush/Dockerfile | f3bfcac57aece54163c0103088e267224d45e463 |
| crates/mu-server/tests/games/aresmush/redis.conf | 5d6ca63ec167ce9f6c647c3fbb5331ffe14af590 |
| crates/mu-server/tests/games/aresmush/start.sh | d4d970e9218d1aad52e634a9ac1723a35716d10c |
| crates/mu-server/tests/games/evennia/Dockerfile | 7f1e233de50258fa107fab59984ff44a72625e8a |
| crates/mu-server/tests/games/evennia/start.sh | 2636c7d8e67963137fada2f18697d5dc11b25b35 |
| crates/mu-server/tests/games/tinymux/Dockerfile | b93045db4fe8ce8aee409275098086eb5dd89f70 |
| crates/mu-server/tests/games/tinymux/start.sh | d2b093321857b4a18b115725f3b2575995c9b6cf |
| crates/mu-server/tests/live_games.rs | 233700a4822570af64194b1e3cd2d0a2dbada58d |
| deny.toml | 19b2f08b8b3abc67f971418db2fc91efeb5d7c5c |
| docs/src/content/docs/contributing/build.md | 7f9e6650dc8c73200d7de2c072255a7505aacfe6 |
| mise.toml | 410ff13dd20e746c8fac9b63df75e9f7ab49d7fe |
| openspec/changes/live-game-tests/.openspec.yaml | 2c274af319950063867f63d8f4d2dd097379c424 |
| openspec/changes/live-game-tests/clarify.md | 0fdbd82939f9553ea999ac5205d0808e755f33e6 |
| openspec/changes/live-game-tests/design.md | cdbfbd8f3a134301226da3b70fed3ed66ca89f33 |
| openspec/changes/live-game-tests/proposal.md | 704dc6db3a589d9f7e73fd45c385fdf694a733c6 |
| openspec/changes/live-game-tests/specs/developer-workflow/spec.md | d79c351d1b3902cc717da50098837e2708646ef4 |
| openspec/changes/live-game-tests/specs/live-games/spec.md | e0488e051ac561e2282f689cff5257a73bc66bcc |
| openspec/changes/live-game-tests/tasks.md | sha256:58d205cb878681754816f1bdc4edc6b9c8bd0b8f0e3289bc9f64163c8271b3b7 |
| openspec/config.yaml | 5e90159d09aece0fd131f0a5c5e183e0d808bdc9 |
| openspec/review.json | absent |
| renovate.json | 3551a29918d34900544d0b44074c8892201ed4c6 |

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
