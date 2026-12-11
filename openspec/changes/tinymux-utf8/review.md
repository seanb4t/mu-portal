---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-11T17:04:48+00:00
head: 4ba196a28dde92584662f4fe82a42acd8a2d5d14
round: 3
next_id: 17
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
| R-13 | verify | blocker | in-change | Task 3.2 is not done: apply.json lists it with done false. Its step is the suite review, not this review or the archive. | tasks.md > 3. Reviews and the whole check — "- [ ] 3.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, and tick task 3.2. |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | Task 3.3 is not done: apply.json lists it with done false. No verification run records mise run test:games, so the aresmush and evennia live tests have no run at head. | tasks.md > 3. Reviews and the whole check — "- [ ] 3.3 Run `mise run check` and `mise run test:games` on the branch. Make sure that both pass." | Run mise run check and mise run test:games on the branch, and tick task 3.3 when both exit 0. |  | severity? should-fix 0.72 | unmet-requirement |
| R-15 | verify | blocker | in-change | the requirement 'The repository holds an image of each Phase 1 game' is PARTIAL: The scenarios 'Each pin is one that Renovate reads' and 'The TinyMUX image follows master' hold, and the repo_config run passed. The scenario 'Each family has its Dockerfile' has no assertion that the directory list is exactly aresmush, evennia and tinymux: game_families asserts only a non-empty list, as before this change. The project rule forbids a test that the fixtures of a test exist, so the operator may decide that the scenario is for review alone. | review > requirement — "The repository holds an image of each Phase 1 game" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-16 | verify | blocker | in-change | the requirement 'Text reaches each game in UTF-8' is PARTIAL: For TinyMUX the scenario holds: the tinymux live test asserts the echoed UTF-8 text and its verification run passed. The scenario also names aresmush and evennia, and no verification run of this round ran their live tests: task 3.3, which runs mise run test:games, is open. A passing run of mise run test:games at head makes this MET. | review > requirement — "Text reaches each game in UTF-8" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-12 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/434 |
| R-15 | blocker | accepted | A project rule forbids tests that check that test fixtures exist, and the gap predates this change. The operator accepted the grade. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 14dc41918f73f0ab3a7b4d1b59032f53a09e124a | 3fbe9dc02f802a529d9f15f8941855878977038fa6888d27c1cf6cedf9554183 | 513d6c73b090 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 425ef22636b658aa0eb5986a938d976e77730a2c | cad24dce488c8f89f9b02a4db1d42d1ac41bdb5760f6cde9261bb1e91bdfdc2e | 6831a0bc618c | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 4ba196a28dde92584662f4fe82a42acd8a2d5d14 | e05a0f6812a0936ea500bffcc7c845df847a3e5efd8b68eec140f81e9945c022 | 6831a0bc618c | changes-requested | 4 | 0 | 0 | 11 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The repository holds an image of each Phase 1 game | PARTIAL | crates/mu-server/tests/games/tinymux/Dockerfile:6 — "# The custom manager for TinyMUX in renovate.json reads this SHA and follows master."; crates/mu-server/tests/games/tinymux/Dockerfile:16 — "RUN curl -fsSL "https://github.com/brazilofmux/tinymux/archive/${TINYMUX_VERSION}.tar.gz" \\"; renovate.json:60 — ""ARG TINYMUX_VERSION=(?<currentDigest>[0-9a-f]{40})""; renovate.json:65 — ""datasourceTemplate": "git-refs""; crates/mu-cli/tests/repo_config.rs:1184 — "assert_eq!(pin_gaps(&repo_file(&path), &managed), none, "{family}");"; crates/mu-cli/tests/repo_config.rs:1295 — "assert_eq!(managers.len(), 1, "one manager reads {pattern}");"; crates/mu-cli/tests/repo_config.rs:1302 — "assert_eq!(manager["currentValueTemplate"], "master");"; crates/mu-cli/tests/repo_config.rs:1060 — "assert!(!families.is_empty(), "{GAMES_DIR} holds no family");" | The scenarios 'Each pin is one that Renovate reads' and 'The TinyMUX image follows master' hold, and the repo_config run passed. The scenario 'Each family has its Dockerfile' has no assertion that the directory list is exactly aresmush, evennia and tinymux: game_families asserts only a non-empty list, as before this change. The project rule forbids a test that the fixtures of a test exist, so the operator may decide that the scenario is for review alone. | 3 |
| Text reaches each game in UTF-8 | PARTIAL | crates/mu-server/tests/live_games.rs:43 — "const TEXT: &str = "Plain text, then UTF-8: café ✓ 日本 😀";"; crates/mu-server/tests/live_games.rs:107 — "echoed: "café ✓ 日本 😀","; crates/mu-server/tests/live_games.rs:293 — "event.kind == EventKind::Line && visible(&event.text).contains(game.echoed)"; crates/mu-core/src/world/types/tinymux.toml:1 — "charset = "utf-8"" | For TinyMUX the scenario holds: the tinymux live test asserts the echoed UTF-8 text and its verification run passed. The scenario also names aresmush and evennia, and no verification run of this round ran their live tests: task 3.3, which runs mise run test:games, is open. A passing run of mise run test:games at head makes this MET. | 3 |
| A layer names its parent with extends | MET | crates/mu-core/src/world/types/tinymux.toml:1 — "charset = "utf-8""; crates/mu-core/src/world/layer.rs:55 — "Self::BuiltIn(name) => write!(f, "built-in {name}"),"; crates/mu-cli/tests/world_config.rs:943 — "has_line_from(&text, "charset = \\"utf-8\\"", "built-in tinymux");"; crates/mu-cli/tests/world_config.rs:950 — "fails_naming(&unused.list(), &["types/rp.toml", "nosuch"]);" |  | 3 |
| Built-in types set only quirks | MET | crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/types/rhostmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/builtin.rs:88 — "let mut layer = parse_quirks(built_in.name, built_in.quirks)?;"; crates/mu-cli/tests/world_config.rs:910 — "has_line(&text, "charset = \\"utf-8\\"");"; crates/mu-core/tests/world_config.rs:326 — "current = parent(&next).unwrap_or_else(\|\| panic!("{name}: {next} is not built in"));" |  | 3 |
| The quirks of the built-in types | MET | crates/mu-core/src/world/types/tinymux.toml:1 — "charset = "utf-8""; crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-cli/tests/world_config.rs:921 — "has_line_from(&text, "charset = \\"utf-8\\"", "built-in tinymux");"; crates/mu-cli/tests/world_config.rs:929 — "has_line_from(&text, "charset = \\"iso-8859-1\\"", "games/alpha.toml");"; crates/mu-core/tests/telnet_framer.rs:361 — "("rhostmush", b" UTF-8")," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each family has its Dockerfile | crates/mu-cli/tests/repo_config.rs: game_images_pin_their_releases | partial | pass | 3 |
| Each pin is one that Renovate reads | crates/mu-cli/tests/repo_config.rs: game_images_pin_their_releases | covered | pass | 3 |
| The TinyMUX image follows master | crates/mu-cli/tests/repo_config.rs: tinymux_image_follows_master | covered | pass | 3 |
| UTF-8 on each family | crates/mu-server/tests/live_games.rs: tinymux, aresmush, evennia | covered | pass | 3 |
| A user type extends a built-in type | crates/mu-cli/tests/world_config.rs: user_type_extends_built_in_type | covered | pass | 3 |
| An unknown type | crates/mu-cli/tests/world_config.rs: unknown_type | covered | pass | 3 |
| A game with no type | crates/mu-cli/tests/world_config.rs: game_with_no_type | covered | pass | 3 |
| A loop of types | crates/mu-cli/tests/world_config.rs: loop_of_types | covered | pass | 3 |
| A type that extends itself | crates/mu-cli/tests/world_config.rs: type_that_extends_itself | covered | pass | 3 |
| A character that names a parent | crates/mu-cli/tests/world_config.rs: character_that_names_a_parent | covered | pass | 3 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_and_scripts | covered | pass | 3 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 3 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 3 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 3 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 3 |
| The character set of the TinyMUX family | crates/mu-cli/tests/world_config.rs: character_set_of_the_tinymux_family | covered | pass | 3 |
| A game overrides the character set of its type | crates/mu-cli/tests/world_config.rs: game_overrides_the_charset_of_its_type | covered | pass | 3 |
| The line break of each built-in type | crates/mu-cli/tests/world_config.rs: line_break_of_each_built_in_type | covered | pass | 3 |
| A game overrides the line break of its type | crates/mu-cli/tests/world_config.rs: game_overrides_the_line_break_of_its_type | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --test telnet_framer --locked -E 'test(=charset_request_of_each_family)'`
- exit 0: `mise run docs:check`
- exit 0: `docker build crates/mu-server/tests/games/tinymux`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=game_images_pin_their_releases)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=tinymux_image_follows_master)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_extends_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=game_with_no_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=loop_of_types)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=type_that_extends_itself)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=character_that_names_a_parent)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=character_set_of_the_tinymux_family)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=game_overrides_the_charset_of_its_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=line_break_of_each_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=game_overrides_the_line_break_of_its_type)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_and_scripts)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`

