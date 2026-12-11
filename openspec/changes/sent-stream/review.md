---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-11T19:10:14+00:00
head: 9df01447262f3a515bc59d7841230817a70f1a6e
round: 3
next_id: 21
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
| R-14 | verify | blocker | in-change | ver-1.1: Task 5.2 is not done in apply.json: its box is open at head, though commit f517f755 says it acted on the suite review.; ver-2.1: Task 5.2 is not done in tasks.md at head. The commit 'act on the suite review' suggests the review ran, but the box is not ticked.; ver-6.1: Task 5.2 is not done: its box is open in tasks.md, and apply.json lists it as not done. It is not this review or the archive.; ver-7.1: Task 5.2 is not done in apply.json. It is not this review or the archive. The commit f517f755 acts on a suite review, but the box stays open. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.1: Confirm the suite-review report holds no open blocker, run `mise run check`, and tick task 5.2.; ver-2.1: Confirm that the suite review report holds no open blocker, then tick task 5.2.; ver-6.1: Finish the suite review of the branch, confirm that its report holds no open blocker and that `mise run check` passes, then tick 5.2.; ver-7.1: Finish the suite review of the branch with no open blocker, and tick task 5.2. |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | ver-1.2: Task 5.3 is not done in apply.json: its box is open at head, though the recorded run of `mise run check` exited 0.; ver-6.2: Task 5.3 is not done: its box is open in tasks.md, and apply.json lists it as not done. It is not this review or the archive. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none" | ver-1.2: Run `mise run check` on the branch at the final head and tick task 5.3 when it exits 0.; ver-6.2: Run `mise run check` on the branch at its final commit and tick 5.3 when it exits 0. The controller's run of `mise run check` at this head passed. |  | severity? should-fix 0.61 | unmet-requirement |
| R-16 | verify | blocker | in-change | ver-2.2: Task 5.3 is not done in tasks.md at head, although the recorded run of mise run check exited 0.; ver-7.2: Task 5.3 is not done in apply.json. The recorded run of mise run check exited 0, but the box stays open. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | ver-2.2: Run mise run check at the final head and tick task 5.3 when it exits 0.; ver-7.2: Run mise run check on the branch at the final head and tick task 5.3 when it exits 0. |  | severity? should-fix 0.69 | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'The built-in layouts' is PARTIAL: Five of six scenarios hold with tests that assert their THEN. The only test of An old built-in name asserts lines 1 to 4 of default and not the new fifth line `quiet sent`, so it is weak for this change (ver-1). The code writes the line: builtin.rs holds it and config_verb.rs prints each line of the reply. | review > requirement — "The built-in layouts" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The only test of the scenario An old built-in name asserts four of the five lines of default and never `#   5. quiet sent`. A fallback to default that lost the quiet line in the output of mu config show would pass it. | crates/mu-cli/tests/config_store.rs:1231 — ""#   4. statusline below editor"," | Add "#   5. quiet sent" to the lines that an_old_built_in_name of crates/mu-cli/tests/config_store.rs asserts. |  |  | false-test |
| R-18 | verify | should-fix | in-change | covered row 'The echo in the guide of the client' has no verification run | review > not-run — "The echo in the guide of the client" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | covered row 'The quiet line in the guide of the layouts' has no verification run | review > not-run — "The quiet line in the guide of the layouts" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | bf49d98707cbf253534e7a6330944b4eba5ddab8 | 476fa03281ce81c42e4a2e1508a8336f47b5ea9f25efe056a509fc1923c5a6bf | b5a4a2b5b0a7 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 2a9f334a960f31383de9bc0466d968c072897a25 | b5d586c89c64ff3af6c11436f58a358f0d5f5024869c1ae9027205ffec3956cd | e34dff4380db | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 9df01447262f3a515bc59d7841230817a70f1a6e | 499bdb79220b3817e250a99a4b2d4688f0d0cffa2ba1125b77cbc46f4e6e24ea | dede73211759 | changes-requested | 7 | 0 | 0 | 13 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client names itself to the server | MET | crates/mu-tui/src/config.rs:25 — ".client_config(Kind::Tui.name(), Os::current().name(), device)"; crates/mu-config/src/names.rs:119 — "if cfg!(target_os = "macos") {"; crates/mu-tui/src/update.rs:1981 — "Streams::sent()"; crates/mu-tui/src/update.rs:1993 — "Echo::Hide => return effects,"; crates/mu-cli/tests/client.rs:1084 — "let config = sent_dir("").file(path, "echo = \\"hide\\"\\n");"; crates/mu-cli/tests/client.rs:1087 — "assert!(!has_echo(&client), "{:?}", client.rows());"; crates/mu-cli/tests/client.rs:1056 — "sent.iter().any(\|row\| row.starts_with("> "))" |  | 3 |
| The guide of the client names the stream of the echo | MET | docs/src/content/docs/guides/client.md:107 — "## The echo line"; docs/src/content/docs/guides/client.md:109 — "The echo line is in the stream `sent`. The output `main` does not show it, and the layout `default` shows it in no pane."; docs/src/content/docs/guides/client.md:109 — "for example with the line `output as sent right of main`."; design.md > What enforces each rule — ""The guide of the client names the stream of the echo": review alone, because no test reads the prose of a page." |  | 3 |
| The echo field sets the echo line | MET | crates/mu-tui/src/update.rs:1980 — "let streams = if event.source.as_known() == Some(Source::SOURCE_PLAYER) {"; crates/mu-tui/src/update.rs:1981 — "Streams::sent()"; crates/mu-tui/src/update.rs:1992 — "Echo::Dim => vec![(0, Style::default().add_modifier(Modifier::DIM))],"; crates/mu-tui/src/update.rs:1993 — "Echo::Hide => return effects,"; crates/mu-cli/tests/client.rs:1063 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);"; crates/mu-cli/tests/client.rs:1071 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [false; 7]);"; crates/mu-cli/tests/client.rs:1079 — "assert!(!has_echo(&client), "{:?}", client.rows());"; crates/mu-cli/tests/client.rs:1052 — "sent.first().is_some_and(\|row\| row.trim() == "[sent]"),"; crates/mu-tui/tests/app.rs:2617 — "assert_eq!(sent_rows(&mut app), Vec::<String>::new());"; crates/mu-tui/tests/update.rs:2292 — "screen.contains("You say, \\"hello\\"") && !screen.contains("sent"),"; crates/mu-cli/tests/config_store.rs:1059 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "echo"]);" |  | 3 |
| A layout names its quiet streams | MET | crates/mu-config/src/layout/mod.rs:148 — "Line::Quiet(_) if index != last => {"; crates/mu-config/src/layout/mod.rs:214 — "&& quiet.to_string().chars().count() > LINE_MAX"; crates/mu-config/src/layout/parse.rs:359 — "checked(text)?;"; crates/mu-config/src/stream.rs:264 — "if patterns.iter().all(Pattern::excludes) {"; crates/mu-cli/tests/layout.rs:438 — "&["output", "quiet sent", "editor below main"],"; crates/mu-config/tests/layout.rs:2009 — "assert!(text.contains("line 3") && text.contains("256"), "{text}");" |  | 3 |
| A quiet stream gets no notice | MET | crates/mu-tui/src/update.rs:2029 — "let layout = model.layout_of(Some(&id));"; crates/mu-tui/src/update.rs:2030 — "missing.retain(\|stream\| !layout.is_quiet(stream));"; crates/mu-tui/tests/update.rs:2312 — "assert_eq!(hints_of(&mut model, "alpha/aria", "other"), 1);"; crates/mu-tui/tests/update.rs:2334 — "(false, 1)" |  | 3 |
| The guide of the layouts describes the quiet line | MET | docs/src/content/docs/guides/layouts.md:70 — "5. quiet sent"; docs/src/content/docs/guides/layouts.md:271 — "The `quiet` line comes after at least one block line, and it is the last line. So a plan holds at most one."; docs/src/content/docs/guides/layouts.md:285 — ""output as sent right of main","; design.md > What enforces each rule — ""The guide of the layouts describes the quiet line" and "The guide of the client names the stream of the echo": review a" |  | 3 |
| An output shows the lines of its id | MET | crates/mu-tui/src/update.rs:1981 — "Streams::sent()"; crates/mu-config/src/stream.rs:327 — "vec![Pattern::exactly(MAIN), Pattern::exactly(NOTICES)]"; crates/mu-tui/tests/app.rs:2700 — "assert!(!main.iter().any(\|row\| row.starts_with("> ")), "{main:?}");"; crates/mu-tui/tests/app.rs:3134 — "assert!(notice_lines(&main).is_empty(), "{main:?}");" |  | 3 |
| A layout is a plan of numbered lines | MET | crates/mu-config/src/layout/mod.rs:257 — ".chain(self.quiet.clone().map(Line::Quiet))"; crates/mu-config/src/layout/builtin.rs:35 — ""quiet sent","; crates/mu-cli/tests/layout.rs:160 — ""5. quiet sent","; crates/mu-cli/tests/client.rs:1699 — "assert_eq!(column_of(&client, 3, "│"), Some(41));" |  | 3 |
| A plan that mu writes again gives the same screen | MET | crates/mu-config/src/layout/mod.rs:316 — "self.with_steps(write::plan(&self.tree))"; crates/mu-config/src/layout/mod.rs:321 — "Self::from_plan(steps, self.quiet.clone())"; crates/mu-config/tests/layout.rs:220 — "prop_assert_eq!(written.tree(), layout.tree(), "{:?} -> {:?}", layout.lines(), written.lines());"; crates/mu-config/tests/layout.rs:221 — "prop_assert_eq!(written.quiet(), layout.quiet());" |  | 3 |
| The built-in layouts | PARTIAL | crates/mu-config/src/layout/builtin.rs:35 — ""quiet sent","; crates/mu-cli/tests/client.rs:1838 — "assert_eq!(column_of(&client, 3, "│"), Some(56));"; crates/mu-cli/tests/config_store.rs:1231 — ""#   4. statusline below editor"," | Five of six scenarios hold with tests that assert their THEN. The only test of An old built-in name asserts lines 1 to 4 of default and not the new fifth line `quiet sent`, so it is weak for this change (ver-1). The code writes the line: builtin.rs holds it and config_verb.rs prints each line of the reply. | 3 |
| A stream with no output gets one notice | MET | crates/mu-tui/src/update.rs:2034 — "if model.first_no_output(stream.as_str(), &id) {"; crates/mu-tui/tests/update.rs:2269 — "assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);"; crates/mu-tui/tests/update.rs:2180 — "assert_eq!((kept, last_hint_names(&mut model, "chan-0")), (true, true));" |  | 3 |
| One output is the main output | MET | crates/mu-config/src/layout/mod.rs:334 — ""a layout holds an `output` with the id `main`","; crates/mu-cli/tests/client.rs:2857 — ""quiet sent","; crates/mu-cli/tests/client.rs:2869 — "(true, 1),"; crates/mu-cli/tests/layout.rs:346 — "bad_layout(&["editor", "output as side above editor"], &[FILE, "main"]).await;" |  | 3 |
| A line stays in the output where it arrived | MET | crates/mu-tui/src/update.rs:2071 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/src/update.rs:2030 — "missing.retain(\|stream\| !layout.is_quiet(stream));"; crates/mu-tui/src/update.rs:1981 — "Streams::sent()"; crates/mu-cli/tests/client.rs:2777 — ""quiet sent","; crates/mu-tui/tests/app.rs:4042 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-cli/tests/client.rs:2916 — "(notice_rows(&main), notice_rows(&notices)),"; crates/mu-tui/tests/update.rs:1800 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:3171 — "assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);" |  | 3 |
| An attached client gets a new configuration | MET | crates/mu-tui/src/update.rs:1980 — "let streams = if event.source.as_known() == Some(Source::SOURCE_PLAYER) {"; crates/mu-tui/src/update.rs:1992 — "Echo::Dim => vec![(0, Style::default().add_modifier(Modifier::DIM))],"; crates/mu-cli/tests/client.rs:1525 — "let config = sent_dir("").file("clients/devices/laptop.toml", "echo = \\"hide\\"\\n");"; crates/mu-cli/tests/client.rs:1529 — "wait_notice(&client, &["clients/devices/laptop.toml", "echo"]).await;"; crates/mu-cli/tests/client.rs:1531 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);"; crates/mu-cli/tests/client.rs:1457 — ".wait_top("the focus", \|top\| top.contains("[beta/bryn]"))"; crates/mu-cli/tests/client.rs:1551 — ".any(\|row\| support::is_warning(row) && row.contains("clients"))" |  | 3 |
| A client gets the notices of its bad layers at attach | MET | crates/mu-tui/src/update.rs:1991 — "Echo::Show => Vec::new(),"; crates/mu-cli/tests/client.rs:1112 — "sent_dir("echo = \\"show\\"\\n").file("clients/devices/laptop.toml", "echo = \\"loud\\"\\n");"; crates/mu-cli/tests/client.rs:1117 — "screen.contains("clients/devices/laptop.toml") && screen.contains("echo"),"; crates/mu-cli/tests/client.rs:1120 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [false; 7]);"; crates/mu-cli/tests/support/process.rs:1025 — "panic!("no row right of the divider starts with {text:?}");" |  | 3 |
| mu layout prints layouts | MET | crates/mu-config/src/layout/builtin.rs:35 — ""quiet sent","; crates/mu-config/src/layout/mod.rs:257 — ".chain(self.quiet.clone().map(Line::Quiet))"; crates/mu-cli/tests/layout.rs:117 — "for line in ["1. output", "2. tabs above main", "3. editor below main"] {"; crates/mu-cli/tests/layout.rs:138 — ""5. quiet sent","; crates/mu-cli/tests/layout.rs:146 — "assert!(rows.windows(2).all(\|pair\| pair[0] < pair[1]), "{text}");" |  | 3 |
| EditLayout refuses what it cannot save | MET | crates/mu-config/src/layout/mod.rs:321 — "Self::from_plan(steps, self.quiet.clone())"; crates/mu-config/src/layout/change.rs:247 — "let layout = self.with_steps(write::plan(wanted))?;"; crates/mu-cli/tests/layout.rs:882 — ""quiet sent""; crates/mu-cli/tests/layout.rs:889 — ".any(\|line\| line == "layout = \\"laptop\\" # clients/devices/laptop.toml"),"; crates/mu-cli/tests/layout.rs:931 — "output.status.code() == Some(1) && stderr(&output).contains("editor"),"; crates/mu-cli/tests/layout.rs:935 — "assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);" |  | 3 |
| The plan commands take the quiet line | MET | crates/mu-config/src/layout/change.rs:182 — "lines.insert(number - 1, new);"; crates/mu-config/src/layout/mod.rs:148 — "Line::Quiet(_) if index != last => {"; crates/mu-tui/src/layouts.rs:215 — "Line::parse(sentence.trim())"; crates/mu-server/src/service.rs:527 — "line_of(&replace.sentence)?,"; crates/mu-cli/tests/layout.rs:975 — "text.lines().any(\|each\| each == "3. quiet sent, chan-*"),"; crates/mu-tui/tests/update.rs:2279 — "assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);"; crates/mu-config/tests/layout.rs:2054 — "assert!(text.contains("line 5") && text.contains("quiet"), "{text}");" |  | 3 |
| The place command puts a block on the screen | MET | crates/mu-config/src/layout/change.rs:268 — "steps.push(step);"; crates/mu-config/src/layout/mod.rs:321 — "Self::from_plan(steps, self.quiet.clone())"; crates/mu-tui/tests/app.rs:3591 — "lines[4..],"; crates/mu-tui/tests/app.rs:3601 — "assert!(notice_with(&mut app, &["quiet"]));" |  | 3 |
| The plan commands list and edit the lines | MET | crates/mu-config/src/layout/mod.rs:257 — ".chain(self.quiet.clone().map(Line::Quiet))"; crates/mu-config/src/layout/builtin.rs:35 — ""quiet sent","; crates/mu-tui/tests/app.rs:3745 — ""💬 5. quiet sent","; crates/mu-tui/tests/app.rs:3798 — "assert_eq!(app.layout().lines().len(), 5);" |  | 3 |
| A change keeps the other lines of the plan | MET | crates/mu-config/src/layout/change.rs:247 — "let layout = self.with_steps(write::plan(wanted))?;"; crates/mu-config/src/layout/change.rs:286 — "at_end.push(step);"; crates/mu-config/tests/layout.rs:2094 — "assert!(changed.rewritten);"; crates/mu-config/tests/layout.rs:2112 — "["editor below notices", "quiet sent"]"; crates/mu-config/tests/layout.rs:2193 — "prop_assert_eq!(after.quiet(), before.quiet());" |  | 3 |
| Each finished change saves the layout | MET | crates/mu-tui/src/layouts.rs:90 — "Ok(changed) if &changed.layout == self.layout() => Vec::new(),"; crates/mu-tui/src/layouts.rs:56 — "let lines = layout.lines();"; crates/mu-cli/tests/client.rs:2242 — ""quiet sent""; crates/mu-tui/tests/app.rs:4090 — "assert_eq!(run_command(&mut app, "/place tabs above main"), []);" |  | 3 |
| The name of a layout saved from a built-in layout | MET | crates/mu-tui/src/layouts.rs:74 — "Ok(SaveTarget::New(target)) => self.save_as(&target, layout),"; crates/mu-tui/src/layouts.rs:33 — "let lines = layout.lines();"; crates/mu-cli/tests/client.rs:2339 — "place_of(config.path(), "laptop.alpha.aria"),"; crates/mu-cli/tests/client.rs:2406 — "&& joined(rows).contains("/layout save")" |  | 3 |
| The echo of a send is in the stream sent | MET | crates/mu-tui/src/update.rs:1980 — "let streams = if event.source.as_known() == Some(Source::SOURCE_PLAYER) {"; crates/mu-tui/src/update.rs:1981 — "Streams::sent()"; crates/mu-config/src/layout/builtin.rs:35 — ""quiet sent","; crates/mu-tui/tests/app.rs:2679 — ".any(\|row\| row.starts_with("> ") \|\| row.contains("sent")),"; crates/mu-tui/tests/app.rs:2690 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:2700 — "assert!(!main.iter().any(\|row\| row.starts_with("> ")), "{main:?}");"; crates/mu-tui/tests/app.rs:2721 — "["alpha/aria: > one", "beta/bryn: > two"]" |  | 3 |
| Lines show their source | MET | crates/mu-tui/src/update.rs:1995 — "echo_rows(&event.text, world.line_break.as_deref())"; crates/mu-tui/src/update.rs:2001 — "vec![model.line_of(Kind::System, &event.text)]"; crates/mu-tui/tests/app.rs:318 — "assert_eq!(sent_rows(&mut app), ["> hello"]);"; crates/mu-tui/tests/app.rs:321 — "["🔌 connect aria ****", "You say, \\"hello\\""]"; crates/mu-tui/tests/app.rs:340 — ""hi there\\u{fffd}\\u{fffd}\\u{fffd}~\\u{a0}.","; crates/mu-tui/tests/app.rs:631 — "(vec![(Color::Red, Modifier::BOLD); 3], plain(6))"; crates/mu-tui/tests/app.rs:643 — "assert_eq!(rows(&mut app), ["before", "abc"]);" |  | 3 |
| The echo line shows each line of a pose | MET | crates/mu-tui/src/update.rs:1995 — "echo_rows(&event.text, world.line_break.as_deref())"; crates/mu-tui/tests/app.rs:2638 — ".position(\|row\| row == "> one")"; crates/mu-tui/tests/app.rs:2640 — "assert_eq!(sent[at + 1], "  two");"; crates/mu-tui/tests/app.rs:2664 — "assert_eq!(rows, ["> one%rtwo"], "{world}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The kind layer applies | crates/mu-cli/tests/client.rs: the_kind_layer_applies | covered | pass | 3 |
| The device layer applies | crates/mu-cli/tests/client.rs: the_device_layer_applies | covered | pass | 3 |
| The OS layer applies | crates/mu-cli/tests/client.rs: the_os_layer_applies | covered | pass | 3 |
| The echo in the guide of the client | review: docs/src/content/docs/guides/client.md: The echo line | covered | not-run | 3 |
| The default dims | crates/mu-cli/tests/client.rs: the_default_dims; crates/mu-tui/tests/app.rs: the_default_dims | covered | pass | 3 |
| Show | crates/mu-cli/tests/client.rs: show; crates/mu-tui/tests/app.rs: show | covered | pass | 3 |
| Hide | crates/mu-cli/tests/client.rs: hide; crates/mu-tui/tests/app.rs: hide | covered | pass | 3 |
| A hidden echo gives no notice | crates/mu-tui/tests/update.rs: a_hidden_echo_gives_no_notice | covered | pass | 3 |
| A bad echo value | crates/mu-cli/tests/config_store.rs: a_bad_echo_value | covered | pass | 3 |
| A plan keeps the quiet line | crates/mu-cli/tests/layout.rs: a_plan_keeps_the_quiet_line | covered | pass | 3 |
| A quiet line that is not the last line | crates/mu-cli/tests/layout.rs: a_quiet_line_that_is_not_the_last_line | covered | pass | 3 |
| Two quiet lines | crates/mu-cli/tests/layout.rs: two_quiet_lines | covered | pass | 3 |
| A quiet line alone | crates/mu-cli/tests/layout.rs: a_quiet_line_alone | covered | pass | 3 |
| A quiet line of only exclusions | crates/mu-cli/tests/layout.rs: a_quiet_line_of_only_exclusions | covered | pass | 3 |
| A quiet line with no pattern | crates/mu-cli/tests/layout.rs: a_quiet_line_with_no_pattern | covered | pass | 3 |
| A quiet line with a bad pattern | crates/mu-cli/tests/layout.rs: a_quiet_line_with_a_bad_pattern | covered | pass | 3 |
| A quiet line that mu writes with more than 256 characters | crates/mu-config/tests/layout.rs: a_quiet_line_that_mu_writes_with_more_than_256_characters | covered | pass | 3 |
| A quiet line counts in the limit of lines | crates/mu-cli/tests/layout.rs: a_quiet_line_counts_in_the_limit_of_lines; crates/mu-config/tests/layout.rs: a_quiet_line_counts_in_the_limit_of_lines | covered | pass | 3 |
| A quiet stream by a glob | crates/mu-tui/tests/update.rs: a_quiet_stream_by_a_glob | covered | pass | 3 |
| An exclusion keeps the notice | crates/mu-tui/tests/update.rs: an_exclusion_keeps_the_notice | covered | pass | 3 |
| A quiet stream does not fill the memory of the notices | crates/mu-tui/tests/update.rs: a_quiet_stream_does_not_fill_the_memory_of_the_notices | covered | pass | 3 |
| The quiet streams of the layout of the world of the line | crates/mu-tui/tests/update.rs: the_quiet_streams_of_the_layout_of_the_world_of_the_line | covered | pass | 3 |
| The quiet line in the guide of the layouts | review: docs/src/content/docs/guides/layouts.md lines 70 and 285 | covered | not-run | 3 |
| One output shows the notices too | crates/mu-tui/tests/app.rs: one_output_shows_the_notices_too | covered | pass | 3 |
| An output for the notices | crates/mu-tui/tests/app.rs: an_output_for_the_notices | covered | pass | 3 |
| An output with no stream yet | crates/mu-tui/tests/app.rs: an_output_with_no_stream_yet | covered | pass | 3 |
| The main output shows no echo | crates/mu-tui/tests/app.rs: the_main_output_shows_no_echo | covered | pass | 3 |
| The output above the tabs | crates/mu-cli/tests/client.rs: the_output_above_the_tabs | covered | pass | 3 |
| A block beside another | crates/mu-cli/tests/client.rs: a_block_beside_another | covered | pass | 3 |
| The numbers of the lines | crates/mu-cli/tests/layout.rs: the_numbers_of_the_lines | covered | pass | 3 |
| Any layout reads back | crates/mu-config/tests/layout.rs: any_layout_reads_back | covered | pass | 3 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 3 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 3 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 3 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 3 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 3 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | partial | pass | 3 |
| A channel with no output | crates/mu-tui/tests/update.rs: a_stream_with_no_output_gives_one_notice | covered | pass | 3 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | covered | pass | 3 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 3 |
| The notice comes back after 256 newer pairs | crates/mu-tui/tests/update.rs: the_oldest_stream_with_no_output_gives_its_hint_again | covered | pass | 3 |
| The echo with no quiet line | crates/mu-tui/tests/update.rs: the_echo_with_no_quiet_line | covered | pass | 3 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 3 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 3 |
| A refused line goes to the notices | crates/mu-tui/tests/app.rs: a_refused_line_goes_to_the_notices_block; crates/mu-cli/tests/client.rs: a_refused_line_goes_to_the_notices | covered | pass | 3 |
| A refused line of a world that lost the focus | crates/mu-tui/tests/app.rs: a_refused_line_of_another_world_waits_in_its_notices, a_refused_line_of_a_world_that_lost_the_focus; crates/mu-cli/tests/client.rs: a_refused_line_of_a_world_that_lost_the_focus | covered | pass | 3 |
| A refused line after a Reset | crates/mu-tui/tests/update.rs: a_refused_line_notice_comes_back_after_a_reset | covered | pass | 3 |
| A line with no world goes to the notices | crates/mu-tui/tests/app.rs: enter_with_no_world_goes_to_the_notices_block; crates/mu-cli/tests/client.rs: a_line_with_no_world_goes_to_the_notices | covered | pass | 3 |
| A notice shows under the world in focus only | crates/mu-tui/tests/app.rs: a_notice_shows_under_the_world_in_focus_only; crates/mu-cli/tests/client.rs: a_notice_shows_under_the_world_in_focus_only | covered | pass | 3 |
| An output that comes later starts with new lines | crates/mu-tui/tests/app.rs: an_output_that_comes_later_starts_with_new_lines; crates/mu-cli/tests/client.rs: an_output_that_comes_later_starts_with_new_lines | covered | pass | 3 |
| A new binding works without a restart | crates/mu-cli/tests/client.rs: a_new_binding_works_without_a_restart | covered | pass | 3 |
| A reload while the stream is down | crates/mu-cli/tests/client.rs: a_reload_while_the_stream_is_down | covered | pass | 3 |
| A reload across a server restart | crates/mu-cli/tests/client.rs: a_reload_across_a_server_restart | covered | pass | 3 |
| A bad layer after a reload | crates/mu-cli/tests/client.rs: a_bad_layer_after_a_reload | covered | pass | 3 |
| A clients directory that turns unlistable | crates/mu-cli/tests/client.rs: a_clients_directory_that_turns_unlistable | covered | pass | 3 |
| A bad device layer at attach | crates/mu-cli/tests/client.rs: a_bad_device_layer_at_attach | covered | pass | 3 |
| The picture of classic | crates/mu-cli/tests/layout.rs: the_picture_of_classic | covered | pass | 3 |
| The picture of default | crates/mu-cli/tests/layout.rs: the_picture_of_default | covered | pass | 3 |
| An edit of a built-in layout | crates/mu-cli/tests/layout.rs: an_edit_of_a_built_in_layout | covered | pass | 3 |
| A bad edit | crates/mu-cli/tests/layout.rs: a_bad_edit | covered | pass | 3 |
| An edit of the quiet line from the command line | crates/mu-cli/tests/layout.rs: an_edit_of_the_quiet_line_from_the_command_line | covered | pass | 3 |
| Edit the quiet line | crates/mu-tui/tests/app.rs: edit_the_quiet_line | covered | pass | 3 |
| Delete the quiet line | crates/mu-tui/tests/update.rs: delete_the_quiet_line | covered | pass | 3 |
| Insert a quiet line at the end | crates/mu-config/tests/layout.rs: insert_a_quiet_line_at_the_end | covered | pass | 3 |
| Insert a quiet line in the middle | crates/mu-tui/tests/app.rs: insert_a_quiet_line_in_the_middle | covered | pass | 3 |
| Insert a block after the quiet line | crates/mu-config/tests/layout.rs: insert_a_block_after_the_quiet_line | covered | pass | 3 |
| Edit a block line into a quiet line | crates/mu-config/tests/layout.rs: edit_a_block_line_into_a_quiet_line | covered | pass | 3 |
| Add the notices | crates/mu-tui/tests/app.rs: add_the_notices | covered | pass | 3 |
| Move the tabs | crates/mu-tui/tests/app.rs: move_the_tabs | covered | pass | 3 |
| A bad sentence | crates/mu-tui/tests/app.rs: a_bad_sentence | covered | pass | 3 |
| A quiet line is no placement sentence | crates/mu-tui/tests/app.rs: a_quiet_line_is_no_placement_sentence | covered | pass | 3 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 3 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 3 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 3 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | covered | pass | 3 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 3 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 3 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 3 |
| A rewrite keeps the quiet line | crates/mu-config/tests/layout.rs: a_rewrite_keeps_the_quiet_line | covered | pass | 3 |
| A moved block goes before the quiet line | crates/mu-config/tests/layout.rs: a_moved_block_goes_before_the_quiet_line | covered | pass | 3 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 3 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 3 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout | covered | pass | 3 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 3 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 3 |
| A save from the built-in layout of one world | crates/mu-cli/tests/client.rs: a_save_from_the_built_in_layout_of_one_world | covered | pass | 3 |
| The other world keeps its layout | crates/mu-cli/tests/client.rs: the_other_world_keeps_its_layout | covered | pass | 3 |
| A name that is too long | crates/mu-cli/tests/client.rs: a_name_that_is_too_long | covered | pass | 3 |
| A device with a built-in name | crates/mu-cli/tests/client.rs: a_device_with_a_built_in_name | covered | pass | 3 |
| The default layout shows no echo | crates/mu-tui/tests/app.rs: the_default_layout_shows_no_echo | covered | pass | 3 |
| An output for the echo | crates/mu-tui/tests/app.rs: an_output_for_the_echo; the_main_output_shows_no_echo | covered | pass | 3 |
| An output for the echo of all worlds | crates/mu-tui/tests/app.rs: an_output_for_the_echo_of_all_worlds | covered | pass | 3 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 3 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 3 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 3 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 3 |
| The echo of a pose of two lines | crates/mu-tui/tests/app.rs: the_echo_of_a_pose_of_two_lines | covered | pass | 3 |

