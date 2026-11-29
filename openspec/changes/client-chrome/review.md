---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-11-29T00:25:18+00:00
head: ed95322b5322b4799bb0e24fbab3037d55351d9a
round: 5
next_id: 220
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
| R-217 | verify | blocker | in-change | the requirement 'The editor grows with its text' is PARTIAL: The code gives each scenario, and the tests of eight of the nine scenarios of both specs assert their THEN. The only test of A short terminal does not assert its AND step, the output pane on rows 3 and 4 (ver-1), so that step is unproved. | review > requirement — "The editor grows with its text" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-218 | verify | blocker | in-change | the requirement 'A stream with no output gets one notice' is PARTIAL: The code names the stream and the world in the notice, and the scenarios of the Reset and of the world of the line hold with tests. The only test of A channel with no output finds alpha/aria anywhere on the screen, where the tabs and the statusline hold it, so a notice that does not name the world still passes (ver-1). | review > requirement — "A stream with no output gets one notice" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-219 | verify | blocker | in-change | the requirement 'Each part of the chrome has a style' is PARTIAL: The tab in focus, The rules and the statusline, and A title row hold, and their tests assert the colors and bold of the THEN. The only test of A game line keeps its colors runs the default layout, which draws no title row, so the title style of its GIVEN never reaches the screen and the test cannot fail for a leak of it (ver-1). | review > requirement — "Each part of the chrome has a style" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-214 | verify | should-fix | in-change | short_terminal, the only test of the scenario A short terminal, asserts rows 5 to 8 alone. The AND step names the output pane on rows 3 and 4, and nothing checks it. If the rule under the tabs went missing at a height of 10, the output would take rows 2 to 4 and the test would still pass. | crates/mu-tui/tests/editor.rs:164 — "assert_eq!(rows[4..8], [RULE, "10", "11", "12"]);" | In short_terminal, also assert that row 2 is RULE and that the pane of main spans rows 3 and 4, for example with mu_tui::solved(&app, 80, 10).pane_of(main). |  |  | false-test |
| R-215 | verify | should-fix | in-change | a_channel_with_no_output checks alpha/aria on the whole screen, not in the notice. The tab row and the statusline of default always hold alpha/aria, so a notice that does not name the world still passes. No other test asserts that the notice names the world. | crates/mu-cli/tests/client.rs:3061 — "wait_notice(&client, &["chan-public", "alpha/aria"]).await;" | Assert on the notice itself: take the packed text from the row that starts with -- and holds chan-public, and check that it holds layoutofalpha/aria, or check that text in the pane of main with the tab row and the statusline left out. |  |  | false-test |
| R-216 | verify | should-fix | in-change | a_game_line_keeps_its_colors sets bg and italic on the part title, but runs the default layout, whose one output pane has no title row. So no title cell is ever drawn, and a title style that spreads over the pane area under a title row (the leak I6 guards) still passes the test. | crates/mu-cli/tests/client.rs:3365 — ""[theme.title]\\nbg = \\"blue\\"\\nitalic = true\\n"," | Give the scenario and the test a layout whose game output has a title row, such as output, output as notices with main and editor below main, and check that the title row itself has the blue background, so the test proves the title style is drawn and stays off the game lines. |  |  | false-test |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-208 | verify | blocker | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "rg -n '^verdict: approve' openspec/changes/client-chrome/review.md" |
| R-30 | verify | blocker | a verification run failed and matches no matrix row: exit 1 | review > unmatched-failure — "gh pr view --json body" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-21 | blocker | accepted | Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  |
| R-30 | blocker | accepted | Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  |
| R-208 | blocker | accepted | Task 9.1 is this review. Its Verify passes only after the review approves, and the archive gate already refuses a change without an approve verdict. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | full | d17a22651839a9e20f0a3dbe8248110c13480248 | ac1f10f2d6fa003135d701c8d6ae3ff3cf73b618616d49b364c229b82b97a9af |  | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | follow-up | 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777 | bc6894d451c71dee5d7195235b3fdc7a8704ff413ad91e936ae2fcca89cc03ea |  | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | c9d8d7d4a01a04ef2df57211173b92e669fd2f9a | 4125eaad71d6fdecd675c7af5c6bc2b02b144e48721e33624b8b4e0a7efade2a | 225b4f7ad062 | changes-requested | 181 | 0 | 0 | 0 |  |
| 4 | implementation | retry | d0affd06101a711b6fdc31dc40c020694ac1680a | f59b75d4d8679161cf4593018f921770e5c6477eec7cf4179595482925df739e | 225b4f7ad062 | changes-requested | 12 | 1 | 1 | 191 |  |
| 5 | implementation | pass | ed95322b5322b4799bb0e24fbab3037d55351d9a | 39049f4cb88f1bf1b4dec6832d006a7206aa08228659ff3329b90a921814015f | 006638b8900a | changes-requested | 6 | 2 | 0 | 18 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:71 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:97 — "pub theme: Option<ThemeTable>,"; crates/mu-server/src/store.rs:344 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-server/src/store.rs:366 — "if let Err((path, error)) = check_fields(&layer) {"; crates/mu-cli/src/config_verb.rs:158 — ""{WORLD_LAYOUTS_TABLE}.{} = {name} # {}","; crates/mu-cli/tests/config_store.rs:288 — "lines.len() == 1 && output.status.code() == Some(0),"; crates/mu-cli/tests/config_store.rs:897 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:909 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1138 — ""tabs.label = \\"{character}\\" # clients/global.toml","; crates/mu-cli/tests/config_store.rs:1244 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 5 |
| An output shows the lines of its id | MET | crates/mu-config/src/layout/builtin.rs:25 — "pub const DEFAULT_LAYOUT: &str = "default";"; crates/mu-tui/src/view.rs:252 — "frame.render_widget(Paragraph::new(title_row(model, pane)), rect(row));"; crates/mu-tui/tests/app.rs:2580 — "assert_eq!(notice_lines(&rows).len(), 1, "{rows:?}");"; crates/mu-tui/tests/app.rs:2606 — "assert_eq!(block_rows(&mut app, "channels"), ["[channels]"]);" |  | 5 |
| A line stays in the output where it arrived | MET | crates/mu-config/src/layout/builtin.rs:28 — "pub const BUILT_IN: &[BuiltIn] = &[BuiltIn {"; crates/mu-tui/tests/app.rs:3446 — "assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "-- down");"; crates/mu-tui/tests/update.rs:1688 — "assert_eq!(count(&rows, \|row\| row == "-- down"), 1, "{rows:?}");" |  | 5 |
| One editor has the input focus | MET | crates/mu-tui/src/view.rs:324 — "if has_input && let Some(cursor) = state.cursor() {"; crates/mu-tui/tests/app.rs:2752 — "assert_eq!(text_of(&app, "alpha/aria", "scratch"), "x");"; crates/mu-tui/tests/app.rs:2755 — "assert!(inside(&app, "scratch", cursor), "{cursor:?}");"; crates/mu-cli/tests/client.rs:2159 — "wait_row(&client, 22, "the editor of beta/bryn", \|row\| {" |  | 5 |
| A layout is a plan of numbered lines | MET | crates/mu-config/src/layout/solve.rs:381 — "divider = Some(area.slice(dir, at, gap));"; crates/mu-cli/tests/client.rs:1673 — "wait_row(&client, 22, "the tabs", \|row\| {"; crates/mu-cli/tests/client.rs:1705 — "assert_eq!(column_of(&client, 3, "│"), Some(41));"; crates/mu-cli/tests/layout.rs:158 — ""4. statusline below editor"," |  | 5 |
| The editor grows with its text | PARTIAL | crates/mu-config/src/layout/solve.rs:267 — "None if dir == Dir::Rows => self.wanted_rows(&part.node, cross, total),"; crates/mu-cli/tests/client.rs:1826 — "[rows[21].trim(), rows[22].trim(), rows[23].trim()],"; crates/mu-tui/tests/app.rs:2962 — "assert_eq!(rect_of(&app, "editor"), (1, 80, 15, 22));"; crates/mu-tui/tests/editor.rs:147 — "assert_eq!(rows[17..22], ["", RULE, "one", "two", "three"]);"; crates/mu-tui/tests/editor.rs:164 — "assert_eq!(rows[4..8], [RULE, "10", "11", "12"]);" | The code gives each scenario, and the tests of eight of the nine scenarios of both specs assert their THEN. The only test of A short terminal does not assert its AND step, the output pane on rows 3 and 4 (ver-1), so that step is unproved. | 5 |
| The built-in layouts | MET | crates/mu-config/src/layout/builtin.rs:28 — "pub const BUILT_IN: &[BuiltIn] = &[BuiltIn {"; crates/mu-config/src/layout/builtin.rs:25 — "pub const DEFAULT_LAYOUT: &str = "default";"; crates/mu-cli/tests/client.rs:1899 — "assert_eq!(rules, [1, 20, 22], "{}", client.contents());"; crates/mu-cli/tests/layout.rs:66 — "assert_eq!(names, ["default (built-in)"], "{text}");"; crates/mu-cli/tests/config_store.rs:1079 — "one_line_with(&output, &["clients/global.toml", "classic"]);" |  | 5 |
| The client draws dividers and title rows | MET | crates/mu-tui/src/view.rs:55 — "for cell in mu_config::layout::rule_cells(solved, Area::new(area.width, area.height)) {"; crates/mu-config/src/layout/solve.rs:326 — "let title = is_text(node) && (blocks.len() > 1 \|\| self.titles);"; crates/mu-tui/tests/app.rs:2498 — "assert_eq!(block_rows(&mut app, "main")[0], "[main]");"; crates/mu-tui/tests/app.rs:2491 — "assert_eq!(block_rows(&mut app, "main"), ["Welcome, aria."]);" |  | 5 |
| The client applies a new layout live | MET | crates/mu-tui/src/config.rs:95 — "self.apply_layouts(&reply);"; crates/mu-cli/tests/client.rs:1866 — "wait_row(&client, 24, "the editor", \|row\| row.trim() == "draft").await;" |  | 5 |
| The client checks the layout that it gets | MET | crates/mu-tui/src/config.rs:166 — "match Layout::parse(&reply.layout) {"; crates/mu-tui/src/config.rs:172 — ""the server sent the bad layout {}: {error}","; crates/mu-tui/tests/app.rs:2662 — ".any(\|row\| row.starts_with("-- ") && row.contains("layout"))," |  | 5 |
| The client draws the layout of the world in focus | MET | crates/mu-tui/src/model.rs:566 — "pub(crate) fn layout_of(&self, world: Option<&str>) -> &Layout {"; crates/mu-cli/tests/client.rs:2062 — "wait_row(&client, 24, "the editor", \|row\| row.trim() == "x").await;"; crates/mu-cli/tests/client.rs:2101 — ".wait_top("the tabs", \|top\| top.starts_with("[alpha/aria]"))"; crates/mu-cli/tests/client.rs:2130 — "wait_row(&client, 24, "the text of alpha/aria", \|row\| {" |  | 5 |
| A line shows in each output that matches it | MET | crates/mu-tui/src/update.rs:1369 — "model.push_to(key, &owner, text, spans);"; crates/mu-cli/tests/client.rs:3026 — ".all(\|rows\| rows.iter().any(\|row\| row.trim() == "Welcome, aria."))"; crates/mu-cli/tests/client.rs:3053 — "assert_eq!(shown, 1, "{}", client.contents());" |  | 5 |
| A stream with no output gets one notice | PARTIAL | crates/mu-tui/src/update.rs:1379 — ""no output of the layout of {id} shows the stream {stream}, so its lines do not show""; crates/mu-cli/tests/client.rs:3061 — "wait_notice(&client, &["chan-public", "alpha/aria"]).await;"; crates/mu-tui/tests/update.rs:2020 — "(0, 1)," | The code names the stream and the world in the notice, and the scenarios of the Reset and of the world of the line hold with tests. The only test of A channel with no output finds alpha/aria anywhere on the screen, where the tabs and the statusline hold it, so a notice that does not name the world still passes (ver-1). | 5 |
| The client remembers a limited number of streams with no output | MET | crates/mu-tui/src/model.rs:971 — "if self.no_output.len() == NO_OUTPUT_MAX {"; crates/mu-tui/tests/update.rs:2052 — "assert_eq!((kept, last_hint_names(&mut model, "chan-0")), (true, true));" |  | 5 |
| A layout always keeps main and the notices | MET | crates/mu-config/src/layout/mod.rs:275 — ""a layout holds an `output` that shows the stream `notices`","; crates/mu-cli/tests/client.rs:3083 — ".any(\|row\| row.trim_start().starts_with("-- ") && row.contains("main"))"; crates/mu-cli/tests/client.rs:3114 — "client.rows().iter().any(\|row\| row.contains("[notices]")),"; crates/mu-cli/tests/client.rs:3136 — ".any(\|row\| row.contains("[notices]") \|\| row.contains('│'))" |  | 5 |
| An output can show the streams of all worlds | MET | crates/mu-config/src/layout/mod.rs:264 — ""the output `main` shows the world in focus, so it takes no `of all worlds`","; crates/mu-cli/tests/client.rs:3153 — ".any(\|row\| row.trim() == "beta/bryn: You say, \\"[Public] hi\\"")"; crates/mu-cli/tests/layout.rs:444 — "shown_line(&["output", "editor below main", line], 3, line).await;"; crates/mu-cli/tests/client.rs:3176 — ".any(\|row\| row.trim_start().starts_with("alpha/aria: -- "))" |  | 5 |
| A world sends a line by its own layout | MET | crates/mu-tui/src/update.rs:1366 — "let owner = Owner::World(id.clone());"; crates/mu-cli/tests/client.rs:3240 — ""[world-layouts]\\n\\"alpha/aria\\" = \\"chat\\"\\n\\"beta/bryn\\" = \\"default\\"\\n","; crates/mu-cli/tests/client.rs:3255 — "!packed(&sides(&client.rows()).1).contains("beta/bryn:")," |  | 5 |
| A rule lies between each two panes | MET | crates/mu-config/src/layout/solve.rs:380 — "if size > 0 && placed && end - at > gap {"; crates/mu-config/src/layout/solve.rs:528 — "pub fn rule_cells(solved: &Solved, area: Area) -> Vec<RuleCell> {"; crates/mu-tui/src/view.rs:55 — "for cell in mu_config::layout::rule_cells(solved, Area::new(area.width, area.height)) {"; crates/mu-cli/tests/client.rs:1916 — ".all(\|(index, mark)\| *mark == if index == 55 { '┬' } else { '─' }),"; crates/mu-cli/tests/client.rs:1941 — "(edges, rows[0].contains('─'), rows[23].contains('─')),"; crates/mu-config/tests/layout.rs:1153 — "!on_the_edge(*divider, width, height)," |  | 5 |
| The statusline shows two lists of segments | MET | crates/mu-tui/src/statusline.rs:57 — "let (right, right_width) = profile.cut(&right, width, true);"; crates/mu-tui/src/statusline.rs:62 — "let (left, left_width) = profile.cut(&left, (width - right_width).saturating_sub(1), false);"; crates/mu-config/src/layout/builtin.rs:34 — ""statusline below editor","; crates/mu-cli/tests/client.rs:1997 — "row.starts_with("alpha/aria \| connected")"; crates/mu-tui/tests/app.rs:2897 — "assert_eq!(mu_tui::statusline::row(&app, 12), "al connected");" |  | 5 |
| The segments of the statusline | MET | crates/mu-tui/src/statusline.rs:30 — "Segment::Connected => world.connected_ms.map(\|since\| time(model.now_ms - since)),"; crates/mu-tui/src/statusline.rs:32 — "Segment::Typed => Some(model.input().chars().count().to_string()),"; crates/mu-tui/src/update.rs:1313 — "world.connected_ms = None;"; crates/mu-tui/tests/app.rs:2887 — "assert_eq!(bottom_row(&mut app), "5");"; crates/mu-cli/tests/client.rs:2011 — "row.starts_with("alpha/aria \| disconnected")"; crates/mu-cli/tests/client.rs:2025 — "row.split_whitespace().last().is_some_and(is_a_young_time)"; crates/mu-cli/tests/client.rs:2038 — "is_a_young_time(row.trim())"; crates/mu-tui/tests/app.rs:2912 — "assert_eq!(bottom_row(&mut app), "alpha/aria");" |  | 5 |
| No world in focus | MET | crates/mu-tui/src/statusline.rs:50 — "if model.focused_world().is_none() {"; crates/mu-tui/src/statusline.rs:51 — "return "no world".to_owned();"; crates/mu-tui/tests/app.rs:2919 — "assert_eq!(bottom_row(&mut app), "no world");" |  | 5 |
| The times count each second | MET | crates/mu-tui/src/update.rs:293 — "if model.tick == TickWait::Idle && model.shows_a_time() {"; crates/mu-tui/src/model.rs:587 — "self.layout().ids_of(BlockKind::Statusline).next().is_some()"; crates/mu-tui/tests/update.rs:1014 — "status_row(&model).ends_with("0:03"),"; crates/mu-tui/tests/update.rs:1036 — "assert_eq!(update(&mut model, Msg::Tick(1_000)), []);" |  | 5 |
| Each part of the chrome has a style | PARTIAL | crates/mu-tui/src/view.rs:396 — "let mut spans = vec![Span::styled(text, model.part(part))];"; crates/mu-tui/src/view.rs:50 — "let style = model.part(Part::Rule);"; crates/mu-tui/src/view.rs:227 — "spans.push(Span::styled(text, model.part(part)));"; crates/mu-tui/src/view.rs:344 — "Paragraph::new(text).style(model.part(Part::Statusline)),"; crates/mu-cli/tests/client.rs:3311 — ".all(\|look\| look.fg == rgb(127, 132, 142) && !look.bold),"; crates/mu-cli/tests/client.rs:3326 — "rule.iter().all(\|(_, look)\| look.fg == rgb(92, 99, 112))"; crates/mu-cli/tests/client.rs:3347 — "wait_cells(&client, "[main]", \|look\| look.fg == ACCENT && look.bold).await;" | The tab in focus, The rules and the statusline, and A title row hold, and their tests assert the colors and bold of the THEN. The only test of A game line keeps its colors runs the default layout, which draws no title row, so the title style of its GIVEN never reaches the screen and the test cannot fail for a leak of it (ver-1). | 5 |
| The built-in theme | MET | crates/mu-config/src/theme.rs:332 — "(Part::TabFocus, style("#61afef", true, false)),"; crates/mu-config/src/layer.rs:138 — "theme: Some(Theme::builtin().to_table()),"; crates/mu-cli/src/config_verb.rs:168 — "let _ = writeln!(text, "{path} = {value} # {}", source(&path));"; crates/mu-config/tests/theme.rs:114 — "assert_eq!(theme.style(part), &style, "{}", part.name());"; crates/mu-cli/tests/config_store.rs:1360 — "assert!(has_line(&output, line), "{line}: {}", stdout(&output));"; crates/mu-cli/tests/client.rs:3403 — ".filter(\|(_, look)\| look.bg != vt100::Color::Default)" |  | 5 |
| The theme table sets each field of a style | MET | crates/mu-server/src/store.rs:661 — ".map(move \|field\| format!("{THEME_TABLE}.{part}.{field}"))"; crates/mu-server/src/store.rs:621 — "theme: theme.to_reply(),"; crates/mu-cli/tests/config_store.rs:1375 — ""theme.tab-focus.bold = false # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:3419 — "look.fg == vt100::Color::Idx(2) && look.bold && look.underline" |  | 5 |
| The values of a color | MET | crates/mu-config/src/theme.rs:182 — "ThemeValue::Int(index) => u8::try_from(*index)"; crates/mu-config/src/theme.rs:204 — "if digits.len() != 6 \|\| !digits.bytes().all(\|byte\| byte.is_ascii_hexdigit()) {"; crates/mu-tui/src/theme.rs:12 — "Color::Default => style::Color::Reset,"; crates/mu-cli/tests/client.rs:3433 — "look.fg == vt100::Color::Idx(244)"; crates/mu-cli/tests/client.rs:3449 — "!client.contents().contains("theme.tab.fg"),"; crates/mu-config/tests/theme.rs:58 — "assert_eq!(color_of("\\"#7F848E\\""), Ok(Color::Rgb(127, 132, 142)));"; crates/mu-cli/tests/client.rs:3464 — "look.fg == vt100::Color::Default && look.bold" |  | 5 |
| A bad theme makes its layer bad | MET | crates/mu-config/src/layer.rs:200 — "Theme::from_table(theme)?;"; crates/mu-server/src/store.rs:366 — "if let Err((path, error)) = check_fields(&layer) {"; crates/mu-cli/tests/config_store.rs:1385 — "one_line_with(&output, &["clients/global.toml", path]);"; crates/mu-cli/tests/config_store.rs:1405 — "bad_theme("[theme.rule]\\nfg = 256\\n", "theme.rule.fg").await;" |  | 5 |
| A terminal without 24-bit color gets the closest indexed color | MET | crates/mu-tui/src/pane.rs:75 — "truecolor: anstyle_query::truecolor(),"; crates/mu-tui/src/theme.rs:18 — "Color::Rgb(red, green, blue) if truecolor => style::Color::Rgb(red, green, blue),"; crates/mu-cli/tests/client.rs:3473 — "look.fg == vt100::Color::Idx(75)"; crates/mu-cli/tests/client.rs:3481 — "wait_cells(&client, "[alpha/aria]", \|look\| look.fg == ACCENT).await;"; crates/mu-cli/tests/client.rs:3493 — "look.fg == vt100::Color::Idx(6)" |  | 5 |
| The client applies a new theme live | MET | crates/mu-tui/src/config.rs:87 — "Ok(theme) => self.theme = theme,"; crates/mu-cli/tests/client.rs:3501 — "wait_cells(&client, "[alpha/aria]", \|look\| look.fg == ACCENT).await;"; crates/mu-cli/tests/client.rs:3509 — "look.fg == vt100::Color::Idx(5)" |  | 5 |
| The layout files | MET | crates/mu-config/src/names.rs:194 — "if crate::layout::BuiltIn::named(name).is_some() {"; crates/mu-config/src/layout/builtin.rs:28 — "pub const BUILT_IN: &[BuiltIn] = &[BuiltIn {"; crates/mu-cli/tests/config_store.rs:1029 — "one_notice(dir.path(), &["clients/layouts/default.toml", "built-in"]).await;"; crates/mu-cli/tests/config_store.rs:1013 — "has_line(&output, "layout = \\"mine\\" # clients/global.toml") && stderr(&output).is_empty()," |  | 5 |
| The layout field names the layout in use | MET | crates/mu-config/src/layout/builtin.rs:25 — "pub const DEFAULT_LAYOUT: &str = "default";"; crates/mu-server/src/store.rs:495 — ""layout: no good layout is named {wanted}, so the layout is {DEFAULT_LAYOUT}""; crates/mu-cli/tests/config_store.rs:1059 — "one_line_with(&output, &["clients/global.toml", "gone"]);"; crates/mu-cli/tests/config_store.rs:1049 — "has_line(&output, "layout = \\"bare\\" # clients/devices/laptop.toml")," |  | 5 |
| ListLayouts gives every layout | MET | crates/mu-server/src/store.rs:430 — "let mut names: BTreeSet<&str> = BUILT_IN.iter().map(\|each\| each.name).collect();"; crates/mu-cli/src/layout_verb.rs:279 — "let mark = if layout.built_in { " (built-in)" } else { "" };"; crates/mu-cli/tests/layout.rs:83 — "assert_eq!(names, ["default (built-in)", "mine"], "{text}");"; crates/mu-cli/tests/layout.rs:92 — "assert!(!stdout(&output).contains("mine"), "{}", stdout(&output));" |  | 5 |
| SaveLayout writes a layout file | MET | crates/mu-server/src/store.rs:1033 — "let name = LayoutName::new(name).map_err(\|error\| refused(&error))?;"; crates/mu-server/src/store.rs:1053 — "put_layout(root, &name, &lines)?;"; crates/mu-cli/tests/layout.rs:547 — "assert!(error.contains("default"), "{error}");"; crates/mu-cli/tests/layout.rs:534 — "assert!(!dir.path().join("clients/layouts/mine.toml").exists());" |  | 5 |
| A write checks first, and keeps links and permissions | MET | crates/mu-server/src/store.rs:1049 — "// Each check runs before the first write."; crates/mu-server/src/write.rs:54 — ""is a link to something that is no regular file, so the server does not write it""; crates/mu-server/tests/store.rs:788 — ".edit_layout("default", hide, Some("laptop"), None)"; crates/mu-server/tests/store.rs:921 — "assert!(text.contains("layout = \\"default\\""), "{text}");" |  | 5 |
| UseLayout sets the layout of a device | MET | crates/mu-server/src/store.rs:1089 — "choice_edit(root, part, &device, &choice, name.as_deref())?.write(root)"; crates/mu-cli/tests/layout.rs:606 — "for line in ["# my laptop", "echo = \\"show\\"", "layout = \\"default\\""] {"; crates/mu-cli/tests/layout.rs:618 — "assert_eq!(text.trim(), "layout = \\"default\\"");" |  | 5 |
| UseLayout refuses what it cannot apply | MET | crates/mu-server/src/store.rs:1085 — "&& part.layout_named(name).is_none()"; crates/mu-cli/tests/layout.rs:631 — "assert!(!device_file(dir.path()).exists());"; crates/mu-cli/tests/layout.rs:644 — "assert!(error.contains("clients/devices/laptop.toml"), "{error}");" |  | 5 |
| An attached client gets a saved layout | MET | crates/mu-tui/src/run.rs:38 — "model.apply_config(config);"; crates/mu-cli/tests/layout.rs:672 — "let output = layout(&session.server, &["use", "default", "--device", "laptop"]).await;"; crates/mu-cli/tests/layout.rs:677 — ".is_some_and(\|row\| row.starts_with("alpha/aria \| "))" |  | 5 |
| mu layout prints layouts | MET | crates/mu-cli/src/layout_verb.rs:265 — "for row in preview(&checked, PICTURE.0, PICTURE.1) {"; crates/mu-config/src/layout/solve.rs:573 — "for cell in joins(&lines, screen) {"; crates/mu-cli/tests/layout.rs:145 — "assert!(rows.windows(2).all(\|pair\| pair[0] < pair[1]), "{text}");"; crates/mu-cli/tests/layout.rs:121 — "row_of(&text, "tabs") < row_of(&text, "main")" |  | 5 |
| EditLayout refuses what it cannot save | MET | crates/mu-server/src/store.rs:1137 — ""{name} is a built-in layout: a change of it needs a device, and saves a new layout for that device""; crates/mu-server/src/store.rs:1123 — "let changed = layout.apply(change).map_err(\|error\| refused(&error))?;"; crates/mu-cli/tests/layout.rs:807 — "["output", "editor below main", "statusline below editor"]"; crates/mu-cli/tests/layout.rs:859 — "assert_eq!(place_of(dir.path(), "mine"), TWO_LINES);" |  | 5 |
| DescribeLayout gives the panes of a layout | MET | crates/mu-server/src/service.rs:460 — "async fn describe_layout("; crates/mu-cli/tests/layout.rs:937 — "assert_eq!(ids, ["main", "tabs", "editor", "statusline", "notices"]);"; crates/mu-cli/tests/layout.rs:944 — "assert_eq!(of("notices")["width"], 24);" |  | 5 |
| The world layouts table names a layout for a world | MET | crates/mu-server/src/store.rs:507 — "if let Some((lines, built_in)) = self.layout_named(&entry) {"; crates/mu-cli/tests/config_store.rs:1266 — ""world-layouts.\\"alpha/aria\\" = \\"default\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/config_store.rs:1288 — ") && !stdout(&output).contains("world-layouts.alpha = \\"bare\\"")," |  | 5 |
| A bad world layouts entry | MET | crates/mu-config/src/layer.rs:190 — "key.parse::<WorldKey>().map_err(\|error\| {"; crates/mu-server/src/store.rs:367 — "return bad(&format!("{path}: {error}"));"; crates/mu-server/src/store.rs:519 — ""{path}: no good layout is named {entry}, so the entry does not apply""; crates/mu-cli/tests/config_store.rs:1335 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "a/b/c"]);"; crates/mu-cli/tests/config_store.rs:1342 — "one_line_with(&output, &["clients/global.toml", "alpha", "gone"]);"; crates/mu-cli/tests/config_store.rs:1344 — "!stdout(&output).contains("world-layouts.alpha")," |  | 5 |
| UseLayout can set the layout of one world | MET | crates/mu-server/src/store.rs:1075 — "let choice = choice_of(key)?;"; crates/mu-server/src/store.rs:936 — "Choice::Entry(key) => write::edit_field(&text, &[WORLD_LAYOUTS_TABLE, key.as_str()], &edit),"; crates/mu-server/src/store.rs:940 — "&& !write::has_field(&text, &[WORLD_LAYOUTS_TABLE, key.as_str()])"; crates/mu-cli/src/layout_verb.rs:179 — "Some(key) => choose(bootstrap, "", Some(key)),"; crates/mu-cli/tests/layout.rs:702 — ""\\"alpha/aria\\" = \\"bare\\"","; crates/mu-cli/tests/layout.rs:720 — ""world-layouts.alpha = \\"bare\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/layout.rs:744 — "text.lines().any(\|line\| line == "alpha = \\"default\\"") && !text.contains("alpha/aria"),"; crates/mu-cli/tests/layout.rs:1138 — "assert!(!dir.path().join("clients/devices/laptop.toml").exists());"; crates/mu-server/tests/store.rs:1014 — "assert_eq!(after, text);"; crates/mu-cli/tests/layout.rs:759 — "output.status.code() == Some(1) && stderr(&output).contains("a/b/c")," |  | 5 |
| EditLayout of a built-in layout can name a world | MET | crates/mu-server/src/store.rs:1134 — "let choice = layout_for(world.as_ref(), &entries);"; crates/mu-config/src/world_id.rs:259 — "Choice::Entry(key) => format!("{}.{}", device, key.as_str().replace('/', ".")),"; crates/mu-tui/src/layouts.rs:57 — "match save_target(&self.choice(), &name, Some(&self.device)) {"; crates/mu-cli/tests/layout.rs:839 — "assert_eq!(place_of(dir.path(), "laptop.alpha.aria").len(), 4);"; crates/mu-cli/tests/layout.rs:842 — ""world-layouts.\\"alpha/aria\\" = \\"laptop.alpha.aria\\" # clients/devices/laptop.toml"," |  | 5 |
| The terminal cursor is at the insertion point | MET | crates/mu-tui/src/editor.rs:86 — "let column = u16::try_from(cursor.col)"; crates/mu-tui/src/editor.rs:88 — ".min(last_column);"; crates/mu-tui/src/view.rs:324 — "if has_input && let Some(cursor) = state.cursor() {"; crates/mu-tui/src/view.rs:111 — "u16::try_from(state.rows(columns)).unwrap_or(u16::MAX)"; crates/mu-cli/tests/client.rs:635 — "cursor_at(&client, 21, 5).await;"; crates/mu-cli/tests/client.rs:677 — "editor_rows(rows, 2) == [first.as_str(), "字"]"; crates/mu-cli/tests/client.rs:688 — "editor_rows(rows, 1) == [full.as_str()] && !rows[20].contains('x')" |  | 5 |
| The place command puts a block on the screen | MET | crates/mu-tui/src/layouts.rs:107 — "match Change::place(sentence) {"; crates/mu-tui/src/layouts.rs:110 — "self.notice(&format!("{sentence}: {error}"));"; crates/mu-tui/tests/app.rs:3038 — "assert_eq!(divider_column(&mut app), Some(56));"; crates/mu-tui/tests/app.rs:3049 — "assert!(rows[19].starts_with("[alpha/aria]"), "{rows:?}");"; crates/mu-tui/tests/app.rs:3058 — "assert_eq!(app.layout().lines(), before);" |  | 5 |
| The pane commands hide and resize a block | MET | crates/mu-tui/src/layouts.rs:119 — "Ok(id) => self.change_layout(Change::Hide(id)),"; crates/mu-tui/src/layouts.rs:135 — ".and_then(\|id\| Change::sized(id, size).map_err(\|error\| error.to_string()));"; crates/mu-tui/tests/app.rs:3065 — "assert_eq!(screen(&mut app)[0], "Welcome, aria.");"; crates/mu-tui/tests/app.rs:3084 — "assert_eq!(text_of(&app, "alpha/aria", "editor"), "x");"; crates/mu-tui/tests/app.rs:3092 — "assert_eq!(divider_column(&mut app), Some(40));"; crates/mu-tui/tests/app.rs:3107 — "assert!(notice_with(&mut app, &["notices"]));" |  | 5 |
| The plan commands list and edit the lines | MET | crates/mu-tui/src/layouts.rs:165 — "for line in self.layout().numbered() {"; crates/mu-tui/src/layouts.rs:191 — "Ok(line) => self.change_layout(Change::Delete(line)),"; crates/mu-tui/tests/app.rs:3171 — ""-- 4. statusline below editor","; crates/mu-tui/tests/app.rs:3185 — "assert_eq!(rect_of(&app, "notices"), (42, 80, 1, 20));"; crates/mu-tui/tests/app.rs:3206 — "assert!(notice_with(&mut app, &["line 2", "main"]));" |  | 5 |
| A change keeps the other lines of the plan | MET | crates/mu-tui/src/layouts.rs:93 — "if changed.rewritten {"; crates/mu-tui/src/arrange.rs:335 — "if mode.rewritten {"; crates/mu-tui/tests/app.rs:3115 — "assert_eq!(lines[4], "output as notices right of main, 40%");"; crates/mu-tui/tests/app.rs:3136 — "assert!(notice_with(&mut app, &["plan"]));"; crates/mu-tui/tests/arrange.rs:447 — "app.notices().iter().any(\|line\| line.contains("plan"))," |  | 5 |
| A drag of a divider resizes two panes | MET | crates/mu-tui/src/update.rs:657 — "let at = (i32::from(line) + i32::from(at) - i32::from(from)).max(0);"; crates/mu-tui/src/update.rs:666 — "model.show_layout(changed.layout);"; crates/mu-tui/tests/app.rs:3216 — "assert_eq!(divider_column(&mut app), Some(40));"; crates/mu-tui/tests/app.rs:3228 — "assert_eq!(right - left + 1, 10);" |  | 5 |
| A drag inside a pane still selects text | MET | crates/mu-tui/src/update.rs:633 — "Some(position) => state.press(position),"; crates/mu-tui/src/update.rs:709 — ".map(Effect::ClipboardWrite)"; crates/mu-tui/tests/app.rs:3401 — "assert_eq!(effects, [Effect::ClipboardWrite("Welcome".to_owned())]);"; crates/mu-tui/tests/app.rs:3402 — "assert_eq!(divider_column(&mut app), Some(56));" |  | 5 |
| Arrange mode marks each block | MET | crates/mu-tui/src/view.rs:155 — "let letters = crate::arrange::marks(model.layout(), pane);"; crates/mu-tui/src/view.rs:176 — "frame.render_widget(Paragraph::new(model.arrange_row()), last);"; crates/mu-tui/tests/arrange.rs:134 — "assert!(rows[20].starts_with('C'), "{rows:?}");"; crates/mu-tui/tests/arrange.rs:150 — "assert_eq!(app.input(), "draft");" |  | 5 |
| Arrange mode moves a block with three keys | MET | crates/mu-tui/src/arrange.rs:381 — "if let Some(change) = self.arrange_step(&pick, place) {"; crates/mu-tui/src/arrange.rs:388 — "&& let Some(change) = self.arrange_step(&pick, Place::With(second))"; crates/mu-tui/tests/arrange.rs:180 — "assert!(rows[18].contains("alpha/aria]"), "{rows:?}");"; crates/mu-tui/tests/arrange.rs:190 — "assert!(rows[23].contains("editor"), "{rows:?}");" |  | 5 |
| Arrange mode adds, hides and resizes | MET | crates/mu-tui/src/arrange.rs:350 — "KeyCode::Char(typed) if key.modifiers.is_empty() && typed.is_ascii_lowercase() => {"; crates/mu-tui/src/arrange.rs:409 — "if self.keymap.get(&key) == Some(EntryId::of("undo")) {"; crates/mu-tui/tests/arrange.rs:204 — "assert_eq!(area_of(&app, "statusline"), (0, 22, 80, 1));"; crates/mu-tui/tests/arrange.rs:214 — "assert_eq!(app.layout().lines(), DEFAULT);"; crates/mu-tui/tests/arrange.rs:298 — "assert_eq!(app.layout().lines()[3], "tabs below main");" |  | 5 |
| Enter saves and Esc restores | MET | crates/mu-tui/src/arrange.rs:332 — "if &mode.before == self.layout() {"; crates/mu-tui/src/arrange.rs:366 — "self.show_layout(before);"; crates/mu-tui/tests/arrange.rs:353 — "assert_eq!(key(&mut app, KeyCode::Enter, Modifiers::NONE), []);"; crates/mu-tui/tests/arrange.rs:324 — "assert_eq!(app.layout().lines(), DEFAULT);" |  | 5 |
| Each finished change saves the layout | MET | crates/mu-tui/src/layouts.rs:89 — "Ok(changed) if &changed.layout == self.layout() => Vec::new(),"; crates/mu-tui/src/update.rs:692 — "if model.layout() == &drag.from {"; crates/mu-tui/src/layouts.rs:74 — "Ok(SaveTarget::New(target)) => self.save_as(&target, layout),"; crates/mu-tui/tests/app.rs:3487 — "assert_eq!(run_command(&mut app, "/place tabs above main"), []);"; crates/mu-cli/tests/client.rs:2228 — "\|shown\| has_config_line(shown, "layout = \\"laptop\\" # clients/devices/laptop.toml"),"; crates/mu-cli/tests/client.rs:2254 — "assert!(!config.path().join("clients/devices/laptop.toml").exists());" |  | 5 |
| A new configuration ends an edit of the layout | MET | crates/mu-tui/src/config.rs:94 — "self.end_edits("the configuration changed", false);"; crates/mu-tui/src/config.rs:150 — "self.end_edits("the server did not take the change", false);"; crates/mu-tui/src/model.rs:751 — "self.say_ended("the focus moved", ended);"; crates/mu-tui/tests/arrange.rs:563 — "assert!(ended[0].contains("did not take the change"), "{ended:?}");"; crates/mu-tui/tests/app.rs:3565 — "assert!(rows.contains("the drag ended"), "{rows}");"; crates/mu-tui/tests/arrange.rs:584 — "assert_eq!(app.layout().lines(), lines);" |  | 5 |
| A failed save puts the layout of the server back | MET | crates/mu-tui/src/update.rs:316 — ""the server did not take the change of the layout: {reason}""; crates/mu-tui/src/config.rs:151 — "if let Some(served) = self.served.clone() {"; crates/mu-tui/tests/update.rs:1316 — "assert_eq!(effects, [Effect::FetchConfig]);"; crates/mu-cli/tests/client.rs:2292 — "&& shown.contains("the server did not take the change of the layout")"; crates/mu-tui/tests/update.rs:1474 — "assert_eq!(notices_of(&model, "the bad layout"), 1);" |  | 5 |
| The layout commands choose and name a layout | MET | crates/mu-tui/src/layouts.rs:257 — "match LayoutName::new(name) {"; crates/mu-config/src/names.rs:194 — "if crate::layout::BuiltIn::named(name).is_some() {"; crates/mu-cli/tests/client.rs:2426 — "has_config_line(&shown, "layout = \\"default\\" # clients/devices/laptop.toml"),"; crates/mu-cli/tests/client.rs:2447 — "place_of(config.path(), "evening"),"; crates/mu-cli/tests/client.rs:2467 — "assert!(!config.path().join("clients/layouts/default.toml").exists());" |  | 5 |
| The name of a layout saved from a built-in layout | MET | crates/mu-config/src/world_id.rs:259 — "Choice::Entry(key) => format!("{}.{}", device, key.as_str().replace('/', ".")),"; crates/mu-tui/src/layouts.rs:77 — ""the layout is not saved: {error}. Use /layout save <name>""; crates/mu-cli/tests/client.rs:2318 — ""world-layouts.\\"alpha/aria\\" = \\"laptop.alpha.aria\\" # clients/devices/laptop.toml","; crates/mu-cli/tests/client.rs:2394 — "assert!(!config.path().join("clients/layouts").exists());" |  | 5 |
| The layout here command sets the layout of one world | MET | crates/mu-tui/src/layouts.rs:238 — "self.notice("no world has the focus, so /layout here sets no layout");"; crates/mu-tui/src/layouts.rs:225 — ""this world has a layout of its own, so the screen does not change. Use /layout here <name>","; crates/mu-cli/tests/client.rs:2524 — "client.send(b"/layout here bare\\r");"; crates/mu-cli/tests/client.rs:2512 — "\|shown\| !shown.contains("world-layouts"),"; crates/mu-cli/tests/client.rs:2585 — "\|shown\| shown.contains("world-layouts.\\"alpha/aria\\" = \\"bare\\"")," |  | 5 |
| A drag of a rule of rows resizes two panes | MET | crates/mu-tui/src/update.rs:601 — "border.line.holds(column, row)"; crates/mu-tui/src/update.rs:651 — "mu_config::layout::Dir::Rows => (row, drag.pressed.1, border.line.y),"; crates/mu-tui/tests/app.rs:3262 — "(rules[1] - 4, true),"; crates/mu-tui/tests/app.rs:3317 — "assert_eq!((effects, app.layout().lines()), (vec![], before));"; crates/mu-tui/tests/app.rs:3326 — "(app.layout().lines(), screen(&mut app)[1].starts_with('─'))," |  | 5 |
| The active rule shows the accent | MET | crates/mu-tui/src/view.rs:89 — ".find(\|border\| border.line.holds(column, row) && movable(model, border))"; crates/mu-tui/src/view.rs:79 — "border.dir == dragged.dir"; crates/mu-tui/src/view.rs:59 — ".set_style(if lit { accent } else { style });"; crates/mu-cli/tests/client.rs:3581 — "look.fg == ACCENT && look.bold"; crates/mu-cli/tests/client.rs:3615 — ".all(\|(_, look)\| look.fg == RULE_COLOR && !look.bold),"; crates/mu-cli/tests/client.rs:3651 — "cell.contents() == "─" && look.fg == ACCENT && look.bold" |  | 5 |
| The screen has three parts | MET | crates/mu-config/src/layout/builtin.rs:28 — "pub const BUILT_IN: &[BuiltIn] = &[BuiltIn {"; crates/mu-tui/src/view.rs:356 — "vec![Span::styled("no worlds", tab)]"; crates/mu-tui/src/view.rs:392 — "(format!("[{label}]"), Part::TabFocus)"; crates/mu-tui/src/model.rs:891 — ".binary_search_by(\|world\| order(&world.id).cmp(&order(id)))"; crates/mu-tui/tests/app.rs:180 — "assert_eq!(screen[19..22], ["", RULE, "look"]);"; crates/mu-tui/tests/app.rs:201 — "assert_eq!(top(&mut app), "[alpha/aria] alpha/bea alpha-2/cy");"; crates/mu-cli/tests/client.rs:3519 — "rows.first().is_some_and(\|top\| top.trim() == "no worlds")" |  | 5 |
| The top row is the tabs block | MET | crates/mu-config/src/layout/builtin.rs:32 — ""tabs above main","; crates/mu-tui/src/view.rs:334 — "frame.render_widget(Paragraph::new(top_row(model)), rect(row));"; crates/mu-tui/src/view.rs:379 — "\|id\| clean(&model.label.render(&id, index + 1)),"; crates/mu-cli/tests/client.rs:1953 — "client.rows()[0].starts_with("[alpha/aria]")," |  | 5 |
| A hint with no world | MET | crates/mu-tui/src/view.rs:258 — "if id == BlockId::of(BlockKind::Output)"; crates/mu-tui/src/view.rs:267 — "let style = model.part(Part::Hint);"; crates/mu-tui/src/view.rs:289 — ""No worlds yet.","; crates/mu-config/src/theme.rs:339 — "(Part::Hint, style("#7f848e", false, true)),"; crates/mu-cli/tests/client.rs:3528 — "let hint = \|look: &Look\| look.fg == rgb(127, 132, 142) && look.italic;"; crates/mu-cli/tests/client.rs:3531 — "assert!(help.iter().all(hint), "{help:?}");"; crates/mu-tui/tests/app.rs:3661 — "assert_eq!((before, rows_with(&mut app, "No worlds yet")), (1, 0));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 5 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 5 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 5 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 5 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 5 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 5 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 5 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 5 |
| One output shows the notices too | crates/mu-tui/tests/app.rs: one_output_shows_the_notices_too; crates/mu-cli/tests/client.rs: one_output_shows_the_notices_too | covered | pass | 5 |
| An output for the notices | crates/mu-tui/tests/app.rs: an_output_for_the_notices; crates/mu-cli/tests/client.rs: an_output_for_the_notices | covered | pass | 5 |
| An output with no stream yet | crates/mu-tui/tests/app.rs: an_output_with_no_stream_yet; crates/mu-cli/tests/client.rs: an_output_with_no_stream_yet | covered | pass | 5 |
| A refused line goes to the notices | crates/mu-tui/tests/app.rs: a_refused_line_goes_to_the_notices_block; crates/mu-cli/tests/client.rs: a_refused_line_goes_to_the_notices | covered | pass | 5 |
| A refused line of a world that lost the focus | crates/mu-tui/tests/app.rs: a_refused_line_of_another_world_waits_in_its_notices; crates/mu-cli/tests/client.rs: a_refused_line_of_a_world_that_lost_the_focus | covered | pass | 5 |
| A refused line after a Reset | crates/mu-tui/tests/update.rs: a_refused_line_notice_comes_back_after_a_reset | covered | pass | 5 |
| A line with no world goes to the notices | crates/mu-tui/tests/app.rs: enter_with_no_world_goes_to_the_notices_block; crates/mu-cli/tests/client.rs: a_line_with_no_world_goes_to_the_notices | covered | pass | 5 |
| A notice shows under the world in focus only | crates/mu-tui/tests/app.rs: a_notice_shows_under_the_world_in_focus_only; crates/mu-cli/tests/client.rs: a_notice_shows_under_the_world_in_focus_only | covered | pass | 5 |
| An output that comes later starts with new lines | crates/mu-tui/tests/app.rs: an_output_that_comes_later_starts_with_new_lines; crates/mu-cli/tests/client.rs: an_output_that_comes_later_starts_with_new_lines | covered | pass | 5 |
| The key moves the input focus | crates/mu-tui/tests/app.rs: the_key_moves_the_input_focus | covered | pass | 5 |
| A click moves the input focus | crates/mu-tui/tests/app.rs: a_click_moves_the_input_focus | covered | pass | 5 |
| One editor | crates/mu-tui/tests/app.rs: one_editor | covered | pass | 5 |
| The input focus after a change of the world | crates/mu-cli/tests/client.rs: the_input_focus_after_a_change_of_the_world | covered | pass | 5 |
| The output above the tabs | crates/mu-cli/tests/client.rs: the_output_above_the_tabs | covered | pass | 5 |
| A block beside another | crates/mu-cli/tests/client.rs: a_block_beside_another | covered | pass | 5 |
| The numbers of the lines | crates/mu-cli/tests/layout.rs: the_numbers_of_the_lines | covered | pass | 5 |
| The editor stops at its max | crates/mu-cli/tests/client.rs: the_editor_stops_at_its_max | covered | pass | 5 |
| The default max | crates/mu-tui/tests/app.rs: the_default_max | covered | pass | 5 |
| Three lines | crates/mu-tui/tests/editor.rs: three_lines | covered | pass | 5 |
| More rows than the limit | crates/mu-tui/tests/editor.rs: more_rows_than_the_limit | covered | pass | 5 |
| A short terminal | crates/mu-tui/tests/editor.rs: short_terminal | partial | pass | 5 |
| A terminal of 17 rows | crates/mu-tui/tests/editor.rs: terminal_of_17_rows | covered | pass | 5 |
| A terminal of 3 rows | crates/mu-tui/tests/editor.rs: terminal_of_3_rows | covered | pass | 5 |
| A terminal of 1 row | crates/mu-tui/tests/editor.rs: terminal_of_1_row | covered | pass | 5 |
| Back to one row | crates/mu-tui/tests/editor.rs: back_to_one_row | covered | pass | 5 |
| The default layout | crates/mu-cli/tests/config_store.rs: the_default_layout | covered | pass | 5 |
| The default screen | crates/mu-cli/tests/client.rs: the_default_screen | covered | pass | 5 |
| The sidebar layout | crates/mu-cli/tests/client.rs: the_sidebar_layout | covered | pass | 5 |
| The sidebar keeps notices out of main | crates/mu-cli/tests/client.rs: the_sidebar_keeps_notices_out_of_main | covered | pass | 5 |
| One built-in layout | crates/mu-cli/tests/layout.rs: one_built_in_layout | covered | pass | 5 |
| An old built-in name | crates/mu-cli/tests/config_store.rs: an_old_built_in_name | covered | pass | 5 |
| Two text panes | crates/mu-tui/tests/app.rs: two_text_panes | covered | pass | 5 |
| One text pane has no title row | crates/mu-tui/tests/app.rs: one_text_pane_has_no_title_row | covered | pass | 5 |
| A reload changes the layout | crates/mu-cli/tests/client.rs: a_reload_changes_the_layout | covered | pass | 5 |
| A layout with no editor from the server | crates/mu-tui/tests/app.rs: a_layout_with_no_editor_from_the_server | covered | pass | 5 |
| A world with its own layout | crates/mu-cli/tests/client.rs: a_world_with_its_own_layout | covered | pass | 5 |
| The focus moves to a world with no entry | crates/mu-cli/tests/client.rs: the_focus_moves_to_a_world_with_no_entry | covered | pass | 5 |
| A layout for a game | crates/mu-cli/tests/client.rs: a_layout_for_a_game | covered | pass | 5 |
| The world entry comes before the game entry | crates/mu-cli/tests/client.rs: the_world_entry_comes_before_the_game_entry | covered | pass | 5 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_takes_the_default_layout | covered | pass | 5 |
| A world keeps its text across a change of layout | crates/mu-cli/tests/client.rs: a_world_keeps_its_text_across_a_change_of_layout | covered | pass | 5 |
| Two outputs show main | crates/mu-cli/tests/client.rs: two_outputs_show_main | covered | pass | 5 |
| A line in two streams of one output | crates/mu-cli/tests/client.rs: a_line_in_two_streams_of_one_output | covered | pass | 5 |
| A channel with no output | crates/mu-cli/tests/client.rs: a_channel_with_no_output | partial | pass | 5 |
| The notice of a stream comes back after a Reset | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_comes_back_after_a_reset | covered | pass | 5 |
| The notice of a stream goes to the world of the line | crates/mu-tui/tests/update.rs: the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line | covered | pass | 5 |
| The oldest stream gets its notice again | crates/mu-tui/tests/update.rs: the_oldest_stream_with_no_output_gives_its_hint_again | covered | pass | 5 |
| Hide the main output | crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 5 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | covered | pass | 5 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 5 |
| A page from another world | crates/mu-cli/tests/client.rs: a_page_from_another_world | covered | pass | 5 |
| Patterns of all worlds | crates/mu-cli/tests/layout.rs: patterns_of_all_worlds | covered | pass | 5 |
| The main output of all worlds | crates/mu-cli/tests/layout.rs: the_main_output_of_all_worlds | covered | pass | 5 |
| The id all | crates/mu-cli/tests/layout.rs: the_id_all | covered | pass | 5 |
| The scope after the place | crates/mu-cli/tests/layout.rs: the_scope_after_the_place | covered | pass | 5 |
| A place command with the scope | crates/mu-cli/tests/client.rs: a_place_command_with_the_scope | covered | pass | 5 |
| A world with another layout | crates/mu-cli/tests/client.rs: a_world_with_another_layout | covered | pass | 5 |
| The joins of a rule | crates/mu-cli/tests/client.rs: the_joins_of_a_rule | covered | pass | 5 |
| No rule on the outer edge | crates/mu-cli/tests/client.rs: no_rule_on_the_outer_edge | covered | pass | 5 |
| The default segments | crates/mu-cli/tests/client.rs: the_default_segments | covered | pass | 5 |
| A narrow terminal | crates/mu-tui/tests/app.rs: a_narrow_statusline | covered | pass | 5 |
| The typed count | crates/mu-tui/tests/app.rs: the_typed_count | covered | pass | 5 |
| The state after a disconnect | crates/mu-cli/tests/client.rs: the_state_after_a_disconnect | covered | pass | 5 |
| The idle time after a send | crates/mu-cli/tests/client.rs: the_idle_time_after_a_send | covered | pass | 5 |
| The connected time | crates/mu-cli/tests/client.rs: the_connected_time | covered | pass | 5 |
| No connected time while disconnected | crates/mu-tui/tests/app.rs: no_connected_time_while_disconnected; crates/mu-tui/tests/update.rs: a_disconnect_event_clears_the_connect_time | covered | pass | 5 |
| No worlds | crates/mu-tui/tests/app.rs: no_world_in_the_statusline | covered | pass | 5 |
| A tick moves the idle time | crates/mu-tui/tests/update.rs: a_tick_moves_the_idle_time | covered | pass | 5 |
| No tick without a time segment | crates/mu-tui/tests/update.rs: no_tick_without_a_time_segment | covered | pass | 5 |
| The tab in focus | crates/mu-cli/tests/client.rs: the_tab_in_focus | covered | pass | 5 |
| The rules and the statusline | crates/mu-cli/tests/client.rs: the_rules_and_the_statusline | covered | pass | 5 |
| A title row | crates/mu-cli/tests/client.rs: a_title_row | covered | pass | 5 |
| A game line keeps its colors | crates/mu-cli/tests/client.rs: a_game_line_keeps_its_colors | partial | pass | 5 |
| The defaults with their source | crates/mu-cli/tests/config_store.rs: the_defaults_with_their_source | covered | pass | 5 |
| No background | crates/mu-cli/tests/client.rs: no_background | covered | pass | 5 |
| A device changes one field | crates/mu-cli/tests/config_store.rs: a_device_changes_one_field | covered | pass | 5 |
| The client draws the merged style | crates/mu-cli/tests/client.rs: the_client_draws_the_merged_style | covered | pass | 5 |
| An index | crates/mu-cli/tests/client.rs: an_index | covered | pass | 5 |
| Upper-case digits | crates/mu-cli/tests/client.rs: upper_case_digits; crates/mu-config/tests/theme.rs: upper_case_digits | covered | pass | 5 |
| The default color | crates/mu-cli/tests/client.rs: the_default_color | covered | pass | 5 |
| An unknown part | crates/mu-cli/tests/config_store.rs: an_unknown_part | covered | pass | 5 |
| An unknown field of a theme | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_a_theme | covered | pass | 5 |
| A bad color | crates/mu-cli/tests/config_store.rs: a_bad_color | covered | pass | 5 |
| An index out of range | crates/mu-cli/tests/config_store.rs: an_index_out_of_range | covered | pass | 5 |
| An attribute that is not a boolean | crates/mu-cli/tests/config_store.rs: an_attribute_that_is_not_a_boolean | covered | pass | 5 |
| No COLORTERM | crates/mu-cli/tests/client.rs: no_colorterm | covered | pass | 5 |
| 24bit | crates/mu-cli/tests/client.rs: colorterm_24bit | covered | pass | 5 |
| A name stays a name | crates/mu-cli/tests/client.rs: a_name_stays_a_name | covered | pass | 5 |
| A reload changes a color | crates/mu-cli/tests/client.rs: a_reload_changes_a_color | covered | pass | 5 |
| A layout file in use | crates/mu-cli/tests/config_store.rs: a_layout_file_in_use | covered | pass | 5 |
| A bad layout file at start | crates/mu-cli/tests/config_store.rs: a_bad_layout_file_at_start | covered | pass | 5 |
| A file with a built-in name | crates/mu-cli/tests/config_store.rs: a_file_with_a_built_in_name | covered | pass | 5 |
| An unknown field of a layout file | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_a_layout_file | covered | pass | 5 |
| The device names another layout | crates/mu-cli/tests/config_store.rs: the_device_names_another_layout | covered | pass | 5 |
| A layout that does not exist | crates/mu-cli/tests/config_store.rs: a_layout_that_does_not_exist | covered | pass | 5 |
| A change to a layout file changes the revision | crates/mu-cli/tests/config_store.rs: a_change_to_a_layout_file_changes_the_revision | covered | pass | 5 |
| The list with one player layout | crates/mu-cli/tests/layout.rs: the_list_with_one_player_layout | covered | pass | 5 |
| The list with a bad layout file | crates/mu-cli/tests/layout.rs: the_list_with_a_bad_layout_file | covered | pass | 5 |
| A save writes the file | crates/mu-cli/tests/layout.rs: a_save_writes_the_file | covered | pass | 5 |
| A save of a bad layout | crates/mu-cli/tests/layout.rs: a_save_of_a_bad_layout | covered | pass | 5 |
| A save with a built-in name | crates/mu-cli/tests/layout.rs: a_save_with_a_built_in_name | covered | pass | 5 |
| A save with a bad name | crates/mu-cli/tests/layout.rs: a_save_with_a_bad_name | covered | pass | 5 |
| A save with the name of two dots | crates/mu-cli/tests/layout.rs: a_save_with_the_name_of_two_dots | covered | pass | 5 |
| A refused save writes no layout file | crates/mu-server/tests/store.rs: a_refused_save_writes_no_layout_file | covered | pass | 5 |
| A refused edit of a built-in layout writes no layout file | crates/mu-server/tests/store.rs: a_refused_edit_of_a_built_in_layout_writes_no_layout_file | covered | pass | 5 |
| A write to a linked device file | crates/mu-server/tests/store.rs: a_write_to_a_linked_device_file_keeps_the_link | covered | pass | 5 |
| A link to a directory | crates/mu-server/tests/store.rs: a_link_to_a_directory_is_not_written | covered | pass | 5 |
| A link to nothing | crates/mu-server/tests/store.rs: a_link_to_nothing_is_not_written | covered | pass | 5 |
| A refused call makes no directory | crates/mu-server/tests/store.rs: a_refused_call_makes_no_directory | covered | pass | 5 |
| A save that makes a good layer bad | crates/mu-server/tests/store.rs: a_save_that_makes_a_good_layer_bad_writes_no_layout_file | covered | pass | 5 |
| A write keeps the permissions | crates/mu-server/tests/store.rs: a_write_keeps_the_permissions_of_the_file | covered | pass | 5 |
| An error holds no line of the file | crates/mu-server/tests/store.rs: an_error_of_a_text_that_is_no_toml_holds_no_part_of_the_text | covered | pass | 5 |
| A save stores the lines as mu writes them | crates/mu-server/tests/store.rs: a_save_stores_the_lines_as_mu_writes_them | covered | pass | 5 |
| A device file with a comment | crates/mu-cli/tests/layout.rs: a_device_file_with_a_comment | covered | pass | 5 |
| No device file | crates/mu-cli/tests/layout.rs: no_device_file | covered | pass | 5 |
| An unknown layout | crates/mu-cli/tests/layout.rs: an_unknown_layout | covered | pass | 5 |
| A bad device layer | crates/mu-cli/tests/layout.rs: a_bad_device_layer | covered | pass | 5 |
| A use from the command line | crates/mu-cli/tests/layout.rs: a_use_from_the_command_line | covered | pass | 5 |
| The picture of classic | crates/mu-cli/tests/layout.rs: the_picture_of_classic | covered | pass | 5 |
| The picture of default | crates/mu-cli/tests/layout.rs: the_picture_of_default | covered | pass | 5 |
| An edit of a built-in layout | crates/mu-cli/tests/layout.rs: an_edit_of_a_built_in_layout | covered | pass | 5 |
| A bad edit | crates/mu-cli/tests/layout.rs: a_bad_edit | covered | pass | 5 |
| Describe gives each block | crates/mu-cli/tests/layout.rs: describe_gives_each_block | covered | pass | 5 |
| Describe of an unknown layout | crates/mu-cli/tests/layout.rs: describe_of_an_unknown_layout | covered | pass | 5 |
| A device adds an entry | crates/mu-cli/tests/config_store.rs: a_device_adds_an_entry | covered | pass | 5 |
| A device replaces an entry | crates/mu-cli/tests/config_store.rs: a_device_replaces_an_entry | covered | pass | 5 |
| An entry for a world that the server does not have | crates/mu-cli/tests/config_store.rs: an_entry_for_a_world_that_the_server_does_not_have | covered | pass | 5 |
| A change to the layout file of an entry changes the revision | crates/mu-cli/tests/config_store.rs: a_change_to_the_layout_file_of_an_entry_changes_the_revision | covered | pass | 5 |
| A key with two slashes | crates/mu-cli/tests/config_store.rs: a_key_with_two_slashes | covered | pass | 5 |
| An entry with a layout that does not exist | crates/mu-cli/tests/config_store.rs: an_entry_with_a_layout_that_does_not_exist | covered | pass | 5 |
| A use for one world | crates/mu-cli/tests/layout.rs: a_use_for_one_world | covered | pass | 5 |
| A use for a game | crates/mu-cli/tests/layout.rs: a_use_for_a_game | covered | pass | 5 |
| Forget the layout of a world | crates/mu-cli/tests/layout.rs: forget_the_layout_of_a_world | covered | pass | 5 |
| Forget an entry that is not there | crates/mu-cli/tests/layout.rs: forget_of_an_entry_that_is_not_there_fails | covered | pass | 5 |
| Forget an entry that is not there, in each form of the file | crates/mu-server/tests/store.rs: a_removal_of_a_missing_entry_is_refused_for_each_form_of_the_file | covered | pass | 5 |
| A use with a bad world id | crates/mu-cli/tests/layout.rs: a_use_with_a_bad_world_id | covered | pass | 5 |
| An edit of the built-in layout of one world | crates/mu-cli/tests/layout.rs: an_edit_of_the_built_in_layout_of_one_world | covered | pass | 5 |
| The cursor after typing | crates/mu-cli/tests/client.rs: cursor_after_typing | covered | pass | 5 |
| The cursor on a wrapped row after a wide grapheme | crates/mu-cli/tests/client.rs: cursor_on_a_wrapped_row_after_a_wide_grapheme | covered | pass | 5 |
| The cursor after a full row | crates/mu-cli/tests/client.rs: cursor_at_a_full_row | covered | pass | 5 |
| Add the notices | crates/mu-tui/tests/app.rs: add_the_notices | covered | pass | 5 |
| Move the tabs | crates/mu-tui/tests/app.rs: move_the_tabs | covered | pass | 5 |
| A bad sentence | crates/mu-tui/tests/app.rs: a_bad_sentence | covered | pass | 5 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 5 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | covered | pass | 5 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 5 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 5 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | covered | pass | 5 |
| List the plan | crates/mu-tui/tests/app.rs: list_the_plan | covered | pass | 5 |
| Insert in the middle | crates/mu-tui/tests/app.rs: insert_in_the_middle | covered | pass | 5 |
| Edit a line by its id | crates/mu-tui/tests/app.rs: edit_a_line_by_its_id | covered | pass | 5 |
| Delete a line that others need | crates/mu-tui/tests/app.rs: delete_a_line_that_others_need | covered | pass | 5 |
| Arrange mode writes the plan again | crates/mu-tui/tests/arrange.rs: a_change_that_writes_the_plan_again_gives_a_notice_at_the_save | covered | pass | 5 |
| A resize changes one line | crates/mu-tui/tests/app.rs: a_resize_changes_one_line | covered | pass | 5 |
| A hide of an anchor writes the plan again | crates/mu-tui/tests/app.rs: a_hide_of_an_anchor_shows_a_notice | covered | pass | 5 |
| A drag to the left | crates/mu-tui/tests/app.rs: a_drag_to_the_left | covered | pass | 5 |
| A drag past the smallest pane | crates/mu-tui/tests/app.rs: a_drag_past_the_smallest_pane | covered | pass | 5 |
| A selection beside a divider | crates/mu-tui/tests/app.rs: a_selection_beside_a_divider | covered | pass | 5 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 5 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 5 |
| The tabs go below the output | crates/mu-tui/tests/arrange.rs: the_tabs_go_below_the_output | covered | pass | 5 |
| A refused stack | crates/mu-tui/tests/arrange.rs: a_refused_stack | covered | pass | 5 |
| Add the statusline | crates/mu-tui/tests/arrange.rs: add_the_statusline | covered | pass | 5 |
| Undo | crates/mu-tui/tests/arrange.rs: undo | covered | pass | 5 |
| A letter bound to undo still picks | crates/mu-tui/tests/arrange.rs: a_letter_bound_to_undo_still_picks | covered | pass | 5 |
| Enter with no change | crates/mu-tui/tests/arrange.rs: enter_with_no_change_saves_nothing | covered | pass | 5 |
| Esc restores | crates/mu-tui/tests/arrange.rs: esc_restores | covered | pass | 5 |
| A command that changes nothing | crates/mu-tui/tests/app.rs: a_command_that_changes_nothing | covered | pass | 5 |
| A drag back to its start | crates/mu-tui/tests/app.rs: a_drag_back_to_its_start | covered | pass | 5 |
| A save from a built-in layout | crates/mu-cli/tests/client.rs: a_save_from_a_built_in_layout | covered | pass | 5 |
| A save to a player layout | crates/mu-cli/tests/client.rs: a_save_to_a_player_layout | covered | pass | 5 |
| A second client gets the change | crates/mu-cli/tests/client.rs: a_second_client_gets_the_change | covered | pass | 5 |
| A new configuration ends arrange mode | crates/mu-tui/tests/arrange.rs: a_new_configuration_ends_arrange_mode | covered | pass | 5 |
| A new configuration ends a drag | crates/mu-tui/tests/app.rs: a_new_configuration_ends_a_drag_and_says_so | covered | pass | 5 |
| The same configuration keeps arrange mode | crates/mu-tui/tests/arrange.rs: a_configuration_with_the_same_revision_keeps_arrange_mode | covered | pass | 5 |
| A failed save ends arrange mode | crates/mu-tui/tests/arrange.rs: a_failed_save_ends_arrange_mode_with_its_own_reason | covered | pass | 5 |
| A focus move ends arrange mode | crates/mu-tui/tests/arrange.rs: a_focus_move_ends_arrange_mode_and_puts_the_layout_back | covered | pass | 5 |
| A focus move ends a drag | crates/mu-tui/tests/app.rs: a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back | covered | pass | 5 |
| The server refuses | crates/mu-cli/tests/client.rs: the_server_refuses | covered | pass | 5 |
| The last good layout comes back | crates/mu-tui/tests/update.rs: the_last_good_layout_comes_back | covered | pass | 5 |
| A change after a failed save | crates/mu-tui/tests/update.rs: a_change_after_a_failed_save_sets_the_choice_again | covered | pass | 5 |
| Use a built-in layout | crates/mu-cli/tests/client.rs: use_a_built_in_layout | covered | pass | 5 |
| Save under a name | crates/mu-cli/tests/client.rs: save_under_a_name | covered | pass | 5 |
| A save over a built-in name | crates/mu-cli/tests/client.rs: a_save_over_a_built_in_name | covered | pass | 5 |
| A save from the built-in layout of one world | crates/mu-cli/tests/client.rs: a_save_from_the_built_in_layout_of_one_world | covered | pass | 5 |
| The other world keeps its layout | crates/mu-cli/tests/client.rs: the_other_world_keeps_its_layout | covered | pass | 5 |
| A name that is too long | crates/mu-cli/tests/client.rs: a_name_that_is_too_long | covered | pass | 5 |
| A device with a built-in name | crates/mu-cli/tests/client.rs: a_device_with_a_built_in_name | covered | pass | 5 |
| A layout for this world | crates/mu-cli/tests/client.rs: a_layout_for_this_world | covered | pass | 5 |
| Remove the layout of this world | crates/mu-cli/tests/client.rs: remove_the_layout_of_this_world | covered | pass | 5 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_for_layout_here | covered | pass | 5 |
| An unknown layout for this world | crates/mu-cli/tests/client.rs: an_unknown_layout_for_this_world | covered | pass | 5 |
| A use behind an entry | crates/mu-cli/tests/client.rs: a_use_behind_an_entry | covered | pass | 5 |
| The next layout of a world entry | crates/mu-cli/tests/client.rs: the_next_layout_of_a_world_entry | covered | pass | 5 |
| A drag of the rule up | crates/mu-tui/tests/app.rs: a_drag_of_the_rule_up | covered | pass | 5 |
| A press on a rule with no move | crates/mu-tui/tests/app.rs: a_press_on_a_rule_with_no_move | covered | pass | 5 |
| A rule that no drag can move | crates/mu-tui/tests/app.rs: a_rule_that_no_drag_can_move | covered | pass | 5 |
| Hover over a divider | crates/mu-cli/tests/client.rs: hover_over_a_divider | covered | pass | 5 |
| The mouse moves away | crates/mu-cli/tests/client.rs: the_mouse_moves_away | covered | pass | 5 |
| Hover over a rule that no drag can move | crates/mu-cli/tests/client.rs: hover_over_a_rule_that_no_drag_can_move | covered | pass | 5 |
| The rule of a drag | crates/mu-cli/tests/client.rs: the_rule_of_a_drag | covered | pass | 5 |
| The first view | crates/mu-tui/tests/app.rs: the_first_view | covered | pass | 5 |
| The order of the worlds | crates/mu-tui/tests/app.rs: world_order | covered | pass | 5 |
| No worlds | crates/mu-cli/tests/client.rs: no_worlds | covered | pass | 5 |
| The default layout puts the tabs first | crates/mu-cli/tests/client.rs: the_default_layout_puts_the_tabs_first | covered | pass | 5 |
| The hint | crates/mu-cli/tests/client.rs: the_hint | covered | pass | 5 |
| The hint goes | crates/mu-tui/tests/app.rs: the_hint_goes | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `gh issue view 213 --json milestone,projectItems`
- exit 0: `rg -n 'italic' openspec/changes/client-chrome/tasks.md`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked && mise run deny`
- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test config_store --test layout --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-config --test layout --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_picture_of_each_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-config --test theme --locked`
- exit 0: `cargo nextest run -p mu-config --locked`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test config_store --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test update -E 'test(=a_bad_theme_from_the_server_keeps_the_last)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app -E 'test(=a_plain_theme_draws_plain_chrome)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test app -E 'test(=the_hint_goes)' --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui --test screen --test app --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 1: `rg -n '^verdict: approve' openspec/changes/client-chrome/review.md`
- exit 1: `gh pr view --json body`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_block_beside_another)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_channel_with_no_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_device_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_game_line_keeps_its_colors)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_in_two_streams_of_one_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_line_with_no_world_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_stays_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_name_that_is_too_long)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_page_from_another_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_place_command_with_the_scope)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_goes_to_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_refused_line_of_a_world_that_lost_the_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_changes_a_color)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_changes_the_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_from_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_over_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_save_to_a_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_client_gets_the_change)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_title_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_use_behind_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_keeps_its_text_across_a_change_of_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_with_another_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_with_its_own_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_index)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=an_unknown_layout_for_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=colorterm_24bit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_after_typing)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_at_a_full_row)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=cursor_on_a_wrapped_row_after_a_wide_grapheme)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_divider)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hover_over_a_rule_that_no_drag_can_move)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_background)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_colorterm)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_rule_on_the_outer_edge)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_for_layout_here)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_takes_the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=remove_the_layout_of_this_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=save_under_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_client_draws_the_merged_style)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_connected_time)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_color)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_layout_puts_the_tabs_first)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_screen)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_segments)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_editor_stops_at_its_max)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_focus_moves_to_a_world_with_no_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_hint)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_idle_time_after_a_send)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_input_focus_after_a_change_of_the_world)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_joins_of_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_mouse_moves_away)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_next_layout_of_a_world_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_other_world_keeps_its_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_output_above_the_tabs)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rule_of_a_drag)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_rules_and_the_statusline)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_server_refuses)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_keeps_notices_out_of_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_sidebar_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_state_after_a_disconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_tab_in_focus)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_world_entry_comes_before_the_game_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=two_outputs_show_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=upper_case_digits)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=use_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_color)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_layout_file_at_start)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_change_to_a_layout_file_changes_the_revision)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_change_to_the_layout_file_of_an_entry_changes_the_revision)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_adds_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_changes_one_field)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_device_replaces_an_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_key_with_two_slashes)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_file_in_use)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_that_does_not_exist)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_attribute_that_is_not_a_boolean)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_for_a_world_that_the_server_does_not_have)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_with_a_layout_that_does_not_exist)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_index_out_of_range)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_old_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_a_layout_file)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_a_theme)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_part)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_default_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_with_their_source)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_device_names_another_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_device_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_bad_edit)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_device_file_with_a_comment)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_of_a_bad_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_with_the_name_of_two_dots)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_save_writes_the_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_use_for_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_use_for_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_use_from_the_command_line)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_use_with_a_bad_world_id)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_a_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_edit_of_the_built_in_layout_of_one_world)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=describe_gives_each_block)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=describe_of_an_unknown_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=forget_of_an_entry_that_is_not_there_fails)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=forget_the_layout_of_a_world)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_device_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=one_built_in_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=patterns_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_id_all)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_list_with_a_bad_layout_file)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_list_with_one_player_layout)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_main_output_of_all_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_numbers_of_the_lines)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_classic)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_picture_of_default)'`
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_scope_after_the_place)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_link_to_a_directory_is_not_written)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_link_to_nothing_is_not_written)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_call_makes_no_directory)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_edit_of_a_built_in_layout_writes_no_layout_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_refused_save_writes_no_layout_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_removal_of_a_missing_entry_is_refused_for_each_form_of_the_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_stores_the_lines_as_mu_writes_them)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_save_that_makes_a_good_layer_bad_writes_no_layout_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_write_keeps_the_permissions_of_the_file)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_write_to_a_linked_device_file_keeps_the_link)'`
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=an_error_of_a_text_that_is_no_toml_holds_no_part_of_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_bad_sentence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_click_moves_the_input_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_command_that_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_back_to_its_start)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_of_the_rule_up)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_past_the_smallest_pane)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_to_the_left)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hide_of_an_anchor_shows_a_notice)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layout_with_no_editor_from_the_server)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_new_configuration_ends_a_drag_and_says_so)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_notice_shows_under_the_world_in_focus_only)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_press_on_a_rule_with_no_move)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_line_of_another_world_waits_in_its_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_changes_one_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_rule_that_no_drag_can_move)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_selection_beside_a_divider)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=add_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_for_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_that_comes_later_starts_with_new_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_output_with_no_stream_yet)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=delete_a_line_that_others_need)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=edit_a_line_by_its_id)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_with_no_world_goes_to_the_notices_block)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=insert_in_the_middle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=list_the_plan)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=move_the_tabs)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_connected_time_while_disconnected)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_world_in_the_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_output_shows_the_notices_too)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_text_pane_has_no_title_row)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_max)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_first_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_goes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_key_moves_the_input_focus)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_typed_count)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_keep_two_texts)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_text_panes)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=world_order)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_change_that_writes_the_plan_again_gives_a_notice_at_the_save)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_configuration_with_the_same_revision_keeps_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_failed_save_ends_arrange_mode_with_its_own_reason)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_focus_move_ends_arrange_mode_and_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_letter_bound_to_undo_still_picks)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_new_configuration_ends_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_refused_stack)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_the_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_with_no_change_saves_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_tabs_go_below_the_output)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_change_after_a_failed_save_sets_the_choice_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_disconnect_event_clears_the_connect_time)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_failed_save_puts_the_layout_back)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_refused_line_notice_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_tick_moves_the_idle_time)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=no_tick_without_a_time_segment)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_comes_back_after_a_reset)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_last_good_layout_comes_back)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_oldest_stream_with_no_output_gives_its_hint_again)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=two_outputs_show_main)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_worlds)'`
- exit 0: `cargo nextest run -p mu-config --test theme --locked -E 'test(=upper_case_digits)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=back_to_one_row)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=more_rows_than_the_limit)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=short_terminal)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_17_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_1_row)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=terminal_of_3_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=three_lines)'`