## Dropped

None.

## Lens notes

- verify: The open-task findings ver-1 and ver-2 are change-wide; batch 1 writes them so that no other batch needs to.
- verify: Task 3.2 asks for the suite review, which operationGuidance orders after a passing implementation review, so ver-1 cannot close before this review passes.
- verify: Whether the pinned TinyMUX commit holds 5d1c811d is not checkable by a read; the docker build and the tinymux live run passed, but verification-runs.txt does not record the host architecture of the live run.
- verify: Invariant I2 holds: renovate.json:60 holds the TinyMUX match string, and game_images_pin_their_releases builds the managed set from renovate.json, so a removed manager makes the TinyMUX Dockerfile a gap.
- verify: D2, D3 and D4 match the code: the build stage uses curl and tar with no git, the manager has the fields of D3, and the pin_gaps and managed_arguments cases are those D4 lists.
- verify: All tests cited in the matrix passed in the run of mise run check (run-0c8e12da.log), and the new world_config and framer tests also passed in their own runs.
- verify: Invariant I1 holds: pennmush.toml and rhostmush.toml set no charset, and character_set_of_the_tinymux_family checks the source comment built-in tinymux for all three types.
- verify: Prior rows R-3 and R-10 are fixed at head: user_type_extends_built_in_type now checks the built-in tinymux source, and game_overrides_the_charset_of_its_type tests the iso-8859-1 override.
- verify: Tasks 3.2 and 3.3 are open in apply.json and cover no requirement. This batch leaves the open-task findings to batch 1, which owns rows that belong to no requirement, so that they are not raised twice.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The configuration guide gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset = \\"iso-8859-1\\"` in the game file."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.80 | One What Changes item has no requirement in the delta specs: the configuration guide's fix for a TinyMUX game on an ARM host. Only D6 and task 1.2 carry it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page of the telnet engine states the cause of the TinyMUX stall that the telnet spike found."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.71 | One What Changes item has no requirement in the delta specs: the decision pages' text on the TinyMUX stall and the new character set. Only D6 and task 1.2 carry it. |
| R-3 | 1 | 3 | blocker | in-change | false-test | ["artifact",["specs/world-config/spec.md","Scenario: A user type extends a built-in type"],"stdout shows `charset = \\"utf-8\\"` and `columns = 78`"] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.78 | With tinymux at utf-8, the scenario and test 'A user type extends a built-in type' no longer prove inheritance: show prints the default charset as lowercase utf-8 too, so the check passes if rp ignores extends. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Why"],"PennMUSH `188p0` offers UTF-8 first and converts each direction after an accept (`src/bsd.c`, `telnet_charset_sb`)."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The plan says PennMUSH 188p0 converts each direction after a UTF-8 accept. The repository's telnet spike ran that same pin and recorded that it sent each character outside ASCII as `?` (the image had no ICU). With this change, a world of type pennmush accepts UTF-8 and loses such characters. No artifact records this. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Not covered"],"PennMUSH and RhostMUSH in a live test. The repository has no live image of them, so only the reading of their sources covers them."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The plan says only a reading of the RhostMUSH source covers it. But the telnet spike ran the commit that design.md cites and recorded that after a UTF-8 accept it sent `café ✓` as `cafe ?`. So the change does not give a rhostmush world the UTF-8 that the proposal says mu refuses today, and no artifact says so. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each pin is one that Renovate reads"],"holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile"] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | 'Each pin is one that Renovate reads' requires a commit that a git-refs manager reads, but D4 counts any manager whose match string only starts with `ARG <NAME>=`. A match string that captures currentValue, or fewer than 40 digits, still counts. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"A manager counts if one of its `managerFilePatterns` is `/^<path>$/`, its `datasourceTemplate` is `git-refs`"] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The step that builds the set of managed arguments from renovate.json checks three conditions. The three planned cases feed pin_gaps a set directly, so no case fails any of these conditions. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"unless it is in that set and its value is 40 hex digits"] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The '40 hex digits' check has no planned edge cases. The one non-commit case is not specified, and nothing tests 39 or 41 digits or uppercase hex. Renovate's `[0-9a-f]{40}` rejects uppercase, but an `is_ascii_hexdigit` check, as the FROM digest code uses, accepts it. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Goals / Non-Goals"],"A world of the TinyMUX family accepts the UTF-8 that its game offers, with no setting by the user."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The goal depends on the framer accepting UTF-8 from each family's CHARSET request. No live test runs PennMUSH or RhostMUSH, and no framer test sends their request forms. RhostMUSH uses a space separator with one name, and the framer tests use only ';'. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"A game file that sets `charset = \\"iso-8859-1\\"` keeps it."] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The BREAKING change of tinymux to utf-8 has a migration, a game file that sets iso-8859-1 and keeps it. No scenario proves it, and the REMOVED requirement says Migration: None. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The TinyMUX image follows master"],"one custom manager reads the TinyMUX Dockerfile of the live tests"] | resolved | resolved in round 3 from fixed 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The scenario 'The TinyMUX image follows master' says one custom manager reads the TinyMUX Dockerfile. The planned test checks the fields of 'the TinyMUX manager' and does not assert that exactly one manager matches the path, so a duplicate manager passes. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/framer.rs",377] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/434; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | scope? deviates-design 0.84 | The CHARSET answer has a property over an unbounded domain: for any separator byte that does not occur in the names, and any position of UTF-8 in the list, a UTF-8 framer answers ACCEPTED with that name. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. Reviews and the whole check"],"- [ ] 3.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | b984e6e2a7aabb3a05470d29e003db2d258bf27f | 3 |  |  | Task 3.2 is not done: apply.json lists it with done false. Its step is the suite review, not this review or the archive. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. Reviews and the whole check"],"- [ ] 3.3 Run `mise run check` and `mise run test:games` on the branch. Make sure that both pass."] | fixed | b984e6e2a7aabb3a05470d29e003db2d258bf27f | 3 |  | severity? should-fix 0.72 | Task 3.3 is not done: apply.json lists it with done false. No verification run records mise run test:games, so the aresmush and evennia live tests have no run at head. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The repository holds an image of each Phase 1 game"] | accepted | ticket: none; reason: A project rule forbids tests that check that test fixtures exist, and the gap predates this change. The operator accepted the grade. |  | operator override |  | the requirement 'The repository holds an image of each Phase 1 game' is PARTIAL: The scenarios 'Each pin is one that Renovate reads' and 'The TinyMUX image follows master' hold, and the repo_config run passed. The scenario 'Each family has its Dockerfile' has no assertion that the directory list is exactly aresmush, evennia and tinymux: game_families asserts only a non-empty list, as before this change. The project rule forbids a test that the fixtures of a test exist, so the operator may decide that the scenario is for review alone. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Text reaches each game in UTF-8"] | fixed | b984e6e2a7aabb3a05470d29e003db2d258bf27f | 3 |  |  | the requirement 'Text reaches each game in UTF-8' is PARTIAL: For TinyMUX the scenario holds: the tinymux live test asserts the echoed UTF-8 text and its verification run passed. The scenario also names aresmush and evennia, and no verification run of this round ran their live tests: task 3.3, which runs mise run test:games, is open. A passing run of mise run test:games at head makes this MET. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/repo_config.rs | a4ce8166ecaacc43c53c26aa346c7f89bdbe1457 |
| crates/mu-cli/tests/world_config.rs | da572dce0430162ed51ae428ea2a9fd67cb34dbc |
| crates/mu-core/src/world/types/tinymux.toml | e872dbd0103c11ee6a44b257b6ca12fb2847b882 |
| crates/mu-core/tests/telnet_framer.rs | b8184db7b61c2aedfef2b0e042ad081534d82fc1 |
| crates/mu-server/tests/games/tinymux/Dockerfile | 6b7b63f2da077c6fb18cfb037cef06ec9b162eab |
| crates/mu-server/tests/live_games.rs | 42445a670c9ddb5780442a563c9d7dc69178bc89 |
| docs/src/content/docs/decisions/telnet-engine.md | ed83ecac3d13efb2014600c2ead32e8f3e05c58e |
| docs/src/content/docs/decisions/world-type-profiles.md | cf3c7938263a87b11da07763810be1ac542c88a1 |
| docs/src/content/docs/guides/configuration.md | e0a733cfaae2c8d8887907f8a6f360101139f68f |
| openspec/changes/tinymux-utf8/.openspec.yaml | fb5756c2b6caa9b42eb2c0c1915e3377d7169fa0 |
| openspec/changes/tinymux-utf8/clarify.md | 43e4f20bf8c0d7257797dd8d79d69c35c82c9ff5 |
| openspec/changes/tinymux-utf8/design.md | 6bbd7499f4868a4e0747145f577b1c2147359869 |
| openspec/changes/tinymux-utf8/proposal.md | e6ef6e24d4d1a43d2e2f8c4c38cfd746696c0597 |
| openspec/changes/tinymux-utf8/specs/live-games/spec.md | 82c3b6838b02c8b48a194c569e80fa2b9019b23f |
| openspec/changes/tinymux-utf8/specs/world-config/spec.md | c18349b2fbdf5aab2eec319b8bfea2ed978f531a |
| openspec/changes/tinymux-utf8/tasks.md | sha256:dde70d8c09064bc120f8e8a00b027790a4e99e607ecd7386a662a57b3b81aec1 |
| openspec/review.json | absent |
| renovate.json | a8c3e64b3b58d396521cd87d0b52eb3e5c4671e5 |

## Plan review (2026-12-11)

Verdict approve at head 425ef22636b658aa0eb5986a938d976e77730a2c.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
