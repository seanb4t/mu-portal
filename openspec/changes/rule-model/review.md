---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-12T16:08:49+00:00
head: 494fbf61b88354d193c27e04491f9e4105f46aae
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
| a new check order | goal | The rules run from the character to the built-in type; Show lists the rules of a world in the order of the check |
| matches that combine | goal | Each rule that matches applies; A stream name comes from a template; A line has at most 8 streams; A script error names its kind; A slow rule is off until the world connects again; Several captures can run at one time |
| a `stop` flag | goal | A rule with stop ends the check; A stop holds for the lines of a capture; A rule is a match part and actions |
| one named table for each rule | goal | A rule is a match part and actions; The tables and arrays of a layer; Rules and scripts have separate ids |
| **BREAKING** A rule is a table with its id as the name, `[rules.bob]`. The form `[[rules]]` and the field `id` go away. | what-changes | A rule is a match part and actions; The tables and arrays of a layer; Rules and scripts accumulate; Rules and scripts have separate ids |
| **BREAKING** The rules of a world run in this order: the character, the game, the user types, `global.toml`, the built-in types. In a chain of types, the type that the game names comes first. In one file, the rules run in the order of the file. | what-changes | The rules run from the character to the built-in type |
| **BREAKING** Each rule that matches applies. The line gets the streams of all of them. A line that gets no stream has the one stream `main`. | what-changes | Each rule that matches applies; A stream name comes from a template; A line has at most 8 streams; A script error names its kind; A slow rule is off until the world connects again |
| A rule with `stop = true` ends the check, so no later rule sees the line. The default is `false`. | what-changes | A rule with stop ends the check; A rule is a match part and actions |
| A rule that replaces an inherited rule by its id runs with the file that holds the new version. | what-changes | The rules run from the character to the built-in type; Rules and scripts accumulate |
| A rule with `until` adds its streams to each line of its capture, and the other rules still run on those lines. So several captures can run at one time. With `stop = true`, the rule ends the check on each of those lines. | what-changes | A capture can span several lines; Several captures can run at one time; A stop holds for the lines of a capture; A capture ends at its line limit; A capture ends at a disconnect |
| `mu world show` lists the rules in the order of the check, each one with its source. | what-changes | Show lists the rules of a world in the order of the check |
| **BREAKING** Rules and scripts have separate ids, so a rule and a script can have the same one. `disable` becomes a table with the lists `rules` and `scripts`. | what-changes | Rules and scripts have separate ids; Disable names rules and scripts apart; The tables and arrays of a layer; A built-in type holds scripts; A layer turns a command script off or replaces it; A pass changes only the scripts |
| `disable` in `global.toml` can name the rules and the scripts of the built-in types. It turns them off in each world. | what-changes | The global layer disables what a built-in type holds |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | No planned test gives a `disable` list of global.toml an id of the other kind, so I6 is untested on the separate path of D10. | design.md > Invariants — "I6: An id in `disable` never removes an entry of the other kind." | In task 3.3 add two cases. In world_config.rs, `disable.rules = ["mux-page"]` in global.toml must fail and name `global.toml`, `disable.rules` and `mux-page`. In resolve.rs, a built-in type with a rule and a script of one id, and a global `disable.rules` with that id, must keep the script. Run `accumulation_matches_a_model` in the verify command of 3.3 too: its filter leaves that test out, and D10 changes how the Global layers of its model disable. |  |  | false-test |
| R-2 | plan-edges | should-fix | in-change | The plan does not name the `table` guard for `disable`, and no planned case fails without it. A derived struct also reads an array, so `disable = []` or `disable = [["a"], ["b"]]` can load with no error. | design.md > D9: Rules and scripts have separate ids, and `disable` is a table — "holds both lists and refuses an unknown field, as `NamesFields` does" | Say in D9 and in task 3.1 that the field `disable` of `LayerFile` uses `deserialize_with = "table"`. Add `disable = []` and `disable = [["a"], ["b"]]` to `a_wrong_disable_table` in task 3.2. The case `disable = ["page"]` fails with or without the guard, so it does not prove it. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | No planned test has a rule with `until` whose match gives one bad name and one good name, the other side of the edge `all bad`. | specs/line-rules/spec.md > Requirement: A capture can span several lines — "A match whose names are all bad SHALL start no capture." | In task 5.5 add `a_bad_name_beside_a_good_name_starts_a_capture` to world_config.rs: the rule `who` with `pattern = '^WHO (.+)$'`, `until = '^End'` and `stream = ["who-$1", "who"]`, and the lines `WHO a b`, `Aria`, `End` and `x`, give `who`, `who`, `who` and `main`. A walk that opens no capture after any bad name then fails. |  |  | false-test |
| R-4 | plan-approach | suggestion | in-change | D2 removes check_ids because file names are unique, but the scripts of a built-in type come from a constant list with no files, and check_ids is the one check that refuses a repeated id there. | design.md > D2: A rule is the table `rules.<id>` — "The files of one directory have unique names, so a script id cannot repeat there." | Keep the repeated-id check for the scripts of a layer, or say in D2 that a built-in type loses it and correct the doc comment of built_in_layers. |  | severity? should-fix 0.76 |  |
| R-5 | plan-approach | suggestion | in-change | The proposal says that the error names the first bad field of the file. That holds only for a wrong type or an unknown field: the value checks run in a fixed order, today and after preserve_order. | proposal.md > Choices the owner will notice — "If a file has two bad fields, the error names the first one in the file." | Limit the sentence to two fields of a wrong type, as D1 does. |  | severity? should-fix 0.75 |  |
| R-6 | plan-approach | suggestion | in-change | D2 gives as its reason that a layer error never quotes the file. At head, an error outside the table login keeps the serde message, which can quote a value, and a refused stream name is quoted too. | design.md > D2: A rule is the table `rules.<id>` — "because a layer error never quotes the file" | State the rule for this one error alone: it names rules.<id> and quotes no value, because the value can be a misplaced secret. |  |  |  |
| R-7 | plan-edges | suggestion | in-change | I5 claims the same order, but task 2.1 asks only for unique ids. Ids from a `btree_map` or `btree_set`, as the generators use today, come in alphabetical order, so the test passes even if the output or the parse sorts them. | tasks.md > 2. The table of a rule — "Change `show_output_parses_back` to unique ids, and compare the order of the ids too." | In task 2.1 say that the rules of `show_output_parses_back` come in any order, for example with `prop_shuffle` of proptest, as task 4.1 says for its model. Example file: crates/mu-cli/tests/world_config.rs. |  | severity? should-fix 0.83 |  |
| R-8 | plan-edges | suggestion | in-change | I1 names only `each_line_holds_the_model`, and the task does not say that its generator passes 8 different names. With small sets of streams the model never reaches the upper edge of I1. | design.md > Invariants — "I1: Each line has 1 to 8 streams, with no name twice." | In task 5.2 say that the proptest model in crates/mu-core/src/rules.rs draws the streams from at least 12 names, with up to 8 for each rule, and that it must fail when the limit of the line is removed. |  | severity? should-fix 0.72 |  |
| R-9 | plan-edges | suggestion | in-change | No scenario and no line of `Not covered` says what happens when global.toml disables a built-in id and the global layer itself holds an entry with that id. The spec says only `another layer`. | specs/world-config/spec.md > Requirement: The global layer disables what a built-in type holds — "An entry with that id in another layer SHALL still run." | Add a case to the unit test of task 3.3: `disable.rules = ["page"]` and the rule `page` in one global layer, and a built-in `page`. The world and the `GlobalLayer` of the fake worlds both hold the rule of global.toml. Say `An entry with that id in global.toml or in another layer`. |  | severity? should-fix 0.75 |  |
| R-10 | plan-edges | suggestion | in-change | No scenario and no planned test has a slow match of a rule with `stop = true`, for `pattern` or for `until`. The rule goes off on that line, and its `stop` must still hold for it. | specs/line-rules/spec.md > Requirement: A slow rule is off until the world connects again — "The result of that match SHALL stand for its line." | Add the unit test `a_slow_rule_with_stop` to task 5.1: the rule `slow` with `stop = true` and then the rule `all`, with a slow match on `a1`. The lines `a1` and `a2` give `slow` and `rest`. Do the same for a slow `until`. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | The proposal states an error when a game disables a built-in id that global.toml already disabled. No scenario, no planned test and no line of `Not covered` holds this input. | proposal.md > Choices the owner will notice — "If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error." | Add a case to task 3.3 in world_config.rs: `disable.scripts = ["mux-page"]` in global.toml and in the game `alpha` on `evennia`. Stderr names `games/alpha.toml`, `disable.scripts` and `mux-page`. |  | severity? should-fix 0.73 |  |
| R-12 | plan-edges | suggestion | in-change | D3 gives a plugin layer a place in the order of the check, but the spec, the model of task 4.1 and `Not covered` leave the plugin out. | design.md > D3: The resolver sorts the rules by the order of the check — "The group is 0 for a character, a plugin, a game and a user type" | Add zero to one plugin layer to the model of task 4.1, or name the plugin layer in `Not covered` with the reason that no source gives one. |  | severity? should-fix 0.80 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 494fbf61b88354d193c27e04491f9e4105f46aae | d34ee18fbbb8c0131034108c0224697c5912ecd768142de29001065b04ce87f4 | 090ea504b93e | approve-with-notes | 12 | 0 | 0 | 0 |  |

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