## Dropped

None.

## Lens notes

- verify: Batch 1 grades only The fields of a client layer. The two failed verification runs are the Verify lines of tasks 9.1 and 9.2, and neither names a test of this requirement.
- verify: Task 9.1 is the review itself and stays open while it runs. Task 9.2 is open, but its row R-21 is closed as accepted and this round has no new evidence, so no open-task finding is raised again.
- verify: Each of the eight tests of this requirement starts a server over its own config directory and runs mu config show. one_line_with asserts exactly one stderr line with each text and exit status 0, so the assertions can fail for the reason that each scenario names.
- verify: Open tasks: 9.1 is this review, and 9.2 (the by-hand run) is the accepted row R-21. Their failed verification runs are those two tasks, and no requirement of this batch depends on them.
- verify: The requirement heading The editor grows with its text is MODIFIED in both specs/client-layout/spec.md and specs/input-editor/spec.md. This one entry grades the scenarios of both, and the matrix rows Three lines to Back to one row answer the open absent-row rows R-138 to R-144.
- verify: The two MODIFIED texts of The editor grows with its text differ: client-layout says at most half the rows of its split, and input-editor says at most half the rows of the terminal. The tests of both pass at head. The archive merges two different texts of one requirement name.
- verify: The client applies the configuration of the reply before the first frame (crates/mu-tui/src/run.rs:38), so the tests that check the screen at the greeting see the layout of the reply, not a layout from before it.
- verify: a_line_in_two_streams_of_one_output leaves out the line statusline below editor that the default layout of the scenario holds. The THEN does not depend on the statusline.
- verify: preview calls the private helper joins with its frame, not rule_cells as task 3.2 words it. Both use the one join algorithm, as the first goal of design.md asks.
- verify: Tasks 9.1 and 9.2 are open. 9.1 is this review. 9.2 is the accepted row R-21, and no new evidence raises it again. The two failed verification runs are their Verify commands.
- verify: the_default_segments writes an empty clients/global.toml through with_layer, where the scenario The default segments names a configuration directory with no clients directory. An empty layer merges to the same defaults at head, so the THEN is proved, but attached_with with ConfigDir::empty() would match the GIVEN exactly.
- verify: no_connected_time_while_disconnected uses a world that never connected, so it alone cannot catch a connected time that outlives a disconnect. a_disconnect_event_clears_the_connect_time in crates/mu-tui/tests/update.rs covers that path, so the row is graded covered on the pair.
- verify: Task 9.2 is still open, as prior row R-21 (accepted) records. This batch raises no open-task finding for it: the row is closed and there is no new evidence. Task 9.1 is this review and stays open while it runs.
- verify: The two failed verification runs are the Verify commands of tasks 9.1 and 9.2. Every run of a test of this batch exited 0.
- verify: The two failed verification runs are the Verify lines of task 9.1 (this review) and task 9.2 (the by-hand run, row R-21, accepted). Neither is a test of a requirement of this batch.
- verify: Task 9.2 is open. Its row R-21 is accepted, and this batch has no new evidence on it, so it gets no finding here.
- verify: upper_case_digits in client.rs uses the built-in value of tab, so its color wait alone cannot fail. Its check that no notice names theme.tab.fg can, because run applies the reply before the first draw and the default layout shows notices in main. The unit test upper_case_digits in crates/mu-config/tests/theme.rs asserts the parse.
- verify: unlisted-edge: a part of [theme] whose value is not a table, such as theme.tab = 5, fails serde for the whole layer. The layer is bad, but the notice is the TOML error and may not hold the path theme.tab. No requirement of this batch names that input.
- verify: The two failed verification runs are the Verify lines of task 9.1 (this review, which stays open while it runs) and task 9.2 (the by-hand run, row R-21 accepted until the pull request). No open-task finding: 9.1 is exempt and R-21 is closed with no new evidence.
- verify: D3 says that preview calls rule_cells. preview in crates/mu-config/src/layout/solve.rs:573 calls joins on the frame plus the dividers, and rule_cells (solve.rs:528) is a wrapper of the same joins. So one join algorithm serves both, and no copy can drift. No finding.
- verify: a_use_from_the_command_line does not wait for the layout bare before the use, and its THEN is the default layout. The GIVEN still holds: run in crates/mu-tui/src/run.rs:38 applies the reply before the first frame, so the screen of the greeting already shows bare, and a missing watch hash fails the wait.
- verify: The scenario A link to a directory says the directory holds what it held. The test checks that keep.txt is unchanged, not that no file was added. The store refuses before any write (crates/mu-server/src/write.rs:54), so the THEN holds.
- verify: Task 9.1 is the review itself and stays open while it runs. Task 9.2 is open and its run gh pr view --json body exited 1; prior row R-21 accepted it until the pull request, so this batch raises no open-task finding for it.
- verify: The failed run rg -n '^verdict: approve' review.md is the review step of task 9.1, which this review is.
- verify: unlisted-edge: Target::key in crates/mu-cli/src/layout_verb.rs takes --world and --game as one key, and WorldKey accepts both forms. So mu layout use bare --world alpha sets the entry of the game alpha, and --game alpha/aria sets the entry of one world. No scenario covers a flag with the other kind of key, and Not covered of design.md does not list it.
- verify: R-202 and R-203 are fixed at head: cursor_with_rows waits for the cursor cell together with the editor rows of the final frame, so no frame drawn before the last key passes.
- verify: cursor_after_typing still waits for the cursor cell alone. A cursor one cell right of the insertion point could match the frame after hell, but cursor_on_a_wrapped_row_after_a_wide_grapheme catches that class, and every frame of the first scenario has the editor on row 22, so the row that D2 moved is proven.
- verify: Task 9.2 is open, but its row R-21 is accepted, and task 9.1 is this review, so this batch raises no open-task finding.
- verify: unlisted-edge: Esc after + with no block picked only ends the list of blocks to add (crates/mu-tui/src/arrange.rs:358, mode.picked.is_some() \|\| mode.adding), where the requirement Enter saves and Esc restores says Esc with no block picked leaves the mode. The code is unchanged by this change, and the list is a pick in progress, so no finding.
- verify: Task 9.2 (the by-hand run in Rex and Ghostty) is still open; its row R-21 is accepted, so this batch raises no open-task finding. Task 9.1 is this review.
- verify: The fixed rows R-204 (list_the_plan now asserts the fourth line) and R-205 (the scenario Delete a line that others need now names main) are gone at head.
- verify: All verification runs of the tests of this batch exited 0; the two failed runs are the Verify lines of tasks 9.1 and 9.2.
- verify: R-206 is gone: the_server_refuses now waits for the text of the refusal and the tabs on row 1 before it checks for no layout file (crates/mu-cli/tests/client.rs:2292).
- verify: R-207 and R-213 are gone: no_world_in_focus_for_layout_here writes clients/layouts/bare.toml and sends /layout here bare (crates/mu-cli/tests/client.rs:2522).
- verify: Tasks 9.1 and 9.2 are open. 9.1 is this review, and 9.2 is the accepted row R-21, with no new evidence in this batch.
- verify: a_save_over_a_built_in_name would also pass if the client sent the save, because the server refuses a built-in name with a notice that names default. The scenario as written still holds, so this is no finding.
- verify: unlisted-edge: when the main pane has fewer rows than the hint (four rows at 80 columns, more where the second line wraps in a narrow main), view.rs:263-277 gives every row to the hint and the OutputPane gets none, so a notice that main shows with no world, such as the notice of a bad layer, is hidden. No scenario covers this, and Not covered of design.md lists only a terminal smaller than the least size of the layout.
- verify: Task 9.2 is still open, and its verification run gh pr view --json body exited 1. Row R-21 of prior.json already holds it as accepted and this batch has no new evidence, so it raises no finding. Task 9.1 is this review.
- verify: The two failed verification runs (rg verdict and gh pr view) do not touch the tests of this batch. Every test that this batch cites passed: in the run of cargo nextest run -p mu-tui -p mu-cli and in its own single run.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | false-test | ["artifact",["specs/config-store/spec.md","Scenario: A use from the command line"],"**WHEN** the user runs `mu layout use status --device laptop` in another terminal"] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The scenario A use from the command line still runs mu layout use status, a name that D1 removes. The use fails, and the THEN still holds because default already ends with the statusline. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page records the chrome: one built-in layout, rules of one cell, a configurable theme, and no style that the user cannot see in a test or a screenshot."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | The What Changes item of the decision page has no requirement in the delta specs. Only D10 and task 8.1 carry it. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Scenario: No tick without a time segment"],"**GIVEN** a model with the layout `default`"] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.66 | The scenario No tick without a time segment now uses default. Under D1 that layout holds the statusline, and the default right segments hold idle, so the requirement asks for a tick and the THEN cannot hold. |
| R-4 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D7: Hover and drag state in the model"],"While `Model::drag` holds a border, that border is active, and the hover does not count. `view` draws the cells of the active border's line with `rule-active`."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.63 | D7 draws the line of the border that Model::drag holds. That Border is the copy taken at the press and is never solved again, so after a move the accent stays on the old row and the rule at its new row is drawn in rule. |
| R-5 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: The defaults with their source"],"**THEN** stdout holds `theme.tab-focus.fg = \\"#61afef\\"` and `theme.tab-focus.bold = true`, each with the source `default`"] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | No decision or task changes render of mu config show, which prints only FIELD_PATHS, world-layouts and keys. D4 adds the theme paths to the store only, so no theme line reaches stdout. |
| R-6 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A run of the client by hand on a real terminal becomes an acceptance step of this change, with screenshots in the pull request."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.70 | The What Changes item of the by-hand run has no requirement in the delta specs. Only D9 and task 9.2 carry it. |
| R-7 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["design.md","D5: The reply carries the theme as text"],"The client reads each value with `toml` and checks it with `Color::parse` and the checks of D4."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D5 has the client read each theme value with toml, but mu-tui has no toml dependency and the boundary test allows none. Task 1.6 adds only the anstyle crates to the row of mu-tui, so task 6.2 breaks the boundary test. |
| R-8 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`ClientLayer` gets `theme: Option<BTreeMap<String, BTreeMap<String, toml::Value>>>`."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? blocker 0.83 | D4 puts toml::Value into ClientLayer, which derives Eq, as do State and ClientPart of the store. toml 1.2.3 derives only PartialEq for Value, so task 4.2 does not compile as designed. |
| R-9 | 1 | 4 | should-fix | in-change | unmet-requirement | ["path","crates/mu-config/src/layout/solve.rs",360] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I1 names solve.rs as its enforcement point, but split pushes a divider whenever any cell is left, even when the next part then gets 0 cells. At a height of 2 the default layout puts the rule on the last row. No task changes split, and Not covered wrongly says the rules go with the panes. |
| R-10 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: The style of a game line is never changed by the theme."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I6 is tested only with a game line that is red by SGR. The null case, a line with no SGR, is untested. A pane or title style that spreads over the pane area would change only unstyled cells, and the red line would still pass. No background excludes game lines. |
| R-11 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`u8::from_str_radix` reads the digits, so no parser library is needed."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D4 reads the hex digits with u8::from_str_radix, which accepts a leading plus sign, so #+f+f+f parses as a color (probed: from_str_radix of +f gives Ok(15)). No planned test of Color::parse passes a sign. |
| R-12 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"a string of a name or of `#` and six hexadecimal digits, or an integer from 0 to 255"] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | A string of # and six bytes that holds a non-ASCII character, such as #aéaaa, has the byte length of a good color. If Color::parse slices it in byte pairs, the server panics while it checks a layer (probed: slicing [1..3] panics). No planned test passes non-ASCII text. |
| R-13 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-theme/spec.md","Requirement: The values of a color"],"an integer from 0 to 255: that index of the 256-color table"] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The index range 0 to 255 is tested only at 244 and at 256. A TOML integer of -1, and the top value 255, have no test. A check of i <= 255 followed by a cast to u8 passes every planned test and takes -1 as 255. |
| R-14 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Hover and drag state in the model"],"It finds the `Border` whose `line` holds the cell of the mouse and stores its index in `Model::hover`, or none."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D7 keeps the hovered border as an index into the solved borders, but no task clears or re-finds it when the layout changes by a reload, a focus move, an arrange edit or a resize. The old index then lights another rule, or points past the end of the list, until the mouse moves again. The drag has this reset (config.rs:91); the hover has none and no test. |
| R-15 | 1 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",901] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 5.1 proves the scenario An unknown field of client-theme with the test an_unknown_field in config_store.rs. That file already has an_unknown_field, which checks a layer with colour and never touches theme.tab.blink. So the task passes by name with the theme check missing. |
| R-16 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The client draws the theme"],"`the_hint_goes` in `crates/mu-tui/tests/app.rs` pass. Verify with `cargo nextest run -p mu-tui -p mu-cli --test client --locked`."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 6.4 names the_hint_goes in crates/mu-tui/tests/app.rs, but its Verify command selects only the test target client. Cargo then builds no target of mu-tui, so the command passes without running the test of the scenario The hint goes. |
| R-17 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The reply carries the theme as text"],"If a value fails the check, the client keeps its last theme."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The bad-reply edge of D5, a theme value that fails the check, has its test a_bad_theme_from_the_server_keeps_the_last in crates/mu-tui/tests/update.rs. The Verify of task 6.2 selects only the test target client, so it never runs that test. |
| R-18 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"Enforced: review alone. Test: none: a test cannot list the colors that the code does not use."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I5 has review as its only enforcement and no test, but one test can enforce it: a theme of defaults. With each part set to fg and bg default and every attribute false, a draw function that sets a fixed color leaves a cell that is not plain. |
| R-19 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D6: The client maps a theme color to a ratatui color"],"If `anstyle_query::truecolor` reads only `COLORTERM`, the client uses it. Otherwise the client compares the value with `truecolor` and `24bit` itself."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | D6 and task 1.3 leave open whether anstyle_query::truecolor reads only COLORTERM. The locked anstyle-query 1.1.5 already answers it: it compares COLORTERM with truecolor and 24bit, as the spec asks. |
| R-20 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The step-down to the 256-color table keeps the colors close. The user can set `COLORTERM`."] | resolved | resolved in round 4 from fixed fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.67 | The risk of a missing COLORTERM is mitigated by the user setting COLORTERM, but no task documents that. Task 5.2 documents only the theme table. |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","9. Checks of the whole change"],"9.2 Run the client by hand in Rex and in Ghostty on macOS (design.md D9): two fake worlds, no world, a terminal of 40 columns"] | accepted | ticket: none; reason: Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  | operator override | severity? should-fix 0.77 | Task 9.2 is not done: the by-hand run in Rex and Ghostty with screenshots in the pull request. Its verification run gh pr view --json body exited 1. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. The client draws the theme"],"Make sure that the existing tests of `client.rs` pass. Verify with `cargo nextest run -p mu-cli --test client --locked`."] | resolved | resolved in round 4 from fixed 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  | severity? should-fix 0.66 | The test suite client.rs fails some of the time. Two of the six recorded runs of cargo nextest run -p mu-cli --test client exited 100: the Verify of task 6.1 and the Verify of task 7.1. Both tasks are ticked anyway. A likely cause is a_notice_in_an_output_of_all_worlds. attached_env waits only for the top row no worlds, and that row shows under the default layout too, before the layout of the reply applies. A line sent then stays in main, so the right pane never gets it. The five single runs of that test passed, so this cause is not proven. |
| R-23 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: the scenario \\"No rule on the outer edge\\" in `crates/mu-cli/tests/layout.rs`."] | resolved | resolved in round 4 from fixed f4afdec98b5e67d562a543f52415d60229f4b74f | 3 |  | severity? should-fix 0.83 | The Test of I1 names the scenario No rule on the outer edge in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is no_rule_on_the_outer_edge in crates/mu-cli/tests/client.rs. The property tests of I1 in crates/mu-config/tests/layout.rs exist. |
| R-24 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: the scenario \\"The joins of a rule\\" in `crates/mu-cli/tests/layout.rs`, and the snapshot tests of `mu layout show`."] | resolved | resolved in round 4 from fixed f4afdec98b5e67d562a543f52415d60229f4b74f | 3 |  | severity? should-fix 0.86 | The Test of I3 names the scenario The joins of a rule in crates/mu-cli/tests/layout.rs, but that file has no such test. The test is the_joins_of_a_rule in crates/mu-cli/tests/client.rs. |
| R-25 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"and draws a layout with a divider, a hover and no world."] | resolved | resolved in round 4 from fixed e5b5d9b372d2849a69f13811ab3a9e02e72ba462 | 3 |  |  | I5 says that its test draws a layout with a divider, a hover and no world. a_plain_theme_draws_plain_chrome has two worlds and no hover, so it never draws the hint or a rule in rule-active. A fixed color in the hint path or in the accent path of draw_rules still passes it. |
| R-26 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3208] | resolved | resolved in round 4 from fixed 620184074775e5b66e68ce3dead50ad47a4c30af | 3 |  |  | The test of the scenario A world with another layout still gives beta/bryn the removed name classic. The scenario gives it the layout default. The entry is now dropped as a name of no good layout, so the test runs the fallback path. It never runs an entry that names default. Task 2.2 asked for each such old name to move. |
| R-27 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-cli --test client --locked"] | resolved | resolved in round 4 from fixed 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run -p mu-tui --test screen --test app --locked && cargo nextest run -p mu-cli --test client --locked"] | resolved | resolved in round 4 from fixed 53f7072b98804be9eac3789e84b8522b1f32daa6 | 3 |  |  | a verification run failed and matches no matrix row: exit 100 |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"rg -n 'Verdict' openspec/changes/client-chrome/review.md"] | refuted | No run of round 4 records the command rg -n 'Verdict'. The merge carried the failed run of round 3 forward, see seanb4t/dotfiles#360. | 3 | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-30 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"gh pr view --json body"] | accepted | ticket: none; reason: Task 9.2 is the by-hand run with screenshots in the pull request. It runs after the pull request opens, and the owner sees the screenshots before the merge. |  | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-31 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A server table"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A server table' has no matrix row |
| R-32 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An unknown field' has no matrix row |
| R-33 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Not TOML"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Not TOML' has no matrix row |
| R-34 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A file that cannot be read"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A file that cannot be read' has no matrix row |
| R-35 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The three new fields"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The three new fields' has no matrix row |
| R-36 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout table"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout table' has no matrix row |
| R-37 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field of tabs"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An unknown field of tabs' has no matrix row |
| R-38 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world layouts table"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A world layouts table' has no matrix row |
| R-39 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"One output shows the notices too"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'One output shows the notices too' has no matrix row |
| R-40 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output for the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An output for the notices' has no matrix row |
| R-41 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output with no stream yet"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An output with no stream yet' has no matrix row |
| R-42 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line goes to the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused line goes to the notices' has no matrix row |
| R-43 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line of a world that lost the focus"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused line of a world that lost the focus' has no matrix row |
| R-44 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused line after a Reset"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused line after a Reset' has no matrix row |
| R-45 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A line with no world goes to the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A line with no world goes to the notices' has no matrix row |
| R-46 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A notice shows under the world in focus only"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A notice shows under the world in focus only' has no matrix row |
| R-47 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An output that comes later starts with new lines"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An output that comes later starts with new lines' has no matrix row |
| R-48 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The key moves the input focus"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The key moves the input focus' has no matrix row |
| R-49 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A click moves the input focus"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A click moves the input focus' has no matrix row |
| R-50 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"One editor"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'One editor' has no matrix row |
| R-51 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The input focus after a change of the world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The input focus after a change of the world' has no matrix row |
| R-52 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The output above the tabs"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The output above the tabs' has no matrix row |
| R-53 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A block beside another"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A block beside another' has no matrix row |
| R-54 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The numbers of the lines"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The numbers of the lines' has no matrix row |
| R-55 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The editor stops at its max"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The editor stops at its max' has no matrix row |
| R-56 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The default max"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The default max' has no matrix row |
| R-57 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A reload changes the layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A reload changes the layout' has no matrix row |
| R-58 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout with no editor from the server"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout with no editor from the server' has no matrix row |
| R-59 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world with its own layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A world with its own layout' has no matrix row |
| R-60 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The focus moves to a world with no entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The focus moves to a world with no entry' has no matrix row |
| R-61 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout for a game"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout for a game' has no matrix row |
| R-62 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The world entry comes before the game entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The world entry comes before the game entry' has no matrix row |
| R-63 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No world in focus"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'No world in focus' has no matrix row |
| R-64 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world keeps its text across a change of layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A world keeps its text across a change of layout' has no matrix row |
| R-65 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Two outputs show main"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Two outputs show main' has no matrix row |
| R-66 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A line in two streams of one output"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A line in two streams of one output' has no matrix row |
| R-67 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A channel with no output"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A channel with no output' has no matrix row |
| R-68 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The notice of a stream comes back after a Reset"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The notice of a stream comes back after a Reset' has no matrix row |
| R-69 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The notice of a stream goes to the world of the line"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The notice of a stream goes to the world of the line' has no matrix row |
| R-70 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The oldest stream gets its notice again"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The oldest stream gets its notice again' has no matrix row |
| R-71 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the main output"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Hide the main output' has no matrix row |
| R-72 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the only output of the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Hide the only output of the notices' has no matrix row |
| R-73 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide a second output of the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Hide a second output of the notices' has no matrix row |
| R-74 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A page from another world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A page from another world' has no matrix row |
| R-75 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Patterns of all worlds"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Patterns of all worlds' has no matrix row |
| R-76 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The main output of all worlds"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The main output of all worlds' has no matrix row |
| R-77 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The id all"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The id all' has no matrix row |
| R-78 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The scope after the place"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The scope after the place' has no matrix row |
| R-79 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A place command with the scope"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A place command with the scope' has no matrix row |
| R-80 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A world with another layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A world with another layout' has no matrix row |
| R-81 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The default segments"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The default segments' has no matrix row |
| R-82 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A narrow terminal"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A narrow terminal' has no matrix row |
| R-83 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The typed count"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The typed count' has no matrix row |
| R-84 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The state after a disconnect"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The state after a disconnect' has no matrix row |
| R-85 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The idle time after a send"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The idle time after a send' has no matrix row |
| R-86 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The connected time"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The connected time' has no matrix row |
| R-87 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No connected time while disconnected"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'No connected time while disconnected' has no matrix row |
| R-88 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A tick moves the idle time"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A tick moves the idle time' has no matrix row |
| R-89 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No tick without a time segment"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'No tick without a time segment' has no matrix row |
| R-90 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout file in use"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout file in use' has no matrix row |
| R-91 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad layout file at start"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A bad layout file at start' has no matrix row |
| R-92 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A file with a built-in name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A file with a built-in name' has no matrix row |
| R-93 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown field of a layout file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An unknown field of a layout file' has no matrix row |
| R-94 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The device names another layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The device names another layout' has no matrix row |
| R-95 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout that does not exist"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout that does not exist' has no matrix row |
| R-96 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change to a layout file changes the revision"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A change to a layout file changes the revision' has no matrix row |
| R-97 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The list with one player layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The list with one player layout' has no matrix row |
| R-98 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The list with a bad layout file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The list with a bad layout file' has no matrix row |
| R-99 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save writes the file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save writes the file' has no matrix row |
| R-100 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save of a bad layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save of a bad layout' has no matrix row |
| R-101 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with a built-in name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save with a built-in name' has no matrix row |
| R-102 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with a bad name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save with a bad name' has no matrix row |
| R-103 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save with the name of two dots"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save with the name of two dots' has no matrix row |
| R-104 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused save writes no layout file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused save writes no layout file' has no matrix row |
| R-105 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused edit of a built-in layout writes no layout file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused edit of a built-in layout writes no layout file' has no matrix row |
| R-106 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A write to a linked device file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A write to a linked device file' has no matrix row |
| R-107 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A link to a directory"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A link to a directory' has no matrix row |
| R-108 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A link to nothing"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A link to nothing' has no matrix row |
| R-109 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused call makes no directory"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused call makes no directory' has no matrix row |
| R-110 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save that makes a good layer bad"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save that makes a good layer bad' has no matrix row |
| R-111 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A write keeps the permissions"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A write keeps the permissions' has no matrix row |
| R-112 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An error holds no line of the file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An error holds no line of the file' has no matrix row |
| R-113 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save stores the lines as mu writes them"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save stores the lines as mu writes them' has no matrix row |
| R-114 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device file with a comment"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A device file with a comment' has no matrix row |
| R-115 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"No device file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'No device file' has no matrix row |
| R-116 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An unknown layout' has no matrix row |
| R-117 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad device layer"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A bad device layer' has no matrix row |
| R-118 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use from the command line"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A use from the command line' has no matrix row |
| R-119 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The picture of classic"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The picture of classic' has no matrix row |
| R-120 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The picture of default"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The picture of default' has no matrix row |
| R-121 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An edit of a built-in layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An edit of a built-in layout' has no matrix row |
| R-122 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad edit"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A bad edit' has no matrix row |
| R-123 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Describe gives each block"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Describe gives each block' has no matrix row |
| R-124 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Describe of an unknown layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Describe of an unknown layout' has no matrix row |
| R-125 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device adds an entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A device adds an entry' has no matrix row |
| R-126 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device replaces an entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A device replaces an entry' has no matrix row |
| R-127 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An entry for a world that the server does not have"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An entry for a world that the server does not have' has no matrix row |
| R-128 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change to the layout file of an entry changes the revision"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A change to the layout file of an entry changes the revision' has no matrix row |
| R-129 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A key with two slashes"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A key with two slashes' has no matrix row |
| R-130 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An entry with a layout that does not exist"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An entry with a layout that does not exist' has no matrix row |
| R-131 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use for one world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A use for one world' has no matrix row |
| R-132 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use for a game"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A use for a game' has no matrix row |
| R-133 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget the layout of a world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Forget the layout of a world' has no matrix row |
| R-134 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget an entry that is not there"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Forget an entry that is not there' has no matrix row |
| R-135 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Forget an entry that is not there, in each form of the file"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Forget an entry that is not there, in each form of the file' has no matrix row |
| R-136 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use with a bad world id"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A use with a bad world id' has no matrix row |
| R-137 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An edit of the built-in layout of one world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An edit of the built-in layout of one world' has no matrix row |
| R-138 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Three lines"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'Three lines' has no matrix row |
| R-139 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"More rows than the limit"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'More rows than the limit' has no matrix row |
| R-140 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A short terminal"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'A short terminal' has no matrix row |
| R-141 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 17 rows"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'A terminal of 17 rows' has no matrix row |
| R-142 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 3 rows"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'A terminal of 3 rows' has no matrix row |
| R-143 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A terminal of 1 row"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'A terminal of 1 row' has no matrix row |
| R-144 | 3 | 5 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Back to one row"] | resolved | resolved in round 5: the merge no longer raises it |  |  |  | delta scenario 'Back to one row' has no matrix row |
| R-145 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor after typing"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The cursor after typing' has no matrix row |
| R-146 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor on a wrapped row after a wide grapheme"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The cursor on a wrapped row after a wide grapheme' has no matrix row |
| R-147 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The cursor after a full row"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The cursor after a full row' has no matrix row |
| R-148 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Add the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Add the notices' has no matrix row |
| R-149 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Move the tabs"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Move the tabs' has no matrix row |
| R-150 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A bad sentence"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A bad sentence' has no matrix row |
| R-151 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide the tabs"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Hide the tabs' has no matrix row |
| R-152 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The editor stays"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The editor stays' has no matrix row |
| R-153 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Hide a second editor"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Hide a second editor' has no matrix row |
| R-154 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Resize the notices"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Resize the notices' has no matrix row |
| R-155 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A size of the first block"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A size of the first block' has no matrix row |
| R-156 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"List the plan"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'List the plan' has no matrix row |
| R-157 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Insert in the middle"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Insert in the middle' has no matrix row |
| R-158 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Edit a line by its id"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Edit a line by its id' has no matrix row |
| R-159 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Delete a line that others need"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Delete a line that others need' has no matrix row |
| R-160 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Arrange mode writes the plan again"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Arrange mode writes the plan again' has no matrix row |
| R-161 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A resize changes one line"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A resize changes one line' has no matrix row |
| R-162 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A hide of an anchor writes the plan again"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A hide of an anchor writes the plan again' has no matrix row |
| R-163 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag to the left"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A drag to the left' has no matrix row |
| R-164 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag past the smallest pane"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A drag past the smallest pane' has no matrix row |
| R-165 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A selection beside a divider"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A selection beside a divider' has no matrix row |
| R-166 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The letters"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The letters' has no matrix row |
| R-167 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Typing in arrange mode"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Typing in arrange mode' has no matrix row |
| R-168 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The tabs go below the output"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The tabs go below the output' has no matrix row |
| R-169 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A refused stack"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A refused stack' has no matrix row |
| R-170 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Add the statusline"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Add the statusline' has no matrix row |
| R-171 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Undo"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Undo' has no matrix row |
| R-172 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A letter bound to undo still picks"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A letter bound to undo still picks' has no matrix row |
| R-173 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Enter with no change"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Enter with no change' has no matrix row |
| R-174 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Esc restores"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Esc restores' has no matrix row |
| R-175 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A command that changes nothing"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A command that changes nothing' has no matrix row |
| R-176 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A drag back to its start"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A drag back to its start' has no matrix row |
| R-177 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save from a built-in layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save from a built-in layout' has no matrix row |
| R-178 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save to a player layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save to a player layout' has no matrix row |
| R-179 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A second client gets the change"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A second client gets the change' has no matrix row |
| R-180 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A new configuration ends arrange mode"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A new configuration ends arrange mode' has no matrix row |
| R-181 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A new configuration ends a drag"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A new configuration ends a drag' has no matrix row |
| R-182 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The same configuration keeps arrange mode"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The same configuration keeps arrange mode' has no matrix row |
| R-183 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A failed save ends arrange mode"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A failed save ends arrange mode' has no matrix row |
| R-184 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A focus move ends arrange mode"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A focus move ends arrange mode' has no matrix row |
| R-185 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A focus move ends a drag"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A focus move ends a drag' has no matrix row |
| R-186 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The server refuses"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The server refuses' has no matrix row |
| R-187 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The last good layout comes back"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The last good layout comes back' has no matrix row |
| R-188 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A change after a failed save"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A change after a failed save' has no matrix row |
| R-189 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Use a built-in layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Use a built-in layout' has no matrix row |
| R-190 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Save under a name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Save under a name' has no matrix row |
| R-191 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save over a built-in name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save over a built-in name' has no matrix row |
| R-192 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A save from the built-in layout of one world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A save from the built-in layout of one world' has no matrix row |
| R-193 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The other world keeps its layout"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The other world keeps its layout' has no matrix row |
| R-194 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A name that is too long"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A name that is too long' has no matrix row |
| R-195 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A device with a built-in name"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A device with a built-in name' has no matrix row |
| R-196 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A layout for this world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A layout for this world' has no matrix row |
| R-197 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"Remove the layout of this world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'Remove the layout of this world' has no matrix row |
| R-198 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"An unknown layout for this world"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'An unknown layout for this world' has no matrix row |
| R-199 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A use behind an entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'A use behind an entry' has no matrix row |
| R-200 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"The next layout of a world entry"] | resolved | resolved in round 4: the merge no longer raises it |  |  |  | delta scenario 'The next layout of a world entry' has no matrix row |
| R-201 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"verify partial"] | resolved | resolved in round 4: lens verify returned ok |  |  |  | lens verify reported partial, gaps: 7 |
| R-202 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",654] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  | severity? should-fix 0.68 | cursor_on_a_wrapped_row_after_a_wide_grapheme waits for the cursor at row 21, column 2 (0-based). The client draws a frame after each key (run.rs:96), and after the first two letters x the one-row editor already puts the cursor at (21, 2). So the wait passes on that early frame, and a wrong cursor on the wrapped row after the wide grapheme still passes the test. |
| R-203 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",661] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | cursor_at_a_full_row first waits for the cursor at (21, 19), which the frame after 19 letters x already shows. The check of the cursor at column 20 after the full row thus passes on that early frame. The later wait that row 20 is not 20 letters x catches a two-row editor only if the last frame has arrived by then, and it never checks the cursor of the full row. |
| R-204 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",3141] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | list_the_plan asserts only the first three lines of the plan. The scenario List the plan names four, and the fourth line of default is the one this change adds, so the test passes with it missing. |
| R-205 | 4 | 5 | should-fix | in-change | unmet-requirement | ["path","crates/mu-config/src/layout/change.rs",223] | resolved | resolved in round 5 from fixed 4fd9b6c23ed5c92e072e7489b123699285700072 | 4 |  |  | The scenario Delete a line that others need asks for a notice that contains output. The code writes the block id main and no word output, and the test checks main, so the THEN as written does not hold. |
| R-206 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2266] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | the_server_refuses waits for a row that starts with -- and a screen that names clients/devices/laptop.toml, with the tabs on row 1. The bad device layer already gives that notice at attach, and the tabs show at attach, so the wait can end before /pane hide tabs is handled. The test then checks for no layout file before the save reaches the server. It can pass with the restore or the refusal broken. |
| R-207 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",2497] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | The test of the scenario No world in focus runs /layout here focus, and writes no layout file. The scenario names bare and writes clients/layouts/bare.toml. D1 removed the built-in layout focus, so no layout of that name exists, and the server refuses any use of it. The check that clients/devices/laptop.toml does not exist then cannot fail, even if the client sent the use. The test was not moved off the old built-in name. |
| R-208 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"rg -n '^verdict: approve' openspec/changes/client-chrome/review.md"] | accepted | ticket: none; reason: Task 9.1 is this review. Its Verify passes only after the review approves, and the archive gate already refuses a change without an approve verdict. |  | operator override |  | a verification run failed and matches no matrix row: exit 1 |
| R-209 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"One editor has the input focus"] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | the requirement 'One editor has the input focus' is PARTIAL: The code puts typed text and the cursor in the editor with the input focus, but three scenarios are proved only by input_id. No test asserts the terminal cursor in scratch (The key moves the input focus), and a_click_moves_the_input_focus and one_editor type nothing, so the THEN that the editor holds x is not asserted. Fix: in those tests type x and assert the text of the editor, and assert the cursor position inside the rect of scratch after Alt+E. |
| R-210 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A layout is a plan of numbered lines"] | resolved | resolved in round 5 from fixed 4fd9b6c23ed5c92e072e7489b123699285700072 | 4 |  |  | the requirement 'A layout is a plan of numbered lines' is PARTIAL: The scenario The output above the tabs does not hold as written. With the rule rows of D2, the plan output, tabs below main, editor below tabs gives main rows 1-20, a rule on 21, the tabs on 22, a rule on 23 and the editor on 24. The test was moved to row 22 in this change, but the delta spec still says row 23. Fix: change the THEN of the scenario to row 22. The other two scenarios hold and are covered. |
| R-211 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The terminal cursor is at the insertion point"] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | the requirement 'The terminal cursor is at the insertion point' is PARTIAL: The code produces each scenario, and cursor_after_typing proves the first. The tests of the wrapped row after a wide grapheme and of the full row wait for a cursor cell that an earlier frame of the same typing already shows, so they pass with those THEN steps broken (ver-1, ver-2). |
| R-212 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The plan commands list and edit the lines"] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | the requirement 'The plan commands list and edit the lines' is PARTIAL: Insert in the middle and Edit a line by its id hold with tests. The only test of List the plan does not assert the fourth line (ver-1). For Delete a line that others need, the notice names `main` and not `output`, so the THEN as written does not hold, and the test asserts `main` (ver-2). |
| R-213 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The layout here command sets the layout of one world"] | resolved | resolved in round 5 from fixed 12596a4cd42665184135220328e70bcb47d404f4 | 4 |  |  | the requirement 'The layout here command sets the layout of one world' is PARTIAL: The only test of the scenario No world in focus sends /layout here focus with no layout of that name, where the scenario writes bare.toml and sends /layout here bare. The check that clients/devices/laptop.toml does not exist then cannot fail (ver-2). The other five scenarios hold and their tests assert them. |
| R-214 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/editor.rs",164] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | short_terminal, the only test of the scenario A short terminal, asserts rows 5 to 8 alone. The AND step names the output pane on rows 3 and 4, and nothing checks it. If the rule under the tabs went missing at a height of 10, the output would take rows 2 to 4 and the test would still pass. |
| R-215 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3061] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | a_channel_with_no_output checks alpha/aria on the whole screen, not in the notice. The tab row and the statusline of default always hold alpha/aria, so a notice that does not name the world still passes. No other test asserts that the notice names the world. |
| R-216 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",3365] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | a_game_line_keeps_its_colors sets bg and italic on the part title, but runs the default layout, whose one output pane has no title row. So no title cell is ever drawn, and a title style that spreads over the pane area under a title row (the leak I6 guards) still passes the test. |
| R-217 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The editor grows with its text"] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | the requirement 'The editor grows with its text' is PARTIAL: The code gives each scenario, and the tests of eight of the nine scenarios of both specs assert their THEN. The only test of A short terminal does not assert its AND step, the output pane on rows 3 and 4 (ver-1), so that step is unproved. |
| R-218 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A stream with no output gets one notice"] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | the requirement 'A stream with no output gets one notice' is PARTIAL: The code names the stream and the world in the notice, and the scenarios of the Reset and of the world of the line hold with tests. The only test of A channel with no output finds alpha/aria anywhere on the screen, where the tabs and the statusline hold it, so a notice that does not name the world still passes (ver-1). |
| R-219 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each part of the chrome has a style"] | fixed | 4bd60acc68ac84b5be95cf2df678b66807a8afcc | 5 |  |  | the requirement 'Each part of the chrome has a style' is PARTIAL: The tab in focus, The rules and the statusline, and A title row hold, and their tests assert the colors and bold of the THEN. The only test of A game line keeps its colors runs the default layout, which draws no title row, so the title style of its GIVEN never reaches the screen and the test cannot fail for a leak of it (ver-1). |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 80e2083114cbebaaf811b0cb2c373a85d210f9ae |
| Cargo.toml | 211c769a12b764d23a97e5315eca8d1194cf0259 |
| crates/mu-cli/src/config_verb.rs | aa34551f989c13bf4ca1ac487ec044b0d160d1b4 |
| crates/mu-cli/tests/client.rs | c9376959aac5344a668e4f02c13597242faf4d56 |
| crates/mu-cli/tests/config_store.rs | b31a3456bc8f980f05d0c4f416b2b9481dab61c1 |
| crates/mu-cli/tests/layout.rs | 989d85df59a3df134f8a6b8253265a2ac8a2ccf6 |
| crates/mu-cli/tests/support/mod.rs | 8974789cd8eb7640a2f27dc12ecc8bb275d8f07b |
| crates/mu-cli/tests/support/process.rs | f8a321764d35aeab02918e73fb8fcc0f6d3d6839 |
| crates/mu-cli/tests/workspace_boundary.rs | 1233fca35adfceddf20f2b52bc7056edb4c0401e |
| crates/mu-config/Cargo.toml | e9aa332f0fce212130b33509f3045bdf81e8f894 |
| crates/mu-config/src/layer.rs | 4c7c39f6a06d81b9a2d593b9ef19b8f3e6117425 |
| crates/mu-config/src/layout/builtin.rs | 7a7406f7c84e1ad7cc58ae4925a5f5d38de0253e |
| crates/mu-config/src/layout/change.rs | 67fef533d7b44f25adc42479f113166bab02139b |
| crates/mu-config/src/layout/mod.rs | b91cd5c42d0d97d12a8a57db636efb55d11f398a |
| crates/mu-config/src/layout/solve.rs | 9c07f7eafc691bbc47b2cac597cb5267a35180a8 |
| crates/mu-config/src/lib.rs | 8dbe8f88de5445d65ca02b92c41937d47fe8d85e |
| crates/mu-config/src/theme.rs | 4f8ff36cbe7c40180b9c066efd61c21833f5790a |
| crates/mu-config/tests/layer.rs | 990c4d693a300c5bcab3707a5bd70e0549379ce9 |
| crates/mu-config/tests/layout.rs | 886f8a75b537828e57719e62b58a1b1713f2d269 |
| crates/mu-config/tests/names.rs | 6c4781720a15174f981ad4c25cc65de23d24a954 |
| crates/mu-config/tests/theme.rs | 848f958fd891f6c8776ed4fd4f7d7f2adb9cb2be |
| crates/mu-proto/proto/mu/v1/portal.proto | 8e337e5271200ac7eea5d9713261dcc4a5484737 |
| crates/mu-server/src/service.rs | db16c3647e2e5fd712bd750f422addd5ecf68ea5 |
| crates/mu-server/src/store.rs | 17b018677770bbf0b44010056e405c85153f5ea1 |
| crates/mu-server/tests/store.rs | d88f5ef02a94b4ce3601a3dea03a5ae977b172bb |
| crates/mu-tui/Cargo.toml | cf4fc1f209334ba5df3aa4dfdcb12d97c78fe89d |
| crates/mu-tui/src/config.rs | ab303ae9f38ce57fdfd8c99505f50d3e80669721 |
| crates/mu-tui/src/lib.rs | ceed866f2063862219fc2c413d72c9eee792f398 |
| crates/mu-tui/src/model.rs | 03624bb460a45e896facfcc94b02079315d9d777 |
| crates/mu-tui/src/pane.rs | 9ca8bd5e21b834337b410158ddfdf1d462446090 |
| crates/mu-tui/src/screen.rs | 7650e91910ad49682fb43021263535b0aa67c8fb |
| crates/mu-tui/src/theme.rs | f31615c375d4296a4b57fffb2265d5741840fa3d |
| crates/mu-tui/src/update.rs | e1cb871c9533dbdb5a1b0bafafe173c1d84ab9c8 |
| crates/mu-tui/src/view.rs | d12772b0a26c6aeaa7038e1dbbe9e7d7800a9e3e |
| crates/mu-tui/tests/app.rs | ca29fd63b04158f7b941595a275f62e1ff0ec3f4 |
| crates/mu-tui/tests/arrange.rs | dc1fc969750fbf1de2c0f35c23dc0f34751187c3 |
| crates/mu-tui/tests/editor.rs | 15977fe556fe45f46cc2eaea72652e0ccede6897 |
| crates/mu-tui/tests/keymap.rs | 84b5f79f9362cf6f40c94e55c5c9dcc9cbb5ee78 |
| crates/mu-tui/tests/pane.rs | 4f66c335a5597e82f31d419ede664242bdf1d5af |
| crates/mu-tui/tests/screen.rs | a1b74cbbbf84e8281a9bdda771ee1ee158f175bb |
| crates/mu-tui/tests/snapshots/app__first_view_snapshot.snap | c7e2d323f7d9f0232007388c740a5a98d099dce7 |
| crates/mu-tui/tests/snapshots/app__the_picture_of_each_built_in_layout.snap | 993bdd3e04addc9d9dad79290525ae051b5feb5e |
| crates/mu-tui/tests/support/mod.rs | 24b59aeddda23c4ddbbdf5ae0a06118970b34bd7 |
| crates/mu-tui/tests/update.rs | 85cf9a3b12f9f0298bc8f8b7dec66b18b2531081 |
| docs/src/content/docs/architecture/terminal-client.mdx | 7a00eb942784c50b6f9327a38ad433f4356d85e6 |
| docs/src/content/docs/decisions/client-chrome.md | e2e6c566276caafad4d76cacccd53af124b19101 |
| docs/src/content/docs/decisions/layout-model.md | 42aa0931517ae3de6083b6d2b7a12f91896e55ca |
| docs/src/content/docs/guides/client.md | 9b9629f60c761001b00c2a9e12be123b3a5fa347 |
| docs/src/content/docs/guides/configuration.md | aa94261780c7edce6791038f20f8b4eabd2a9da3 |
| docs/src/content/docs/guides/first-run.md | e02f026cba40f9c49d19c8409ed9dc215cb57ca3 |
| docs/src/content/docs/guides/layouts.md | 30c8adf1463db2e9bbd7c05ae80cf591df3f5466 |
| docs/src/content/docs/guides/telemetry.md | 1e94810ddfaa77aa129284b2fb21e4a69421bab7 |
| openspec/changes/client-chrome/.openspec.yaml | 4e6d15301d953b0885cbde1ec8a01796120d3dde |
| openspec/changes/client-chrome/clarify.md | 487f1410b0c2db0ff083431c9ad35bd298dc0786 |
| openspec/changes/client-chrome/design.md | 8cc72cd76352e41a48c0cfc769d966157e154d9c |
| openspec/changes/client-chrome/proposal.md | 63ea589eda15fc8e9b96980b406905ed2c154d18 |
| openspec/changes/client-chrome/specs/client-config/spec.md | b6886aeb9d06542eb25de17e41437a0e13ae2dd8 |
| openspec/changes/client-chrome/specs/client-layout/spec.md | 441a995fabacbe546668b0bcadbb11941071223f |
| openspec/changes/client-chrome/specs/client-statusline/spec.md | 37cf0a134c247098cc18715999e5b246e043d19e |
| openspec/changes/client-chrome/specs/client-theme/spec.md | b8bb6d5e558e35d120da5d4cb1cfe7ba57794bb6 |
| openspec/changes/client-chrome/specs/config-store/spec.md | 294bd8fb3beecfe62ca015033260ac31687166b2 |
| openspec/changes/client-chrome/specs/input-editor/spec.md | 37b2d14b96688149dc34bd2243e8fee15f8c1fd8 |
| openspec/changes/client-chrome/specs/layout-editing/spec.md | 24cdfd7265ce481e64d9da8dcc4c39dca55bc2fa |
| openspec/changes/client-chrome/specs/terminal-client/spec.md | d29576cafa711a0f2f35af4170b6cb343a48ae86 |
| openspec/changes/client-chrome/tasks.md | sha256:17b8942d02fddc761f0dbcfc6d870e54f8aa763f51f40685905abe53b0d7ec75 |
| openspec/review.json | absent |

## Plan review (2026-11-27)

Verdict approve at head 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
