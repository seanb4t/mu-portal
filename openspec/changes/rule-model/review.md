---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-12T16:42:28+00:00
head: 53e5b974a8305bd6f0d51f4882d56c3a9bff7cd8
round: 2
next_id: 15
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
| R-13 | verify | blocker | in-change | ver-1.1: Task 6.2 is not done: "Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." It is not this review and not the archive, so the exception for open tasks does not hold for it.; ver-3.1: Task 6.2 is not done. It is neither this review nor the archive, so the exception for an open task does not cover it. The operation guidance of apply.json puts it after this review passes. | tasks.md > 6. The whole change — "6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.1: Run the suite review, triage its findings, run `mise run check` and tick 6.2. The project guidance puts this step after a passed implementation review, so the operator can also defer this row until then. No code change is asked.; ver-3.1: Run `/sb:suite-review` on the branch, triage its findings, run `mise run check`, and tick task 6.2. If the order of the workflow holds it until this review passes, record that as the disposition. |  |  | unmet-requirement |
| R-14 | verify | blocker | in-change | ver-2.1: Task 6.2 is not done: the suite review of the branch has no record of a run, and it is neither this review nor the archive.; ver-4.1: Task 6.2 is not done: the suite review of the branch has not run. Its step is not this review, so the exception for an open task does not hold. The operation guidance of apply.json puts it after this review passes.; ver-5.1: Task 6.2 is not done. Its step is the suite review of the branch, which is neither this review nor the archive. The project guidance puts it after this review passes, so its order is right and only the work is open.; ver-6.1: Task 6.2 is not done: the suite review of the branch has not run. The operation guidance in apply.json puts it after this review passes, so its place in the order explains the open box. | tasks.md > 6. The whole change — "- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-2.1: Run the suite review on the branch, fix or triage its blocker and major findings, run `mise run check`, and tick task 6.2.; ver-4.1: Run the suite review after this review, fix or triage its findings, run `mise run check`, and tick task 6.2 before the archive. No code change is asked here.; ver-5.1: Run `/sb:suite-review` on the branch, fix or triage each blocker and major finding, run `mise run check`, and then tick task 6.2.; ver-6.1: Run the suite review of task 6.2 after this review and before the pull request, and tick its box. No code change is needed for this finding. |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 494fbf61b88354d193c27e04491f9e4105f46aae | d34ee18fbbb8c0131034108c0224697c5912ecd768142de29001065b04ce87f4 | 090ea504b93e | approve-with-notes | 12 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 53e5b974a8305bd6f0d51f4882d56c3a9bff7cd8 | 58d9fb1a2936e4c42c4aa2cfb3e9148488ca6bb12b4b65158b5d935ac24257ad | 57397f643225 | changes-requested | 2 | 0 | 0 | 12 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A rule is a match part and actions | MET | crates/mu-core/src/rules.rs:183 — "if !table.keys().any(\|key\| ACTIONS.contains(&key.as_str())) {"; crates/mu-core/src/rules.rs:187 — "return Err(field_error(id, key, "is not a field of a rule"));"; crates/mu-core/src/world/check.rs:327 — "crate::rules::Rule::compile(id, table)?;"; crates/mu-cli/tests/world_config.rs:1404 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.chan.id"]);"; crates/mu-cli/tests/world_config.rs:1836 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "colour"]);"; crates/mu-cli/tests/world_config.rs:1842 — "fails_naming(&config.list(), &["games/alpha.toml", "chan", "pattern"]);" |  | 2 |
| A stream name comes from a template | MET | crates/mu-core/src/rules.rs:255 — "bad.get_or_insert((lower, reason));"; crates/mu-core/src/rules.rs:647 — "if streams.contains(&name) {"; crates/mu-cli/tests/world_config.rs:2355 — "assert_eq!(stdout(&output), "chat\\t[Role Play] hi\\n");"; crates/mu-cli/tests/world_config.rs:2374 — "assert_eq!(stdout(&output), "bob\\t[Role Play] Bob waves\\n");" |  | 2 |
| A capture can span several lines | MET | crates/mu-core/src/rules.rs:627 — "if until.is_some() && *lines > 1 && !all_bad && !self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:612 — "if ended \|\| full \|\| self.matches.is_off(&rule.id) {"; crates/mu-cli/tests/world_config.rs:2436 — "assert_eq!(first_fields(&text), ["who", "who,chat", "who", "chat"]);"; crates/mu-cli/tests/world_config.rs:2475 — "["who", "who", "who", "main"]" |  | 2 |
| A capture ends at its line limit | MET | crates/mu-core/src/rules.rs:609 — "let full = capture.count >= *lines;"; crates/mu-cli/tests/world_config.rs:2490 — "["who,log", "who,log", "log", "main"]"; crates/mu-cli/tests/world_config.rs:2561 — "assert_eq!(first_fields(&text), ["who", "who", "main", "who"]);"; crates/mu-cli/tests/world_config.rs:2590 — "(101, true, "main")" |  | 2 |
| A capture ends at a disconnect | MET | crates/mu-core/src/rules.rs:695 — "self.captures.clear();"; crates/mu-core/src/session.rs:988 — "self.route.reset();"; crates/mu-cli/tests/journal.rs:443 — "assert_eq!((who, hi), (vec!["who".to_owned()], vec!["main".to_owned()]));"; crates/mu-cli/tests/journal.rs:453 — "vec!["who".to_owned(), "log".to_owned()]," |  | 2 |
| A slow rule is off until the world connects again | MET | crates/mu-core/src/rules.rs:499 — "if timed.took > SLOW_CALL {"; crates/mu-core/src/rules.rs:574 — "if self.matches.is_off(&rule.id) {"; crates/mu-core/src/rules.rs:1491 — "[line("slow,rest", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1505 — "[line("slow", &[ErrorKind::SlowRule]), line("rest", &[])]"; crates/mu-core/src/rules.rs:1545 — "assert!(text.contains("slow") && text.contains("250 ms"), "{text}");"; crates/mu-core/src/rules.rs:1639 — "assert_eq!(out, [line("slow,rest", &[])]);" |  | 2 |
| Each rule that matches applies | MET | crates/mu-core/src/rules.rs:580 — "self.add(&mut errors, &mut streams, rule, names);"; crates/mu-core/src/rules.rs:587 — "streams: Streams::new(streams).unwrap_or_else(\|_\| Streams::main()),"; crates/mu-cli/tests/world_config.rs:2036 — ""public,chat\\t[Public] hi\\nchat\\t[Help] yo\\n""; crates/mu-cli/tests/world_config.rs:2091 — "assert_eq!(match_lines(&config, &["hi"]), "chat,main,bob\\thi\\n");" |  | 2 |
| The rules run from the character to the built-in type | MET | crates/mu-core/src/world/resolve.rs:414 — "(is_built_in(layer), Reverse(place))"; crates/mu-core/src/world/resolve.rs:452 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; crates/mu-cli/tests/world_config.rs:2116 — ""aria,alpha,one,two,global\\thi\\n""; crates/mu-cli/tests/world_config.rs:2130 — "assert_eq!(match_lines(&config, &["hi"]), "zed,bob,mid\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2149 — "assert_eq!(match_lines(&config, &["hi"]), "ooc,new,chan\\thi\\n");"; crates/mu-core/src/world/resolve.rs:982 — "assert_eq!(ids, ["c", "g", "t"]);" |  | 2 |
| A rule with stop ends the check | MET | crates/mu-core/src/rules.rs:581 — "if rule.stops() {"; crates/mu-core/src/rules.rs:214 — ".ok_or_else(\|\| field_error(id, "stop", "must be true or false"))?;"; crates/mu-cli/tests/world_config.rs:2206 — "assert_eq!(first_fields(&text), ["bob", "pages"]);"; crates/mu-cli/tests/world_config.rs:2219 — "assert_eq!(match_lines(&config, &["hi"]), "a,b\\thi\\n");"; crates/mu-cli/tests/world_config.rs:2229 — "assert_eq!(first_fields(&text), ["main", "chat"]);"; crates/mu-cli/tests/world_config.rs:2256 — ""main\\t[Role Play] hi\\n""; crates/mu-cli/tests/world_config.rs:2269 — "fails_naming(&config.list(), &["games/alpha.toml", "rules.bob.stop"]);" |  | 2 |
| Several captures can run at one time | MET | crates/mu-core/src/rules.rs:539 — "captures: BTreeMap<String, Capture>,"; crates/mu-core/src/rules.rs:613 — "self.captures.remove(&rule.id);"; crates/mu-cli/tests/world_config.rs:2502 — "["log", "who,log", "who,log", "who,log", "log", "log", "main"]"; crates/mu-core/src/rules.rs:1175 — "["who", "who,log", "who,log", "who", "who", "main"]" |  | 2 |
| A stop holds for the lines of a capture | MET | crates/mu-core/src/rules.rs:607 — "capture.count += 1;"; crates/mu-core/src/rules.rs:581 — "if rule.stops() {"; crates/mu-cli/tests/world_config.rs:2513 — "["who", "who", "who", "chat"]"; crates/mu-cli/tests/world_config.rs:2524 — "["main", "main", "main", "chat"]"; crates/mu-cli/tests/world_config.rs:2538 — "["who", "chat", "who", "main"]"; crates/mu-cli/tests/world_config.rs:2550 — "["who", "fin", "who"]" |  | 2 |
| A line has at most 8 streams | MET | crates/mu-core/src/rules.rs:650 — "if streams.len() == STREAMS_MAX {"; crates/mu-core/src/rules.rs:657 — ".report(errors, &rule.id, ErrorKind::TooManyStreams, text);"; crates/mu-cli/tests/world_config.rs:2180 — "lines.len() == 1 && lines[0].contains("rule b") && lines[0].contains("`s9`"),"; crates/mu-cli/tests/world_config.rs:2190 — "("s1,s2,s3,s4,s5,s6,s7,s8\\thi\\n", "")"; crates/mu-core/src/rules.rs:1138 — "vec![line(FULL, &[ErrorKind::TooManyStreams])]" |  | 2 |
| A layer turns a command script off or replaces it | MET | crates/mu-core/src/world/resolve.rs:469 — "&fields.disable.scripts,"; crates/mu-core/src/world/resolve.rs:485 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_input.rs:954 — "["p Bob=hi", "whisper Bob = hi"]"; crates/mu-cli/tests/world_input.rs:990 — "[r"\\\\ hi", r"\\\\ hi", "emit hi"]"; crates/mu-cli/tests/world_input.rs:1000 — "assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);" |  | 2 |
| A script error names its kind | MET | crates/mu-core/src/rules.rs:336 — "Self::TooManyStreams => "too-many-streams","; crates/mu-core/src/rules.rs:657 — ".report(errors, &rule.id, ErrorKind::TooManyStreams, text);"; crates/mu-core/src/session.rs:1470 — "self.script_error(error.kind.name(), &error.text, 0).await?;"; crates/mu-core/src/session.rs:850 — "mu.script.error.kind = kind,"; crates/mu-core/src/session.rs:1556 — "self.script_error("line-break", LINE_BREAK_ERROR, depth)"; crates/mu-core/src/session.rs:927 — "Note::Error { kind, text } => self.script_error(kind.name(), &text, depth).await?,"; crates/mu-cli/tests/telemetry_engine.rs:587 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1));"; crates/mu-cli/tests/telemetry_engine.rs:606 — ""too-many-streams","; crates/mu-cli/tests/telemetry_engine.rs:529 — "("mu.script.error.kind", "line-break")"; crates/mu-cli/tests/telemetry_engine.rs:571 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1), "{kind}");"; crates/mu-core/src/rules.rs:1295 — ""too-many-streams"," |  | 2 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:444 — "if rules[old].0 < check_place {"; crates/mu-core/src/world/resolve.rs:485 — "Some((_, old)) => *old = script,"; crates/mu-cli/tests/world_config.rs:1333 — "assert_eq!(ids(&text, "rules"), ["hl-aria", "hl-ooc", "hl-page"]);"; crates/mu-core/src/world/resolve.rs:991 — "[("page".to_owned(), "global.toml".to_owned())]"; crates/mu-cli/tests/world_input.rs:444 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");" |  | 2 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:282 — "rules: toml::Table,"; crates/mu-core/src/world/layer.rs:283 — "#[serde(default, deserialize_with = "table")]"; crates/mu-cli/tests/world_config.rs:1410 — "fails_naming(&config.list(), &["games/alpha.toml", "rules: "]);"; crates/mu-cli/tests/world_config.rs:1458 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 2 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/builtin.rs:94 — "layer.fields.scripts = built_in"; crates/mu-core/src/world/resolve.rs:480 — "origin => origin.clone(),"; crates/mu-core/src/world/resolve.rs:908 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:920 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1708 — "("mux-whisper".to_owned(), "built-in tinymux".to_owned())," |  | 2 |
| Rules and scripts have separate ids | MET | crates/mu-core/src/world/resolve.rs:315 — "let rules = accumulate_rules(chain)?;"; crates/mu-core/src/world/parse.rs:49 — ".map_err(\|error\| ConfigError::new(at(place, text, error.span()), error.message()))?;"; crates/mu-cli/tests/world_config.rs:1531 — "("hi!\\n".to_owned(), "chat\\thi\\n".to_owned())"; crates/mu-cli/tests/world_config.rs:1510 — "fails_naming(&config.list(), &["games/alpha.toml:5:"]);" |  | 2 |
| Disable names rules and scripts apart | MET | crates/mu-core/src/world/resolve.rs:362 — "format!("{id} names no inherited entry of this kind"),"; crates/mu-core/src/world/layer.rs:163 — "pub struct DisableFields {"; crates/mu-cli/tests/world_config.rs:1432 — "assert_eq!(ids(&text, "rules"), [] as [&str; 0]);"; crates/mu-cli/tests/world_config.rs:1445 — "fails_naming(&config.list(), &[aria, "disable.scripts", "page"]);" |  | 2 |
| The global layer disables what a built-in type holds | MET | crates/mu-core/src/world/resolve.rs:118 — "check_global_disable(global, built_in)?;"; crates/mu-core/src/world/resolve.rs:435 — "if is_built_in(layer) && off.contains(id) {"; crates/mu-core/src/world/resolve.rs:473 — "if is_built_in(layer) && off.contains(&file.id) {"; crates/mu-core/src/world/resolve.rs:968 — "assert_eq!(rule_sources(&world.rules), []);"; crates/mu-cli/tests/world_input.rs:965 — "assert_eq!(lines_of(&no_page_script(), &["p Bob=hi"]), ["p Bob=hi"]);"; crates/mu-cli/tests/world_config.rs:1482 — "&["global.toml", "disable.scripts", "mux-pgae"]," |  | 2 |
| Show lists the rules of a world in the order of the check | MET | crates/mu-cli/src/world.rs:560 — "let rule = toml::Table::from_iter([(entry.id.clone(), entry.table.clone().into())]);"; crates/mu-cli/src/world.rs:579 — "Ok(format!("\\n# {origin}\\n{body}"))"; crates/mu-core/src/world/resolve.rs:452 — "rules.sort_by_key(\|(check_place, _)\| *check_place);"; crates/mu-cli/tests/world_config.rs:1343 — "assert_eq!(ids(&text, "rules"), ["aria", "ooc", "zed", "bob"]);"; crates/mu-cli/tests/world_config.rs:1352 — "lines.windows(2).any(\|pair\| pair == [source, rule])," |  | 2 |
| A pass changes only the scripts | MET | crates/mu-server/src/store.rs:1224 — ".filter(\|world\| applied.contains_key(&world.id))"; crates/mu-server/src/store.rs:865 — "let _ = portal.set_hooks(&world.id, Some(load.hooks.clone()), load.notes, true);"; crates/mu-core/src/world/resolve.rs:469 — "&fields.disable.scripts,"; crates/mu-cli/tests/script_watch.rs:400 — "assert_eq!(lines, ["alpha/aria: changed, applies at the next connect"]);"; crates/mu-cli/tests/script_watch.rs:413 — "assert_eq!(ids, [ARIA]);"; crates/mu-cli/tests/script_watch.rs:431 — "assert_eq!(game_gets(&session, &game, ARIA, "hi").await, "hi?");" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A rule with a stream loads | crates/mu-cli/tests/world_config.rs: a_rule_with_a_stream_loads | covered | pass | 2 |
| An unknown field | crates/mu-cli/tests/world_config.rs: a_rule_with_an_unknown_field | covered | pass | 2 |
| A rule with no action | crates/mu-cli/tests/world_config.rs: a_rule_with_no_action | covered | pass | 2 |
| An action with no pattern | crates/mu-cli/tests/world_config.rs: an_action_with_no_pattern | covered | pass | 2 |
| A field id in a rule | crates/mu-cli/tests/world_config.rs: a_field_id_in_a_rule | covered | pass | 2 |
| One stream for each channel | crates/mu-cli/tests/world_config.rs: one_stream_for_each_channel | covered | pass | 2 |
| A name from a capture that is not valid | crates/mu-cli/tests/world_config.rs: a_name_from_a_capture_that_is_not_valid | covered | pass | 2 |
| A line in two streams | crates/mu-cli/tests/world_config.rs: a_line_in_two_streams | covered | pass | 2 |
| A bad name beside a good name of the rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name | covered | pass | 2 |
| A bad name beside the stream of another rule | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_another_rule | covered | pass | 2 |
| A WHO list | crates/mu-cli/tests/world_config.rs: a_who_list | covered | pass | 2 |
| A line that starts and could end | crates/mu-cli/tests/world_config.rs: a_line_that_starts_and_could_end | covered | pass | 2 |
| Another rule during a capture | crates/mu-cli/tests/world_config.rs: another_rule_during_a_capture | covered | pass | 2 |
| A bad name starts no capture | crates/mu-cli/tests/world_config.rs: a_bad_name_starts_no_capture | covered | pass | 2 |
| A bad name beside a good name starts a capture | crates/mu-cli/tests/world_config.rs: a_bad_name_beside_a_good_name_starts_a_capture | covered | pass | 2 |
| A capture that never sees its end | crates/mu-cli/tests/world_config.rs: a_capture_that_never_sees_its_end | covered | pass | 2 |
| A capture of one line | crates/mu-cli/tests/world_config.rs: a_capture_of_one_line | covered | pass | 2 |
| The default limit | crates/mu-cli/tests/world_config.rs: the_default_limit | covered | pass | 2 |
| Two captures with their own limits | crates/mu-cli/tests/world_config.rs: two_captures_with_their_own_limits | covered | pass | 2 |
| A drop during a capture | crates/mu-cli/tests/journal.rs: a_drop_during_a_capture | covered | pass | 2 |
| A drop during two captures | crates/mu-cli/tests/journal.rs: a_drop_during_two_captures | covered | pass | 2 |
| A slow pattern | crates/mu-core/src/rules.rs: a_slow_pattern, the_text_of_a_slow_rule | covered | pass | 2 |
| A slow pattern with no match | crates/mu-core/src/rules.rs: a_slow_pattern_with_no_match_tries_the_next_rule | covered | pass | 2 |
| A slow match that ends at the backtrack limit | crates/mu-core/src/rules.rs: a_slow_backtrack_limit_turns_the_rule_off | covered | pass | 2 |
| A slow pattern with a bad name | crates/mu-core/src/rules.rs: a_slow_pattern_with_a_bad_name | covered | pass | 2 |
| A match of exactly 250 ms | crates/mu-core/src/rules.rs: the_slow_limit_is_above_250_ms | covered | pass | 2 |
| A connect turns the rule on again | crates/mu-core/src/rules.rs: a_connect_turns_the_rule_on_again | covered | pass | 2 |
| A slow pattern starts no capture | crates/mu-core/src/rules.rs: a_slow_pattern_starts_no_capture | covered | pass | 2 |
| A slow until ends the capture | crates/mu-core/src/rules.rs: a_slow_until_ends_the_capture | covered | pass | 2 |
| A slow rule with stop | crates/mu-core/src/rules.rs: a_slow_rule_with_stop | covered | pass | 2 |
| Two rules match | crates/mu-cli/tests/world_config.rs: two_rules_match | covered | pass | 2 |
| A character rule and a global rule | crates/mu-cli/tests/world_config.rs: a_character_rule_and_a_global_rule | covered | pass | 2 |
| No match | crates/mu-cli/tests/world_config.rs: no_match | covered | pass | 2 |
| A rule that names main | crates/mu-cli/tests/world_config.rs: a_rule_that_names_main | covered | pass | 2 |
| Two rules name one stream | crates/mu-cli/tests/world_config.rs: two_rules_name_one_stream | covered | pass | 2 |
| A rule in each layer | crates/mu-cli/tests/world_config.rs: a_rule_in_each_layer | covered | pass | 2 |
| The order of a file | crates/mu-cli/tests/world_config.rs: the_order_of_a_file | covered | pass | 2 |
| A rule that replaces an inherited rule | crates/mu-cli/tests/world_config.rs: a_rule_that_replaces_an_inherited_rule | covered | pass | 2 |
| A rule of a built-in type | crates/mu-core/src/world/resolve.rs: a_rule_of_a_built_in_type_is_last | covered | pass | 2 |
| A stop of a character rule | crates/mu-cli/tests/world_config.rs: a_stop_of_a_character_rule | covered | pass | 2 |
| The rules before a stop | crates/mu-cli/tests/world_config.rs: the_rules_before_a_stop | covered | pass | 2 |
| A stop with no stream | crates/mu-cli/tests/world_config.rs: a_stop_with_no_stream | covered | pass | 2 |
| A stop of false | crates/mu-cli/tests/world_config.rs: a_stop_of_false | covered | pass | 2 |
| A stop after a bad name | crates/mu-cli/tests/world_config.rs: a_stop_after_a_bad_name | covered | pass | 2 |
| A stop that is not a boolean | crates/mu-cli/tests/world_config.rs: a_stop_that_is_not_a_boolean | covered | pass | 2 |
| Two captures that overlap | crates/mu-cli/tests/world_config.rs: two_captures_that_overlap | covered | pass | 2 |
| A capture with stop | crates/mu-cli/tests/world_config.rs: a_capture_with_stop | covered | pass | 2 |
| A capture with stop and no stream | crates/mu-cli/tests/world_config.rs: a_capture_with_stop_and_no_stream | covered | pass | 2 |
| A line that a capture does not see | crates/mu-cli/tests/world_config.rs: a_line_that_a_capture_does_not_see | covered | pass | 2 |
| An end that a capture does not see | crates/mu-cli/tests/world_config.rs: an_end_that_a_capture_does_not_see | covered | pass | 2 |
| Ten streams of two rules | crates/mu-cli/tests/world_config.rs: ten_streams_of_two_rules | covered | pass | 2 |
| Eight streams and a name twice | crates/mu-cli/tests/world_config.rs: eight_streams_and_a_name_twice | covered | pass | 2 |
| A game turns the page script off | crates/mu-cli/tests/world_input.rs: a_game_turns_the_page_script_off | covered | pass | 2 |
| A game replaces the emit script | crates/mu-cli/tests/world_input.rs: a_game_replaces_the_emit_script | covered | pass | 2 |
| A PennMUSH game replaces the emit script of TinyMUX | crates/mu-cli/tests/world_input.rs: a_pennmush_game_replaces_the_emit_script_of_tinymux | covered | pass | 2 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | pass | 2 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | pass | 2 |
| Each kind of a Lua script error | crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error | covered | pass | 2 |
| A line with too many streams | crates/mu-cli/tests/telemetry_engine.rs: too_many_streams_names_its_kind | covered | pass | 2 |
| Entries from each layer | crates/mu-cli/tests/world_config.rs: entries_from_each_layer | covered | pass | 2 |
| A layer disables an inherited rule | crates/mu-cli/tests/world_config.rs: layer_disables_an_inherited_rule | covered | pass | 2 |
| A layer replaces an inherited rule | crates/mu-cli/tests/world_config.rs: layer_replaces_an_inherited_rule | covered | pass | 2 |
| An entry with no id | crates/mu-cli/tests/world_config.rs: entry_with_no_id | covered | pass | 2 |
| A disable with no target | crates/mu-cli/tests/world_config.rs: disable_with_no_target | covered | pass | 2 |
| A layer disables an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_disables_an_inherited_script | covered | pass | 2 |
| A layer replaces an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_replaces_an_inherited_script | covered | pass | 2 |
| A rule of global.toml with the id of a built-in rule | crates/mu-core/src/world/resolve.rs: a_global_rule_replaces_a_built_in_rule | covered | pass | 2 |
| A game disables a rule that two layers hold | crates/mu-core/src/world/resolve.rs: a_game_disables_a_rule_of_two_layers | covered | pass | 2 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 2 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 2 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 2 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 2 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 2 |
| An array of rules | crates/mu-cli/tests/world_config.rs: an_array_of_rules | covered | pass | 2 |
| A wrong disable table | crates/mu-cli/tests/world_config.rs: a_wrong_disable_table | covered | pass | 2 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 2 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 2 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 2 |
| A rule and a script with the same id | crates/mu-cli/tests/world_config.rs: a_rule_and_a_script_with_the_same_id | covered | pass | 2 |
| A rule id twice in one file | crates/mu-cli/tests/world_config.rs: id_twice_in_one_layer | covered | pass | 2 |
| A disable of the rule keeps the script | crates/mu-cli/tests/world_config.rs: a_disable_of_the_rule_keeps_the_script | covered | pass | 2 |
| An id of the other kind | crates/mu-cli/tests/world_config.rs: an_id_of_the_other_kind | covered | pass | 2 |
| A built-in script off for each world | crates/mu-cli/tests/world_input.rs: a_built_in_script_off_for_each_world | covered | pass | 2 |
| A world without the disabled script | crates/mu-cli/tests/world_config.rs: a_world_without_the_disabled_script | covered | pass | 2 |
| A script of the game with the disabled id | crates/mu-cli/tests/world_input.rs: a_game_script_with_the_disabled_id | covered | pass | 2 |
| A built-in rule off for each world | crates/mu-core/src/world/resolve.rs: the_global_layer_disables_a_built_in_rule | covered | pass | 2 |
| A rule of global.toml with the id that it disables | crates/mu-core/src/world/resolve.rs: a_global_disable_keeps_the_global_entry | covered | pass | 2 |
| A game disables the script again | crates/mu-cli/tests/world_config.rs: a_second_disable_of_a_built_in_script | covered | pass | 2 |
| An id of the other kind in global.toml | crates/mu-cli/tests/world_config.rs: a_global_disable_of_the_other_kind | covered | pass | 2 |
| An id that no built-in type holds | crates/mu-cli/tests/world_config.rs: a_global_disable_that_no_built_in_type_holds | covered | pass | 2 |
| The rules of three layers | crates/mu-cli/tests/world_config.rs: show_lists_the_rules_in_the_order_of_the_check | covered | pass | 2 |
| A changed field waits for the reload | crates/mu-cli/tests/script_watch.rs: a_changed_field_waits_for_the_reload | covered | pass | 2 |
| A new world waits for the reload | crates/mu-cli/tests/script_watch.rs: a_new_world_waits_for_the_reload | covered | pass | 2 |
| A disable of the TOML file applies with the saved script | crates/mu-cli/tests/script_watch.rs: a_disable_of_the_toml_file_applies_with_the_saved_script | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/disable/) or test(/built_in/) or test(/accumulation_matches_a_model/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/resolve::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/stop/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/capture/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --test telemetry_engine --locked`
- exit 0: `openspec validate rule-model --strict`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_drop_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_drop_during_two_captures)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_changed_field_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_disable_of_the_toml_file_applies_with_the_saved_script)'`
- exit 0: `cargo nextest run -p mu-cli --test script_watch --locked -E 'test(=a_new_world_waits_for_the_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=each_kind_of_a_lua_script_error)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=hook_line_break_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=rule_error_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=too_many_streams_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_a_good_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_a_good_name_starts_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_beside_another_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_of_one_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_that_never_sees_its_end)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_with_stop)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_capture_with_stop_and_no_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_rule_and_a_global_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_disable_of_the_rule_keeps_the_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_field_id_in_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_global_disable_of_the_other_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_global_disable_that_no_built_in_type_holds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keepalive_command_is_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_in_two_streams)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_that_a_capture_does_not_see)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_line_that_starts_and_could_end)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_name_from_a_capture_that_is_not_valid)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_and_a_script_with_the_same_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_in_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_names_main)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_that_replaces_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_a_stream_loads)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_an_unknown_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_rule_with_no_action)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_second_disable_of_a_built_in_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_after_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_a_character_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_of_false)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_that_is_not_a_boolean)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_stop_with_no_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_who_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_world_without_the_disabled_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_disable_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_action_with_no_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_array_of_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_end_that_a_capture_does_not_see)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_id_of_the_other_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=another_rule_during_a_capture)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=disable_with_no_target)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=eight_streams_and_a_name_twice)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entries_from_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entry_with_no_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=id_twice_in_one_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_disables_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_replaces_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_match)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=one_stream_for_each_channel)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=show_lists_the_rules_in_the_order_of_the_check)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=ten_streams_of_two_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_default_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_order_of_a_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_rules_before_a_stop)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_shipped_scripts_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_captures_that_overlap)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_captures_with_their_own_limits)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_match)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=two_rules_name_one_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_built_in_script_off_for_each_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_replaces_the_emit_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_script_with_the_disabled_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_turns_the_page_script_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_disables_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_replaces_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pennmush_game_replaces_the_emit_script_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_connect_turns_the_rule_on_again)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_backtrack_limit_turns_the_rule_off)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_starts_no_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_pattern_with_no_match_tries_the_next_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_rule_with_stop)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::a_slow_until_ends_the_capture)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_slow_limit_is_above_250_ms)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=rules::tests::the_text_of_a_slow_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_character_disables_the_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_game_disables_a_rule_of_two_layers)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_global_disable_keeps_the_global_entry)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_global_rule_replaces_a_built_in_rule)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_rule_of_a_built_in_type_is_last)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::the_global_layer_disables_a_built_in_rule)'`

## Dropped

None.

## Lens notes

- verify: Task 6.1 is also open. Its one step is this review, so it has no finding.
- verify: The tests of the slow rules compare the kind of each error. The text with the rule name and `250 ms` is asserted one time, in the_text_of_a_slow_rule, and one format call in MatchGuard::judge makes it for `pattern` and for `until`.
- verify: Task 6.1 is open too, but its step is this review, so it gets no finding.
- verify: The invariants I1, I2 and I3 hold in crates/mu-core/src/rules.rs, and I4 and I6 in crates/mu-core/src/world/resolve.rs. Each named test exists and can fail. The model of each_line_holds_the_model computes its own result and does not call the code under test.
- verify: The statement of D6 that the rules of a session never change holds: session.rs takes the settings of a replace only with the world down, and RuleState::reset runs before the next line.
- verify: The guide configuration.md states the order of the rules in two numbered lists, in the sections 'Rules, scripts and disable' and 'Line rules'. Both are correct at head.
- verify: The type `evennia` ships no `mux-emit`, so the scenario "A game replaces the emit script" adds a script and replaces none. The PennMUSH scenario is the one that proves the replacement.
- verify: No one test runs a real Lua script up to the metric. The chain is proved in two halves, the note of a call in lua.rs and the metric of a note in telemetry_engine.rs. This change touches neither half.
- verify: This batch also read the matcher, the resolver, the layer checks and the render of mu world show at head, and found no defect there. It did not grade the requirements of the other batches or read their tests in full.
- verify: This batch read the resolver, the layer checks, the parse, the render of `mu world show`, and their tests. The matcher (D4 to D8) and its tests belong to the requirements of the other batches.
- verify: Task 6.1 is this review, so it gets no finding. Task 6.2 is open and is ver-1; each batch can report the same task.
- verify: The change touches this requirement only through the form of `disable`. The pass itself, in crates/mu-server/src/store.rs and crates/mu-server/src/watch.rs, is not in the diff.
- verify: The test of the disable scenario can fail for its reason: if the pass ignored `disable.scripts`, the script `a` would still add `!`, and the game would get `hi!?`.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: An id in `disable` never removes an entry of the other kind."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test gives a `disable` list of global.toml an id of the other kind, so I6 is untested on the separate path of D10. |
| R-2 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D9: Rules and scripts have separate ids, and `disable` is a table"],"holds both lists and refuses an unknown field, as `NamesFields` does"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | The plan does not name the `table` guard for `disable`, and no planned case fails without it. A derived struct also reads an array, so `disable = []` or `disable = [["a"], ["b"]]` can load with no error. |
| R-3 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A capture can span several lines"],"A match whose names are all bad SHALL start no capture."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No planned test has a rule with `until` whose match gives one bad name and one good name, the other side of the edge `all bad`. |
| R-4 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"The files of one directory have unique names, so a script id cannot repeat there."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.76 | D2 removes check_ids because file names are unique, but the scripts of a built-in type come from a constant list with no files, and check_ids is the one check that refuses a repeated id there. |
| R-5 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If a file has two bad fields, the error names the first one in the file."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | The proposal says that the error names the first bad field of the file. That holds only for a wrong type or an unknown field: the value checks run in a fixed order, today and after preserve_order. |
| R-6 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D2: A rule is the table `rules.<id>`"],"because a layer error never quotes the file"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | D2 gives as its reason that a layer error never quotes the file. At head, an error outside the table login keeps the serde message, which can quote a value, and a refused stream name is quoted too. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["tasks.md","2. The table of a rule"],"Change `show_output_parses_back` to unique ids, and compare the order of the ids too."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.83 | I5 claims the same order, but task 2.1 asks only for unique ids. Ids from a `btree_map` or `btree_set`, as the generators use today, come in alphabetical order, so the test passes even if the output or the parse sorts them. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: Each line has 1 to 8 streams, with no name twice."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.72 | I1 names only `each_line_holds_the_model`, and the task does not say that its generator passes 8 different names. With small sets of streams the model never reaches the upper edge of I1. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: The global layer disables what a built-in type holds"],"An entry with that id in another layer SHALL still run."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.75 | No scenario and no line of `Not covered` says what happens when global.toml disables a built-in id and the global layer itself holds an entry with that id. The spec says only `another layer`. |
| R-10 | 1 | 2 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: A slow rule is off until the world connects again"],"The result of that match SHALL stand for its line."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  |  | No scenario and no planned test has a slow match of a rule with `stop = true`, for `pattern` or for `until`. The rule goes off on that line, and its `stop` must still hold for it. |
| R-11 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"If `global.toml` turns a built-in script off, and a game also names it in `disable`, the game has an error."] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.73 | The proposal states an error when a game disables a built-in id that global.toml already disabled. No scenario, no planned test and no line of `Not covered` holds this input. |
| R-12 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D3: The resolver sorts the rules by the order of the check"],"The group is 0 for a character, a plugin, a game and a user type"] | resolved | resolved in round 2 from fixed 39e22fc9f38656de2f29ed17d1ba341b35d5b8e7 | 1 |  | severity? should-fix 0.80 | D3 gives a plugin layer a place in the order of the check, but the spec, the model of task 4.1 and `Not covered` leave the plugin out. |
| R-13 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The whole change"],"6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 7903b995bd8df300519f44e8a011f1406c5d22d3 | 2 |  |  | ver-1.1: Task 6.2 is not done: "Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." It is not this review and not the archive, so the exception for open tasks does not hold for it.; ver-3.1: Task 6.2 is not done. It is neither this review nor the archive, so the exception for an open task does not cover it. The operation guidance of apply.json puts it after this review passes. |
| R-14 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The whole change"],"- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 7903b995bd8df300519f44e8a011f1406c5d22d3 | 2 |  |  | ver-2.1: Task 6.2 is not done: the suite review of the branch has no record of a run, and it is neither this review nor the archive.; ver-4.1: Task 6.2 is not done: the suite review of the branch has not run. Its step is not this review, so the exception for an open task does not hold. The operation guidance of apply.json puts it after this review passes.; ver-5.1: Task 6.2 is not done. Its step is the suite review of the branch, which is neither this review nor the archive. The project guidance puts it after this review passes, so its order is right and only the work is open.; ver-6.1: Task 6.2 is not done: the suite review of the branch has not run. The operation guidance in apply.json puts it after this review passes, so its place in the order explains the open box. |

