---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-11-29T14:39:36+00:00
head: 0d6e046674a89d38e18d2144b4998dacb7b2e84e
round: 8
next_id: 100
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
| R-99 | verify | should-fix | in-change | Segment::check refuses a segment twice in one list only, so `left = ["notice"]` with `right = ["notice"]` is a good layer. With a world in focus both sides show the notice, but statusline::cells keeps one range and drops the right one with or_else, so the right copy draws in the style of the statusline, not of notice-info. | crates/mu-tui/src/statusline.rs:110 — "let notice = within(left_notice, 0, left_cut.len()).or_else(\|\| {" | Either refuse `notice` in both lists of one layer (in layer.rs and in the check of the reply in config.rs), or let statusline::cells give a range for each side and style both in draw_statusline. Add a test of the chosen rule. |  |  | wrong-behaviour |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-18 | blocker | accepted | Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  |
| R-21 | blocker | accepted | Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0b82e9b604ccd7e289cb08c892d0c8832790bf04 | ea1c501c2840f2b883e0e7e1337856de1c5b29e50cce27aff41df4621a219f18 | 3fc027c3a59d | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | f2d375548faaeb67b43d40cb750a505892a50d73 | 7a027a5b13e397267227df69c21555f54d2d7804c30cb832ef0e1ed019f112a9 | e0ed301c991e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | a48a4922a0f1abe119d2c656d2e1d424b33cdffc | be477e85542d747e8356817b679fa414030fbf4368e2825c091b8d77f1b6be4a | e0ed301c991e | changes-requested | 64 | 0 | 0 | 16 |  |
| 4 | implementation | pass | 5085bc281059ca683656e818552082421df4a65c | 910d250f8467199e64a8ab1e4584ced4f0265f6a043520bb9dfea27849b43af3 | b597fbffc972 | changes-requested | 9 | 0 | 3 | 59 |  |
| 5 | implementation | pass | 3a10a19ba6ce173972dc9c903b106324a588eebf | eed5e7314a21bdaac19cfc63171e06a35bd0e468091115ba5a8e006538a49223 | 54fe2b6fd4d4 | changes-requested | 5 | 1 | 0 | 0 |  |
| 6 | implementation | pass | 483896029c8d0cb0a6aa290c6b16debf871aa09e | 93e67359b36046d414b76cd20ffac2346c6c6204086ef58303c97c97d4a8c507 | ada8859d7978 | approve-with-notes | 1 | 1 | 0 | 0 |  |
| 7 | implementation | pass | a8f735f1aa326a4aff51c263e1c9d471fc5cb6fa | 93e67359b36046d414b76cd20ffac2346c6c6204086ef58303c97c97d4a8c507 | ada8859d7978 | changes-requested | 1 | 0 | 0 | 18 |  |
| 8 | implementation | pass | 0d6e046674a89d38e18d2144b4998dacb7b2e84e | 38539d4da321b6e87f08ef0a4546ec851e3d7fbe50c6e089920533a28bbad5e3 | eb81d2cc98e0 | approve-with-notes | 1 | 0 | 0 | 1 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One registry names each entry | MET | crates/mu-tui/src/update.rs:1131 — "model.reply(&format!("{}{arg}: {}", entry.name, entry.description));"; crates/mu-tui/src/model.rs:1153 — "self.add_line(&owner, Kind::Info, text);"; crates/mu-tui/tests/app.rs:1688 — ".any(\|row\| support::is_info(row) && row.contains(name))"; crates/mu-tui/tests/app.rs:1690 — "assert_eq!((notice("connect"), notice("focus-next")), (true, true));"; crates/mu-tui/tests/update.rs:1217 — "["main", "editor", "scratch"]" |  | 8 |
| Each front end runs an entry the same way | MET | crates/mu-tui/src/update.rs:872 — ""/{name} is not a command, because it edits the text""; crates/mu-tui/src/update.rs:835 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/tests/app.rs:966 — "has_line(app, support::WARNING, text)"; crates/mu-tui/tests/app.rs:1640 — "bad_command(&mut app, "/undo", "not a command"),"; crates/mu-cli/tests/client.rs:881 — ".wait_top("the focus on beta/bryn", \|top\| top.contains("[beta/bryn]"))" |  | 8 |
| A bad command keeps its text | MET | crates/mu-tui/src/update.rs:866 — "(None, None) => return Err(format!("unknown command /{}", parse.name)),"; crates/mu-tui/src/update.rs:893 — "(None, Some(_)) => Err(format!("{shown} takes no argument")),"; crates/mu-tui/src/update.rs:817 — "Some(world) => Err(format!("no world is named {world}")),"; crates/mu-tui/src/update.rs:835 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/tests/app.rs:1597 — "(app.input(), has_notice(app, text))"; crates/mu-tui/tests/app.rs:975 — ".any(\|row\| row.starts_with(leader) && row.contains(text))" |  | 8 |
| Connect and disconnect a world | MET | crates/mu-tui/src/update.rs:1108 — "Ok(world) if connect => vec![Effect::Connect { world }],"; crates/mu-tui/src/update.rs:1111 — "model.hint(Level::Warning, &reason);"; crates/mu-tui/src/update.rs:436 — "ControlError::Refused(reason) => model.hint(Level::Warning, &format!("{world}: {reason}")),"; crates/mu-cli/tests/client.rs:869 — ".any(\|row\| support::is_warning(row) && row.contains("gamma/gil"))"; crates/mu-cli/tests/client.rs:1424 — ".any(\|row\| support::is_warning(row) && row.contains("no world"))"; crates/mu-cli/tests/client.rs:858 — "(false, true)"; crates/mu-tui/tests/app.rs:1650 — "("/connect".to_owned(), true)" |  | 8 |
| Quit by command | MET | crates/mu-tui/src/update.rs:831 — "model.quit_arm = None;"; crates/mu-tui/src/update.rs:843 — "model.quit_arm = Some(QuitArm::Command);"; crates/mu-tui/src/update.rs:949 — "model.hint(Level::Warning, &text);"; crates/mu-cli/tests/client.rs:917 — ".any(\|row\| support::is_warning(row) && row.contains("1 line not sent yet"))"; crates/mu-cli/tests/client.rs:929 — ".find(\|row\| support::is_warning(row))"; crates/mu-cli/tests/client.rs:892 — "assert_eq!(session.client.list_worlds().await.unwrap().len(), 2);"; crates/mu-tui/tests/app.rs:1662 — ".any(\|row\| support::is_info(row) && row.contains("connect"))" |  | 8 |
| An output shows the lines of its id | MET | crates/mu-tui/src/model.rs:1172 — "let (keys, _) = self.route(owner.world(), &notices_stream());"; crates/mu-tui/tests/app.rs:2609 — "assert_eq!(notice_lines(&rows).len(), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:2622 — "assert!(notice_lines(&main).is_empty(), "{main:?}");"; crates/mu-tui/tests/app.rs:2636 — "assert_eq!(block_rows(&mut app, "channels"), ["[channels]"]);" |  | 8 |
| One output is the main output | MET | crates/mu-tui/src/model.rs:949 — "for (id, selection) in layout.showing(name) {"; crates/mu-cli/tests/client.rs:2869 — "warning_rows(&notices)"; crates/mu-cli/tests/layout.rs:344 — "bad_layout(&["editor", "output as side above editor"], &[FILE, "main"]).await;" |  | 8 |
| A line stays in the output where it arrived | MET | crates/mu-tui/src/update.rs:1455 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/src/model.rs:895 — "let (keys, _) = self.route(notice.owner.world(), &notices_stream());"; crates/mu-tui/tests/app.rs:3493 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:3506 — "assert!(!has_a_notice_row(&mut app, "notices"));"; crates/mu-tui/tests/update.rs:1689 — "assert_eq!(count(&rows, \|row\| row == "🔶 down"), 1, "{rows:?}");"; crates/mu-cli/tests/client.rs:2938 — ".wait_rows("the notice", \|rows\| warning_rows(&sides(rows).1) > 0)"; crates/mu-cli/tests/client.rs:2985 — ".any(\|row\| support::is_warning(row.trim_start()) && row.contains("nowhere/nobody"))," |  | 8 |
| The built-in layouts | MET | crates/mu-tui/src/model.rs:1212 — "pub(crate) fn default_layout() -> Layout {"; crates/mu-cli/tests/client.rs:1919 — "assert_eq!(rules, [1, 20, 22], "{}", client.contents());"; crates/mu-cli/tests/client.rs:1854 — "assert_eq!(column_of(&client, 3, "│"), Some(56));"; crates/mu-cli/tests/client.rs:2997 — "(notice_rows(&main), warning_rows(&notices)),"; crates/mu-cli/tests/layout.rs:66 — "assert_eq!(names, ["default (built-in)"], "{text}");" |  | 8 |
| The client checks the layout that it gets | MET | crates/mu-tui/src/config.rs:181 — "Err(error) => self.notice("; crates/mu-tui/src/config.rs:182 — "Level::Error,"; crates/mu-tui/tests/app.rs:2695 — ".any(\|row\| support::is_error(row) && row.contains("layout"))," |  | 8 |
| A stream with no output gets one notice | MET | crates/mu-tui/src/update.rs:1418 — "if model.first_no_output(stream.as_str(), &id) {"; crates/mu-tui/src/model.rs:1114 — "if self.no_output.len() == NO_OUTPUT_MAX {"; crates/mu-tui/src/update.rs:1304 — "model.no_output.clear();"; crates/mu-cli/tests/client.rs:3118 — "warning_rows(&rows),"; crates/mu-tui/tests/update.rs:2037 — "(0, 1),"; crates/mu-tui/tests/update.rs:2326 — "assert!(after_256.contains("chan-public"), "{after_256}");" |  | 8 |
| A layout always keeps main and the notices | MET | crates/mu-cli/tests/client.rs:3139 — "assert_eq!(warning_rows(&client.rows()), 1, "{}", client.contents());"; crates/mu-cli/tests/client.rs:3163 — ".rposition(\|row\| support::is_warning(row.trim_start()))"; crates/mu-cli/tests/client.rs:3190 — ".any(\|row\| row.contains("[notices]") \|\| row.contains('│'))"; crates/mu-tui/src/model.rs:1124 — "pub(crate) fn notice(&mut self, level: Level, text: &str) {" |  | 8 |
| An output can show the streams of all worlds | MET | crates/mu-tui/src/model.rs:980 — "let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);"; crates/mu-cli/tests/client.rs:3207 — ".any(\|row\| row.trim() == "beta/bryn: You say, \\"[Public] hi\\"")"; crates/mu-cli/tests/client.rs:3230 — ".strip_prefix("alpha/aria: ")"; crates/mu-cli/tests/layout.rs:451 — "&["line 1", "main"]," |  | 8 |
| A line in an output of all worlds names its owner | MET | crates/mu-tui/src/model.rs:1200 — "let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];"; crates/mu-cli/tests/client.rs:3252 — ""alpha/aria: You say, \\"[Public] one\\"","; crates/mu-cli/tests/client.rs:3283 — ".strip_prefix("client: ")"; crates/mu-tui/tests/update.rs:1710 — ".strip_prefix("client: ")" |  | 8 |
| A notice has a level | MET | crates/mu-tui/src/model.rs:93 — "pub enum Level {"; crates/mu-tui/src/config.rs:105 — "self.notice(Level::Warning, &notice.text);"; crates/mu-tui/tests/update.rs:2226 — "fn a_bad_layer_is_a_warning() {" |  | 8 |
| The level follows the cause | MET | crates/mu-tui/src/update.rs:1455 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/src/update.rs:394 — "&format!("could not list the worlds: {reason}"),"; crates/mu-tui/tests/app.rs:4144 — "assert!(has_line(&mut app, support::WARNING, "no answer"));"; crates/mu-tui/tests/update.rs:2122 — "assert!(shows(&mut model, support::WARNING, "unknown command"));"; crates/mu-tui/tests/update.rs:2222 — "assert!(shows(&mut model, support::ERROR, "boom"));" |  | 8 |
| Each kind of line has a leader and a style | MET | crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/src/text.rs:131 — "(text, vec![(0, style)])"; crates/mu-tui/src/update.rs:1389 — "vec![model.line_of(Kind::System, &event.text)]"; crates/mu-cli/tests/client.rs:3758 — "look.fg == rgb(229, 192, 123)"; crates/mu-tui/tests/update.rs:2113 — "&& styles.iter().all(\|style\| style.fg == styles[0].fg),"; crates/mu-tui/tests/update.rs:2138 — "assert!(line_starting(&mut model, &support::system("connect aria ****")).is_some());" |  | 8 |
| An empty leader shows the text alone | MET | crates/mu-tui/src/text.rs:127 — "let text = match leader.filter(\|leader\| !leader.is_empty()) {"; crates/mu-tui/src/text.rs:129 — "None => clean(text),"; crates/mu-tui/tests/update.rs:2158 — "assert!(line_starting(&mut model, "unknown command").is_some());" |  | 8 |
| No line has the mark of a notice | MET | crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/tests/app.rs:3754 — "holds("alpha/aria: 🔶 unknown command")"; crates/mu-tui/tests/app.rs:3757 — "&& !holds("-- ")," |  | 8 |
| A reply shows only in the notices output | MET | crates/mu-tui/src/model.rs:1153 — "self.add_line(&owner, Kind::Info, text);"; crates/mu-tui/src/update.rs:610 — "model.reply(&format!("layouts: {}", names.join(", ")));"; crates/mu-tui/src/layouts.rs:170 — "self.reply(&line);"; crates/mu-tui/tests/update.rs:2249 — "assert!(shows(&mut model, support::INFO, "layouts: default"));"; crates/mu-tui/tests/update.rs:2254 — "statusline.starts_with("alpha/aria") && !statusline.contains("layouts:")," |  | 8 |
| An info notice shows in the statusline | MET | crates/mu-tui/src/model.rs:707 — "Level::Info => (&mut self.status_notice, Some(STATUS_NOTICE_MS)),"; crates/mu-tui/src/statusline.rs:35 — ".map(\|shown\| model.line_of(Kind::Info, &shown.text).0);"; crates/mu-tui/tests/app.rs:3819 — "assert_eq!(off, [], "{rows:#?}");"; crates/mu-tui/tests/app.rs:3831 — "(true, String::new())" |  | 8 |
| A warning or an error shows in the alert bar | MET | crates/mu-tui/src/view.rs:164 — "let style = model.part(kind.part()).add_modifier(Modifier::REVERSED);"; crates/mu-tui/src/view.rs:154 — "height: content(pane).height.min(1),"; crates/mu-tui/tests/app.rs:3890 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-tui/tests/app.rs:3893 — "assert_eq!(places(&app), before);"; crates/mu-tui/tests/update.rs:2354 — "&& row.contains("clients/devices/laptop.toml"))," |  | 8 |
| The alert bar and the statusline notice belong to a world | MET | crates/mu-tui/src/model.rs:685 — "&& (shown.owner == Owner::Client \|\| shown.owner == Owner::of(self.focused()))"; crates/mu-tui/tests/app.rs:4029 — "(None, Some(support::warning("down")))"; crates/mu-tui/tests/app.rs:4031 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");"; crates/mu-tui/tests/app.rs:4057 — "reversed && row.starts_with(support::WARNING) && row.contains("no world")," |  | 8 |
| The alert bar goes after its time or a dismiss | MET | crates/mu-tui/src/model.rs:709 — "Level::Error => (&mut self.alert, None),"; crates/mu-tui/src/model.rs:697 — "if self.alert().is_some() {"; crates/mu-tui/src/keymap.rs:218 — "keymap.bind(Chord::plain(KeyCode::Escape), EntryId::of("alert-dismiss"));"; crates/mu-tui/tests/app.rs:3927 — "(true, false, false, "Welcome, aria.".to_owned())"; crates/mu-tui/tests/app.rs:3996 — "assert!(has_line(&mut app, support::ERROR, "boom"));"; crates/mu-tui/tests/app.rs:4043 — "assert_eq!(alert_row(&mut app), Some(support::warning("down")));" |  | 8 |
| The alert bar and the statusline notice do not come back | MET | crates/mu-tui/src/model.rs:896 — "let (line, spans) = self.line_of(notice.level.kind(), &notice.text);"; crates/mu-tui/src/update.rs:437 — "ControlError::Failed(reason) => model.notice(Level::Error, &format!("{world}: {reason}")),"; crates/mu-tui/tests/update.rs:2273 — "(1, false),"; crates/mu-tui/tests/update.rs:2300 — "assert_eq!((before, model.shows_an_alert()), (false, false));"; crates/mu-tui/tests/update.rs:2373 — "count(&rows, \|row\| row == support::error("alpha/aria: boom"))," |  | 8 |
| The segments of the statusline | MET | crates/mu-config/src/label.rs:182 — "pub const LEFT_DEFAULT: [Self; 3] = [Self::World, Self::State, Self::Notice];"; crates/mu-tui/src/statusline.rs:43 — "Segment::Typed => Some(model.input().chars().count().to_string()),"; crates/mu-tui/src/statusline.rs:41 — "Segment::Connected => world.connected_ms.map(\|since\| time(model.now_ms - since)),"; crates/mu-tui/tests/app.rs:2920 — "assert_eq!(bottom_row(&mut app), "5");"; crates/mu-cli/tests/client.rs:2031 — "row.starts_with("alpha/aria \| disconnected")"; crates/mu-cli/tests/client.rs:2045 — "row.split_whitespace().last().is_some_and(is_a_young_time)"; crates/mu-cli/tests/client.rs:2058 — "is_a_young_time(row.trim())"; crates/mu-tui/tests/app.rs:2945 — "assert_eq!(bottom_row(&mut app), "alpha/aria");" |  | 8 |
| No world in focus | MET | crates/mu-tui/src/statusline.rs:82 — "let notice = (left.contains(&Segment::Notice) \|\| right.contains(&Segment::Notice))"; crates/mu-tui/src/statusline.rs:85 — "let mut text = NO_WORLD.to_owned();"; crates/mu-tui/tests/app.rs:2952 — "assert_eq!(bottom_row(&mut app), "no world");"; crates/mu-tui/tests/app.rs:3841 — "row.starts_with(&format!("no world \| {}", support::INFO)),"; crates/mu-tui/tests/app.rs:3859 — "row.starts_with(&format!("no world \| {}", support::INFO))," |  | 8 |
| The segment notice | MET | crates/mu-tui/src/statusline.rs:32 — "if segment == Segment::Notice {"; crates/mu-tui/src/model.rs:1153 — "self.add_line(&owner, Kind::Info, text);"; crates/mu-tui/src/model.rs:707 — "Level::Info => (&mut self.status_notice, Some(STATUS_NOTICE_MS)),"; crates/mu-cli/tests/config_store.rs:1209 — "let line = "statusline.left = [\\"world\\", \\"state\\", \\"notice\\"] # default";"; crates/mu-cli/tests/config_store.rs:1210 — "assert!(has_line(&output, line), "{line}: {}", stdout(&output));" |  | 8 |
| Each part of the chrome has a style | MET | crates/mu-config/src/theme.rs:48 — "pub const ALL: [Self; 13] = ["; crates/mu-tui/src/model.rs:1077 — "let leader = self.theme.style(kind.part()).leader.as_deref();"; crates/mu-cli/tests/client.rs:3359 — "wait_cells(&client, "[alpha/aria]", \|look\| {"; crates/mu-cli/tests/client.rs:3382 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:3450 — "&& red.iter().all(\|look\| look.fg == vt100::Color::Idx(1))" |  | 8 |
| The theme table sets each field of a style | MET | crates/mu-config/src/theme.rs:313 — ""leader" => self.leader = Some(leader(part, value)?),"; crates/mu-config/src/theme.rs:347 — "let leader = self"; crates/mu-cli/tests/config_store.rs:1382 — ""theme.tab-focus.bold = false # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:3486 — "look.fg == vt100::Color::Idx(2) && look.bold && look.underline"; crates/mu-config/tests/theme.rs:310 — "prop_assert_eq!(Theme::from_reply(&theme.to_reply()), Ok(theme));" |  | 8 |
| The built-in styles of the notice parts | MET | crates/mu-config/src/theme.rs:392 — "(Part::NoticeError, led("#e06c75", true, "⛔")),"; crates/mu-config/src/theme.rs:393 — "(Part::System, led("#7f848e", false, "🔌")),"; crates/mu-config/tests/theme.rs:118 — "(Part::NoticeError, led(rgb(0xe0, 0x6c, 0x75), true, "⛔")),"; crates/mu-cli/tests/config_store.rs:1424 — ""theme.notice-error.leader = \\"⛔\\" # default"," |  | 8 |
| The leader of a part | MET | crates/mu-config/src/theme.rs:521 — "if !part.has_leader() {"; crates/mu-config/src/theme.rs:537 — "if !crate::filter::STORE.keeps(text) {"; crates/mu-config/src/theme.rs:540 — "if text.graphemes(true).count() > LEADER_GRAPHEMES {"; crates/mu-cli/tests/client.rs:3744 — ".any(\|row\| row.starts_with("!! ") && row.contains("unknown command"))"; crates/mu-cli/tests/client.rs:2747 — ".is_some_and(\|cell\| cell.inverse() && !cell.contents().trim().is_empty())"; crates/mu-cli/tests/config_store.rs:1463 — "let line = "theme.system.leader = \\"🇺🇸🇺🇸🇺🇸🇺🇸\\" # clients/global.toml";"; crates/mu-cli/tests/config_store.rs:1392 — "one_line_with(&output, &["clients/global.toml", path]);" |  | 8 |
| The place command puts a block on the screen | MET | crates/mu-tui/src/layouts.rs:111 — "self.notice(Level::Warning, &format!("{sentence}: {error}"));"; crates/mu-tui/tests/app.rs:3084 — "assert_eq!((&rows[18], &rows[20]), (&rule, &rule), "{rows:?}");"; crates/mu-tui/tests/app.rs:3062 — "app.notices_of(Level::Warning)" |  | 8 |
| The pane commands hide and resize a block | MET | crates/mu-tui/src/layouts.rs:100 — "self.notice(Level::Warning, &error.to_string());"; crates/mu-tui/tests/app.rs:3132 — "assert_eq!(divider_column(&mut app), Some(40));"; crates/mu-tui/tests/app.rs:3147 — "assert!(notice_with(&mut app, &["notices"]));" |  | 8 |
| The plan commands list and edit the lines | MET | crates/mu-tui/src/layouts.rs:170 — "self.reply(&line);"; crates/mu-tui/tests/app.rs:3212 — ""💬 1. output","; crates/mu-tui/tests/app.rs:3250 — "assert!(notice_with(&mut app, &["line 2", "main"]));" |  | 8 |
| A change keeps the other lines of the plan | MET | crates/mu-tui/src/layouts.rs:95 — "self.notice(Level::Info, REWRITTEN);"; crates/mu-tui/src/arrange.rs:336 — "self.notice(Level::Info, REWRITTEN);"; crates/mu-tui/tests/app.rs:3156 — "assert_eq!(lines[..4], sidebar_lines()[..4]);"; crates/mu-tui/tests/app.rs:3177 — "app.notices_of(Level::Info)" |  | 8 |
| A failed save puts the layout of the server back | MET | crates/mu-tui/src/update.rs:334 — "model.notice(Level::Warning, &text);"; crates/mu-tui/tests/update.rs:1317 — "assert_eq!(notices_of(&model, "clients/devices/laptop.toml"), 1);"; crates/mu-cli/tests/client.rs:2312 — "support::is_warning(row.trim_start())" |  | 8 |
| The layout commands choose and name a layout | MET | crates/mu-tui/src/layouts.rs:274 — "self.notice(Level::Warning, &error.to_string());"; crates/mu-cli/tests/client.rs:2486 — ".any(\|row\| support::is_warning(row) && row.contains("default"))"; crates/mu-cli/tests/client.rs:2448 — "has_config_line(&shown, "layout = \\"default\\" # clients/devices/laptop.toml")," |  | 8 |
| The name of a layout saved from a built-in layout | MET | crates/mu-tui/src/layouts.rs:78 — "&format!("the layout is not saved: {error}. Use /layout save <name>"),"; crates/mu-cli/tests/client.rs:2411 — ".any(\|row\| row.starts_with("🔶 the layout is not saved"))"; crates/mu-cli/tests/client.rs:2350 — "place_of(config.path(), "laptop.alpha.aria")," |  | 8 |
| The layout here command sets the layout of one world | MET | crates/mu-tui/src/layouts.rs:247 — ""no world has the focus, so /layout here sets no layout","; crates/mu-tui/src/layouts.rs:232 — ""this world has a layout of its own, so the screen does not change. Use /layout here <name>","; crates/mu-cli/tests/client.rs:2550 — ".any(\|row\| support::is_warning(row) && row.contains("no world has the focus"))"; crates/mu-cli/tests/client.rs:2588 — "support::is_warning(row.trim_start())" |  | 8 |
| Lines show their source | MET | crates/mu-tui/src/update.rs:1388 — "Some(Source::SOURCE_SYSTEM \| Source::SOURCE_CREDENTIAL) => {"; crates/mu-tui/src/update.rs:1389 — "vec![model.line_of(Kind::System, &event.text)]"; crates/mu-tui/src/text.rs:128 — "Some(leader) => format!("{} {}", clean(leader), clean(text)),"; crates/mu-tui/tests/app.rs:258 — "["🔌 connect aria ****", "> hello", "You say, \\"hello\\""]"; crates/mu-tui/tests/app.rs:568 — "assert_eq!(rows(&mut app), ["before", "abc"]);" |  | 8 |
| Enter sends the input to the world in focus | MET | crates/mu-tui/src/update.rs:1139 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/src/update.rs:1455 — "model.keep_notice(Owner::World(world), Level::Warning, &notice);"; crates/mu-tui/tests/app.rs:337 — ".any(\|row\| support::is_warning(row) && row.contains("no world")),"; crates/mu-tui/tests/app.rs:351 — ""🔶 alpha/aria is not connected""; crates/mu-cli/tests/client.rs:596 — ".any(\|row\| support::is_warning(row) && row.contains("line break"))" |  | 8 |
| Ctrl+C quits the client only | MET | crates/mu-tui/src/update.rs:948 — "let text = format!("{count} not sent yet, quit again to leave and drop them");"; crates/mu-tui/src/update.rs:949 — "model.hint(Level::Warning, &text);"; crates/mu-tui/tests/app.rs:1323 — "support::is_warning(&alert) && alert.contains("3 lines not sent yet"),"; crates/mu-tui/tests/app.rs:1326 — "assert_eq!(press(&mut app, ctrl('c')), [Effect::Quit]);"; crates/mu-cli/tests/client.rs:243 — ".all(\|world\| world.state == WorldState::WORLD_STATE_CONNECTED)" |  | 8 |
| A refused text stops the sends after it | MET | crates/mu-tui/src/update.rs:1453 — "let notice = format!("{reason}{}", in_history(kept));"; crates/mu-tui/src/update.rs:1526 — "Level::Error,"; crates/mu-tui/tests/app.rs:1022 — "assert!(has_notice(&mut app, "not connected (1 in history)"));"; crates/mu-tui/tests/app.rs:966 — "has_line(app, support::WARNING, text)"; crates/mu-tui/tests/app.rs:1274 — ""2 lines that waited went back""; crates/mu-tui/tests/app.rs:1905 — "assert!(has_notice(&mut app, "(1 in history)"));" |  | 8 |
| Alt+R joins the lines in place | MET | crates/mu-tui/src/update.rs:1192 — "model.hint(Level::Warning, &no_world("no line break joins the lines"));"; crates/mu-tui/src/update.rs:1205 — "model.hint(Level::Warning, &hint);"; crates/mu-tui/src/update.rs:1211 — ""the world in focus sets no line break, so the lines stay as they are","; crates/mu-tui/tests/app.rs:1238 — ".any(\|row\| support::is_warning(row) && row.contains("line break")),"; crates/mu-tui/tests/app.rs:1383 — "assert!(has_notice(&mut app, "does not know the line break"));"; crates/mu-tui/tests/app.rs:1423 — "assert!(has_notice(&mut app, "line break"));" |  | 8 |
| The top row shows the first list | MET | crates/mu-tui/src/view.rs:391 — "let mut spans = if model.first_list {"; crates/mu-tui/src/view.rs:392 — "vec![Span::styled("listing worlds", tab)]"; crates/mu-tui/src/model.rs:848 — "if self.first_list {"; crates/mu-tui/src/model.rs:879 — "for kept in &mut self.notices {"; crates/mu-tui/src/update.rs:1139 — "model.hint(Level::Warning, &no_world("the line goes nowhere"));"; crates/mu-tui/src/update.rs:392 — "model.notice("; crates/mu-tui/src/update.rs:451 — "model.notice(Level::Warning, WIDTH_NOTICE);"; crates/mu-tui/tests/app.rs:966 — "has_line(app, support::WARNING, text)"; crates/mu-tui/tests/app.rs:972 — "support::dismiss(app);"; crates/mu-tui/tests/app.rs:2259 — "assert!(has_notice(&mut app, "no world"), "{:?}", rows(&mut app));"; crates/mu-tui/tests/app.rs:2338 — "has_line(&mut app, support::ERROR, "boom")," |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the entries | crates/mu-tui/tests/app.rs: help_lists_the_entries | covered | pass | 8 |
| An entry takes the id of a block | crates/mu-tui/tests/update.rs: a_block_argument_lists_the_ids_of_the_plan | covered | pass | 8 |
| A key and a command give the same focus | crates/mu-cli/tests/client.rs: a_key_and_a_command_give_the_same_focus | covered | pass | 8 |
| An editing entry is not a command | crates/mu-tui/tests/app.rs: an_editing_entry_is_not_a_command | covered | pass | 8 |
| An unknown command | crates/mu-tui/tests/app.rs: an_unknown_command | covered | pass | 8 |
| A missing world | crates/mu-tui/tests/app.rs: a_missing_world | covered | pass | 8 |
| An argument to an entry that takes none | crates/mu-tui/tests/app.rs: an_argument_to_an_entry_that_takes_none | covered | pass | 8 |
| An unknown world | crates/mu-tui/tests/app.rs: an_unknown_world | covered | pass | 8 |
| Connect the world in focus | crates/mu-cli/tests/client.rs: connect_the_world_in_focus | covered | pass | 8 |
| Disconnect a named world | crates/mu-cli/tests/client.rs: disconnect_a_named_world | covered | pass | 8 |
| A key bound to connect with no world in focus | crates/mu-cli/tests/client.rs: a_key_bound_to_connect_with_no_world_in_focus | covered | pass | 8 |
| Connect with no world in focus | crates/mu-tui/tests/app.rs: connect_with_no_world_in_focus | covered | pass | 8 |
| A trailing space is no argument | crates/mu-cli/tests/client.rs: a_trailing_space_is_no_argument | covered | pass | 8 |
| Disconnect an unknown world | crates/mu-cli/tests/client.rs: disconnect_an_unknown_world | covered | pass | 8 |
| Quit | crates/mu-cli/tests/client.rs: quit_by_command | covered | pass | 8 |
| Quit twice while a text waits | crates/mu-cli/tests/client.rs: quit_twice_while_a_text_waits | covered | pass | 8 |
| Another command cancels the quit | crates/mu-cli/tests/client.rs: another_command_cancels_the_quit | covered | pass | 8 |
| A command with no world in focus | crates/mu-tui/tests/app.rs: a_command_with_no_world_in_focus | covered | pass | 8 |
| One output shows the notices too | crates/mu-tui/tests/app.rs: one_output_shows_the_notices_too | covered | pass | 8 |
| An output for the notices | crates/mu-tui/tests/app.rs: an_output_for_the_notices | covered | pass | 8 |
| An output with no stream yet | crates/mu-tui/tests/app.rs: an_output_with_no_stream_yet | covered | pass | 8 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 8 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 8 |
| A refused line goes to the notices | crates/mu-tui/tests/app.rs: a_refused_line_goes_to_the_notices_block | covered | pass | 8 |
| A refused line of a world that lost the focus | crates/mu-tui/tests/app.rs: a_refused_line_of_another_world_waits_in_its_notices | covered | pass | 8 |
| A refused line after a Reset | crates/mu-tui/tests/update.rs: a_refused_line_notice_comes_back_after_a_reset | covered | pass | 8 |
| A line with no world goes to the notices | crates/mu-cli/tests/client.rs: a_line_with_no_world_goes_to_the_notices | covered | pass | 8 |
| A notice shows under the world in focus only | crates/mu-tui/tests/app.rs: a_notice_shows_under_the_world_in_focus_only | covered | pass | 8 |
| An output that comes later starts with new lines | crates/mu-tui/tests/app.rs: an_output_that_comes_later_starts_with_new_lines | covered | pass | 8 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 8 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 8 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 8 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 8 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 8 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | covered | pass | 8 |
| A layout with no editor from the server | crates/mu-tui/tests/app.rs: a_layout_with_no_editor_from_the_server | covered | pass | 8 |
| A channel with no output | crates/mu-cli/tests/client.rs: a_channel_with_no_output | covered | pass | 8 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | covered | pass | 8 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 8 |
| The notice comes back after 256 newer pairs | crates/mu-tui/tests/update.rs: the_notice_comes_back_after_256_newer_pairs | covered | pass | 8 |
| Hide the main output | crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 8 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | covered | pass | 8 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 8 |
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 8 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 8 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 8 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 8 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 8 |
| A place command with the scope | crates/mu-cli/tests/client.rs: a_place_command_with_the_scope | covered | pass | 8 |
| Two worlds in one pane | crates/mu-cli/tests/client.rs: two_worlds_in_one_pane | covered | pass | 8 |
| A notice in an output of all worlds | crates/mu-cli/tests/client.rs: a_notice_in_an_output_of_all_worlds | covered | pass | 8 |
| A bad layer is a warning | crates/mu-tui/tests/update.rs: a_bad_layer_is_a_warning | covered | pass | 8 |
| A send with no reply is a warning | crates/mu-tui/tests/app.rs: a_send_with_no_reply_is_a_warning; crates/mu-tui/tests/send.rs: send_with_no_answer_is_refused | covered | pass | 8 |
| A bad command is a warning | crates/mu-tui/tests/update.rs: a_bad_command_is_a_warning | covered | pass | 8 |
| A failed list is an error | crates/mu-tui/tests/update.rs: a_failed_list_is_an_error | covered | pass | 8 |
| The leader and the style of a warning | crates/mu-cli/tests/client.rs: the_leader_and_the_style_of_a_warning; crates/mu-tui/tests/update.rs: the_leader_and_the_style_of_a_warning | covered | pass | 8 |
| A system line | crates/mu-tui/tests/update.rs: a_system_line | covered | pass | 8 |
| An empty leader | crates/mu-tui/tests/update.rs: an_empty_leader | covered | pass | 8 |
| No mark | crates/mu-tui/tests/app.rs: no_line_has_the_mark | covered | pass | 8 |
| The list of the layouts | crates/mu-tui/tests/update.rs: the_list_of_the_layouts | covered | pass | 8 |
| A rewritten plan | crates/mu-tui/tests/app.rs: a_rewritten_plan | covered | pass | 8 |
| The notice goes after 5 seconds | crates/mu-tui/tests/app.rs: the_notice_goes_after_5_seconds | covered | pass | 8 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 8 |
| A newer warning replaces the alert bar | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_alert | covered | pass | 8 |
| A bad layer at the start | crates/mu-tui/tests/update.rs: a_warning_of_the_first_configuration_shows | covered | pass | 8 |
| A refused line of a world that lost the focus | crates/mu-tui/tests/app.rs: a_refused_line_of_a_world_that_lost_the_focus | covered | pass | 8 |
| A notice of no world | crates/mu-tui/tests/app.rs: a_notice_of_no_world | covered | pass | 8 |
| A warning goes after 10 seconds | crates/mu-tui/tests/app.rs: a_warning_goes_after_10_seconds | covered | pass | 8 |
| An error stays | crates/mu-tui/tests/app.rs: an_error_stays | covered | pass | 8 |
| Esc dismisses the alert bar | crates/mu-tui/tests/app.rs: esc_dismisses_the_alert | covered | pass | 8 |
| Esc with no alert bar | crates/mu-tui/tests/app.rs: esc_with_no_alert | covered | pass | 8 |
| Esc keeps the alert bar of another world | crates/mu-tui/tests/app.rs: esc_keeps_the_alert_of_a_world_without_the_focus | covered | pass | 8 |
| A Reset after a dismiss | crates/mu-tui/tests/update.rs: a_reset_after_a_dismiss | covered | pass | 8 |
| A Reset while lines wait | crates/mu-tui/tests/update.rs: a_reset_while_lines_wait | covered | pass | 8 |
| A failed connect after a Reset | crates/mu-tui/tests/update.rs: a_failed_control_comes_back_after_a_reset | covered | pass | 8 |
| The typed count | crates/mu-tui/tests/app.rs: the_typed_count | covered | pass | 8 |
| The state after a disconnect | crates/mu-cli/tests/client.rs: the_state_after_a_disconnect | covered | pass | 8 |
| The idle time after a send | crates/mu-cli/tests/client.rs: the_idle_time_after_a_send | covered | pass | 8 |
| The connected time | crates/mu-cli/tests/client.rs: the_connected_time | covered | pass | 8 |
| No connected time while disconnected | crates/mu-tui/tests/app.rs: no_connected_time_while_disconnected | covered | pass | 8 |
| No worlds | crates/mu-tui/tests/app.rs: no_world_in_the_statusline | covered | pass | 8 |
| A notice with no world | crates/mu-tui/tests/app.rs: a_notice_with_no_world | covered | pass | 8 |
| The default left side holds the notice | crates/mu-cli/tests/config_store.rs: the_default_left_side_holds_the_notice | covered | pass | 8 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 8 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 8 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 8 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | covered | pass | 8 |
| A device changes one field | crates/mu-cli/tests/config_store.rs: a_device_changes_one_field | covered | pass | 8 |
| The client draws the merged style | crates/mu-cli/tests/client.rs: the_client_draws_the_merged_style | covered | pass | 8 |
| The leader defaults with their source | crates/mu-cli/tests/config_store.rs: the_leader_defaults_with_their_source | covered | pass | 8 |
| A leader of the user | crates/mu-cli/tests/client.rs: a_leader_of_the_user | covered | pass | 8 |
| A leader on another part | crates/mu-cli/tests/config_store.rs: a_leader_on_another_part | covered | pass | 8 |
| A leader that is too long | crates/mu-cli/tests/config_store.rs: a_leader_that_is_too_long | covered | pass | 8 |
| A leader with a control character | crates/mu-cli/tests/config_store.rs: a_leader_with_a_control_character | covered | pass | 8 |
| Four flags | crates/mu-cli/tests/config_store.rs: four_flags | covered | pass | 8 |
| Five flags | crates/mu-cli/tests/config_store.rs: five_flags | covered | pass | 8 |
| Four wide graphemes | crates/mu-cli/tests/config_store.rs: four_wide_graphemes | covered | pass | 8 |
| Add the notices | crates/mu-tui/tests/app.rs: add_the_notices | covered | pass | 8 |
| Move the tabs | crates/mu-tui/tests/app.rs: move_the_tabs | covered | pass | 8 |
| A bad sentence | crates/mu-tui/tests/app.rs: a_bad_sentence | covered | pass | 8 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 8 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | covered | pass | 8 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 8 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 8 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | covered | pass | 8 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 8 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 8 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 8 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | covered | pass | 8 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 8 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 8 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 8 |
| The server refuses | crates/mu-cli/tests/client.rs: the_server_refuses; crates/mu-tui/tests/update.rs: a_failed_save_puts_the_layout_back | covered | pass | 8 |
| The last good layout comes back | crates/mu-tui/tests/update.rs: the_last_good_layout_comes_back | covered | pass | 8 |
| A change after a failed save | crates/mu-tui/tests/update.rs: a_change_after_a_failed_save_sets_the_choice_again | covered | pass | 8 |
| Use a built-in layout | crates/mu-cli/tests/client.rs: use_a_built_in_layout | covered | pass | 8 |
| Save under a name | crates/mu-cli/tests/client.rs: save_under_a_name | covered | pass | 8 |
| A save over a built-in name | crates/mu-cli/tests/client.rs: a_save_over_a_built_in_name | covered | pass | 8 |
| A save from the built-in layout of one world | crates/mu-cli/tests/client.rs: a_save_from_the_built_in_layout_of_one_world | covered | pass | 8 |
| The other world keeps its layout | crates/mu-cli/tests/client.rs: the_other_world_keeps_its_layout | covered | pass | 8 |
| A name that is too long | crates/mu-cli/tests/client.rs: a_name_that_is_too_long | covered | pass | 8 |
| A device with a built-in name | crates/mu-cli/tests/client.rs: a_device_with_a_built_in_name | covered | pass | 8 |
| A layout for this world | crates/mu-cli/tests/client.rs: a_layout_for_this_world | covered | pass | 8 |
| Remove the layout of this world | crates/mu-cli/tests/client.rs: remove_the_layout_of_this_world | covered | pass | 8 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_for_layout_here | covered | pass | 8 |
| An unknown layout for this world | crates/mu-cli/tests/client.rs: an_unknown_layout_for_this_world | covered | pass | 8 |
| A use behind an entry | crates/mu-cli/tests/client.rs: a_use_behind_an_entry | covered | pass | 8 |
| The next layout of a world entry | crates/mu-cli/tests/client.rs: the_next_layout_of_a_world_entry | covered | pass | 8 |
| Prefixes | crates/mu-tui/tests/app.rs: line_prefixes | covered | pass | 8 |
| Control characters | crates/mu-tui/tests/app.rs: control_characters_are_replaced | covered | pass | 8 |
| Colors | crates/mu-tui/tests/app.rs: colors | covered | pass | 8 |
| Other escape sequences | crates/mu-tui/tests/app.rs: other_escape_sequences | covered | pass | 8 |
| A line goes to the world in focus | crates/mu-tui/tests/app.rs: a_line_goes_to_the_world_in_focus | covered | pass | 8 |
| An empty line | crates/mu-tui/tests/app.rs: an_empty_line | covered | pass | 8 |
| Enter with no world | crates/mu-tui/tests/app.rs: enter_with_no_world | covered | pass | 8 |
| A refused line | crates/mu-tui/tests/app.rs: a_refused_line | covered | pass | 8 |
| A refused line after more text | crates/mu-tui/tests/app.rs: a_refused_line_after_more_text | covered | pass | 8 |
| Ctrl+M sends | crates/mu-tui/tests/app.rs: ctrl_m_sends | covered | pass | 8 |
| A pose of two lines | crates/mu-cli/tests/client.rs: a_pose_of_two_lines | covered | pass | 8 |
| A line break that the world refuses | crates/mu-cli/tests/client.rs: a_line_break_that_the_world_refuses | covered | pass | 8 |
| Quit | crates/mu-cli/tests/client.rs: ctrl_c_quits_client_only | covered | pass | 8 |
| Quit while lines wait | crates/mu-tui/tests/app.rs: quit_with_waiting_sends_asks_again | covered | pass | 8 |
| Quit while only the line with the server waits | crates/mu-tui/tests/app.rs: quit_with_only_the_line_with_the_server_asks_again | covered | pass | 8 |
| Another key between the two | crates/mu-tui/tests/app.rs: another_key_cancels_the_second_quit | covered | pass | 8 |
| A line that the server refuses | crates/mu-tui/tests/app.rs: a_line_that_the_server_refuses | covered | pass | 8 |
| The last line is refused | crates/mu-tui/tests/app.rs: the_last_line_is_refused | covered | pass | 8 |
| A refused send of Enter with a send after it | crates/mu-tui/tests/app.rs: a_refused_send_of_enter_with_a_send_after_it | covered | pass | 8 |
| The sends stay apart | crates/mu-tui/tests/app.rs: the_sends_stay_apart | covered | pass | 8 |
| The stream ends while lines wait | crates/mu-tui/tests/app.rs: the_stream_ends_while_lines_wait | covered | pass | 8 |
| Lines of two worlds wait | crates/mu-tui/tests/app.rs: lines_of_two_worlds_wait | covered | pass | 8 |
| A refusal out of focus | crates/mu-tui/tests/app.rs: a_refusal_out_of_focus | covered | pass | 8 |
| The server resets while lines wait | crates/mu-tui/tests/app.rs: the_server_resets_while_lines_wait | covered | pass | 8 |
| A refusal during a walk of the history | crates/mu-tui/tests/app.rs: a_refusal_during_a_walk_of_the_history | covered | pass | 8 |
| A refusal after the stream ended | crates/mu-tui/tests/app.rs: a_refusal_after_the_stream_ended | covered | pass | 8 |
| The lines become one line | crates/mu-tui/tests/app.rs: lines_become_one_line | covered | pass | 8 |
| A world with no line break | crates/mu-tui/tests/app.rs: join_with_no_line_break | covered | pass | 8 |
| A line break that the editor cannot hold | crates/mu-tui/tests/app.rs: line_break_that_the_editor_cannot_hold_is_no_line_break | covered | pass | 8 |
| A world that the first list did not hold | crates/mu-tui/tests/app.rs: list_takes_the_line_break_of_a_new_world | covered | pass | 8 |
| The server resets while a list is with it | crates/mu-tui/tests/app.rs: reset_during_a_list_asks_again_after_its_reply | covered | pass | 8 |
| A list that failed | crates/mu-tui/tests/app.rs: failed_list_names_its_reason_at_alt_r | covered | pass | 8 |
| A list with a new world | crates/mu-tui/tests/app.rs: list_adds_a_world_that_the_client_did_not_hold | covered | pass | 8 |
| No world in focus | crates/mu-tui/tests/app.rs: alt_r_with_no_world_names_the_line_break | covered | pass | 8 |
| A line break that the client does not know | crates/mu-tui/tests/app.rs: unknown_line_break_asks_the_server | covered | pass | 8 |
| Before the first list | crates/mu-tui/tests/app.rs: before_the_first_list | covered | pass | 8 |
| A send before the first list | crates/mu-tui/tests/app.rs: a_send_before_the_first_list | covered | pass | 8 |
| Text typed before the first list | crates/mu-tui/tests/app.rs: text_typed_before_the_first_list | covered | pass | 8 |
| An event before the first list | crates/mu-tui/tests/app.rs: an_event_before_the_first_list | covered | pass | 8 |
| A focus key before the first list | crates/mu-tui/tests/app.rs: a_focus_key_before_the_first_list | covered | pass | 8 |
| A failed first list after an event | crates/mu-tui/tests/app.rs: a_failed_first_list_after_an_event | covered | pass | 8 |
| A notice before the first list | crates/mu-tui/tests/app.rs: a_notice_before_the_first_list | covered | pass | 8 |
| The first list fails | crates/mu-tui/tests/app.rs: the_first_list_fails | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 218 --json milestone,projectItems`
- exit 0: `rg -n 'emoji-data' openspec/changes/client-notices/design.md`
- exit 0: `rg -n 'graphemes' openspec/changes/client-notices/design.md`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked && mise run deny`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test config_store --test client --locked`
- exit 0: `cargo nextest run -p mu-config -p mu-cli --test config_store --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked && cargo nextest run -p mu-cli --test client --locked -E 'test(=a_leader_of_the_user)'`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-tui --test width --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test send --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_notice_comes_back_after_256_newer_pairs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --test send --locked`
- exit 0: `cargo nextest run -p mu-tui --test send --test app --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_keeps_the_alert_of_a_world_without_the_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_control_comes_back_after_a_reset)'`
- exit 0: `rg -n '^verdict:' openspec/changes/client-notices/review.md`
- exit 0: `mise run docs:check && cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_look_of_/)'`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=help_lists_the_entries)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_block_argument_lists_the_ids_of_the_plan)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_and_a_command_give_the_same_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editing_entry_is_not_a_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_missing_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_argument_to_an_entry_that_takes_none)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=connect_the_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=disconnect_a_named_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_key_bound_to_connect_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=connect_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_trailing_space_is_no_argument)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=disconnect_an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_by_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=quit_twice_while_a_text_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=another_command_cancels_the_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_with_no_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layout_with_no_editor_from_the_server)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_channel_with_no_output)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_notice_comes_back_after_256_newer_pairs)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_from_another_world)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=patterns_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_main_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_id_all)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_scope_after_the_place)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_place_command_with_the_scope)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=two_worlds_in_one_pane)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_notice_of_no_world_has_the_owner_client)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_layer_is_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_with_no_reply_is_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=send_with_no_answer_is_refused)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_bad_command_is_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_list_is_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_leader_and_the_style_of_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_leader_and_the_style_of_a_warning)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_system_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_empty_leader)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_line_has_the_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_list_of_the_layouts)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rewritten_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_notice_goes_after_5_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_hide)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_of_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_warning_goes_after_10_seconds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_error_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_dismisses_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_with_no_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_after_a_dismiss)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_reset_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_typed_count)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_state_after_a_disconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_idle_time_after_a_send)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_connected_time)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_connected_time_while_disconnected)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_world_in_the_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_with_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_left_side_holds_the_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_leader_defaults_with_their_source)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_leader_of_the_user)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_on_another_part)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_leader_with_a_control_character)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_flags)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=five_flags)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_wide_graphemes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=add_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=move_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_bad_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_a_line_by_its_id)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=delete_a_line_that_others_need)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_save_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_good_layout_comes_back)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_after_a_failed_save_sets_the_choice_again)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=use_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_under_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_over_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_other_world_keeps_its_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_device_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=remove_the_layout_of_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_for_layout_here)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_unknown_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_use_behind_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_next_layout_of_a_world_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_prefixes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=control_characters_are_replaced)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=colors)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=other_escape_sequences)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_line_goes_to_the_world_in_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_empty_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_after_more_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_m_sends)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_pose_of_two_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_break_that_the_world_refuses)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=ctrl_c_quits_client_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_waiting_sends_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=quit_with_only_the_line_with_the_server_asks_again)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=another_key_cancels_the_second_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_line_that_the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_last_line_is_refused)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_send_of_enter_with_a_send_after_it)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_sends_stay_apart)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_stream_ends_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_of_two_worlds_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_out_of_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_server_resets_while_lines_wait)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_during_a_walk_of_the_history)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refusal_after_the_stream_ended)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=lines_become_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=join_with_no_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=line_break_that_the_editor_cannot_hold_is_no_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_takes_the_line_break_of_a_new_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=reset_during_a_list_asks_again_after_its_reply)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=failed_list_names_its_reason_at_alt_r)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_adds_a_world_that_the_client_did_not_hold)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=alt_r_with_no_world_names_the_line_break)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=unknown_line_break_asks_the_server)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=text_typed_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_event_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_key_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_failed_first_list_after_an_event)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_before_the_first_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_first_list_fails)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_keeps_the_alert_of_a_world_without_the_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_control_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_in_an_output_of_all_worlds)'`