### Not run

- The echo in the guide of the client: design.md assigns this requirement to review alone, as no test reads the prose of a page. Line 109 names the stream sent and holds the line output as sent right of main. mise run docs:check exited 0.
- The quiet line in the guide of the layouts: Review alone covers the guide, as design.md What enforces each rule states. The guide lists `5. quiet sent` under default and holds `"output as sent right of main",`; mise run docs:check passed.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test layout --test client --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bad_device_layer_at_attach)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bad_layer_after_a_reload)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_block_beside_another)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_clients_directory_that_turns_unlistable)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_device_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding_works_without_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_across_a_server_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_while_the_stream_is_down)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=show)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=show)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_dims)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_dims)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_device_layer_applies)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_kind_layer_applies)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_os_layer_applies)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_other_world_keeps_its_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_output_above_the_tabs)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_echo_value)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_edit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_plan_keeps_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_alone)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_counts_in_the_limit_of_lines)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_quiet_line_counts_in_the_limit_of_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_of_only_exclusions)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_that_is_not_the_last_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_with_a_bad_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_quiet_line_with_no_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_the_quiet_line_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_numbers_of_the_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_classic)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_default)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=two_quiet_lines)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_moved_block_goes_before_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_quiet_line_that_mu_writes_with_more_than_256_characters)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_rewrite_keeps_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=any_layout_reads_back)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=edit_a_block_line_into_a_quiet_line)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=insert_a_block_after_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=insert_a_quiet_line_at_the_end)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_bad_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_quiet_line_is_no_placement_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=add_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_echo_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_main_output_shows_no_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=delete_a_line_that_others_need)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_a_line_by_its_id)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_a_quiet_line_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=move_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_layout_shows_no_echo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_echo_of_a_pose_of_two_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_hidden_echo_gives_no_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quiet_stream_by_a_glob)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_quiet_stream_does_not_fill_the_memory_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_stream_with_no_output_gives_one_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_exclusion_keeps_the_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=delete_the_quiet_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_echo_with_no_quiet_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_oldest_stream_with_no_output_gives_its_hint_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_quiet_streams_of_the_layout_of_the_world_of_the_line)'`