## Reviewed files

| path | content |
|---|---|
| Cargo.toml | d661d3f413872912ec209a0ced5aa159fa66b1e0 |
| crates/mu-cli/src/world.rs | f5971dd2786f7966424e085068d547b3ca346d9e |
| crates/mu-cli/tests/journal.rs | ec1160b92dc41c9af2690646086c3265d2678714 |
| crates/mu-cli/tests/script_watch.rs | 1b9040ab20a0ddd2e70c24aa822a070da744a9d6 |
| crates/mu-cli/tests/support/mod.rs | f24c66d827dea89d638af5e93de70e7bf1cfda12 |
| crates/mu-cli/tests/telemetry_engine.rs | 07e7f3632afb4c516e64a0830edd9432e8672d6b |
| crates/mu-cli/tests/world_config.rs | f0ed9effe3ec4d655d5da5c64ba8c2c3f4959794 |
| crates/mu-cli/tests/world_input.rs | 4375f2e33eb10b1695e344b09e526bdbaa735385 |
| crates/mu-core/src/player_names.rs | 7a3adde662546865a6b744bab168204f0688773f |
| crates/mu-core/src/rules.rs | b7c38a35712e497d5f9614526cf906acac3e97a2 |
| crates/mu-core/src/world/check.rs | 0edf7833d4b5a4ffa34bffc2be0a0c117dfd20dc |
| crates/mu-core/src/world/layer.rs | 15b69db882c21c0979997596dbc9436552c67f4b |
| crates/mu-core/src/world/mod.rs | dce5c0d9c344c3667990023aa9b57416ae14df13 |
| crates/mu-core/src/world/resolve.rs | 87aaae00943f39928138d728d1fedf8ccea116e5 |
| crates/mu-core/tests/scripts.rs | 2937ce4320e3f685f0f9084110dc9cdfcbed302a |
| crates/mu-core/tests/support/mod.rs | e0289afed09caf3d86e1723f38f7a71a91c34b6c |
| docs/src/content/docs/decisions/lua-scripting.md | 2b27e5be16f178ba1357f847dd99ab3d9c69131e |
| docs/src/content/docs/decisions/telemetry.md | d47a96de9a1f512f9bea439e29e75dd0b536017b |
| docs/src/content/docs/decisions/world-type-profiles.md | f16903fcecb1fa5dc77b68cf8de84f8ead5a6cdb |
| docs/src/content/docs/guides/configuration.md | f3437ad40b8a7dd784618b5d856ff996b6aa8646 |
| docs/src/content/docs/guides/layouts.md | 49525966032b3331bae580b2cc2caf560aa24609 |
| openspec/changes/rule-model/.openspec.yaml | 186c2cd1a256efb03e6815c96ea03b9dce2354a0 |
| openspec/changes/rule-model/clarify.md | 5e45f144e482d5e9f999e0708e3f9257770b9822 |
| openspec/changes/rule-model/design.md | 77a1983bf009bf5407f5701b822d10ee876ccdaa |
| openspec/changes/rule-model/proposal.md | 6958b2056dc7ddc30474a0c308874655984b1308 |
| openspec/changes/rule-model/specs/line-rules/spec.md | 806b3dffd40f1cfd8eccd29b28f84831bb4fdc59 |
| openspec/changes/rule-model/specs/mux-commands/spec.md | 6d8ff4b39df5b224eead3fa216df364edc3b96ab |
| openspec/changes/rule-model/specs/telemetry/spec.md | 78b6899a5cef8c5e85eabf2a2c80dd4b4f0336c6 |
| openspec/changes/rule-model/specs/world-config/spec.md | 49bc675699f511528f683ff32ab502f038639f51 |
| openspec/changes/rule-model/specs/world-sessions/spec.md | c7ca24fb27a3590b9b427cd2e75941a4e06c096a |
| openspec/changes/rule-model/tasks.md | sha256:dc218521608ed1ad02e4ca7b113db1108880c97bd3db79ca1bf4b826c9103add |
| openspec/review.json | absent |

## Plan review (2026-12-12)

Verdict approve-with-notes at head 494fbf61b88354d193c27e04491f9e4105f46aae.

### Findings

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

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
