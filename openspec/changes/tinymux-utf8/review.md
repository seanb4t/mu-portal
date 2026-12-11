---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-11T15:03:09+00:00
head: 14dc41918f73f0ab3a7b4d1b59032f53a09e124a
round: 1
next_id: 13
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
| Fix #413: mu loses the UTF-8 that the game offers to a world of the built-in type tinymux (without changing the telnet framer) | goal | Text reaches each game in UTF-8; The quirks of the built-in types |
| Make UTF-8 the default charset of the built-in type tinymux | goal | The quirks of the built-in types; A layer names its parent with extends |
| and so of pennmush and rhostmush, which extend it | goal | Built-in types set only quirks; The quirks of the built-in types |
| **BREAKING**: The built-in type `tinymux` sets `charset = "utf-8"`. The types `pennmush` and `rhostmush` get the value from `tinymux` and set no `charset` of their own. | what-changes | The quirks of the built-in types; Built-in types set only quirks; A layer names its parent with extends |
| The live TinyMUX image builds from a commit of the TinyMUX `master` branch, not from the tag `Build-2.14.0.11`. | what-changes | The repository holds an image of each Phase 1 game; Text reaches each game in UTF-8 |
| `renovate.json` gets a custom manager that moves the TinyMUX commit along `master`, as it does for the RhostMUSH commit of the telnet spike. | what-changes | The repository holds an image of each Phase 1 game |
| **BREAKING**: The live TinyMUX test expects the text `café ✓ 日本 😀` back, not `café ? ?? ?`. | what-changes | Text reaches each game in UTF-8 |
| The configuration guide gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset = "iso-8859-1"` in the game file. | what-changes | none |
| The decision page of the telnet engine states the cause of the TinyMUX stall that the telnet spike found. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | One What Changes item has no requirement in the delta specs: the configuration guide's fix for a TinyMUX game on an ARM host. Only D6 and task 1.2 carry it. | proposal.md > What Changes — "The configuration guide gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset =" | Either add a requirement to a delta spec that states what the guide holds, with review as its only check, or move the item out of What Changes into a note that D6 and task 1.2 carry the documentation. |  | severity? should-fix 0.80 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | One What Changes item has no requirement in the delta specs: the decision pages' text on the TinyMUX stall and the new character set. Only D6 and task 1.2 carry it. | proposal.md > What Changes — "The decision page of the telnet engine states the cause of the TinyMUX stall that the telnet spike found." | Either add a requirement to a delta spec that states what the two decision pages hold, with review as its only check, or move the item out of What Changes into a note that D6 and task 1.2 carry the documentation. |  | severity? should-fix 0.71 | unmet-requirement |
| R-3 | plan-edges | blocker | in-change | With tinymux at utf-8, the scenario and test 'A user type extends a built-in type' no longer prove inheritance: show prints the default charset as lowercase utf-8 too, so the check passes if rp ignores extends. | specs/world-config/spec.md > Scenario: A user type extends a built-in type — "stdout shows `charset = "utf-8"` and `columns = 78`" | Change the THEN of 'A user type extends a built-in type' to show `charset = "utf-8"` on a line that names `built-in tinymux` (or add `line_break = "%r"`, which has no default). In task 1.1, make user_type_extends_built_in_type assert that the charset line ends with `# built-in tinymux`, and check that it fails when types/rp.toml has no extends. |  | severity? should-fix 0.78 | false-test |
| R-4 | plan-approach | should-fix | in-change | The plan says PennMUSH 188p0 converts each direction after a UTF-8 accept. The repository's telnet spike ran that same pin and recorded that it sent each character outside ASCII as `?` (the image had no ICU). With this change, a world of type pennmush accepts UTF-8 and loses such characters. No artifact records this. | proposal.md > Why — "PennMUSH `188p0` offers UTF-8 first and converts each direction after an accept (`src/bsd.c`, `telnet_charset_sb`)." | In design.md Context, add the spike result for PennMUSH 188p0 next to the source reading. Add an item to Not covered: a PennMUSH build without ICU sends `?` for each character outside ASCII after a UTF-8 accept, and `charset = "iso-8859-1"` is the way out. Add the same point to proposal.md 'Choices the owner will notice' and to the D6 text for the guide. |  |  | wrong-behaviour |
| R-5 | plan-approach | should-fix | in-change | The plan says only a reading of the RhostMUSH source covers it. But the telnet spike ran the commit that design.md cites and recorded that after a UTF-8 accept it sent `café ✓` as `cafe ?`. So the change does not give a rhostmush world the UTF-8 that the proposal says mu refuses today, and no artifact says so. | design.md > Not covered — "PennMUSH and RhostMUSH in a live test. The repository has no live image of them, so only the reading of their sources co" | In design.md Not covered and in proposal.md 'Choices the owner will notice', replace 'only the reading of their sources' with the spike record. In its default build at the cited commit, RhostMUSH loses characters outside ASCII after a UTF-8 accept. Say what this change gives a rhostmush world. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | 'Each pin is one that Renovate reads' requires a commit that a git-refs manager reads, but D4 counts any manager whose match string only starts with `ARG <NAME>=`. A match string that captures currentValue, or fewer than 40 digits, still counts. | specs/live-games/spec.md > Scenario: Each pin is one that Renovate reads — "holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile" | In D4 and task 2.2, count a manager only when a match string is exactly `ARG <NAME>=(?<currentDigest>[0-9a-f]{40})`. Add a case to game_images_pin_their_releases: a manager with `ARG TINYMUX_VERSION=(?<currentValue>\\S+)` leaves the commit a gap. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The step that builds the set of managed arguments from renovate.json checks three conditions. The three planned cases feed pin_gaps a set directly, so no case fails any of these conditions. | design.md > D4: The pin test accepts a commit that a custom manager reads — "A manager counts if one of its `managerFilePatterns` is `/^<path>$/`, its `datasourceTemplate` is `git-refs`" | Split the set builder into a function, such as `managed_arguments(renovate, path)`, and in task 2.2 add one case for each condition. A manager with the right ARG for another path, such as the spike RhostMUSH path, gives an empty set. So does a manager with datasource `github-tags`, and a manager whose match string names another ARG. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | The '40 hex digits' check has no planned edge cases. The one non-commit case is not specified, and nothing tests 39 or 41 digits or uppercase hex. Renovate's `[0-9a-f]{40}` rejects uppercase, but an `is_ascii_hexdigit` check, as the FROM digest code uses, accepts it. | design.md > D4: The pin test accepts a commit that a custom manager reads — "unless it is in that set and its value is 40 hex digits" | In D4, state that the value is 40 lowercase hex digits. In task 2.2, add three gap cases with a manager present: 39 lowercase hex digits, 41 lowercase hex digits, and 40 digits with one uppercase letter. Also add one no-gap case of exactly 40 lowercase digits. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | The goal depends on the framer accepting UTF-8 from each family's CHARSET request. No live test runs PennMUSH or RhostMUSH, and no framer test sends their request forms. RhostMUSH uses a space separator with one name, and the framer tests use only ';'. | design.md > Goals / Non-Goals — "A world of the TinyMUX family accepts the UTF-8 that its game offers, with no setting by the user." | Add a task that writes `charset_request_of_each_family` in crates/mu-core/tests/telnet_framer.rs. Feed a UTF-8 framer the three request bodies of the fixtures: b" UTF-8" (RhostMUSH), the PennMUSH list and the TinyMUX list. Assert ACCEPTED UTF-8 for each. Verify with `cargo nextest run -p mu-core --test telnet_framer --locked`. The test adds no framer change. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The BREAKING change of tinymux to utf-8 has a migration, a game file that sets iso-8859-1 and keeps it. No scenario proves it, and the REMOVED requirement says Migration: None. | proposal.md > Choices the owner will notice — "A game file that sets `charset = "iso-8859-1"` keeps it." | Add the scenario 'A game overrides the character set of its type' to 'The quirks of the built-in types'. GIVEN the game alpha extends tinymux and sets `charset = "iso-8859-1"`, THEN show prints `charset = "iso-8859-1"` on a line that names `games/alpha.toml`. Add `game_overrides_the_charset_of_its_type` in crates/mu-cli/tests/world_config.rs to task 1.1, and write the migration in the REMOVED requirement. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | The scenario 'The TinyMUX image follows master' says one custom manager reads the TinyMUX Dockerfile. The planned test checks the fields of 'the TinyMUX manager' and does not assert that exactly one manager matches the path, so a duplicate manager passes. | specs/live-games/spec.md > Scenario: The TinyMUX image follows master — "one custom manager reads the TinyMUX Dockerfile of the live tests" | In task 2.2, make tinymux_image_follows_master collect every customManagers entry whose managerFilePatterns names crates/mu-server/tests/games/tinymux/Dockerfile. Assert that the count is 1, then assert git-refs, the package URL and `master` on that entry. Verify with `cargo nextest run -p mu-cli --test repo_config --locked`. |  |  | false-test |
| R-12 | plan-edges | suggestion | in-change | The CHARSET answer has a property over an unbounded domain: for any separator byte that does not occur in the names, and any position of UTF-8 in the list, a UTF-8 framer answers ACCEPTED with that name. | crates/mu-core/src/framer.rs:377 — "names.split(\|byte\| byte == separator).find(\|name\| {" | Add a proptest (the repository uses proptest, as in crates/mu-core/tests/telnet_framer.rs) named charset_accepted_for_any_separator_and_position. It generates a separator byte outside A-Z, 0-9 and '-', a list of other names, and an insert index for 'UTF-8' or 'utf-8', and asserts ACCEPTED with the name as sent. |  | scope? deviates-design 0.84 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 14dc41918f73f0ab3a7b4d1b59032f53a09e124a | 3fbe9dc02f802a529d9f15f8941855878977038fa6888d27c1cf6cedf9554183 | 513d6c73b090 | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-3 and pap-4 come from the rule that each part of the ask needs a requirement. The project rule 'No test reads the prose of a documentation page' explains why the author left out a requirement. D6 still produces both items, so the controller can weigh this.
- plan-approach: The goal clause 'Do not change the telnet framer (option B)' is a constraint, not a part to build. Proposal 'Not in this change' and the Non-Goals of design.md hold it, and no task touches crates/mu-core/src/framer.rs. It is folded into the first goal entry.
- plan-approach: The requirement map holds. D1 gives the utf-8 value from built-in tinymux for all three types: the source shows the origin of the layer, and the default charset is UTF-8. D2/D3 copy the RhostMUSH git-refs manager in renovate.json field for field. D4 fits the pin_gaps and game_images_pin_their_releases code at head. D5 matches the echoed text that aresmush and evennia already expect.
- plan-approach: D2 says a GitHub archive gives the files 'arbitrary times'. A git archive gives each file the commit time. Keeping the touch step is harmless, so this review raises no finding.
- plan-edges: I1: pennmush and rhostmush set no charset, so they read the tinymux value \| enforced at crates/mu-core/src/world/types/pennmush.toml, rhostmush.toml \| boundary test character_set_of_the_tinymux_family (line ends with # built-in tinymux; mutation of pennmush.toml planned in 1.1).
- plan-edges: I2: Renovate reads the release of each game image \| enforced at pin_gaps and the planned set builder in crates/mu-cli/tests/repo_config.rs \| boundary test game_images_pin_their_releases, partial (ped-2, ped-3, ped-4).
- plan-edges: I3: tinymux sets charset = utf-8 and shows built-in tinymux as its source \| enforced at crates/mu-core/src/world/types/tinymux.toml \| boundary test character_set_of_the_tinymux_family.
- plan-edges: I4: A charset name matches with no regard to case \| enforced at Charset::from_name (framer.rs:228) and check.rs:193 \| boundary test charset_case in crates/mu-cli/tests/world_config.rs (existing, unchanged).
- plan-edges: I5: The TinyMUX image pins a master commit that holds 5d1c811d \| enforced at none automated (task 2.1 manual git merge-base) \| boundary test none on CI; manual arm64 run in 2.3 and 3.3, which Not covered lists.
- plan-edges: I6: Exactly one custom manager reads the TinyMUX Dockerfile with git-refs, the package URL and master \| enforced at renovate.json \| boundary test tinymux_image_follows_master, without a count (ped-7).
- plan-edges: I7: No `# renovate:` comment stays before a git-refs-managed argument (D3) \| enforced at none \| boundary test none. pin_gaps accepts a comment plus a managed commit. The preset would most likely skip a 40-hex currentValue as an invalid version, so this is a note and not a finding.
- plan-edges: I8: A UTF-8 framer accepts UTF-8 in each family's CHARSET request \| enforced at TelnetFramer::charset_answer (framer.rs:371) \| boundary test only ';' lists in telnet_framer.rs (ped-5).
- plan-edges: I9: Each family echoes café ✓ 日本 😀 \| enforced at the contains check in live_games.rs:294 \| boundary test the tinymux, aresmush and evennia live tests. The old Latin-1 echo 'café ? ?? ?' does not contain the new text, so the test discriminates.
- plan-edges: I10: Each FROM names a tag and a sha256 digest \| enforced at pin_gaps \| boundary test the existing no-digest and no-tag cases.
- plan-edges: Probe: a Python transliteration of charset_answer (handoff probe/charset_answer.py) ran on the three request bodies of the pennmush, tinymux-utf8 and rhostmush fixtures and gave ACCEPTED UTF-8 for each. The Rust framer itself was not run, because the rule allows no test command.
- plan-edges: Scenario 'A built-in type that extends another' still discriminates, because line_break %r has no default. Only the user-type scenario lost its proof (ped-1).
- plan-edges: crates/mu-cli/tests/connection.rs latin1_game already proves end to end that a character-file charset of iso-8859-1 over tinymux works. ped-6 asks for the spec scenario of the game-file override.
- plan-fit: Each Reuse row names the closest pattern: the RhostMUSH Dockerfile (curl\|tar commit pin), the RhostMUSH git-refs manager in renovate.json, pin_gaps and its serde_json use in repo_config.rs.
- plan-fit: No other file in crates/ reads customManagers, so D4 adds the one reader and has no copy to reuse.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The configuration guide gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset = \\"iso-8859-1\\"` in the game file."] |  |  |  |  | severity? should-fix 0.80 | One What Changes item has no requirement in the delta specs: the configuration guide's fix for a TinyMUX game on an ARM host. Only D6 and task 1.2 carry it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page of the telnet engine states the cause of the TinyMUX stall that the telnet spike found."] |  |  |  |  | severity? should-fix 0.71 | One What Changes item has no requirement in the delta specs: the decision pages' text on the TinyMUX stall and the new character set. Only D6 and task 1.2 carry it. |
| R-3 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/world-config/spec.md","Scenario: A user type extends a built-in type"],"stdout shows `charset = \\"utf-8\\"` and `columns = 78`"] |  |  |  |  | severity? should-fix 0.78 | With tinymux at utf-8, the scenario and test 'A user type extends a built-in type' no longer prove inheritance: show prints the default charset as lowercase utf-8 too, so the check passes if rp ignores extends. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Why"],"PennMUSH `188p0` offers UTF-8 first and converts each direction after an accept (`src/bsd.c`, `telnet_charset_sb`)."] |  |  |  |  |  | The plan says PennMUSH 188p0 converts each direction after a UTF-8 accept. The repository's telnet spike ran that same pin and recorded that it sent each character outside ASCII as `?` (the image had no ICU). With this change, a world of type pennmush accepts UTF-8 and loses such characters. No artifact records this. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Not covered"],"PennMUSH and RhostMUSH in a live test. The repository has no live image of them, so only the reading of their sources covers them."] |  |  |  |  |  | The plan says only a reading of the RhostMUSH source covers it. But the telnet spike ran the commit that design.md cites and recorded that after a UTF-8 accept it sent `café ✓` as `cafe ?`. So the change does not give a rhostmush world the UTF-8 that the proposal says mu refuses today, and no artifact says so. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each pin is one that Renovate reads"],"holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile"] |  |  |  |  |  | 'Each pin is one that Renovate reads' requires a commit that a git-refs manager reads, but D4 counts any manager whose match string only starts with `ARG <NAME>=`. A match string that captures currentValue, or fewer than 40 digits, still counts. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"A manager counts if one of its `managerFilePatterns` is `/^<path>$/`, its `datasourceTemplate` is `git-refs`"] |  |  |  |  |  | The step that builds the set of managed arguments from renovate.json checks three conditions. The three planned cases feed pin_gaps a set directly, so no case fails any of these conditions. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"unless it is in that set and its value is 40 hex digits"] |  |  |  |  |  | The '40 hex digits' check has no planned edge cases. The one non-commit case is not specified, and nothing tests 39 or 41 digits or uppercase hex. Renovate's `[0-9a-f]{40}` rejects uppercase, but an `is_ascii_hexdigit` check, as the FROM digest code uses, accepts it. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Goals / Non-Goals"],"A world of the TinyMUX family accepts the UTF-8 that its game offers, with no setting by the user."] |  |  |  |  |  | The goal depends on the framer accepting UTF-8 from each family's CHARSET request. No live test runs PennMUSH or RhostMUSH, and no framer test sends their request forms. RhostMUSH uses a space separator with one name, and the framer tests use only ';'. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"A game file that sets `charset = \\"iso-8859-1\\"` keeps it."] |  |  |  |  |  | The BREAKING change of tinymux to utf-8 has a migration, a game file that sets iso-8859-1 and keeps it. No scenario proves it, and the REMOVED requirement says Migration: None. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The TinyMUX image follows master"],"one custom manager reads the TinyMUX Dockerfile of the live tests"] |  |  |  |  |  | The scenario 'The TinyMUX image follows master' says one custom manager reads the TinyMUX Dockerfile. The planned test checks the fields of 'the TinyMUX manager' and does not assert that exactly one manager matches the path, so a duplicate manager passes. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/framer.rs",377] |  |  |  |  | scope? deviates-design 0.84 | The CHARSET answer has a property over an unbounded domain: for any separator byte that does not occur in the names, and any position of UTF-8 in the list, a UTF-8 framer answers ACCEPTED with that name. |