## Dropped

None.

## Lens notes

- verify: Task 5.1 is open but is this review itself, so it gets no open-task finding.
- verify: Prior rows R-3 and R-8 (fixed) are gone at head: `hide` uses the layout SENT_BESIDE, and `has_echo` reads only the part of each row right of the divider and asserts that the pane of sent is on the screen.
- verify: has_echo works on the cells right after the divider: `the_default_dims` finds `> hello` at the column after the divider, so `starts_with("> ")` on the right side of `sides` can match, and with a layer ignored the dim echo would make `hides_with` fail.
- verify: The open-task findings ver-1 and ver-2 apply to the whole change, so another batch may raise them too. Task 5.1 is this review and stays open by rule.
- verify: Prior rows R-3 and R-8 (hide and hides_with on the layout default, or a check of whole rows) are gone at head. hide and hides_with use sent_dir, and has_echo reads the part right of the divider and panics if the screen shows no pane of sent.
- verify: The requirement 'The guide of the client names the stream of the echo' has no test by the project rule that no test reads the prose of a page. Its MET grade rests on a read of the page at head and the passed run of mise run docs:check.
- verify: Tasks 5.2 (suite review) and 5.3 (mise run check) are open in apply.json; this batch leaves the open-task findings to the batch that writes completeness findings, so the merge does not get them twice. Task 5.1 is this review.
- verify: The verification run of mise run check exited 0 at head, and commit f517f755 acts on a suite review, yet the boxes of 5.2 and 5.3 are not ticked.
- verify: The delta of this requirement only adds the line `quiet sent` to the layouts of three scenarios. The SIDEBAR constant of crates/mu-cli/tests/client.rs now ends with `quiet sent`, and that line is load-bearing in a_refused_line_of_a_world_that_lost_the_focus: the send of `hello` on beta/bryn makes an echo in `sent`, which without the quiet line would add a notice row and fail the assertion (0, 0).
- verify: The model tests of mu-tui use sidebar_lines() of crates/mu-tui/tests/support/mod.rs, which has no `quiet sent` line. They feed no player event for the send, so no echo reaches the notice path and the quiet line does not change their result. The binary tests use the exact layout of the scenarios.
- verify: The binary tests of the refusal use the reason of a disconnect, not `down`. The model tests assert the warning line `down` exactly, so the scenarios hold as written.
- verify: Open tasks 5.2 and 5.3 of tasks.md, and task 5.1, which is this review, are change-wide and not graded in this batch. No row of prior.json belongs to this requirement.
- verify: Tasks 5.2 and 5.3 of tasks.md are open in apply.json. This batch grades only its four config-store requirements and leaves the change-wide completeness findings to the batch that checks the whole task list.
- verify: The three reload scenarios with Alt+N and the unlistable-directory scenario are unchanged by this change; their tests in crates/mu-cli/tests/client.rs are unchanged and passed in the run of cargo nextest run -p mu-cli --test client --locked.
- verify: dims_right_of_the_divider in crates/mu-cli/tests/support/process.rs panics when no row right of the first divider starts with the text, so the dim checks of the two bad-layer tests also fail if the echo lands in main or is hidden.
- verify: The requirement 'The plan commands take the quiet line' names `mu layout delete`, but no binary test deletes the quiet line from the command line. No scenario asks for it, and the server sends Change::Delete to the same Layout::delete that crates/mu-config/tests/layout.rs: delete_the_quiet_line_by_its_number tests.
- verify: Decisions D3, D4 and D7 match the code: from_lines refuses a quiet line before the last line, each screen change builds through with_steps with the old quiet line, Change::place still reads only a placement sentence, and BUILT_IN ends with `quiet sent`. No constructor in a src directory builds a Layout without the quiet line of the old one.
- verify: ver-1 and ver-2 are change-wide open-task findings. Other verify batches can raise them too, and the merge can collapse them.
- verify: The model tests inject the player event that the server echoes, in place of typing and Enter; the send path itself is covered by other tests, such as a_line_goes_to_the_world_in_focus and lines_become_one_line.
- verify: The second check of the_echo_of_a_pose_of_two_lines (no screen row starts with `> ` and holds one%rtwo) reads whole screen rows, where the pane of sent starts mid-row, so it cannot fail by itself; the first check (row `> one`, then `  two`) already fails if the split breaks.
- verify: The player events of the tests carry no wire streams, which from_wire maps to main, the stream the server gives a player event; no test gives a player event other wire streams, but update.rs ignores them for a player event.
- verify: The open-task findings ver-1 and ver-2 hold for the whole change; other verify batches may raise the same tasks.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guides of the client and of the layouts describe the stream `sent` and the `quiet` line."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.83 | The What Changes item about the guides has no requirement in any delta spec, and task 4.1 covers no requirement. |
| R-2 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/src/layout/mod.rs",147] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | No task checks the quiet line as mu writes it. `quiet a,b,...` of 255 characters reads, but mu writes it with `, ` joins at 379 characters, so the next save or load of the plan fails. I2 depends on this check. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1055] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Task 3.2 leaves `hide` of crates/mu-cli/tests/client.rs on the layout `default`. After D1 that layout shows no echo in any pane, so `!has_echo` holds whether or not `echo = "hide"` works. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["proposal.md","Choices the owner will notice"],"The `quiet` line counts in the limit of 32 lines and in the limit of 256 characters of a line."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The task plans the 256-character limit for the quiet line, but no test reads a quiet line at 256 or at 257 characters. Line::parse could split on the word `quiet` before the length check of `read` and no planned test would fail. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-config/tests/layout.rs",940] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The existing screen-change property draws only Hide, Resize and a Move of a block on the screen. If the I4 property reuses it, `fill` and `place` of a new block can drop the quiet line, and the property still passes. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-layout/spec.md","Requirement: A quiet stream gets no notice"],"A stream that no output of the layout of its world shows, and that is a quiet stream of that layout, SHALL give no notice of a stream with no output."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Every planned quiet-stream test uses one layout. A check that reads the quiet line from the layout of the world in focus, not the world of the line, passes them all. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",527] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | Task 2.1 makes the server read the Replace sentence with Line::parse, but only the insert is tested from the command line. If the server's Replace still uses Step::parse, `mu layout edit <name> <n> quiet ...` is refused and no planned test fails. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1036] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The three layer scenarios require that the pane of `sent` holds no row starting with `> `. `hides_with` checks only whole screen rows. A `> hello` in a pane right of main starts mid-row, so with the layer ignored the check still passes. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: The `quiet` line is `quiet <pattern>, ...`"],"at least one pattern without `!`, and the same refusals"] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | D5 shares only the match rule, but Quiet needs the same list checks (non-empty, one pattern without !) that Selection::new holds, with a showing-worded error. A second copy is likely. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: `a_quiet_stream_by_a_glob` and `a_quiet_stream_does_not_fill_the_memory_of_the_notices` in `crates/mu-tui/tests/app.rs`."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.70 | Invariant I6 names two tests in crates/mu-tui/tests/app.rs, but task 3.1 adds them to crates/mu-tui/tests/update.rs. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: The quiet patterns reuse the matcher of `showing`"],"moves from `Selection::shows` to one function that `Selection::shows` and `Quiet::matches` both call."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | D5 says quiet patterns follow each rule of `showing` patterns. Agreement between `Quiet::matches` and `Selection::shows` over any list of patterns and any stream name is an unbounded invariant, and one example test (`a_quiet_glob_and_an_exclusion`) checks it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/update.rs",1988] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  | severity? should-fix 0.64 | With `echo = "hide"`, a layout with no quiet line and no output for `sent`, on_event returns before the notice loop. The first send gives no notice, which the proposal's statement does not qualify. No scenario covers it and `Not covered` does not list it. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"A pane of `sent` of all worlds, `output as sent of all worlds`, shows the echo of each world with the name of the world in front."] | resolved | resolved in round 3 from fixed 01e84377fd133b00690c3e86efc7a33e43165b44 | 1 |  |  | The proposal promises that `output as sent of all worlds` shows the echo of each world with its name in front. No scenario or task tests a pane of `sent` of all worlds. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 8e79e587cb4b1df29810ae08bcbddb49e25c5b01 | 3 |  |  | ver-1.1: Task 5.2 is not done in apply.json: its box is open at head, though commit f517f755 says it acted on the suite review.; ver-2.1: Task 5.2 is not done in tasks.md at head. The commit 'act on the suite review' suggests the review ran, but the box is not ticked.; ver-6.1: Task 5.2 is not done: its box is open in tasks.md, and apply.json lists it as not done. It is not this review or the archive.; ver-7.1: Task 5.2 is not done in apply.json. It is not this review or the archive. The commit f517f755 acts on a suite review, but the box stays open. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | 8e79e587cb4b1df29810ae08bcbddb49e25c5b01 | 3 |  | severity? should-fix 0.61 | ver-1.2: Task 5.3 is not done in apply.json: its box is open at head, though the recorded run of `mise run check` exited 0.; ver-6.2: Task 5.3 is not done: its box is open in tasks.md, and apply.json lists it as not done. It is not this review or the archive. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | 8e79e587cb4b1df29810ae08bcbddb49e25c5b01 | 3 |  | severity? should-fix 0.69 | ver-2.2: Task 5.3 is not done in tasks.md at head, although the recorded run of mise run check exited 0.; ver-7.2: Task 5.3 is not done in apply.json. The recorded run of mise run check exited 0, but the box stays open. |
| R-17 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",1231] | fixed | 66764847ad5f19683517a97a4f8348abfe137aae | 3 |  |  | The only test of the scenario An old built-in name asserts four of the five lines of default and never `#   5. quiet sent`. A fallback to default that lost the quiet line in the output of mu config show would pass it. |
| R-18 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The echo in the guide of the client"] | refuted | The covering row is a review of guide prose; the project rule xd1vy27jtn and design keep page prose out of tests, so no test exists to run. mise run docs:check passed at head. |  |  |  | covered row 'The echo in the guide of the client' has no verification run |
| R-19 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The quiet line in the guide of the layouts"] | refuted | The covering row is a review of guide prose; the project rule xd1vy27jtn and design keep page prose out of tests, so no test exists to run. mise run docs:check passed at head. |  |  |  | covered row 'The quiet line in the guide of the layouts' has no verification run |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The built-in layouts"] | fixed | 66764847ad5f19683517a97a4f8348abfe137aae | 3 |  |  | the requirement 'The built-in layouts' is PARTIAL: Five of six scenarios hold with tests that assert their THEN. The only test of An old built-in name asserts lines 1 to 4 of default and not the new fifth line `quiet sent`, so it is weak for this change (ver-1). The code writes the line: builtin.rs holds it and config_verb.rs prints each line of the reply. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 367e9a49cd2b18908d6876d5eec972f84866b27d |
| crates/mu-cli/tests/layout.rs | 1ffe6c468563e4ea9dc0ff91965b8fb88038d5db |
| crates/mu-cli/tests/support/process.rs | d18060b313adc52f2895657002673bad38fcd249 |
| crates/mu-config/src/layout/builtin.rs | 9da6c8b628fa81a4a6dbc21225dfa10636c9c298 |
| crates/mu-config/src/layout/change.rs | f6ea8b40250f89a0bdd228ad1e4aa660927684af |
| crates/mu-config/src/layout/mod.rs | 7b8cbbad6a5de973a0d891914f266be0ffe201e9 |
| crates/mu-config/src/layout/parse.rs | ce1ccc21cba335a894b92731ab91e79a72e32e56 |
| crates/mu-config/src/layout/step.rs | 6ffea61f2c2c67bbeabd3d19541e469e367d384c |
| crates/mu-config/src/stream.rs | 453a042a0f5003598d878e422fe479cc85aabacf |
| crates/mu-config/tests/layout.rs | df7f72971e72af3fd7e7c00e4bf203ddf72d2bab |
| crates/mu-config/tests/stream.rs | 2902d16a3a4d42d48849cb9f8810516acd91e006 |
| crates/mu-server/src/service.rs | a8d3227cc4f6cea98a3d050527e9ade36f4bd65b |
| crates/mu-tui/src/layouts.rs | b6b3d4bc750ea5bf2200b7b3a493de984cce82f2 |
| crates/mu-tui/src/model.rs | b57f7b713c8c98f6c6701efa2f0c19fbebe4855c |
| crates/mu-tui/src/update.rs | 60e0154b195c0f7d6b883a1c61e345332970daf4 |
| crates/mu-tui/tests/app.rs | 6e5e6c998b732cced9f8438a779cebdd1d0d2618 |
| crates/mu-tui/tests/arrange.rs | 4fd8d8fd713c75ba4231c27bd9676bc3a8039178 |
| crates/mu-tui/tests/update.rs | 9042e30a6f9165519774622fee19dbcae2e093e2 |
| docs/src/content/docs/decisions/layout-model.md | 5ac4011c28683a961d972e2873ab0e83d551d57f |
| docs/src/content/docs/guides/client.md | 80be110507e0d5d5be8e18b58d5740cb6d6dde8a |
| docs/src/content/docs/guides/layouts.md | 4a1f6b77fe520e1d1d7ffb85bb6eb43db5ad4167 |
| openspec/changes/sent-stream/.openspec.yaml | 4dc9a96ee7be5bee09d70fc652d55e8aeebd3105 |
| openspec/changes/sent-stream/clarify.md | fc7e4c757c1df950e9084ac85a2f7e7363b47450 |
| openspec/changes/sent-stream/design.md | 07e2b8e609d683f982fe864275553891cdd44725 |
| openspec/changes/sent-stream/proposal.md | da198799abc9d2549186287670b323c8d7f5b877 |
| openspec/changes/sent-stream/specs/client-bootstrap/spec.md | 585f14189b79b757103da9b04e9dbf4919efe2d0 |
| openspec/changes/sent-stream/specs/client-config/spec.md | fb2cef377872de8eee02076557c983578ad2cad8 |
| openspec/changes/sent-stream/specs/client-layout/spec.md | 9e0676f410a244924c365385efa842731c516d95 |
| openspec/changes/sent-stream/specs/config-store/spec.md | 4464a5751b011610be7d3c10749c8a8ae24964d3 |
| openspec/changes/sent-stream/specs/layout-editing/spec.md | 1f53970b0f614c94728a2ec94da60f2d8fce494f |
| openspec/changes/sent-stream/specs/terminal-client/spec.md | 58f70d3803e121917293cdc02731578cf102a464 |
| openspec/changes/sent-stream/tasks.md | sha256:5f62666f90418e8ed8ffd1268461129ffe5395fffc2f836fa7d60a7ecf48806c |
| openspec/review.json | absent |

## Plan review (2026-12-11)

Verdict approve at head 2a9f334a960f31383de9bc0466d968c072897a25.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
