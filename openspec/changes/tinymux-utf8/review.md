---
verdict: approve
phase: plan
reviewed_at: 2026-12-11T16:41:12+00:00
head: 425ef22636b658aa0eb5986a938d976e77730a2c
round: 2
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

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-12 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/434 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 14dc41918f73f0ab3a7b4d1b59032f53a09e124a | 3fbe9dc02f802a529d9f15f8941855878977038fa6888d27c1cf6cedf9554183 | 513d6c73b090 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 425ef22636b658aa0eb5986a938d976e77730a2c | cad24dce488c8f89f9b02a4db1d42d1ac41bdb5760f6cde9261bb1e91bdfdc2e | 6831a0bc618c | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The configuration guide gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset = \\"iso-8859-1\\"` in the game file."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.80 | One What Changes item has no requirement in the delta specs: the configuration guide's fix for a TinyMUX game on an ARM host. Only D6 and task 1.2 carry it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page of the telnet engine states the cause of the TinyMUX stall that the telnet spike found."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.71 | One What Changes item has no requirement in the delta specs: the decision pages' text on the TinyMUX stall and the new character set. Only D6 and task 1.2 carry it. |
| R-3 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/world-config/spec.md","Scenario: A user type extends a built-in type"],"stdout shows `charset = \\"utf-8\\"` and `columns = 78`"] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  | severity? should-fix 0.78 | With tinymux at utf-8, the scenario and test 'A user type extends a built-in type' no longer prove inheritance: show prints the default charset as lowercase utf-8 too, so the check passes if rp ignores extends. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Why"],"PennMUSH `188p0` offers UTF-8 first and converts each direction after an accept (`src/bsd.c`, `telnet_charset_sb`)."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The plan says PennMUSH 188p0 converts each direction after a UTF-8 accept. The repository's telnet spike ran that same pin and recorded that it sent each character outside ASCII as `?` (the image had no ICU). With this change, a world of type pennmush accepts UTF-8 and loses such characters. No artifact records this. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Not covered"],"PennMUSH and RhostMUSH in a live test. The repository has no live image of them, so only the reading of their sources covers them."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The plan says only a reading of the RhostMUSH source covers it. But the telnet spike ran the commit that design.md cites and recorded that after a UTF-8 accept it sent `café ✓` as `cafe ?`. So the change does not give a rhostmush world the UTF-8 that the proposal says mu refuses today, and no artifact says so. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: Each pin is one that Renovate reads"],"holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile"] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | 'Each pin is one that Renovate reads' requires a commit that a git-refs manager reads, but D4 counts any manager whose match string only starts with `ARG <NAME>=`. A match string that captures currentValue, or fewer than 40 digits, still counts. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"A manager counts if one of its `managerFilePatterns` is `/^<path>$/`, its `datasourceTemplate` is `git-refs`"] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The step that builds the set of managed arguments from renovate.json checks three conditions. The three planned cases feed pin_gaps a set directly, so no case fails any of these conditions. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The pin test accepts a commit that a custom manager reads"],"unless it is in that set and its value is 40 hex digits"] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The '40 hex digits' check has no planned edge cases. The one non-commit case is not specified, and nothing tests 39 or 41 digits or uppercase hex. Renovate's `[0-9a-f]{40}` rejects uppercase, but an `is_ascii_hexdigit` check, as the FROM digest code uses, accepts it. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Goals / Non-Goals"],"A world of the TinyMUX family accepts the UTF-8 that its game offers, with no setting by the user."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The goal depends on the framer accepting UTF-8 from each family's CHARSET request. No live test runs PennMUSH or RhostMUSH, and no framer test sends their request forms. RhostMUSH uses a space separator with one name, and the framer tests use only ';'. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"A game file that sets `charset = \\"iso-8859-1\\"` keeps it."] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The BREAKING change of tinymux to utf-8 has a migration, a game file that sets iso-8859-1 and keeps it. No scenario proves it, and the REMOVED requirement says Migration: None. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: The TinyMUX image follows master"],"one custom manager reads the TinyMUX Dockerfile of the live tests"] | fixed | 425ef22636b658aa0eb5986a938d976e77730a2c | 1 |  |  | The scenario 'The TinyMUX image follows master' says one custom manager reads the TinyMUX Dockerfile. The planned test checks the fields of 'the TinyMUX manager' and does not assert that exactly one manager matches the path, so a duplicate manager passes. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/framer.rs",377] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/434; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | scope? deviates-design 0.84 | The CHARSET answer has a property over an unbounded domain: for any separator byte that does not occur in the names, and any position of UTF-8 in the list, a UTF-8 framer answers ACCEPTED with that name. |