- plan-approach: Each row of the requirement map was read against its decisions, and each THEN of the delta specs was walked through D2 to D11. No scenario needs a step that the design does not create.
- plan-approach: The source of toml 1.2.3 confirms D1 and D2: preserve_order uses an IndexMap, a removal keeps the order, equality is the equality of the map, and a repeated table header is the error `duplicate key` at the second header.
- plan-approach: Cargo.lock already lists indexmap under toml, although no crate of the workspace turns the feature on at head. So task 1.1 should leave Cargo.lock as it is.
- plan-approach: GitHub issue #459 was not readable with the tools of this agent. The ask was read from the goal, proposal.md and clarify.md.
- plan-approach: The facts about TinyFugue and MUSHclient were not checked against their documentation in this review.
- plan-edges: I1: Each line has 1 to 8 streams, with no name twice \| enforced at crates/mu-core/src/rules.rs \| boundary test each_line_holds_the_model, ten_streams_of_two_rules, eight_streams_and_a_name_twice (see ped-5)
- plan-edges: I2: No rule after a stop adds a stream, runs a match or counts the line \| enforced at crates/mu-core/src/rules.rs \| boundary test each_line_holds_the_model, a_line_that_a_capture_does_not_see, an_end_that_a_capture_does_not_see
- plan-edges: I3: A capture never holds more than its lines \| enforced at crates/mu-core/src/rules.rs \| boundary test a_capture_never_holds_more_than_its_lines, a_capture_of_one_line, the_default_limit
- plan-edges: I4: The rules come in the order of the check, with each id once \| enforced at crates/mu-core/src/world/resolve.rs \| boundary test accumulation_matches_a_model (plugin layer left out, see ped-9)
- plan-edges: I5: The output of show parses back to the same rules in the same order \| enforced at crates/mu-cli/src/world.rs \| boundary test show_output_parses_back (see ped-4)
- plan-edges: I6: An id in disable never removes an entry of the other kind \| enforced at crates/mu-core/src/world/resolve.rs \| boundary test accumulation_matches_a_model, and none for the lists of global.toml (see ped-1)
- plan-edges: I7: A wrong type of disable is always an error \| enforced at none named \| boundary test a_wrong_disable_table, which passes without the guard (see ped-2)
- plan-edges: I8: A match whose names are all bad starts no capture, and one good name starts one \| enforced at crates/mu-core/src/rules.rs \| boundary test a_bad_name_starts_no_capture for one side only (see ped-3)
- plan-edges: I9: Each rule that lost a name is reported once until a connect \| enforced at MatchGuard::report \| boundary test too_many_streams_are_reported_once
- plan-edges: I10: A disconnect ends every capture \| enforced at RuleState::reset \| boundary test reset_ends_each_capture, a_drop_during_two_captures
- plan-edges: I11: A change of the id or of the order of a rule is a changed world \| enforced at ResolvedWorld::same_values in crates/mu-core/src/world/mod.rs, which compares the id apart from the table, so D2 does not weaken it \| boundary test none planned
- plan-edges: No existing enforcement script covers these invariants, so no probe ran. The enforcement points are Rust code, and the controller is the only test runner.
- plan-fit: Reuse rows checked against resolve.rs rank, stream.rs STREAMS_MAX and Streams::new, layer.rs NamesFields, and the two test helpers; all exist and fit.
- plan-fit: Streams::new errors on more than 8 names rather than truncating, so D7 needs its own truncation before calling it; not a finding, the design names the walk keeping the first 8.
- plan-fit: The test helper rule() in crates/mu-cli/tests/support/mod.rs still emits [[rules]]; the plan reuses it, so it must change with D2.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: An id in `disable` never removes an entry of the other kind."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test gives a `disable` list of global.toml an id of the other kind, so I6 is untested on the separate path of D10. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D9: Rules and scripts have separate ids, and `disable` is a table"],"holds both lists and refuses an unknown field, as `NamesFields` does"] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | The plan does not name the `table` guard for `disable`, and no planned case fails without it. A derived struct also reads an array, so `disable = []` or `disable = [["a"], ["b"]]` can load with no error. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A capture can span several lines"],"A match whose names are all bad SHALL start no capture."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test has a rule with `until` whose match gives one bad name and one good name, the other side of the edge `all bad`. |
| R-4 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"The files of one directory have unique names, so a script id cannot repeat there."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.76 | D2 removes check_ids because file names are unique, but the scripts of a built-in type come from a constant list with no files, and check_ids is the one check that refuses a repeated id there. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If a file has two bad fields, the error names the first one in the file."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | The proposal says that the error names the first bad field of the file. That holds only for a wrong type or an unknown field: the value checks run in a fixed order, today and after preserve_order. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"because a layer error never quotes the file"] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | D2 gives as its reason that a layer error never quotes the file. At head, an error outside the table login keeps the serde message, which can quote a value, and a refused stream name is quoted too. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","2. The table of a rule"],"Change `show_output_parses_back` to unique ids, and compare the order of the ids too."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.83 | I5 claims the same order, but task 2.1 asks only for unique ids. Ids from a `btree_map` or `btree_set`, as the generators use today, come in alphabetical order, so the test passes even if the output or the parse sorts them. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: Each line has 1 to 8 streams, with no name twice."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.72 | I1 names only `each_line_holds_the_model`, and the task does not say that its generator passes 8 different names. With small sets of streams the model never reaches the upper edge of I1. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: The global layer disables what a built-in type holds"],"An entry with that id in another layer SHALL still run."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | No scenario and no line of `Not covered` says what happens when global.toml disables a built-in id and the global layer itself holds an entry with that id. The spec says only `another layer`. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"The result of that match SHALL stand for its line."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No scenario and no planned test has a slow match of a rule with `stop = true`, for `pattern` or for `until`. The rule goes off on that line, and its `stop` must still hold for it. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error."] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.73 | The proposal states an error when a game disables a built-in id that global.toml already disabled. No scenario, no planned test and no line of `Not covered` holds this input. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The resolver sorts the rules by the order of the check"],"The group is 0 for a character, a plugin, a game and a user type"] | fixed | 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.80 | D3 gives a plugin layer a place in the order of the check, but the spec, the model of task 4.1 and `Not covered` leave the plugin out. |
