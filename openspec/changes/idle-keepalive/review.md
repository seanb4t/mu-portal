---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-11T21:42:14+00:00
head: 809bde1c998c1c52931a008f763ec828f19e74e9
round: 3
next_id: 23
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
| R-16 | verify | blocker | in-change | Task 7.2 is not done. Its step is a suite review of the branch, not this review or the archive. | openspec/changes/idle-keepalive/tasks.md:40 — "- [ ] 7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch once this review passes, fix or triage each blocker and major finding, run mise run check, and tick 7.2. |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'The scripts run on each Send and on no other line' is PARTIAL: The code holds for all three scenarios, but the only test of 'A script does not see a keepalive line' never checks that the NOP reaches the game, so it passes with no keepalive (ver-1). | review > requirement — "The scripts run on each Send and on no other line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'The idle functions decide the anti-idle line' is PARTIAL: The chain, the refusal and the skip hold in code, and three scenarios are covered. The test of 'An idle function skips a deadline' does not pin the time 120 that its THEN names (ver-2). | review > requirement — "The idle functions decide the anti-idle line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'A Lua error in an idle function sends nothing' is PARTIAL: A held error leaves the script on and the deadline restarts from the error, but the only test does not pin the time 120 of the retry that its THEN names (ver-3). | review > requirement — "A Lua error in an idle function sends nothing" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | a_script_does_not_see_a_keepalive_line never checks that the game gets IAC NOP. FakeGame records only framed lines and its framer drops the NOP, so the test passes with no keepalive at all, and so cannot show that a script missed a keepalive that went out. | crates/mu-core/tests/scripts.rs:959 — "assert_eq!(game.lines(), [format!("connect aria {PW}")]);" | Require the NOP in this test: run it on the scripted game of crates/mu-core/tests/connection.rs, which keeps the raw reads (game.reads() with NOP_BYTES), and assert at least one IAC NOP after 60 s beside the current checks. |  |  | false-test |
| R-18 | verify | should-fix | in-change | an_idle_function_skips_a_deadline checks only that no line went out by 61 and that one line went out by 150. The scenario names the time 120, and the test passes with the line at any time from 62 to 150. | crates/mu-core/tests/scripts.rs:1030 — "run_to(&portal, start, 150).await;" | Move the clock to 119 and require no line, then to 121 and require ["@@"], then to 150 and require that the lines did not change. |  |  | false-test |
| R-19 | verify | should-fix | in-change | an_error_at_one_idle_deadline checks only that `@@ ok` went out between 61 and 150. The scenario names the time 120, and the test passes with the next deadline anywhere in that window. | crates/mu-core/tests/scripts.rs:1047 — "run_to(&portal, start, 150).await;" | Move the clock to 119 and require no line, then to 121 and require ["@@ ok"], then to 150 and require that the lines did not change. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 841b83ecd9fca86afde2ae116205bb2eab07abd8 | 49ab9aff1b3a03c4e6508db3830b8fab2ac287593149078e86d1febc9ebd72ba | ca68c4caa54a | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | ae5a2da19084676ea92f35f09a2db1bd971b9caf | 0d9c8c97098cf68a056de970fb5186cb3b97c630aa0fb0f65b60e0cc5243b987 | e42689a13484 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 809bde1c998c1c52931a008f763ec828f19e74e9 | ac63dc8d0e4a21b0c7bad01b6e75567ba6752e02bac88f733629cb087244b33e | 7486b1745fb2 | changes-requested | 7 | 0 | 0 | 15 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The scripts run on each Send and on no other line | PARTIAL | crates/mu-core/src/session.rs:1317 — ".write_bytes(&[telnet::IAC, telnet::NOP], 0)"; crates/mu-core/src/session.rs:1354 — "let send = run_idle_hooks(&self.settings.hooks, command, &mut notes);"; crates/mu-core/tests/scripts.rs:1014 — "assert_eq!(after_login(&game), ["@@"]);" | The code holds for all three scenarios, but the only test of 'A script does not see a keepalive line' never checks that the NOP reaches the game, so it passes with no keepalive (ver-1). | 3 |
| A script registers one idle function | MET | crates/mu-core/src/lua.rs:807 — "if place.is_some() {"; crates/mu-core/src/lua.rs:372 — "if functions.input.is_some() \|\| functions.idle.is_some() {"; crates/mu-cli/tests/world_input.rs:889 — "each_holds(&errors, 1, &["scripts/global/a.lua:1:", "number"]);"; crates/mu-core/tests/scripts.rs:1077 — "assert_eq!(after_login(&game), ["hi"]);" |  | 3 |
| The idle functions decide the anti-idle line | PARTIAL | crates/mu-core/src/lua.rs:518 — "Some(_) => held(&format!("the {} returned a refusal", kind.name())),"; crates/mu-core/src/session.rs:1349 — "live.last_anti_idle = Some(at);"; crates/mu-cli/tests/world_input.rs:904 — "assert_eq!(clean(&idle(&config)), "IDLE g\\n");"; crates/mu-core/tests/scripts.rs:1031 — "assert_eq!(after_login(&game), ["@@"]);" | The chain, the refusal and the skip hold in code, and three scenarios are covered. The test of 'An idle function skips a deadline' does not pin the time 120 that its THEN names (ver-2). | 3 |
| The world checks the line of the idle functions | MET | crates/mu-core/src/script.rs:280 — "PlayerSend::Line(text) if text.is_empty() => PlayerSend::Gagged,"; crates/mu-core/src/session.rs:1360 — "return self.script_error("line-break", LINE_BREAK_ERROR, 0).await;"; crates/mu-core/tests/scripts.rs:1065 — "assert_eq!(input_kinds(&portal), [EventKind::ScriptError]);"; crates/mu-cli/tests/world_input.rs:918 — "assert_eq!(clean(&idle(&config)), "");" |  | 3 |
| A Lua error in an idle function sends nothing | PARTIAL | crates/mu-core/src/lua.rs:529 — "Err(error) => held(&message(&error)),"; crates/mu-core/tests/scripts.rs:1048 — "assert_eq!(after_login(&game), ["@@ ok"]);" | A held error leaves the script on and the deadline restarts from the error, but the only test does not pin the time 120 of the retry that its THEN names (ver-3). | 3 |
| `mu world input --idle` shows the anti-idle line | MET | crates/mu-cli/src/world.rs:400 — "let Some(command) = world.anti_idle.command() else {"; crates/mu-cli/src/world.rs:411 — "let send = run_idle_hooks(&hooks, command, &mut notes);"; crates/mu-cli/tests/world_input.rs:925 — "assert_eq!(clean(&idle(&config)), "keepalive\\n");"; crates/mu-cli/tests/world_input.rs:936 — "each_holds(&errors, 1, &["anti_idle.command"]);" |  | 3 |
| Metrics of the worlds | MET | crates/mu-core/src/session.rs:1327 — ""monotonic_counter.mu.keepalive.sent" = 1_u64,"; crates/mu-core/src/session.rs:1371 — ""monotonic_counter.mu.anti_idle.sent" = 1_u64,"; crates/mu-core/src/session.rs:1364 — "if self.write_line(&text, 0).await.is_err() {"; crates/mu-core/src/session.rs:432 — "let anti_idle = anti_idle.active().map(\|(_, seconds)\| {"; crates/mu-core/src/world/resolve.rs:508 — "if fields.mode == Some(KeepaliveMode::Off) {"; crates/mu-cli/tests/telemetry_engine.rs:687 — "memory.value("mu.anti_idle.sent", &world),"; crates/mu-cli/tests/telemetry_engine.rs:692 — "(Some(2), None)"; crates/mu-cli/tests/telemetry_engine.rs:666 — "memory.value("mu.keepalive.sent", &[("mu.world", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:464 — "memory.value("mu.commands.dropped", &[world, ("mu.drop.reason", "depth")]),"; crates/mu-cli/tests/telemetry_engine.rs:491 — "Some(5)" |  | 3 |
| The echo of an anti-idle line | MET | crates/mu-tui/src/update.rs:1946 — "Some(Source::SOURCE_SYSTEM) => event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT),"; crates/mu-tui/src/update.rs:1990 — "let streams = if echo {"; crates/mu-tui/src/update.rs:2012 — "Some(Source::SOURCE_SYSTEM) if echo => echo_rows(&event.text, world.line_break.as_deref())"; crates/mu-tui/src/update.rs:2046 — "missing.retain(\|stream\| !layout.is_quiet(stream));"; crates/mu-tui/tests/app.rs:2698 — "with_sent(&mut app, "hide");"; crates/mu-tui/tests/app.rs:2701 — "assert_eq!(sent_rows(&mut app), ["> @@"]);"; crates/mu-tui/tests/app.rs:2705 — "assert_eq!(looks(&sent_cells(&mut app, "> @@")), vec![system; 4]);"; crates/mu-tui/tests/app.rs:2716 — ".any(\|row\| row.contains("@@") \|\| row.contains("no output of the layout"))," |  | 3 |
| Built-in types set only quirks | MET | crates/mu-core/src/world/layer.rs:305 — "struct QuirkAntiIdle {"; crates/mu-core/src/world/layer.rs:292 — "anti_idle: Option<QuirkAntiIdle>,"; crates/mu-core/src/world/types/rhostmush.toml:1 — "extends = "tinymux""; crates/mu-core/tests/world_config.rs:302 — "if let Some(anti_idle) = &mut rest.anti_idle {"; crates/mu-core/src/world/builtin.rs:112 — "("[anti_idle]\\nmode = \\"idle\\"\\n", "anti_idle.mode"),"; crates/mu-cli/tests/world_config.rs:1489 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);" |  | 3 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:248 — "anti_idle: Option<AntiIdleFields>,"; crates/mu-core/src/world/layer.rs:186 — "pub struct KeepaliveFields {"; crates/mu-cli/tests/world_config.rs:522 — "("keepalive.mode", "[keepalive]\\nmode = \\"interval\\"\\n"),"; crates/mu-cli/tests/world_config.rs:1035 — "fails_naming(&config.list(), &["games/alpha.toml", "keepalive.command"]);"; crates/mu-cli/tests/world_config.rs:1336 — "fails_naming(&config.list(), &["games/alpha.toml", "scripts"]);" |  | 3 |
| Each value is in its range | MET | crates/mu-core/src/world/check.rs:108 — "check_idle_seconds("anti_idle.seconds", seconds)"; crates/mu-core/src/world/check.rs:113 — "if seconds.is_some_and(\|seconds\| !(1..=MAX_KEEPALIVE_SECONDS).contains(&seconds)) {"; crates/mu-cli/tests/world_config.rs:556 — "("anti_idle.seconds", 86_400),"; crates/mu-cli/tests/world_config.rs:566 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 3 |
| The text of each text field | MET | crates/mu-core/src/world/check.rs:99 — "Some("") => return Err(FieldError::new("anti_idle.command", "must not be empty")),"; crates/mu-core/src/world/check.rs:100 — "Some(command) if has_line_break(command) => {"; crates/mu-cli/tests/world_config.rs:1044 — "fails_naming(&config.list(), &["games/alpha.toml", "anti_idle.command"]);"; crates/mu-cli/tests/world_config.rs:581 — ""[anti_idle]\\ncommand = \\"@@\\\\nquit\\"\\n"," |  | 3 |
| The connection fields have defaults | MET | crates/mu-core/src/world/resolve.rs:269 — "anti_idle: Some(AntiIdleFields {"; crates/mu-core/src/world/mod.rs:95 — "anti_idle_seconds: 600,"; crates/mu-cli/src/world.rs:506 — ""anti_idle.mode" => toml::Value::try_from(world.anti_idle.mode()).ok()?,"; crates/mu-cli/tests/world_config.rs:1170 — "("anti_idle", "mode = \\"off\\" # default"),"; crates/mu-cli/tests/world_config.rs:1171 — "("anti_idle", "seconds = 600 # default")," |  | 3 |
| Each built-in type sets an anti-idle command | MET | crates/mu-core/src/world/types/tinymux.toml:8 — "command = "@@""; crates/mu-core/src/world/types/evennia.toml:7 — "command = "idle""; crates/mu-core/src/world/types/aresmush.toml:7 — "command = "keepalive""; crates/mu-cli/tests/world_config.rs:1052 — "("gamma", "rhostmush", "command = \\"@@\\" # built-in tinymux"),"; crates/mu-cli/tests/world_config.rs:1084 — "let line = "command = \\"IDLE\\" # characters/alpha/aria.toml";" |  | 3 |
| Anti-idle needs a command | MET | crates/mu-core/src/world/mod.rs:323 — "if mode == AntiIdleMode::Idle && command.is_none() {"; crates/mu-core/src/world/resolve.rs:527 — ".map_err(\|error\| ConfigError::of_field(id, &error))"; crates/mu-cli/tests/world_config.rs:1097 — "fails_naming(&config.list(), &["alpha/aria", "anti_idle.command"]);"; crates/mu-cli/tests/world_config.rs:1113 — "for start in ["mode = \\"idle\\" ", "command = \\"keepalive\\" "] {" |  | 3 |
| The keepalive keeps an idle world connected | MET | crates/mu-core/src/session.rs:1317 — ".write_bytes(&[telnet::IAC, telnet::NOP], 0)"; crates/mu-core/src/session.rs:1334 — "live.last_keepalive = Some(at);"; crates/mu-core/src/world/mod.rs:285 — "idle_deadline(connected, [last_write, last_keepalive], self.seconds)"; crates/mu-core/src/world/resolve.rs:508 — "if fields.mode == Some(KeepaliveMode::Off) {"; crates/mu-core/tests/connection.rs:271 — "seconds(&[90, 150])"; crates/mu-core/tests/connection.rs:273 — "assert_eq!(lines_read(&game), b"hello\\r\\n");"; crates/mu-core/tests/connection.rs:301 — "assert_eq!((last.kind, last.text.as_str()), (EventKind::Input, "hello"));"; crates/mu-cli/tests/world_config.rs:522 — "("keepalive.mode", "[keepalive]\\nmode = \\"interval\\"\\n")," |  | 3 |
| The anti-idle line keeps the game from booting an idle player | MET | crates/mu-core/src/session.rs:433 — "let lasts = [live.last_write, live.last_anti_idle];"; crates/mu-core/src/session.rs:1349 — "live.last_anti_idle = Some(at);"; crates/mu-core/src/session.rs:1093 — "live.last_write = Some(Instant::now());"; crates/mu-core/src/world/mod.rs:359 — "(AntiIdleMode::Idle, Some(command)) => Some((command, self.seconds)),"; crates/mu-core/tests/connection.rs:354 — "seconds(&[630, 1230])"; crates/mu-core/tests/connection.rs:364 — "assert_eq!(lines_read(&game), ANTI_IDLE);"; crates/mu-core/tests/connection.rs:379 — "seconds(&[60, 150])"; crates/mu-core/tests/connection.rs:423 — "none_until(&game, start, ANTI_IDLE, 1300).await,"; crates/mu-core/tests/connection.rs:432 — "assert_eq!(time, Duration::from_secs(10));" |  | 3 |
| The journal records each anti-idle line | MET | crates/mu-core/src/session.rs:1373 — "self.record(EventKind::Input, Origin::System, &text, 0)"; crates/mu-core/src/session.rs:1358 — "PlayerSend::Gagged \| PlayerSend::Refused { .. } => return Ok(()),"; crates/mu-core/src/session.rs:1354 — "let send = run_idle_hooks(&self.settings.hooks, command, &mut notes);"; crates/mu-core/tests/connection.rs:448 — "assert_eq!(inputs, [(Source::System, "@@".to_owned())]);"; crates/mu-core/tests/scripts.rs:1015 — "assert_eq!(input_kinds(&portal), [EventKind::Input]);"; crates/mu-core/tests/scripts.rs:1032 — "assert_eq!(system_inputs(&portal), ["@@"]);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A script does not see the login line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_the_login_line | covered | pass | 3 |
| A script does not see a keepalive line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_a_keepalive_line | partial | pass | 3 |
| A script does not see an anti-idle line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_an_anti_idle_line | covered | pass | 3 |
| A second idle function | crates/mu-cli/tests/world_input.rs: a_second_idle_function | covered | pass | 3 |
| An idle function that is not a function | crates/mu-cli/tests/world_input.rs: an_idle_function_that_is_not_a_function | covered | pass | 3 |
| An idle function does not see a player line | crates/mu-core/tests/scripts.rs: an_idle_function_does_not_see_a_player_line | covered | pass | 3 |
| An idle function replaces the line | crates/mu-cli/tests/world_input.rs: an_idle_function_replaces_the_line | covered | pass | 3 |
| The idle functions run from the character to the type | crates/mu-cli/tests/world_input.rs: the_idle_functions_run_from_the_character_to_the_type | covered | pass | 3 |
| An idle function skips a deadline | crates/mu-core/tests/scripts.rs: an_idle_function_skips_a_deadline | partial | pass | 3 |
| An idle function returns a refusal | crates/mu-cli/tests/world_input.rs: an_idle_function_returns_a_refusal | covered | pass | 3 |
| An idle function returns an empty line | crates/mu-cli/tests/world_input.rs: an_idle_function_returns_an_empty_line | covered | pass | 3 |
| An idle function returns a line break | crates/mu-core/tests/scripts.rs: an_idle_function_returns_a_line_break | covered | pass | 3 |
| An error at one deadline | crates/mu-core/tests/scripts.rs: an_error_at_one_idle_deadline | partial | pass | 3 |
| The command of the type | crates/mu-cli/tests/world_input.rs: the_idle_command_of_the_type | covered | pass | 3 |
| A world with no anti-idle command | crates/mu-cli/tests/world_input.rs: a_world_with_no_anti_idle_command | covered | pass | 3 |
| A skip | crates/mu-cli/tests/world_input.rs: an_idle_skip | covered | pass | 3 |
| A command past the depth limit | crates/mu-cli/tests/telemetry_engine.rs: command_past_the_depth_limit | covered | pass | 3 |
| A command over the rate | crates/mu-cli/tests/telemetry_engine.rs: command_over_the_rate | covered | pass | 3 |
| Commands at the rate | crates/mu-cli/tests/telemetry_engine.rs: commands_at_the_rate | covered | pass | 3 |
| The keepalive lines | crates/mu-cli/tests/telemetry_engine.rs: keepalive_lines_are_counted | covered | pass | 3 |
| The anti-idle lines | crates/mu-cli/tests/telemetry_engine.rs: anti_idle_lines_are_counted | covered | pass | 3 |
| An anti-idle line in a pane of sent | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_sent | covered | pass | 3 |
| An anti-idle line in the default layout | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_the_default_layout | covered | pass | 3 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_and_scripts | covered | pass | 3 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 3 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 3 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 3 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 3 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 3 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 3 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 3 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 3 |
| The edges of each range | crates/mu-cli/tests/world_config.rs: edges_of_each_range | covered | pass | 3 |
| The edges of the attempts | crates/mu-cli/tests/world_config.rs: edges_of_the_attempts | covered | pass | 3 |
| The edges of match_kib | crates/mu-cli/tests/world_config.rs: the_edges_of_match_kib | covered | pass | 3 |
| A line break in a line field | crates/mu-cli/tests/world_config.rs: line_break_in_a_line_field | covered | pass | 3 |
| An empty anti-idle command | crates/mu-cli/tests/world_config.rs: an_empty_anti_idle_command | covered | pass | 3 |
| The edges of the line break | crates/mu-cli/tests/world_config.rs: edges_of_the_line_break | covered | pass | 3 |
| The defaults | crates/mu-cli/tests/world_config.rs: connection_defaults | covered | pass | 3 |
| The anti-idle command of each built-in type | crates/mu-cli/tests/world_config.rs: the_anti_idle_command_of_each_built_in_type | covered | pass | 3 |
| A character overrides the anti-idle command of its type | crates/mu-cli/tests/world_config.rs: a_character_overrides_the_anti_idle_command | covered | pass | 3 |
| Anti-idle with no command | crates/mu-cli/tests/world_config.rs: anti_idle_with_no_command | covered | pass | 3 |
| Anti-idle with the command of the type | crates/mu-cli/tests/world_config.rs: anti_idle_with_the_command_of_the_type | covered | pass | 3 |
| Idle | crates/mu-core/tests/connection.rs: keepalive_idle | covered | pass | 3 |
| Interval | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 3 |
| Off | crates/mu-core/tests/connection.rs: keepalive_off | covered | pass | 3 |
| The journal holds no keepalive | crates/mu-core/tests/connection.rs: journal_holds_no_keepalive | covered | pass | 3 |
| No keepalive before the login | crates/mu-core/tests/connection.rs: no_keepalive_before_login | covered | pass | 3 |
| Anti-idle after a send | crates/mu-core/tests/connection.rs: anti_idle_after_a_send | covered | pass | 3 |
| A NOP does not delay the anti-idle line | crates/mu-core/tests/connection.rs: a_nop_does_not_delay_the_anti_idle_line | covered | pass | 3 |
| The anti-idle line starts the keepalive time again | crates/mu-core/tests/connection.rs: the_anti_idle_line_starts_the_keepalive_again | covered | pass | 3 |
| Anti-idle is off by default | crates/mu-core/tests/connection.rs: anti_idle_is_off_by_default | covered | pass | 3 |
| No anti-idle line before the login | crates/mu-core/tests/connection.rs: no_anti_idle_before_the_login | covered | pass | 3 |
| An anti-idle line in the journal | crates/mu-core/tests/connection.rs: an_anti_idle_line_in_the_journal | covered | pass | 3 |
| The input functions do not see an anti-idle line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_an_anti_idle_line | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate idle-keepalive --strict`
- exit 0: `cargo build -p mu-core --locked`
- exit 0: `cargo build --workspace --locked`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/builtin|quirk/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --test connection --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/script::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/lua/)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `mise run test:games`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=anti_idle_lines_are_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_over_the_rate)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_past_the_depth_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=commands_at_the_rate)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=keepalive_lines_are_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_overrides_the_anti_idle_command)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keepalive_command_is_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_empty_anti_idle_command)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=anti_idle_with_no_command)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=anti_idle_with_the_command_of_the_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=connection_defaults)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_each_range)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_attempts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_line_break)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=line_break_in_a_line_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_anti_idle_command_of_each_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_match_kib)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_second_idle_function)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_anti_idle_command)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_idle_function_replaces_the_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_idle_function_returns_a_refusal)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_idle_function_returns_an_empty_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_idle_function_that_is_not_a_function)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_idle_skip)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_idle_command_of_the_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_idle_functions_run_from_the_character_to_the_type)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=a_nop_does_not_delay_the_anti_idle_line)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=an_anti_idle_line_in_the_journal)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=anti_idle_after_a_send)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=anti_idle_is_off_by_default)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=journal_holds_no_keepalive)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=keepalive_idle)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=keepalive_off)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=no_anti_idle_before_the_login)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=no_keepalive_before_login)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=the_anti_idle_line_starts_the_keepalive_again)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_does_not_see_a_keepalive_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_does_not_see_an_anti_idle_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_does_not_see_the_login_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_error_at_one_idle_deadline)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_idle_function_does_not_see_a_player_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_idle_function_returns_a_line_break)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_idle_function_skips_a_deadline)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_and_scripts)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_sent)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_the_default_layout)'`

## Dropped

None.

## Lens notes

- verify: All rows of prior.json are plan-phase rows. For the ones in this batch (R-1, R-2, R-5, R-6, R-7, R-8, R-10, R-11), the defect is gone at head: Hook::on_idle exists, the load keeps idle-only scripts, run and run_idle share run_with, and the named tests exist and assert what the rows asked for.
- verify: Task 7.1 is open, but its only step is this review, so it gets no finding.
- verify: Task 7.2 (suite review) comes after this review in operationGuidance, so ver-4 can only close after the review passes; it is raised because the completeness rule exempts only this review and the archive.
- verify: idle_send maps PlayerSend::Refused to Gagged with no note. Only LuaHost implements on_idle, and it turns a refusal into a held line with a script error first, so the spec holds; a future Rust hook that refuses in on_idle would skip silently.
- verify: Tasks 7.1 and 7.2 are open in apply.json. 7.1 is this review. 7.2 (suite-review, then mise run check) comes after the implementation review by the operation guidance, and mise run check already exited 0 in verification-runs.txt. This batch grades only Metrics of the worlds, so it raises no open-task finding and leaves completeness to batch 1.
- verify: Task 7.2 (line 40 of tasks.md, run /sb:suite-review) is open. The operation guidance of apply.json sequences it after the implementation review passes, so it cannot close during this review. Completeness is a change-wide check, and this batch grades only the echo requirement, so it raises no open-task finding for it.
- verify: The tests of both scenarios send the event with no streams. The code at crates/mu-tui/src/update.rs line 1990 picks Streams::sent() for each echo whatever the wire streams are, so the clause 'whatever streams its event carries' holds by reading; a test with a non-empty streams list would pin it further.
- verify: Task 7.2 (suite-review) is open in apply.json. It is change-wide, not a requirement of this batch, so batch 4 leaves the open-task finding to batch 1 to avoid a duplicate row. Task 7.1 is this review and stays open.
- verify: quirks_refuse_connection_fields in crates/mu-core/src/world/builtin.rs proves the quirk schema refuses anti_idle.mode and anti_idle.seconds: unwrap_err panics if the schema took either field.
- verify: Decision D3 matches the code: FIELD_PATHS gains the three anti_idle paths after keepalive.seconds, check_anti_idle shares the range of keepalive.seconds, and the type files set only anti_idle.command.
- verify: keepalive_idle and journal_holds_no_keepalive check their THEN when the second NOP arrives (time 150), not at 200 as the scenario says. The next NOP is due at 210, so no correct behaviour falls in between. Recorded as a remark, not a finding.
- verify: Completeness: task 7.2 (/sb:suite-review, then mise run check) is open in apply.json. It is not this review or the archive, but operationGuidance orders it after the implementation review passes. Batch 5 grades only its three requirements and leaves the change-wide open-task check to batch 1, so the merge does not get five copies of one blocker. Task 7.1 is this review and is exempt.
- verify: The prior.json rows are all plan-phase and fixed. R-10, the only row on these requirements, is gone: a_script_does_not_see_an_anti_idle_line now asserts the journal (scripts.rs lines 1015-1016).
- verify: Invariants I1, I2 and I4 hold: on_keepalive writes only IAC NOP through write_bytes (session.rs 1317). The anti-idle deadline reads only last_write and last_anti_idle (session.rs 433). on_anti_idle records Input/System after write_line (session.rs 1364-1373). Each named test exists.
- verify: D1, D2 and D5 match the code: last_anti_idle is set before the hooks run, a skip or refusal returns with no event, a failed write makes no event, and the event goes to the main stream through record. No decision-drift found.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: An idle function skips a deadline"],"**THEN** the game gets `@@` at the time 120 and no other line"] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The session cannot reach the idle functions: D4 puts run_idle on LuaHost alone, but the session holds its scripts only as dyn Hook, and the Hook trait gets no idle method. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: An idle function replaces the line"],"**THEN** stdout is the line `@@ x`"] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | LuaHost keeps only the scripts that register an input function, so a script with only mu.on_idle is dropped at the load and its idle function never runs. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Scenario: The defaults"],"**AND** stdout shows `mode = \\"off\\"` and `seconds = 600` under `anti_idle`"] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The resolved world carries anti-idle only as Option<AntiIdle> of a command and seconds, after Keepalive, which is none for off or no command. So mu world show cannot print the mode-off defaults or a type command, and D7 has no command path. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The configuration has the table `anti_idle`, and the types set its command"],"`mu world show` prints the table `anti_idle` after `keepalive`, through the snapshot of `crates/mu-core/src/world/snapshot.rs`."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | D3 and task 2.2 say mu world show prints through snapshot.rs, but that file is the directory snapshot. mu world show prints through render and value_of in mu-cli and FIELD_PATHS in resolve.rs. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: none: the line check of a `Send` has its own tests, and the property holds by that path."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | I5 (no CR or LF in an anti-idle line) has a planned enforcement point and no test. The Send path has two checks with different results: joined() replaces an LF with line_break, and player_send() drops the line with a script error. Nothing fails if run_idle output goes through the wrong one. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Requirement: The idle functions decide the anti-idle line"],"The limits of a call and the off state of a script SHALL apply as for an input function."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The input and idle functions share one off state, and a limit turns the script off. No task tests either limb: a limit hit in an idle function, or an input-function limit that should make the idle function skip. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Requirement: A Lua error in an idle function sends nothing"],"The script SHALL stay on, and the next deadline SHALL run the idle functions again."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | The scenario's idle function returns nothing after its error. So if the Lua error wrongly turned the script off, the game would still get `@@` at 120, and the test cannot prove that the script stays on. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `a_script_does_not_see_an_anti_idle_line` in `crates/mu-core/tests/scripts.rs`, and the scenario \\"A script changes a line\\" that exists."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | For the second half of I3 (idle functions never run on a player line), the design names the existing scenario 'A script changes a line'. That script has no idle function, so the test passes even if `run` calls idle functions. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-config/spec.md","Requirement: Built-in types set only quirks"],"The TOML text of a built-in type SHALL set only quirk fields: `charset`, `line_break`, `login.template` and `anti_idle.command`."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | A built-in type must set only `anti_idle.command`, so that anti-idle stays off by default. No task tests that the quirk schema refuses `anti_idle.mode` or `anti_idle.seconds`. The layer test that guards built-in fields today clears the whole keepalive table, a pattern that would hide a stray mode. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Scenario: The input functions do not see an anti-idle line"],"- **AND** the journal holds no script error"] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | Scenario 'The input functions do not see an anti-idle line' gets no test from tasks 3.1 and 3.2, which cover its requirement. The nearest test, task 4.2's `a_script_does_not_see_an_anti_idle_line`, checks only that the game gets `@@`, not the journal. |
| R-11 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`run_idle` follows `run_with` and the registration of `mu.on_input` in `crates/mu-core/src/lua.rs`."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | run_idle is planned as a second walk over the scripts that follows run_with. The off set, the slow-call note and the Outcome-to-action match would exist twice and could drift. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D2: Anti-idle is a second timer with its own clock"],"The deadline is the latest of the connect, `last_write` and `last_anti_idle`, plus the seconds."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? suggestion 0.63 | AntiIdle gets its own deadline rule (latest of connect, last_write and its last time, plus the seconds). That is the rule that Keepalive::deadline keeps for the idle mode. Two copies of one formula would sit in world/mod.rs and the timer code. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: The keepalive writes a NOP through `write_bytes`"],"its probes do not cross a proxy or a TLS terminator, and the configuration of the host sets their interval."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? should-fix 0.74 | The second reason for rejecting SO_KEEPALIVE is false: socket2, already in the lock file, sets the probe time and interval for each socket. The first reason, about proxies and TLS terminators, still holds. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I5: An anti-idle line holds no CR and no LF, whatever the idle functions return."] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  |  | I5 is stated over every string that an idle function can return, an unbounded domain. The repository already proves the same property for `joined` with proptest. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-core/src/world/check.rs",92] | resolved | resolved in round 3 from fixed ae5a2da19084676ea92f35f09a2db1bd971b9caf | 1 |  | severity? should-fix 0.82 | Nothing covers an empty anti-idle line, and `## Not covered` does not list it. `anti_idle.command = ""` passes the text check, which tests only for CR and LF, and an idle function may return an empty string. The world would then send an empty line, which may not count as activity on the game. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/changes/idle-keepalive/tasks.md",40] | fixed | 9d0297ee9e2e15abde4d6895cd40e9d0a02ce8dd | 3 |  |  | Task 7.2 is not done. Its step is a suite review of the branch, not this review or the archive. |
| R-17 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/scripts.rs",959] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | a_script_does_not_see_a_keepalive_line never checks that the game gets IAC NOP. FakeGame records only framed lines and its framer drops the NOP, so the test passes with no keepalive at all, and so cannot show that a script missed a keepalive that went out. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/scripts.rs",1030] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | an_idle_function_skips_a_deadline checks only that no line went out by 61 and that one line went out by 150. The scenario names the time 120, and the test passes with the line at any time from 62 to 150. |
| R-19 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/scripts.rs",1047] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | an_error_at_one_idle_deadline checks only that `@@ ok` went out between 61 and 150. The scenario names the time 120, and the test passes with the next deadline anywhere in that window. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The scripts run on each Send and on no other line"] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | the requirement 'The scripts run on each Send and on no other line' is PARTIAL: The code holds for all three scenarios, but the only test of 'A script does not see a keepalive line' never checks that the NOP reaches the game, so it passes with no keepalive (ver-1). |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The idle functions decide the anti-idle line"] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | the requirement 'The idle functions decide the anti-idle line' is PARTIAL: The chain, the refusal and the skip hold in code, and three scenarios are covered. The test of 'An idle function skips a deadline' does not pin the time 120 that its THEN names (ver-2). |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A Lua error in an idle function sends nothing"] | fixed | 243368b1770849734fab868b5a040cdb339f2baf | 3 |  |  | the requirement 'A Lua error in an idle function sends nothing' is PARTIAL: A held error leaves the script on and the deadline restarts from the error, but the only test does not pin the time 120 of the retry that its THEN names (ver-3). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/world.rs | 414a4196d738a37c67240626cae21aee9d3d6c0c |
| crates/mu-cli/tests/telemetry_engine.rs | 875b0269d0fade86a7fdb7f532da5cd347347a1a |
| crates/mu-cli/tests/world_config.rs | ebba322b3d9a7f5090cf1124e8cb50a1ecd920da |
| crates/mu-cli/tests/world_input.rs | ab5c565ce986f92cd7667f56bba823dd389724db |
| crates/mu-core/proptest-regressions/script.txt | 2e193414442354d227c717055b5c8816aa643c2a |
| crates/mu-core/src/lib.rs | 8f7ac0aca9da6c5008509a914f513c4ee1783e49 |
| crates/mu-core/src/lua.rs | 7da0fc10d954adc2ceac75ef3fdb1a439a0bbf70 |
| crates/mu-core/src/portal.rs | 8f0e17ceb786338642aef1fd7d5058c695d296c2 |
| crates/mu-core/src/script.rs | 61de12a44726a4b76106e257c157925a28473b5d |
| crates/mu-core/src/session.rs | 5fac6ea77d80db8b3b03111525b06f78e81c3b84 |
| crates/mu-core/src/world/builtin.rs | 67b0581f342bb5429a9d1e2b47d7a814923b22d9 |
| crates/mu-core/src/world/check.rs | 6a64f52c243d6ca77f18829705b784bae6460edd |
| crates/mu-core/src/world/layer.rs | 9311e9d96fc0ede8339ac6ddf89a35cc8ffa6984 |
| crates/mu-core/src/world/mod.rs | c0b3ea45f1bdb3fe00f0822f6749a30ffc8f0f88 |
| crates/mu-core/src/world/resolve.rs | f777ffc8c58a9e653b92498c5ff720c720edf6f6 |
| crates/mu-core/src/world/types/aresmush.toml | 18479d4f1bc9624412ef311de59c3b0962bf7c81 |
| crates/mu-core/src/world/types/evennia.toml | e97fbb04d016002e7154e8493b29aca6a48341d5 |
| crates/mu-core/src/world/types/rhostmush.toml | 4cd3398caf4bed01690c32137a4a391ba118ce22 |
| crates/mu-core/src/world/types/tinymux.toml | b70b32a4245c463fd1d951f582a9c9362988853f |
| crates/mu-core/tests/connection.rs | 5bafcc4e4492c6d1a3e94b5786e4a9b52d4b9e69 |
| crates/mu-core/tests/scripts.rs | a297d7b4fffa2974307bb17651a5e983cd806add |
| crates/mu-core/tests/world_config.rs | 8d218425435d0549f364d966c8bf198282e9604f |
| crates/mu-server/tests/live_games.rs | bde4141e935164550cef3aaae475324194122e19 |
| crates/mu-tui/src/update.rs | fb9e0521818557dc37b5dc72bf73a98e3c803e4a |
| crates/mu-tui/tests/app.rs | b1795c3f75535a3c3d909216296f80c320f94ddb |
| docs/src/content/docs/decisions/telemetry.md | 04db00787d1fa1d6799896a336f1fa3452a68eaf |
| docs/src/content/docs/decisions/world-type-profiles.md | ccdc833e76f268a2da7f79655377a0eb519f2fff |
| docs/src/content/docs/guides/configuration.md | 36cf6aaa3ac15979cdc524aba0be7bea3455fe8e |
| docs/src/content/docs/guides/telemetry.md | 1625062ee794fb5feb242e924d3a3837ca99458e |
| openspec/changes/idle-keepalive/.openspec.yaml | 7049258e378fc1e089b1977cbb20c3180747a563 |
| openspec/changes/idle-keepalive/clarify.md | 54518de9fb8859a22076a6e605695cc37b9d5c5d |
| openspec/changes/idle-keepalive/design.md | 7e893c7090980dce9d7d955cbaed5a2f94f3650c |
| openspec/changes/idle-keepalive/proposal.md | 5d6c6957a023f160d51bd2669c3b62f011b34ab1 |
| openspec/changes/idle-keepalive/specs/lua-scripts/spec.md | d62292cb797658f963b4d81a47982c6a7250b1cd |
| openspec/changes/idle-keepalive/specs/telemetry/spec.md | 3e510912054b36b4c6ba082a8a984f18338d4564 |
| openspec/changes/idle-keepalive/specs/terminal-client/spec.md | ba0c893b8d00e7d424c9791ad323e7ccb2e84eaf |
| openspec/changes/idle-keepalive/specs/world-config/spec.md | d1b83011f8517bf36c0eb1b604a8740808d844b9 |
| openspec/changes/idle-keepalive/specs/world-connection/spec.md | 3c0237b3139d3cbf12a2e1a5d3e8e03936bbea2d |
| openspec/changes/idle-keepalive/tasks.md | sha256:152e6624bbe2f2ed135509d62b2e6e097453ac32670f4ab21179b9a8b77aefa6 |
| openspec/review.json | absent |

## Plan review (2026-12-11)

Verdict approve at head ae5a2da19084676ea92f35f09a2db1bd971b9caf.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