## Dropped

None.

## Lens notes

- verify: Every run of verification-runs.txt exited 0, including the one-test runs of each scenario of this batch.
- verify: Task 7.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: The scenarios of this batch say the screen shows a warning or info line. The client-notices spec says the alert bar shows a warning line too, so a CLI test that matches the alert bar row still checks the THEN. The mu-tui tests dismiss the alert bar first and read the pane.
- verify: Outside this batch: prior row R-98 (fixed) is gone at head. dismiss_alert in crates/mu-tui/src/model.rs clears the alert only when one shows for the focus.
- verify: Task 7.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: The mu-cli test a_refused_line_goes_to_the_notices checks only the text of the refusal in the notices pane, not that it is the last line or a warning line. The mu-tui test a_refused_line_goes_to_the_notices_block asserts the exact last line, so the scenario is still covered.
- verify: hide_the_only_output_of_the_notices reads the rows from the last warning row to the end as one text, so that a wrapped warning still matches. A non-notice line after the warning that held the word notices would also pass. This is not raised as a finding, because no such line comes in the test.
- verify: a_layout_with_no_editor_from_the_server reads the whole screen, so the alert bar row alone can satisfy it. The scenario says the screen shows an error line, so this read is enough for that THEN.
- verify: No row of prior.json falls in this batch: R-98 concerns alert-dismiss, a requirement of another batch.
- verify: R-98 (alert-dismiss cleared the alert of a world without the focus) is gone at head: dismiss_alert in crates/mu-tui/src/model.rs removes the alert only when alert() shows, and esc_keeps_the_alert_of_a_world_without_the_focus passed in a verification run.
- verify: unlisted-edge: after a Reset, the replay of the journal makes the warning of a stream with no output again (no_output is cleared), and show_notice sets the alert bar with it, also when the user dismissed it before. D5 counts only a replay of Kept as a replay, so this is a new notice of the Reset, but Not covered does not list it.
- verify: a_rewritten_plan checks the 256-color value Color::Indexed(75), because the model of the test has no truecolor caps, where the scenario names COLORTERM truecolor and red 97, green 175, blue 239. The built-in value of notice-info is pinned by the theme tests of another batch.
- verify: Task 7.1 is open: its only step is this review, so it gets no open-task finding.
- verify: unlisted-edge: `notice` in both the left and the right list with a world in focus. Both copies show, and only the left one takes the style of notice-info (ver-1). Not covered of design.md does not list it.
- verify: Task 5.2 names `no_worlds` for the scenario No worlds, but both tests of that name check the tab row and the hint, not the statusline. The scenario is proven by no_world_in_the_statusline in crates/mu-tui/tests/app.rs, which asserts the row equals `no world` and passed in the run of `cargo nextest run -p mu-tui --test app --locked`.
- verify: a_notice_with_no_world sets `right = []` and the layout REWRITE, where the scenario names the default segments and the layout default. The THEN, a row that starts with `no world \| 💬 `, does not depend on the right side, because the path with no world shows only `no world` and the notice. a_notice_on_the_right_with_no_world covers a notice on the right side.
- verify: D7 says that statusline::row gives the row as spans. At head, row gives a String, statusline::cells gives the text and the byte range of the notice, and draw_statusline in view.rs builds the spans. The cells take the style that D7 names, so this is a change of shape with no change of behaviour.
- verify: The right default `["idle"]` of the requirement The segments of the statusline has no test of `mu config show`. It is not a scenario, and the change does not change it.
- verify: Task 7.1 is open, and its only step is this review, so it gets no open-task finding.
- verify: The test the_client_draws_the_merged_style starts the client with no --device laptop, where the scenario names it. The layer is global, so the device does not change the THEN; the test predates the change.
- verify: The control-character check of a leader runs before the grapheme count in theme::leader, so a long leader with a control character names the control character. Both make the layer bad, as the requirement says.
- verify: The helper notice_with in crates/mu-tui/tests/app.rs reads the kept notices of Level::Warning, not the screen rows. keep_notice always draws the line through show_notice and add_line with the kind of its level, so a kept warning is a warning line in each pane that shows the stream notices. The level gap of R-39 is closed.
- verify: the_server_refuses matches clients/devices/laptop.toml anywhere on the screen, where the warning of the bad layer at attach also names it. The reason in the refusal notice is asserted by a_failed_save_puts_the_layout_back in crates/mu-tui/tests/update.rs, so the scenario holds across the two tests.
- verify: restore_layouts ends arrange mode with an info hint, the server did not take the change, so arrange mode ended with no save, beside the warning of the refusal. D2 names info only for the end of arrange mode by a change of the configuration. No scenario of this batch covers it.
- verify: a_refused_line reads the last row of main with no dismiss. If the line never reached main, the alert bar row holds the same text, so the test passes from the alert bar alone. The scenario names the screen, and the spec counts the alert bar as a warning line, so this is no finding. The routing to the pane of the refused world is proved by a_line_that_the_server_refuses and a_refusal_out_of_focus, which dismiss first.
- verify: enter_with_no_world and join_with_no_line_break read the screen with no dismiss. Both scenarios name the screen, so the alert bar row meets them.
- verify: Esc runs alert-dismiss and so cancels the armed second Ctrl+C, as the requirement says any other key does. The tests of the quit read the alert bar row for this reason.
- verify: has_notice in crates/mu-tui/tests/app.rs now calls has_line with support::WARNING, and has_line runs support::dismiss before it reads the screen. So the three tests of R-53, R-54 and R-55 assert the warning level, and a_notice_before_the_first_list (R-86) cannot pass from the alert bar alone.
- verify: a_send_before_the_first_list, an_event_before_the_first_list and a_focus_key_before_the_first_list prove that the server records no player event because Enter returns no effect. That is the only path to a Send in update.rs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: An info notice shows in the statusline"],"It SHALL show with its leader and the style of `notice-info`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.76 | D7 draws the segment notice as plain text in the style of the statusline, but the requirement asks for the style of notice-info. No scenario checks that style, so no test forces it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: The strip and the statusline notice do not come back"],"A Reset SHALL replay the kept notices into the outputs, with the level, the leader and the style that each had."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The requirement replays each kept notice with the leader and style it had. D1 replays it with the theme at the time of the Reset, and refuses the old leader as its rejected alternative. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A channel with no output"],"the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.74 | The scenario A channel with no output needs a warning line. Its call site bypasses Model::notice and Model::hint of D1. D2 has no row for it, and the rule of the requirement does not clearly make it a warning. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A use behind an entry"],"the screen shows a warning line that contains `/layout here`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.69 | The scenario A use behind an entry needs a warning line, but /layout use is not refused: it sends its effect. So the rule of the requirement makes the notice info. D2 has no row for it. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: A leader of the user"],"**THEN** the pane of `main` shows a line that starts with `!! ` and contains `unknown command`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.73 | The scenario 'A leader of the user' has no planned test: tasks 2.1 and 2.2 cover its requirement but name only the refusal tests and four_wide_graphemes, none of which draws a user leader on the screen. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",683] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | scope? deviates-design 0.64 | The main-spec scenario 'A place command with the scope' still requires the mark after the owner prefix. The delta of client-layout does not modify its requirement, and no task rewrites its test, so after D3 the test fails or the spec keeps the mark. |
| R-7 | 1 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",723] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.66 | The main-spec scenario 'A notice in an output of all worlds' still requires `client: -- `. The delta does not modify its requirement and no task rewrites its test. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A Reset shows no notice in the strip or the statusline."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I4 says a Reset shows no notice in the strip, but the Reset path itself makes a new hint when sends wait (return_waiting). D2 lists no level for it; as the return of refused sends it reads as a warning, and by D5 a warning sets the strip. No planned test pins which rule wins for that edge. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A `Shown` holds the level, the full text and the `now_ms` of its arrival."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s and 10 s times count from Model::now_ms at arrival, but now_ms only moves on Msg::Clock at start and Msg::Tick, and no tick runs while no time segment and no flash or strip shows. A warning that comes after a quiet minute gets a stale `since` and leaves the strip at the first tick, within 1 s. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"`flash` shows while `now_ms - since < 5000`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s rule of the statusline notice has only its outer edge tested (gone at 5000). No test asserts it still shows at 4999, so a notice that goes after 1 s passes a_rewritten_plan and the_notice_goes_after_5_seconds. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A warning in `strip` shows while `now_ms - since < 10000`, and an error shows until a dismiss."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 10 s rule of a warning has only its outer edge tested (gone at 10000). No test asserts the strip still shows at 9999, so a strip that goes early passes. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader of more than 4 graphemes, by `unicode-segmentation`"] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The grapheme limit has edges that do not tell graphemes from chars: 'abcde' is 5 of each and the four blue circles are 4 of each. A check by chars().count() passes both, and would refuse a leader of 4 flags or 4 skin-tone emoji (8 chars, 4 graphemes). |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"The server refuses it, and the client cleans the leader of a reply."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I2 names a_leader_of_a_reply_is_cleaned, but a reply with a control character in a leader never reaches a clean: the client reads the reply with Theme::from_reply, which runs Style::set, which D4 makes refuse it. The test cannot pass the edge value to the clean that it names. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: No line that the client adds starts with `-- `. Enforced: `crates/mu-tui/src/text.rs`. Test: `no_line_has_the_mark` in `crates/mu-tui/tests/app.rs`."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I1 and the scenario 'No mark' check that a line starts with `-- `. In a pane of all worlds each line starts with its owner prefix, so a line `client: -- x` passes the check; no_line_has_the_mark cannot catch the mark where ped-2 and ped-3 show it stays. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Migration Plan"],"None. The rule a6n6mqwf1n holds: no release exists, so the change has no migration."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The Migration Plan cites a rule id that no file of the repository holds at head. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader that is not a string, and one with a control character."] | resolved | resolved in round 3 from fixed f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | D4 refuses a leader with a control character but names no check. mu-config already has a control-character test in filter.rs. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"- [ ] 7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)."] | resolved | resolved in round 4 from fixed 016a652a59b064e24f89985dc168f18ece940f84 | 3 |  | severity? should-fix 0.67 | ver-1.8: Task 7.2 is not done: mise.toml has no task screenshots at head.; ver-2.1: Task 7.2 is not done: mise.toml has no task screenshots, and the pull request holds no screenshots.; ver-3.4: Task 7.2 is not done.; ver-4.2: Task 7.2 is not done: apply.json lists it with done false.; ver-6.6: Task 7.2 is not done: no screenshots task or script is in the diff, and its box is open. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"- [ ] 7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | accepted | ticket: none; reason: Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  | operator override |  | ver-1.9: Task 7.3 is not done: the suite review of the branch has not run.; ver-2.2: Task 7.3 is not done: the suite review of the branch and mise run check are not recorded.; ver-3.5: Task 7.3 is not done.; ver-4.3: Task 7.3 is not done: apply.json lists it with done false.; ver-6.7: Task 7.3 is not done: its box is open. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Requirement: No world in focus"],"If a side lists `notice`, the segment `notice` SHALL follow `no world` after ` \| `."] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  | severity? should-fix 0.72 | With no world in focus, statusline::cells looks for `notice` only in the left list (`model.segments.0`). A configuration with `right = ["notice"]` shows `no world` and no notice, although the requirement says that a notice on either side follows `no world`. The guide says the same as the requirement. No scenario tests a notice on the right side. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"7.2 Add the task `screenshots` to `mise.toml` and its script (design.md D10)."] | resolved | resolved in round 4 from fixed 016a652a59b064e24f89985dc168f18ece940f84 | 3 |  | severity? should-fix 0.75 | ver-5.1: Task 7.2 is not done: the task screenshots, its script, the capture of a window for Rex and Ghostty, and the screenshots in the pull request.; ver-7.10: Task 7.2 is not done: the screenshots task and the captures on Rex and Ghostty. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Acceptance"],"7.3 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | accepted | ticket: none; reason: Task 7.3 runs the suite review and mise run check after this review passes, so it cannot be done before the review. |  | operator override |  | ver-5.2: Task 7.3 is not done: the suite review of the branch and the run of mise run check.; ver-7.11: Task 7.3 is not done: the suite review of the branch and a passing mise run check. |
| R-22 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",967] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The helper has_notice, which bad_command uses, accepts a row with the leader of any level. So an_unknown_command, a_missing_world, an_unknown_world, an_argument_to_an_entry_that_takes_none, an_editing_entry_is_not_a_command and connect_with_no_world_in_focus pass if the bad command shows as an info or an error line, where each scenario names a warning line. |
| R-23 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1662] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | help_lists_the_entries accepts a notice row of any level, where the scenario names an info line. The lines of /help could be warnings and the test still passes, and no other test pins /help as info. |
| R-24 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1636] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_command_with_no_world_in_focus accepts a notice row of any level, where the scenario names an info line. |
| R-25 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",861] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | disconnect_an_unknown_world accepts a notice row of any level, where the scenario names a warning line. |
| R-26 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",1416] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_key_bound_to_connect_with_no_world_in_focus accepts a notice row of any level, where the scenario names a warning line. |
| R-27 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",909] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | quit_twice_while_a_text_waits accepts a notice row of any level for the first quit, where the scenario names a warning line. |
| R-28 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",921] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | last_hint_holds, which another_command_cancels_the_quit uses for the hint after the last Enter, takes the last notice row of any level, where the scenario names a warning line. |
| R-29 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2015] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The Reset test of a stream with no output passes with the behaviour broken: a Reset keeps the strip, so the old strip over main holds chan-public even if no notice comes back. |
| R-30 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3098] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A channel with no output asks for one warning line, but both tests count a notice of any level, so an info or error notice passes. |
| R-31 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2664] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A layout with no editor from the server asks for an error line, but the test accepts a notice of any level. |
| R-32 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2918] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line with no world goes to the notices asks for a warning line in notices, but both tests accept a notice of any level. |
| R-33 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3140] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Hide the only output of the notices asks for a warning line that contains notices, but the test takes the last notice of any level. |
| R-34 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3208] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A place command with the scope asks for a line that starts with alpha/aria and the warning leader, but the test accepts any notice leader after the owner. |
| R-35 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3261] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A notice in an output of all worlds asks for a line that starts with client and the warning leader, but both tests accept any notice leader. |
| R-36 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3749] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_rewritten_plan does not assert the colour 97/175/239 that the scenario names. Its search for the info line of main also matches the statusline row 23, so when main lacks the line the colour check compares a cell with itself. |
| R-37 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2101] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | Both tests of the style of a warning line match the strip first: the strip covers the top row of main and draws with model.part, not with the spans of the line. A notice line with no style still passes. |
| R-38 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3919] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | esc_dismisses_the_strip checks the error line through Model::notices, the list of kept texts, not the outputs. A dismiss that also cleared the line from the panes would pass. |
| R-39 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3033] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The helper notice_with reads only the text of the kept notices, not their level or the screen. The scenarios A bad sentence, The editor stays, A size of the first block and Delete a line that others need name a warning line. Their tests pass if the notice is info or error, or has no leader. |
| R-40 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2303] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the_server_refuses checks that any row is a notice of any level. The warning of the bad layer at attach already satisfies it and already names clients/devices/laptop.toml, so the level of the refusal notice is never asserted. |
| R-41 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2476] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_save_over_a_built_in_name accepts a notice of any level that contains default, where the scenario names a warning line. |
| R-42 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2540] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | no_world_in_focus_for_layout_here accepts a notice of any level, where the scenario names a warning line. |
| R-43 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2577] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_use_behind_an_entry checks only that a row contains /layout here. It checks no leader, so the notice can be info, error or bare text and the test still passes, though the scenario names a warning line. |
| R-44 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Enter with no world"],"**THEN** the screen shows a warning line that contains `no world`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Enter with no world asks for a warning line, but enter_with_no_world accepts a row with any notice leader (info, warning or error), so a wrong level passes. |
| R-45 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line break that the world refuses"],"**THEN** the screen shows a warning line that contains `line break`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line break that the world refuses asks for a warning line, but its only test accepts any notice leader. |
| R-46 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Quit while lines wait"],"the screen shows a warning line that contains `3 lines not sent yet`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario Quit while lines wait asks for a warning line, but quit_with_waiting_sends_asks_again checks has_notice, which takes any notice leader. |
| R-47 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line that the server refuses"],"**AND** the screen shows a warning line"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line that the server refuses asks for a warning line, but a_line_that_the_server_refuses checks has_notice, which takes any level. |
| R-48 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: The stream ends while lines wait"],"**AND** the screen shows an error line that contains `2 lines that waited`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario The stream ends while lines wait asks for an error line, but the_stream_ends_while_lines_wait checks has_notice, so a warning or info line passes. The error level is only asserted on the Reset path in update.rs. |
| R-49 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A refusal during a walk of the history"],"**AND** the screen shows a warning line that contains `(1 in history)`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A refusal during a walk of the history asks for a warning line, but its test checks has_notice, which takes any level. |
| R-50 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A world with no line break"],"**AND** the screen shows a warning line that contains `line break`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A world with no line break asks for a warning line, but join_with_no_line_break accepts any notice leader. |
| R-51 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: No world in focus"],"**AND** the screen shows a warning line that contains `line break`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario No world in focus of Alt+R asks for a warning line, but alt_r_with_no_world_names_the_line_break checks has_notice, which takes any level. |
| R-52 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A line break that the client does not know"],"**AND** the screen shows a warning line that contains `does not know the line break`"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | The scenario A line break that the client does not know asks for a warning line, but unknown_line_break_asks_the_server checks has_notice, which takes any level. |
| R-53 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2233] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_send_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the send hint became an info or an error notice, the test would still pass. No other test checks the level of this hint. |
| R-54 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2268] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | an_event_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. |
| R-55 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2278] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | a_focus_key_before_the_first_list checks for a notice of any level that holds `no world`, but the scenario asks for a warning line. If the level changed, the test would still pass. |
| R-56 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One registry names each entry"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'One registry names each entry' is PARTIAL: The code shows the lines of /help as info replies, but the only test of Help lists the entries accepts a row of any notice level, where the scenario names an info line (ver-2). |
| R-57 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each front end runs an entry the same way"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Each front end runs an entry the same way' is PARTIAL: A key and a command give the same focus is covered. An editing entry is not a command is tested only through has_notice, which accepts any notice level, where the scenario names a warning line (ver-1). |
| R-58 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A bad command keeps its text"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A bad command keeps its text' is PARTIAL: The code makes each bad command a warning and keeps the text, and the four tests check the editor and the text. They accept a notice of any level, where each scenario names a warning line (ver-1). |
| R-59 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Connect and disconnect a world"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Connect and disconnect a world' is PARTIAL: Connect the world in focus, Disconnect a named world and A trailing space is no argument are covered. The three scenarios that name a warning line are tested with checks that accept any notice level (ver-1, ver-4, ver-5). |
| R-60 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Quit by command"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Quit by command' is PARTIAL: Quit is covered. Quit twice while a text waits and Another command cancels the quit accept a notice of any level where they name a warning line, and A command with no world in focus accepts any level where it names an info line (ver-6, ver-7, ver-3). |
| R-61 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line stays in the output where it arrived"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A line stays in the output where it arrived' is PARTIAL: The code gives each scenario its THEN, but the only tests of A line with no world goes to the notices accept a notice of any level, not the warning line that the scenario names (ver-6). |
| R-62 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client checks the layout that it gets"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The client checks the layout that it gets' is PARTIAL: The code keeps the layout and adds an error notice, but the only test accepts a notice of any level where the scenario asks for an error line (ver-5). |
| R-63 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stream with no output gets one notice"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | the requirement 'A stream with no output gets one notice' is PARTIAL: The Reset test passes with no notice after the Reset, because the strip from before it still holds chan-public (ver-3), and the tests of A channel with no output do not assert the warning level (ver-4). |
| R-64 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A layout always keeps main and the notices"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A layout always keeps main and the notices' is PARTIAL: Hide the main output and Hide a second output of the notices hold with strong tests, but the only test of Hide the only output of the notices accepts a notice of any level (ver-7). |
| R-65 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An output can show the streams of all worlds"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'An output can show the streams of all worlds' is PARTIAL: The layout checks and the page from another world hold, but the only test of A place command with the scope accepts any notice leader after the owner, where the scenario names the warning leader (ver-8). |
| R-66 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A line in an output of all worlds names its owner"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A line in an output of all worlds names its owner' is PARTIAL: Two worlds in one pane holds, but the tests of A notice in an output of all worlds accept any notice leader after client:, where the scenario names the warning leader (ver-9). |
| R-67 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each kind of line has a leader and a style"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Each kind of line has a leader and a style' is PARTIAL: The code gives each line its leader and one span of the part style, and the system line test holds. The only tests of the warning style read the strip row, which draws with its own style, so the style of the warning line itself is not asserted (ver-2). |
| R-68 | 3 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An info notice shows in the statusline"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'An info notice shows in the statusline' is PARTIAL: The code shows the notice with its leader in the style of notice-info for 5 seconds, and the 4999/5000 test holds. The scenario A rewritten plan names the colour 97/175/239 and an info line in main; its test asserts neither firmly (ver-1). |
| R-69 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The strip goes after its time or a dismiss"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The strip goes after its time or a dismiss' is PARTIAL: The times, the error that stays, Esc and Esc with no strip hold in code and tests. The scenario Esc dismisses the strip names the error line in the outputs, and its test reads the kept texts instead (ver-3). |
| R-70 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The place command puts a block on the screen"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  | severity? should-fix 0.64 | the requirement 'The place command puts a block on the screen' is PARTIAL: The only test of A bad sentence does not assert a warning line on the screen (ver-1). Move the tabs does not assert the rules around the tabs. |
| R-71 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The pane commands hide and resize a block"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The pane commands hide and resize a block' is PARTIAL: The tests of The editor stays and A size of the first block do not assert the warning level (ver-1). |
| R-72 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The plan commands list and edit the lines"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The plan commands list and edit the lines' is PARTIAL: The test of Delete a line that others need does not assert the warning level (ver-1). |
| R-73 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A failed save puts the layout of the server back"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A failed save puts the layout of the server back' is PARTIAL: The test of The server refuses never asserts that the refusal is a warning line; the bad-layer warning at attach meets its is_notice check (ver-2). |
| R-74 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The layout commands choose and name a layout"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The layout commands choose and name a layout' is PARTIAL: The test of A save over a built-in name accepts a notice of any level (ver-3). |
| R-75 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The layout here command sets the layout of one world"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'The layout here command sets the layout of one world' is PARTIAL: The tests of No world in focus and A use behind an entry do not assert a warning line (ver-4, ver-5). |
| R-76 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Enter sends the input to the world in focus"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Enter sends the input to the world in focus' is PARTIAL: The code gives the warning level, but the only tests of Enter with no world and A line break that the world refuses accept any notice leader, so they pass with the wrong level (ver-1, ver-2). |
| R-77 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Ctrl+C quits the client only"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Ctrl+C quits the client only' is PARTIAL: The only test of Quit while lines wait checks has_notice, which takes any level where the scenario names a warning line (ver-3). The other three scenarios hold and are tested. |
| R-78 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A refused text stops the sends after it"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'A refused text stops the sends after it' is PARTIAL: The code gives the levels the scenarios name, but the only tests of A line that the server refuses, The stream ends while lines wait and A refusal during a walk of the history accept any notice leader (ver-4, ver-5, ver-6). |
| R-79 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Alt+R joins the lines in place"] | resolved | resolved in round 4 from fixed fd3b4ec01efe457c748c1c6c3023dd497886780f | 3 |  |  | the requirement 'Alt+R joins the lines in place' is PARTIAL: The code gives the warning level, but the only tests of A world with no line break, No world in focus and A line break that the client does not know accept any notice leader (ver-7, ver-8, ver-9). |
| R-80 | 3 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The top row shows the first list"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | the requirement 'The top row shows the first list' is PARTIAL: The code gives each THEN. But the only tests of three scenarios (A send, An event, A focus key before the first list) accept a notice of any level, where each scenario asks for a warning line (ver-1, ver-2, ver-3). |
| R-81 | 4 | 7 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A stream with no output gets one notice"],"It SHALL show no other such notice for that stream and world until the client starts again."] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  | severity? should-fix 0.62 | The client remembers at most NO_OUTPUT_MAX (256) pairs of a stream and a world. After 256 newer pairs, the first pair gets its warning again before the client starts again, which the requirement forbids. The bound predates the change, but the delta restates the requirement, and Not covered of design.md does not list the edge. |
| R-82 | 4 | 7 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-notices/spec.md","Requirement: The level follows the cause"],"If a call to the server fails, the server sends bad data, or the event stream ends, the notice SHALL be an error."] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  | severity? should-fix 0.79 | A connect or disconnect call that fails, such as one with no answer in 30 s (a reason the client writes itself), shows as a warning. The requirement says a failed call to the server is an error. Not covered lists only the save of a layout for this mix-up. |
| R-83 | 4 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2032] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line counts the rows of main after focus_next with no dismiss. The warning belongs to beta/bryn, so its alert bar draws over the top row of main of beta/bryn and holds chan-public. The count is 1 if the line reaches the notices of beta/bryn, and also 1 if it reaches no pane, so the test cannot fail for the routing that the scenario names. It is the only test of The notice of a stream goes to the world of the line. |
| R-84 | 4 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2646] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | The mu-tui test an_output_that_comes_later_starts_with_new_lines reads main with no dismiss. The warning of /focus nowhere/nobody still shows in the alert bar over the top row of main, since /place of the built-in layout adds no newer warning, so the check of a warning row with nowhere/nobody passes from the alert bar alone, also if the line left main. The test in crates/mu-cli/tests/client.rs dismisses first and still proves the scenario. |
| R-85 | 4 | 7 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3726] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | a_leader_of_the_user accepts any row that starts with `!! ` and contains `unknown command`. The alert bar draws the same leader and text over the top row of main, which starts at column 0, so the wait matches the alert bar row at once. The test passes if the notice line in main lacks the user leader. The sibling test the_leader_and_the_style_of_a_warning dismisses the alert bar first for this reason, and this test does not. |
| R-86 | 4 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2313] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | a_notice_before_the_first_list cannot fail if the kept notice of no world does not move into the pane of alpha/aria. The warning of the probe sets an alert of no world, which shows with each focus, and the alert bar draws its leader and text over the top row of main. So has_notice finds the alert bar row whether the line is in the pane or not. The scenario names the pane of alpha/aria. |
| R-87 | 4 | 7 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The list of the layouts"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | covered row 'The list of the layouts' has no verification run |
| R-88 | 4 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The leader of a part"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | the requirement 'The leader of a part' is PARTIAL: The checks of the leader hold in code and in their tests: another part, too long, a control character, four and five flags, and four wide graphemes. The only test of the scenario A leader of the user matches the alert bar row, which shows the same leader and text over main, so it passes if the notice line in main lacks the user leader (ver-1). |
| R-89 | 4 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The place command puts a block on the screen"] | resolved | resolved in round 7 from fixed 4442d79a74f2923cd6b113fa7aca7300e27e04c8 | 4 |  |  | the requirement 'The place command puts a block on the screen' is PARTIAL: Add the notices and A bad sentence hold, and their tests assert the THEN. The only test of Move the tabs asserts the row of the tabs, not the rule above and the rule below it that the scenario names (ver-1). |
| R-90 | 5 | 7 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",1456] | resolved | resolved in round 7 from fixed 248e4209e48e880a14f7c4c79f576155387db748 | 5 |  | severity? should-fix 0.70 | A send call that fails, such as one with no answer in 30 s (a reason the client writes itself) or a transport error, becomes Reply::Refused, and on_reply makes every refusal a warning. The requirement makes a failed call to the server an error. Task 5.9 split refusal from failure for connect and disconnect only, and Not covered lists only the save of a layout for this mix-up. |
| R-91 | 5 | 7 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3134] | resolved | resolved in round 7 from fixed 248e4209e48e880a14f7c4c79f576155387db748 | 5 |  | scope? deviates-design 0.66 | hide_the_main_output waits for any warning row that contains main, with no dismiss. The alert bar draws the same leader and text over the top row of main, so the test passes if the warning line never reaches the pane of main. |
| R-92 | 5 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",2156] | resolved | resolved in round 7 from fixed 248e4209e48e880a14f7c4c79f576155387db748 | 5 |  |  | an_empty_leader reads the first screen row that starts with `unknown command` with no dismiss. The warning of /nosuch shows in the alert bar, which draws the same line_of text over the top row of main from column 0, so the test passes from the alert bar alone, also if the notice line never reaches the pane of main that the scenario names. It is the only test of the scenario An empty leader; the sibling tests the_leader_and_the_style_of_a_warning and a_leader_of_the_user dismiss first for this reason. |
| R-93 | 5 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/send.rs",95] | resolved | resolved in round 7 from fixed 248e4209e48e880a14f7c4c79f576155387db748 | 5 |  |  | I6 names run.rs as its Enforced path and a_notice_takes_the_time_of_its_message as its Test, and D11 says a test of the loop passes a fake clock. The test calls update_at itself and never runs the loop, so it passes if event_loop called update with no clock read before each message. |
| R-95 | 5 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An empty leader shows the text alone"] | resolved | resolved in round 7 from fixed 248e4209e48e880a14f7c4c79f576155387db748 | 5 |  |  | the requirement 'An empty leader shows the text alone' is PARTIAL: The code gives the text alone for an empty leader, but the only test of An empty leader matches the alert bar row with no dismiss, so it does not prove that the pane of main shows the line (ver-1). |
| R-96 | 6 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3803] | resolved | resolved in round 7 from fixed 80b9262c14ee0df4c3f09b57be3054e614407737 | 6 |  |  | a_rewritten_plan checks the color of one cell of the statusline, column 0, which holds the leader. The scenario names the cells of the notice. A wrong byte range for the segment notice that colors only the leader still passes, and no other test reads the color of the notice text in the statusline. |
| R-98 | 7 | 8 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/model.rs",696] | resolved | resolved in round 8 from fixed 6ab75f65a9193573c396058ee33e951c7e7687d6 | 7 |  |  | alert-dismiss clears the alert of every world, also when no alert bar shows. With an error of alpha/aria kept while beta/bryn has the focus, Esc on beta/bryn shows nothing to dismiss but drops the error, so it never shows when alpha/aria gets the focus back. The requirement says alert-dismiss does nothing with no alert bar, and an error stays until the user dismisses it. Not covered of design.md does not list this input. |
| R-99 | 8 | 8 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/statusline.rs",110] | fixed | e8f8265cc42ff59c50654a9f81bf52ff1935050a | 8 |  |  | Segment::check refuses a segment twice in one list only, so `left = ["notice"]` with `right = ["notice"]` is a good layer. With a world in focus both sides show the notice, but statusline::cells keeps one range and drops the right one with or_else, so the right copy draws in the style of the statusline, not of notice-info. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 9c2b669d9628095ef0f89d677dec97eb866cae02 |
| crates/mu-cli/Cargo.toml | 4f2ebf9e24be28c7cff9a7ba165c14275008b425 |
| crates/mu-cli/src/client.rs | c0250cfad6d143f344b4fcf76bfcb768c1b38303 |
| crates/mu-cli/tests/client.rs | ae2e6e9c1dd3f00d343cea15bc14ccf01e853f1e |
| crates/mu-cli/tests/config_store.rs | 0669488b2f72856ab668338c9b773c12c28a1c43 |
| crates/mu-cli/tests/support/mod.rs | 24d9ccf3f1edf09a5221bdccc27e77b4fca01a70 |
| crates/mu-cli/tests/workspace_boundary.rs | d00482ecb4529dbc9323615b2c44980ffae9fc99 |
| crates/mu-config/Cargo.toml | db83f111b4c596969ff09589172733e07485f03a |
| crates/mu-config/src/entries.rs | 4898eb813cda37e107775a60d3d95b55f2b6842f |
| crates/mu-config/src/label.rs | c49ed1c293ba9c38a9bfa48bd16b64c5a9e0a85f |
| crates/mu-config/src/theme.rs | 743c47e9bbf149c3fc2683117a6594e5b42c862f |
| crates/mu-config/tests/layer.rs | 230dd4fc466cf9a009a47afdd2662f2fccf7cd91 |
| crates/mu-config/tests/theme.rs | 759269a3d4708f9aa12cb88714e4f1f31acf87d0 |
| crates/mu-tui/src/arrange.rs | fe39c505d1f9f8ad73a19398e012870d9f02ffb5 |
| crates/mu-tui/src/config.rs | 717745209dc9bafad1b9d50e3f85df3108d44d4f |
| crates/mu-tui/src/keymap.rs | 18a78631d1f25a93c5aa2b275ab65c2b6a610600 |
| crates/mu-tui/src/layouts.rs | 8b66ee708164b4689f9ab4e9c355409ffde1fd08 |
| crates/mu-tui/src/lib.rs | a75b927adf9b15739d312f025f7f9f1fddc8cdda |
| crates/mu-tui/src/model.rs | 2bfd44a9d8b2571a3db23e1d4da23ae02f977f1b |
| crates/mu-tui/src/registry.rs | 88656a3d40d41cfe9ab4cc80e076e31cd6ecd3ef |
| crates/mu-tui/src/run.rs | e75127b01dd8c34128cb73d3d08b3c7bfe33455d |
| crates/mu-tui/src/statusline.rs | 6e11e0f0a5994623759b65877dbb0bfc55dfeb28 |
| crates/mu-tui/src/text.rs | 055130e9ad1f9b2b84e83eb8ef3193aa2e89090a |
| crates/mu-tui/src/update.rs | bcc8ea6139f540b0bee88dde310dfca2c254fada |
| crates/mu-tui/src/view.rs | bb9cbf953c272f31592a2941b34755ae42bd2b1d |
| crates/mu-tui/tests/app.rs | a2aa9bf4a96ce1861309fd859d518d9f5c963280 |
| crates/mu-tui/tests/arrange.rs | 74d4bd00a03e3574de32bdffa635a585e591476e |
| crates/mu-tui/tests/send.rs | 5a1225b5ae386cf046582c0277474d589a2f3fe9 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_statusline_notice.snap | 0c6634cf943c26ba6c7b19af1116cb25510a78cb |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_system_line.snap | f77cd9da8657918d95fc03381371286d0dd6f7af |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_warning_alert.snap | 4ba7b64cc06cd03aa7b9b2773fc30c55c703009b |
| crates/mu-tui/tests/snapshots/app__the_look_of_an_error_alert.snap | 2b0a418a8ddf0a64adb419fe85c5c2b7096b57a9 |
| crates/mu-tui/tests/support/mod.rs | 3db4f24a3bde9e337fcb6d378f07309cd02a08fc |
| crates/mu-tui/tests/update.rs | 68b2ebacc9719cc98841d6470cad51c29a54dbea |
| crates/mu-tui/tests/width.rs | e20cdef51d6e64d2db181c6fd3ac6f854831e94e |
| docs/src/content/docs/contributing/tui-style.md | 8d940cc0838a1ef76e7a754a116f47aba1731aa2 |
| docs/src/content/docs/decisions/client-chrome.md | 4572fe90592a5197e927fa37294077af3c80838d |
| docs/src/content/docs/decisions/client-notices.md | bc338b96d31bf4999cee0a46e9faa08087b82df9 |
| docs/src/content/docs/guides/client.md | 994236fa821679036a2910473dae5d5b777d23bf |
| docs/src/content/docs/guides/first-run.md | 27b29e838a2f6d22302d3ea9051f24ea091182f0 |
| openspec/changes/client-notices/.openspec.yaml | c5e7f8ee3b5811bf1cfbe02bac369bb87a21f998 |
| openspec/changes/client-notices/clarify.md | 07c70a7d89c048acce271b9f10fdbf92caaf28e0 |
| openspec/changes/client-notices/design.md | ab937115f4fd328e96f029a75a9cb172b5f6ac6b |
| openspec/changes/client-notices/proposal.md | 77da3c4e7ae212fa6358b46828792634ca7b014c |
| openspec/changes/client-notices/specs/client-commands/spec.md | 894d873148d81c6c8e0eaef87811f421525ecdef |
| openspec/changes/client-notices/specs/client-layout/spec.md | 569a5954a9b4dbfc48162c9f6a31f8bcb4a552e9 |
| openspec/changes/client-notices/specs/client-notices/spec.md | ed60c695e87321eb22611fd7c7fa11da416cc34f |
| openspec/changes/client-notices/specs/client-statusline/spec.md | abc589e52447d6fc25e899a75118ba7cc5c11bb1 |
| openspec/changes/client-notices/specs/client-theme/spec.md | 21e380451d78309a9d735a6c19b5e521f25453a7 |
| openspec/changes/client-notices/specs/layout-editing/spec.md | 70ebc2b96832f8c8cfb5aae4c24994b07a881282 |
| openspec/changes/client-notices/specs/terminal-client/spec.md | d5b7905dfeb6407b476f3cd7b2f3759534522c23 |
| openspec/changes/client-notices/tasks.md | sha256:c5e9d25106bfac6210668b8359c976e290adf3125250b3c9e3b737f95bd71a20 |
| openspec/review.json | absent |

## Plan review (2026-11-29)

Verdict approve at head f2d375548faaeb67b43d40cb750a505892a50d73.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
