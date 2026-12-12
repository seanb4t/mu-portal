---
verdict: approve
phase: implementation
reviewed_at: 2026-12-12T01:14:35+00:00
head: 77b2f1aaca39f3dbee5e3c1d5890f450fbf0ed5c
round: 4
next_id: 26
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6f7b560ea497240dba18678ad780f4ec18759ef0 | d5f919b7cab19cdd511c7fd04df679298d5f4c8cee53f03dae642b4f35b8f914 | 0c8270c361ef | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 88e162224e1af54633e1c3c5f5c40cf719930154 | fbd4f35d983b2154372f03526709b84953bf6c3efee1479638ec64a4666dad72 | 27e35c0b8c07 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 9a6e3e51308325e0321de090f6b37a7d8cf70aa0 | 0c76e3386f5088349836ae9ada28deb39733e6103a8b00c906b5d11d8dd3d5c6 | 984f17de4594 | changes-requested | 8 | 0 | 0 | 17 |  |
| 4 | implementation | pass | 77b2f1aaca39f3dbee5e3c1d5890f450fbf0ed5c | 4a6150183e3b49401be9e4de4ddcb096ca4db3385131b784489ee2e8299af3d3 | d12f17998fca | approve | 0 | 0 | 0 | 8 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| No ghost text outside a command | MET | crates/mu-tui/src/completion.rs:246 — "if cursor != text.len() {"; crates/mu-tui/src/completion.rs:184 — "if text.contains('\\n') \|\| list.has_quote() \|\| !(range.start..=range.end).contains(&cursor) {"; crates/mu-tui/tests/app.rs:5899 — "assert_eq!(editor_row(&mut app), "look");"; crates/mu-tui/tests/app.rs:5925 — "assert_eq!(support::block_rows(&mut app, &id), ["x", "/disc"]);" |  | 4 |
| Tab outside a command keeps its old effect | MET | crates/mu-tui/src/update.rs:749 — "if crate::completion::complete(model) {"; crates/mu-tui/src/update.rs:756 — "model.pose().textarea().input(input_key(key));"; crates/mu-tui/tests/app.rs:5807 — "assert_eq!(app.input(), "/   ");"; crates/mu-tui/tests/app.rs:7042 — "assert_eq!(tab_after(&["Bob"], "page Ann=bo", 0), "page Ann=bo ");" |  | 4 |
| The completion menu lists the matches | MET | crates/mu-tui/src/completion.rs:373 — "matches.texts.truncate(MENU_ROWS);"; crates/mu-tui/src/completion.rs:468 — "MatchKind::Player { .. } => return "name".to_owned(),"; crates/mu-tui/tests/app.rs:7173 — "(Some("name"), vec!["Ann".to_owned(), "Bob".to_owned()])"; crates/mu-tui/tests/app.rs:6233 — "assert_eq!(menu_rows(&app).map(\|rows\| rows.len()), Some(8));" |  | 4 |
| Typing in the menu edits the command | MET | crates/mu-tui/src/update.rs:806 — "model.modal = crate::completion::open_menu(model, anchor).map(Modal::completion);"; crates/mu-tui/src/model.rs:1103 — "self.end_completion();"; crates/mu-tui/tests/app.rs:7219 — "(Vec::new(), true, "page Bob".to_owned())"; crates/mu-tui/tests/app.rs:7232 — "(true, true, "page Bob=".to_owned())"; crates/mu-tui/tests/app.rs:6984 — "(left.first().copied(), None)" |  | 4 |
| A name list is the part of a line that takes names | MET | crates/mu-tui/src/completion.rs:182 — "let list = NameList::parse(text, &focused.name_commands)?;"; crates/mu-config/src/player_name.rs:91 — "let equals = line[start..].find('=');"; crates/mu-tui/src/model.rs:1263 — "world.name_commands = listed.name_commands;"; crates/mu-tui/tests/app.rs:7026 — "assert_eq!(tab_after(&["Bob"], "page Ann, b=hi", 3), "page Ann, Bob=hi");"; crates/mu-cli/tests/client.rs:4479 — "editor_holds(&client, "page bo x").await;" |  | 4 |
| Completion offers the names that start with the word | MET | crates/mu-tui/src/names.rs:72 — ".filter(move \|known\| known.key.starts_with(&word))"; crates/mu-tui/src/completion.rs:210 — "let joins = splits && (earlier > 0 \|\| later > 1);"; crates/mu-tui/tests/app.rs:7192 — "assert_eq!(menu_after(&["Bob", "Ann"], "page ann "), ["Bob"]);"; crates/mu-tui/tests/app.rs:7207 — "assert_eq!(tab_after(&["Jo Ann"], typed, left), completed);" |  | 4 |
| The ghost text shows a name | MET | crates/mu-tui/src/completion.rs:49 — ".map_or_else(\|\| format!(" \\u{2192} {text}"), str::to_owned);"; crates/mu-tui/src/completion.rs:264 — "model.completion.matches = matches_at_end(model, GHOST_WORD);"; crates/mu-tui/tests/app.rs:7132 — "assert_eq!((cells[7].fg, app.input().as_str()), (ghost_fg(), "page Bo"));"; crates/mu-tui/tests/app.rs:7139 — "assert_eq!(editor_row(&mut app), "page bo \\u{2192} Bob");"; crates/mu-tui/tests/app.rs:7147 — "assert_eq!(editor_row(&mut app), "page B");" |  | 4 |
| Complete puts a name in the list | MET | crates/mu-tui/src/completion.rs:119 — "MatchKind::Player { splits: true } if text.contains(' ') => ",","; crates/mu-tui/src/completion.rs:337 — "model.completion.steps = steps;"; crates/mu-cli/tests/client.rs:4373 — "editor_holds(&client, "page Bob").await;"; crates/mu-tui/tests/app.rs:7021 — "assert_eq!(app.input(), "page bo");"; crates/mu-tui/tests/app.rs:7068 — "assert_eq!(app.input(), "page Jo Ann,=hi");"; crates/mu-tui/tests/app.rs:7085 — "assert_eq!(app.input(), "page zzx");" |  | 4 |
| CI runs the live tests for the changes that can break them | MET | .github/workflows/games.yml:25 — "- crates/mu-core/src/player_names.rs"; .github/workflows/games.yml:28 — "- crates/mu-config/src/player_name.rs"; .github/workflows/games.yml:34 — "- cron: "0 6 * * 1""; .github/workflows/games.yml:53 — "- run: mise run test:games"; .github/rulesets/main.json:40 — ""context": "ci-ok""; crates/mu-cli/tests/repo_config.rs:1572 — "assert_eq!(trigger_gaps(&workflow), none);"; crates/mu-cli/tests/repo_config.rs:1621 — "assert_eq!(linux_gaps(&repo_file(GAMES_WORKFLOW)), none);"; crates/mu-cli/tests/repo_config.rs:1666 — "assert_eq!(required_jobs(&ruleset, &repo_file(GAMES_WORKFLOW)), none);" |  | 4 |
| Each built-in type holds its command scripts | MET | crates/mu-core/src/world/builtin.rs:40 — "scripts: &[],"; crates/mu-core/src/world/builtin.rs:47 — "("mux-page", include_str!("types/rhostmush/mux-page.lua")),"; crates/mu-core/src/world/builtin.rs:56 — "("mux-whisper", include_str!("types/tinymux/mux-whisper.lua")),"; crates/mu-cli/tests/world_config.rs:1565 — "["mux-emit", "mux-page", "mux-whisper"]"; crates/mu-cli/tests/world_config.rs:1573 — "["mux-emit", "mux-page", "mux-whisper"]" |  | 4 |
| PennMUSH pages a list with spaces | MET | crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-core/src/world/types/tinymux/mux-page.lua:11 — "if string.find(list, ",", 1, true) and not string.find(list, '"', 1, true) then"; crates/mu-core/src/world/types/tinymux/mux-page.lua:12 — "return page.command .. " " .. mux.join(page.names, " ", true) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:707 — "r#"p "Jo Ann" Bob=:waves"#,"; crates/mu-cli/tests/world_input.rs:710 — ""p Bob= :waves"" |  | 4 |
| RhostMUSH doubles the backslash and pages a list with commas | MET | crates/mu-core/src/world/types/rhostmush/mux-emit.lua:10 — "return "\\\\\\\\" .. emit.text"; crates/mu-core/src/world/types/rhostmush/mux-page.lua:13 — "return page.command .. " " .. mux.join(page.names, ",", true) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:764 — "[r"\\\\hi", r"\\\\hi", "@emit hi"]"; crates/mu-cli/tests/world_input.rs:772 — "["p Bob,Ann=hi", "p Bob Ann=hi"]"; crates/mu-cli/tests/world_input.rs:789 — "r#"p "Jo Ann",Bob=:waves"#," |  | 4 |
| TinyMUX pages and whispers a list with commas | MET | crates/mu-core/src/world/types/tinymux/mux-page.lua:12 — "return page.command .. " " .. mux.join(page.names, " ", true) .. "=" .. (page.mark or "") .. page.text"; crates/mu-core/src/world/types/tinymux/mux-whisper.lua:11 — "if string.find(list, ",", 1, true) and not string.find(list, '"', 1, true) then"; crates/mu-cli/tests/world_input.rs:730 — "r#"page "Jo Ann" Bob=:waves"#,"; crates/mu-cli/tests/world_input.rs:750 — "r#"w "Jo Ann" Bob=hi"#,"; crates/mu-server/tests/live_games.rs:133 — "("w \\"wizard\\"=mux-whisper-7", "mux-whisper-7")," |  | 4 |
| A pattern finds the sender of a game line | MET | crates/mu-core/src/player_names.rs:172 — "let sender = patterns.sender(matches, &mut errors, cut(&plain, match_kib));"; crates/mu-server/src/service.rs:186 — "Ok(event_message(&event, &found.names))"; crates/mu-cli/tests/worlds.rs:548 — "(vec!["Bob".to_owned()], vec!["main".to_owned()])"; crates/mu-cli/tests/worlds.rs:555 — "assert_eq!(said.player_names, Vec::<String>::new());"; crates/mu-cli/tests/worlds.rs:566 — "assert_eq!(page.player_names, ["Bob"]);"; crates/mu-core/src/player_names.rs:414 — "assert_eq!((line(8192), line(8193)), (Some("Bob".to_owned()), None));" |  | 4 |
| A name has a fixed form | MET | crates/mu-config/src/player_name.rs:44 — "let good = (1..=PLAYER_NAME_MAX).contains(&name.chars().count())"; crates/mu-core/src/player_names.rs:90 — "return PlayerName::new(captures.get(1)?.as_str());"; crates/mu-cli/tests/world_config.rs:2334 — "["Bob", "", "", "", "", "", most.as_str(), ""]"; crates/mu-config/src/player_name.rs:250 — "assert_eq!(PlayerName::new(&format!("a{c}b")), None, "{c:?}");" |  | 4 |
| A typed line gives the names of its list | MET | crates/mu-core/src/player_names.rs:121 — "names: NameList::parse(&event.text, settings.names.commands())"; crates/mu-config/src/player_name.rs:136 — "if self.has_quote() {"; crates/mu-cli/tests/worlds.rs:578 — "[["Bob", "Ann"], ["Jo Ann", "Bob"], ["Jo Ann", "Bob"]]"; crates/mu-cli/tests/worlds.rs:593 — "[const { Vec::<String>::new() }; 5]" |  | 4 |
| The own character gives no name | MET | crates/mu-core/src/player_names.rs:133 — "Some(&key) != login.as_ref() && key != character"; crates/mu-core/src/portal.rs:127 — ".and_then(\|login\| PlayerName::new(login.name().trim().trim_matches('"'))),"; crates/mu-cli/tests/worlds.rs:611 — "(vec![], vec!["Bob".to_owned()]),"; crates/mu-cli/tests/worlds.rs:626 — "(vec![], vec!["Bob".to_owned()])"; crates/mu-cli/tests/client.rs:4428 — "menu_holds(&mut client, &["no match"]).await;" |  | 4 |
| The journal does not store names | MET | crates/mu-server/src/service.rs:182 — "names(&event.world).map_or_else(Found::default, \|names\| finder.event(&event, &names));"; crates/mu-core/src/portal.rs:372 — "pub fn names(&self, world: &WorldId) -> Option<Arc<NameSettings>> {"; crates/mu-cli/tests/journal.rs:1236 — "(before.seq, vec!["Bob".to_owned()])"; crates/mu-cli/tests/journal.rs:1253 — "(vec!["Bob".to_owned()], vec![])"; crates/mu-cli/tests/world_reload.rs:929 — "(true, vec![], vec!["Bob".to_owned()])" |  | 4 |
| A bad match turns its pattern off | MET | crates/mu-core/src/player_names.rs:79 — "self.guard.turn_off(subject);"; crates/mu-server/src/service.rs:184 — "tracing::warn!("{}: {error}", event.world);"; crates/mu-core/src/player_names.rs:304 — "(vec![line(&[kind]), line(&[]), line(&[kind])], 2)"; crates/mu-cli/tests/world_config.rs:2346 — "(format!("a\\t{line}\\n").repeat(2), 1),"; crates/mu-cli/tests/worlds.rs:654 — "(1, true, false)," |  | 4 |
| `mu world match --names` shows the name of each line | MET | crates/mu-cli/src/world.rs:461 — "let found = finder.line(&world.id, &world.names, world.match_kib, &line);"; crates/mu-cli/src/world.rs:466 — "let _ = writeln!(text, "{name}\\t{line}");"; crates/mu-cli/tests/world_config.rs:2287 — "assert_eq!(succeeds(&output), "Bob\\tBob pages: hi\\n\\thello\\n");"; crates/mu-cli/tests/world_config.rs:2312 — "assert_eq!(succeeds(&output), "Bob\\tBob pages: hi\\n");" |  | 4 |
| The client keeps the names of each world | MET | crates/mu-tui/src/names.rs:54 — "self.0.push_front(known);"; crates/mu-tui/src/update.rs:1973 — "world.names.take(&event.player_names, typed);"; crates/mu-cli/tests/client.rs:4386 — "menu_holds(&mut client, &["Bob", "Ann"]).await;"; crates/mu-cli/tests/client.rs:4394 — "menu_holds(&mut client, &["Ann", "Bob"]).await;"; crates/mu-cli/tests/client.rs:4403 — "menu_holds(&mut client, &["Bob"]).await;"; crates/mu-cli/tests/client.rs:4440 — "menu_holds(&mut client, &["no match"]).await;"; crates/mu-cli/tests/client.rs:4464 — "editor_holds(&second, "page Bob").await;"; crates/mu-tui/src/names.rs:140 — "[(1000, "n1"), (1000, "n1"), (1000, "n2")]" |  | 4 |
| The words of a known name are one name | MET | crates/mu-tui/src/names.rs:34 — "if let Some(name) = typed.and_then(as_one_name)"; crates/mu-config/src/player_name.rs:193 — "PlayerName::new(&words.join(" "))"; crates/mu-cli/tests/client.rs:4412 — "menu_holds(&mut client, &["Jo Ann"]).await;"; crates/mu-cli/tests/client.rs:4421 — "menu_holds(&mut client, &["Jo Aria"]).await;" |  | 4 |
| Built-in types set only quirks | MET | crates/mu-core/src/world/layer.rs:304 — "pub(crate) struct Quirks {"; crates/mu-core/src/world/layer.rs:313 — "names: Option<NamesFields>,"; crates/mu-core/src/world/resolve.rs:105 — "format!("{name} is the name of a built-in type"),"; crates/mu-core/tests/world_config.rs:351 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-core/tests/world_config.rs:373 — "assert!(!seen.contains(&next), "{name}: a loop through {next}");"; crates/mu-cli/tests/world_config.rs:1604 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);" |  | 4 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:235 — "pub struct NamesFields {"; crates/mu-core/src/world/layer.rs:268 — "names: Option<NamesFields>,"; crates/mu-cli/tests/world_config.rs:895 — "fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:527 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:1136 — "fails_naming(&config.list(), &["games/alpha.toml", "keepalive.command"]);" |  | 4 |
| A script is a file in the directory of its layer | MET | crates/mu-core/src/world/dir.rs:249 — "Some(stem) if is_id(stem) => Ok((key, stem.to_owned())),"; crates/mu-core/src/world/builtin.rs:55 — "("mux-page", include_str!("types/tinymux/mux-page.lua")),"; crates/mu-cli/tests/world_config.rs:1456 — "["c", "g", "mux-emit", "mux-page", "mux-whisper", "o", "t"]"; crates/mu-cli/tests/world_config.rs:1483 — "["mux-emit", "mux-page", "mux-whisper"]"; crates/mu-cli/tests/world_input.rs:450 — "assert_eq!(clean(&input(&config, &["hi"])), "hi!\\n");" |  | 4 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/builtin.rs:94 — "layer.fields.scripts = built_in"; crates/mu-core/src/world/resolve.rs:374 — "items.remove(position);"; crates/mu-core/src/world/resolve.rs:790 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:802 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1590 — "("mux-whisper".to_owned(), "built-in tinymux".to_owned())," |  | 4 |
| The lists of the table names | MET | crates/mu-core/src/world/check.rs:163 — "if items.len() > MAX_NAME_ITEMS {"; crates/mu-core/src/world/check.rs:178 — "if !(1..=MAX_NAME_COMMAND_CHARS).contains(&command.chars().count()) {"; crates/mu-core/src/world/check.rs:211 — "if regex.captures_len() < 2 {"; crates/mu-core/src/world/resolve.rs:283 — "commands: Some(Vec::new()),"; crates/mu-cli/tests/world_config.rs:907 — "fails_naming(&command(text), &["games/alpha.toml", "names.commands"]);"; crates/mu-cli/tests/world_config.rs:915 — "fails_naming(&config.list(), &["games/alpha.toml", "names.patterns"]);"; crates/mu-cli/tests/world_config.rs:927 — "fails_naming(&list(33).list(), &["games/alpha.toml", &path]);" |  | 4 |
| A later layer replaces a list of names | MET | crates/mu-core/src/world/merge.rs:25 — "figment = figment.merge(Named::new(place.to_string(), Serialized::defaults(layer)));"; crates/mu-cli/src/world.rs:546 — ""names.commands" => world.names.commands().to_vec().into(),"; crates/mu-cli/tests/world_config.rs:936 — "names[0], "commands = [\\"page\\", \\"+finger\\"] # games/alpha.toml","; crates/mu-cli/tests/world_config.rs:949 — "let line = "commands = [] # characters/alpha/aria.toml";" |  | 4 |
| Each built-in type sets its name commands | MET | crates/mu-core/src/world/types/tinymux.toml:11 — "commands = ["p", "page", "w", "whisper"]"; crates/mu-core/src/world/types/evennia.toml:10 — "commands = ["p", "page", "w", "whisper"]"; crates/mu-core/src/world/types/aresmush.toml:10 — "commands = ["p", "page", "pm", "tell"]"; crates/mu-cli/tests/world_config.rs:973 — "lines_under(&text, "names").contains(&line)," |  | 4 |
| The patterns of TinyMUX find a sender | MET | crates/mu-core/src/world/types/tinymux.toml:13 — "pages: ''',"; crates/mu-core/src/player_names.rs:90 — "return PlayerName::new(captures.get(1)?.as_str());"; crates/mu-cli/tests/world_config.rs:2364 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);"; crates/mu-cli/tests/world_config.rs:2373 — "("To Aria, Dave, and Carol, Bob pages: hi", "Bob"),"; crates/mu-cli/tests/world_config.rs:2390 — "("Bob says, “Carol pages: hi”", "")," |  | 4 |
| The patterns of PennMUSH find a sender | MET | crates/mu-core/src/world/types/pennmush.toml:5 — "pages(?: [^:]+)?: ''',"; crates/mu-core/src/world/types/pennmush.toml:7 — "whispers(?: to [^:]+)?: ''',"; crates/mu-cli/tests/world_config.rs:2406 — "("From afar (to Aria, Carol), Bob (b) waves.", "Bob"),"; crates/mu-cli/tests/world_config.rs:2364 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 4 |
| The patterns of RhostMUSH find a sender | MET | crates/mu-core/src/world/types/rhostmush.toml:5 — "pages: ''',"; crates/mu-core/src/world/types/rhostmush.toml:7 — "is looking for you in ''',"; crates/mu-cli/tests/world_config.rs:2422 — "("(To: Aria(a), and Carol(c)) Bob(b) pages: hi", "Bob"),"; crates/mu-cli/tests/world_config.rs:2364 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 4 |
| The patterns of Evennia and AresMUSH find a sender | MET | crates/mu-core/src/world/types/evennia.toml:12 — "pages: ''',"; crates/mu-core/src/world/types/aresmush.toml:12 — "'''^<PM> \\(to [^)]*\\)"; crates/mu-cli/tests/world_config.rs:2441 — "("Account Jo Ann pages: Jo Ann waves", "Jo Ann"),"; crates/mu-cli/tests/world_config.rs:2454 — "("<PM> (to Aria<DND>, Carol<3m>) Bob waves.", "Bob"),"; crates/mu-cli/tests/world_config.rs:2364 — "assert_eq!(text.lines().collect::<Vec<_>>(), expected);" |  | 4 |
| ListWorlds gives the state of each world | MET | crates/mu-server/src/service.rs:675 — "names.as_deref().map_or(&[], \|names\| names.names.commands()),"; crates/mu-server/src/convert.rs:83 — "name_commands: name_commands.to_vec(),"; crates/mu-cli/tests/worlds.rs:478 — "("beta/bryn", vec!["p", "page", "w", "whisper"])"; crates/mu-cli/tests/worlds.rs:446 — "[("alpha/aria", None), ("beta/bryn", Some("%r"))]"; crates/mu-cli/tests/worlds.rs:420 — "assert!(next > called, "{next} is not after {called}");" |  | 4 |
| A changed world takes its settings at the next connect | MET | crates/mu-core/src/session.rs:892 — "self.pending = Some(settings);"; crates/mu-core/src/session.rs:667 — "let new = self.parts.published.send_if_modified(\|published\| {"; crates/mu-core/src/session.rs:675 — "self.parts.router.changed();"; crates/mu-server/src/service.rs:640 — "move \|world\| portal.names(world),"; crates/mu-cli/tests/world_reload.rs:902 — "(vec!["page".to_owned()], vec!["tell".to_owned()])"; crates/mu-cli/tests/world_reload.rs:655 — "assert_eq!(game_gets(&server, &game_a, "hi").await, "hi?");"; crates/mu-core/tests/portal.rs:547 — "(Some("one".to_owned()), Vec::<String>::new()),"; crates/mu-core/tests/portal.rs:563 — "assert_eq!(lines, [format!("connect aria {PW}")]);"; crates/mu-core/tests/portal.rs:599 — "(Some("%r".to_owned()), Some("%n".to_owned()))" |  | 4 |
| The fake world stands in for a game | MET | crates/mu-cli/src/server.rs:331 — "let names = built_in_names("tinymux").map_err(\|error\| error.to_string())?;"; crates/mu-cli/src/server.rs:345 — "reconnect: Reconnect::Off,"; crates/mu-cli/src/server.rs:54 — "#[arg(long = "fake-world", hide = true,"; crates/mu-cli/tests/worlds.rs:56 — "assert!(!stdout(&output).contains("fake-world"));"; crates/mu-cli/tests/worlds.rs:68 — "assert!(stderr(&output).contains("ALPHA_PW"));"; crates/mu-cli/tests/worlds.rs:390 — "session.no_connect_after("alpha/aria", gone.seq).await;"; crates/mu-cli/tests/worlds.rs:49 — "session.line("alpha/aria", "You say, \\"one%rtwo\\"").await;" |  | 4 |
| The fake world answers like a game | MET | crates/mu-fake-server/src/memory.rs:119 — "} else if let Some(text) = line.strip_prefix("@line ") {"; crates/mu-fake-server/src/memory.rs:122 — "format!("You say, \\"{line}\\"")"; crates/mu-fake-server/src/memory.rs:278 — "assert_eq!(got, expected, "cut at {cut}");"; crates/mu-cli/tests/worlds.rs:495 — "assert_eq!(next.text, "Bob pages: hi");"; crates/mu-cli/tests/worlds.rs:42 — "assert!(answer.seq > welcome.seq);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Text for the game | crates/mu-tui/tests/app.rs: no_ghost_text_for_game_text | covered | pass | 4 |
| The cursor inside the text | crates/mu-tui/tests/app.rs: no_ghost_text_with_the_cursor_inside | covered | pass | 4 |
| An entry with no argument | crates/mu-tui/tests/app.rs: no_ghost_text_for_an_entry_with_no_argument | covered | pass | 4 |
| Several lines | crates/mu-tui/tests/app.rs: no_ghost_text_on_several_lines | covered | pass | 4 |
| Tab on a slash alone | crates/mu-tui/tests/app.rs: tab_on_a_slash_alone_keeps_its_effect | covered | pass | 4 |
| Tab in text for the game | crates/mu-tui/tests/app.rs: tab_in_game_text_keeps_its_effect | covered | pass | 4 |
| Tab after the equals sign | crates/mu-tui/tests/app.rs: tab_after_the_equals_sign_keeps_its_effect | covered | pass | 4 |
| The menu of the names | crates/mu-tui/tests/app.rs: the_menu_of_the_names | covered | pass | 4 |
| The menu of the worlds | crates/mu-tui/tests/app.rs: the_menu_of_the_worlds | covered | pass | 4 |
| Only a slash | crates/mu-tui/tests/app.rs: no_menu_for_a_slash_alone | covered | pass | 4 |
| No name | crates/mu-tui/tests/app.rs: no_menu_for_an_empty_name | covered | pass | 4 |
| At most 8 rows | crates/mu-tui/tests/app.rs: the_menu_shows_at_most_8_rows | covered | pass | 4 |
| The menu of the names of players | crates/mu-tui/tests/app.rs: the_menu_of_the_players | covered | pass | 4 |
| Text for the game with no name list | crates/mu-tui/tests/app.rs: no_menu_for_other_game_text | covered | pass | 4 |
| Typing filters the menu | crates/mu-tui/tests/app.rs: typing_filters_the_menu | covered | pass | 4 |
| Enter accepts and does not run | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run | covered | pass | 4 |
| Esc keeps the text | crates/mu-tui/tests/app.rs: esc_in_the_menu_keeps_the_text | covered | pass | 4 |
| Backspace over the slash closes the menu | crates/mu-tui/tests/app.rs: backspace_over_the_slash_closes_the_menu | covered | pass | 4 |
| The world of the menu leaves the list | crates/mu-tui/tests/app.rs: the_menu_closes_when_its_world_leaves_the_list | covered | pass | 4 |
| A send key in the menu sends nothing | crates/mu-tui/tests/app.rs: a_send_key_in_the_menu_sends_nothing | covered | pass | 4 |
| Backspace edits the command | crates/mu-tui/tests/app.rs: backspace_in_the_menu_edits_the_command | covered | pass | 4 |
| Enter accepts a name and sends nothing | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_a_player_and_sends_nothing | covered | pass | 4 |
| An equals sign closes the menu | crates/mu-tui/tests/app.rs: an_equals_sign_closes_the_menu | covered | pass | 4 |
| Each name command of the fake world | crates/mu-tui/tests/app.rs: tab_completes_a_player | covered | pass | 4 |
| The word inside a list | crates/mu-tui/tests/app.rs: tab_completes_inside_a_name_list | covered | pass | 4 |
| Text that has no name list | crates/mu-tui/tests/app.rs: tab_with_no_name_list_keeps_its_effect | covered | pass | 4 |
| A world with no name commands | crates/mu-cli/tests/client.rs: no_players_with_no_name_commands | covered | pass | 4 |
| No loose match | crates/mu-tui/tests/app.rs: no_loose_match_of_a_player | covered | pass | 4 |
| A name that the list holds | crates/mu-tui/tests/app.rs: the_menu_leaves_out_a_name_of_the_list | covered | pass | 4 |
| A name with a space after a name with no comma | crates/mu-tui/tests/app.rs: the_menu_leaves_out_a_spaced_name_after_a_name | covered | pass | 4 |
| A name with a space before other names | crates/mu-tui/tests/app.rs: a_spaced_name_before_other_names | covered | pass | 4 |
| The rest of a name | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_player | covered | pass | 4 |
| A name in another case | crates/mu-tui/tests/app.rs: the_ghost_text_shows_a_player_in_another_case | covered | pass | 4 |
| One character of a name | crates/mu-tui/tests/app.rs: no_ghost_text_for_one_character_of_a_player | covered | pass | 4 |
| Tab at once | crates/mu-cli/tests/client.rs: tab_completes_a_player; crates/mu-tui/tests/app.rs: one_undo_removes_a_player | covered | pass | 4 |
| Tab with no character | crates/mu-tui/tests/app.rs: tab_takes_the_newest_name | covered | pass | 4 |
| The next name | crates/mu-tui/tests/app.rs: shift_tab_shows_the_next_player | covered | pass | 4 |
| A name with a space | crates/mu-tui/tests/app.rs: tab_adds_a_comma_after_a_spaced_name | covered | pass | 4 |
| A name with a space after a comma | crates/mu-tui/tests/app.rs: tab_after_a_comma_adds_no_comma | covered | pass | 4 |
| No name matches | crates/mu-tui/tests/app.rs: tab_with_no_player_keeps_the_text | covered | pass | 4 |
| The triggers of the games workflow | crates/mu-cli/tests/repo_config.rs: games_workflow_triggers | covered | pass | 4 |
| The games workflow runs one task on Linux | crates/mu-cli/tests/repo_config.rs: games_workflow_runs_on_linux | covered | pass | 4 |
| The games workflow blocks no merge | crates/mu-cli/tests/repo_config.rs: games_workflow_is_not_required | covered | pass | 4 |
| The scripts of a PennMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_pennmush_world | covered | pass | 4 |
| The scripts of a RhostMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_rhostmush_world | covered | pass | 4 |
| A list with commas on PennMUSH | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_pennmush | covered | pass | 4 |
| Emit on RhostMUSH | crates/mu-cli/tests/world_input.rs: emit_on_rhostmush | covered | pass | 4 |
| A page on RhostMUSH | crates/mu-cli/tests/world_input.rs: a_page_on_rhostmush | covered | pass | 4 |
| A name with a space on RhostMUSH | crates/mu-cli/tests/world_input.rs: a_name_with_a_space_on_rhostmush | covered | pass | 4 |
| A page on TinyMUX | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_tinymux | covered | pass | 4 |
| A whisper on TinyMUX and its children | crates/mu-cli/tests/world_input.rs: a_whisper_with_commas_on_tinymux_and_its_children | covered | pass | 4 |
| The sender of a page | crates/mu-cli/tests/worlds.rs: the_sender_of_a_page | covered | pass | 4 |
| A line that only quotes a page | crates/mu-cli/tests/worlds.rs: a_line_that_only_quotes_a_page | covered | pass | 4 |
| A colored page | crates/mu-cli/tests/worlds.rs: a_colored_page | covered | pass | 4 |
| The edges of a name | crates/mu-cli/tests/world_config.rs: match_names_edges_of_a_name | covered | pass | 4 |
| Three forms of a list | crates/mu-cli/tests/worlds.rs: the_names_of_a_typed_list | covered | pass | 4 |
| Lines with no list of names | crates/mu-cli/tests/worlds.rs: a_typed_line_with_no_list | covered | pass | 4 |
| A login name with a space | crates/mu-cli/tests/worlds.rs: the_login_name_is_no_name | covered | pass | 4 |
| The character part of the id | crates/mu-cli/tests/client.rs: the_own_character_is_no_match | covered | pass | 4 |
| Names after a restart of the server | crates/mu-cli/tests/journal.rs: names_after_a_restart | covered | pass | 4 |
| A new pattern reads old events | crates/mu-cli/tests/world_reload.rs: a_new_pattern_reads_old_events | covered | pass | 4 |
| A world that left the configuration | crates/mu-cli/tests/journal.rs: no_names_of_a_removed_world | covered | pass | 4 |
| A pattern that backtracks too much | crates/mu-cli/tests/world_config.rs: match_names_of_a_slow_pattern | covered | pass | 4 |
| The warning of the server | crates/mu-cli/tests/worlds.rs: the_warning_of_a_slow_name_pattern | covered | pass | 4 |
| One page and one other line | crates/mu-cli/tests/world_config.rs: match_names_of_a_page | covered | pass | 4 |
| A rule does not show | crates/mu-cli/tests/world_config.rs: match_names_runs_no_rule | covered | pass | 4 |
| The newest name comes first | crates/mu-cli/tests/client.rs: the_newest_player_is_first | covered | pass | 4 |
| The spelling of the game | crates/mu-cli/tests/client.rs: the_spelling_of_the_game | covered | pass | 4 |
| Two names of one line | crates/mu-cli/tests/client.rs: two_players_of_one_line | covered | pass | 4 |
| Two worlds | crates/mu-cli/tests/client.rs: the_players_of_two_worlds | covered | pass | 4 |
| A new client has the names | crates/mu-cli/tests/client.rs: a_new_client_has_the_players | covered | pass | 4 |
| A name with a space on a second page | crates/mu-cli/tests/client.rs: a_known_name_with_a_space | covered | pass | 4 |
| A known name that holds the own character | crates/mu-cli/tests/client.rs: a_known_name_with_the_own_character | covered | pass | 4 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks_and_scripts | covered | pass | 4 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 4 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 4 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 4 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 4 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 4 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 4 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 4 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 4 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 4 |
| A script of each layer | crates/mu-cli/tests/world_config.rs: a_script_of_each_layer | covered | pass | 4 |
| A global script with no global file | crates/mu-cli/tests/world_input.rs: a_global_script_with_no_global_file | covered | pass | 4 |
| Files that are not Lua files | crates/mu-cli/tests/world_config.rs: files_that_are_not_lua_files | covered | pass | 4 |
| The edges of an id | crates/mu-cli/tests/world_config.rs: the_edges_of_an_id | covered | pass | 4 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 4 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 4 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 4 |
| The edges of a command | crates/mu-cli/tests/world_config.rs: edges_of_a_name_command | covered | pass | 4 |
| A bad pattern | crates/mu-cli/tests/world_config.rs: a_bad_name_pattern | covered | pass | 4 |
| The edges of a list | crates/mu-cli/tests/world_config.rs: edges_of_the_lists_of_names | covered | pass | 4 |
| A game with its own commands | crates/mu-cli/tests/world_config.rs: a_game_with_its_own_name_commands | covered | pass | 4 |
| A character with no name commands | crates/mu-cli/tests/world_config.rs: a_character_with_no_name_commands | covered | pass | 4 |
| The name commands of each type | crates/mu-cli/tests/world_config.rs: the_name_commands_of_each_built_in_type | covered | pass | 4 |
| Lines of TinyMUX | crates/mu-cli/tests/world_config.rs: names_of_tinymux | covered | pass | 4 |
| Other lines of TinyMUX | crates/mu-cli/tests/world_config.rs: no_names_of_tinymux | covered | pass | 4 |
| Lines of PennMUSH | crates/mu-cli/tests/world_config.rs: names_of_pennmush | covered | pass | 4 |
| Lines of RhostMUSH | crates/mu-cli/tests/world_config.rs: names_of_rhostmush | covered | pass | 4 |
| Lines of Evennia | crates/mu-cli/tests/world_config.rs: names_of_evennia | covered | pass | 4 |
| Lines of AresMUSH | crates/mu-cli/tests/world_config.rs: names_of_aresmush | covered | pass | 4 |
| A world that waits to reconnect | crates/mu-cli/tests/worlds.rs: list_worlds_shows_reconnecting | covered | pass | 4 |
| The line break of a world | crates/mu-cli/tests/worlds.rs: list_worlds_shows_the_line_break | covered | pass | 4 |
| The name commands of a world | crates/mu-cli/tests/worlds.rs: list_worlds_shows_the_name_commands | covered | pass | 4 |
| A connected world with a new port | crates/mu-core/tests/portal.rs: a_changed_connected_world_stays | covered | pass | 4 |
| An automatic reconnect takes the new port | crates/mu-core/tests/portal.rs: a_reconnect_takes_the_new_setup | covered | pass | 4 |
| The line break of an open session | crates/mu-core/tests/portal.rs: the_line_break_follows_the_session | covered | pass | 4 |
| A new port beside a changed script | crates/mu-cli/tests/world_reload.rs: a_new_port_beside_a_changed_script | covered | pass | 4 |
| The name commands of an open session | crates/mu-cli/tests/world_reload.rs: the_name_commands_of_an_open_session | covered | pass | 4 |
| The flag is hidden | crates/mu-cli/tests/worlds.rs: fake_world_flag_is_hidden | covered | pass | 4 |
| A missing password variable | crates/mu-cli/tests/worlds.rs: missing_password_variable | covered | pass | 4 |
| A fake world does not reconnect | crates/mu-cli/tests/worlds.rs: fake_world_does_not_reconnect | covered | pass | 4 |
| The fake world gets a joined line | crates/mu-cli/tests/worlds.rs: fake_world_gets_a_joined_line | covered | pass | 4 |
| The fake world answers | crates/mu-cli/tests/worlds.rs: fake_world_answers | covered | pass | 4 |
| The fake world answers a mark in order | crates/mu-fake-server/src/memory.rs: fake_game_answers_mark_in_order | covered | pass | 4 |
| The fake world sends a given line | crates/mu-cli/tests/worlds.rs: the_fake_world_sends_a_given_line | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate name-completion --strict`
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/player_name::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/rules::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/player_names::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/match_names/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/names_of/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --test world_input --locked`
- exit 0: `cargo nextest run -p mu-cli --test worlds --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-cli --test worlds --test journal --test world_reload --locked`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/names/) or test(/name/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run test:games`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_game_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_with_the_cursor_inside)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_an_entry_with_no_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_on_several_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_on_a_slash_alone_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_in_game_text_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_after_the_equals_sign_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_of_the_names)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_of_the_worlds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_for_a_slash_alone)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_for_an_empty_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_at_most_8_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_of_the_players)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_for_other_game_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_filters_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_in_the_menu_accepts_and_does_not_run)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_in_the_menu_keeps_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=backspace_over_the_slash_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_key_in_the_menu_sends_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=backspace_in_the_menu_edits_the_command)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_in_the_menu_accepts_a_player_and_sends_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_equals_sign_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_inside_a_name_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_with_no_name_list_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_players_with_no_name_commands)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_loose_match_of_a_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_leaves_out_a_name_of_the_list)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_leaves_out_a_spaced_name_after_a_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_spaced_name_before_other_names)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_a_player_in_another_case)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_one_character_of_a_player)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_completes_a_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_undo_removes_a_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_the_newest_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=shift_tab_shows_the_next_player)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_adds_a_comma_after_a_spaced_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_after_a_comma_adds_no_comma)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_with_no_player_keeps_the_text)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_pennmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_rhostmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_page_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_with_a_space_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_whisper_with_commas_on_tinymux_and_its_children)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_sender_of_a_page)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_line_that_only_quotes_a_page)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_colored_page)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_names_edges_of_a_name)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_names_of_a_typed_list)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_typed_line_with_no_list)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_login_name_is_no_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_own_character_is_no_match)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=names_after_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_pattern_reads_old_events)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=no_names_of_a_removed_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_names_of_a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_warning_of_a_slow_name_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_names_of_a_page)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=match_names_runs_no_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_newest_player_is_first)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_spelling_of_the_game)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=two_players_of_one_line)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_players_of_two_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_client_has_the_players)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_known_name_with_a_space)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks_and_scripts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keepalive_command_is_an_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_wrong_names_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_script_of_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_global_script_with_no_global_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=files_that_are_not_lua_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_id)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_script_of_a_built_in_type$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_character_disables_the_script_of_a_built_in_type$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_shipped_scripts_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_a_name_command)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_name_pattern)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=edges_of_the_lists_of_names)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_with_its_own_name_commands)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_character_with_no_name_commands)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_name_commands_of_each_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_names_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=names_of_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=list_worlds_shows_reconnecting)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=list_worlds_shows_the_line_break)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=list_worlds_shows_the_name_commands)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_changed_connected_world_stays)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_reconnect_takes_the_new_setup)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_line_break_follows_the_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_port_beside_a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=the_name_commands_of_an_open_session)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=fake_world_flag_is_hidden)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=missing_password_variable)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=fake_world_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=fake_world_gets_a_joined_line)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=fake_world_answers)'`
- exit 0: `cargo nextest run -p mu-fake-server --lib --locked -E 'test(/::fake_game_answers_mark_in_order$/)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_fake_world_sends_a_given_line)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_character_of_the_id_is_no_name)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_known_name_with_the_own_character)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_closes_when_its_world_leaves_the_list)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_triggers)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_runs_on_linux)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::a_stack_overflow_turns_a_pattern_off$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/::each_error_says_that_the_pattern_is_off$/)'`
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/::characters_that_no_name_holds$/)'`
- exit 0: `cargo nextest run -p mu-config --lib --locked -E 'test(/::a_list_as_one_name$/)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=games_workflow_is_not_required)'`

## Dropped

None.

## Lens notes

- verify: Task 9.1 is the one open task of apply.json. Its only step is this review, so it is no finding.
- verify: This batch read the code of D3, D6 and D7 and the tests of I3, I4 and I6. The server, the configuration, the patterns and the scripts belong to the other batches.
- verify: The filter of games.yml also holds crates/mu-core/src/lua.rs and crates/mu-core/src/lua/**, which GAMES_PATHS and the scenario do not name. Both gaps are older than this change, so they are no finding here.
- verify: Task 9.1 is open, and its only step is this review. Task 9.2 has its tick, and verification-runs.txt holds a passed run of `mise run check`, so the defect of R-18 and R-19 is gone.
- verify: This batch read the D10 part of the change: the workflow, its tests, live_games.rs and the changed documentation pages. The code of the other requirements belongs to the other batches.
- verify: unlisted-edge: a name with a tab between its words in a list with a comma, such as `p Jo<TAB>Ann,Bob=hi`, gets no double quotes, because mux.join looks only for the space character. No scenario gives a wrong result on it.
- verify: Task 9.1 is the one open task. Its only step is this review, so it is no open-task finding. Task 9.2 is ticked, and verification-runs.txt holds `mise run check` with exit code 0, so the defect of R-18 and R-19 is gone.
- verify: The defect of R-20 is gone: the PennMUSH requirement now says that each other page passes as typed, and a_list_with_commas_on_pennmush asserts `p Bob= :waves`.
- verify: This batch read D8 and I6, and the live pages of TinyMUX in D10, against the code. The code of the other decisions belongs to the requirements of the other batches.
- verify: Task 9.1 is the one open task. Its only step is this review, so it gets no finding.
- verify: R-21 and R-23 are gone: the_character_of_the_id_is_no_name in crates/mu-cli/tests/worlds.rs uses a world with no login name, so it fails with the check of the character part deleted.
- verify: R-18 and R-19 are gone: task 9.2 is done, and verification-runs.txt holds a passed run of mise run check.
- verify: Task 9.1 is the one open task. Its only step is this review, so it gets no finding.
- verify: The fixed rows R-18 and R-19 do not come back: task 9.2 has its tick, and verification-runs.txt holds a passed run of `mise run check`.
- verify: This batch read the code of D4 and the parts of D1, D2, D3, D8, D9 and D10 that its requirements use. The decisions D5, D6 and D7 belong to the requirements of the other batches.
- verify: The runs that R-24 and R-25 asked for are now in verification-runs.txt: the three tests of crates/mu-core/tests/portal.rs and fake_game_answers_mark_in_order, each with exit code 0.
- verify: Task 9.1 is the only open task, and it is this review, so it gives no open-task finding. Task 9.2 is ticked, and `mise run check` has a run with exit code 0.
- verify: D5 is met through its recorded alternative: the line break and the NameSettings share one watch channel, the struct Published in crates/mu-core/src/session.rs.
- verify: This batch checked D1 and D5 in the server path, and D9 for the fake world. The client, the parser, the patterns and the Lua scripts belong to the requirements of the other batches.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A bad match turns its pattern off"],"The pattern SHALL be off for the rest of that stream until a connect event of the world."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | pap-1: No decision turns a name pattern off after a match that passes the backtrack limit. The guards of RuleState that D2 moves keep the subject on in that case.; ped-3: Nothing in the plan turns a name pattern off after the backtrack limit. D2 moves the guard of RuleState unchanged, and that guard leaves the subject on after the limit. The scenario cannot see it, because the guard reports each error only once: a probe of three such lines with a rule also gave one line on stderr. |
| R-2 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/mux-commands/spec.md","Requirement: RhostMUSH doubles the backslash and pages a list with commas"],"they SHALL join its names with commas and no space, and put a name that holds a space in double quotes."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.70 | D8 makes mux-page of rhostmush quote each name with a space, but gives it no test for a list that already holds a double quote. The module keeps typed quotes in the name, so `p "Jo Ann",=hi` becomes `p ""Jo Ann""=hi`. Today the script sends `p "Jo Ann"=hi`. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A pattern finds the sender of a game line"],"A pattern SHALL see the text of the line with no color codes, up to `match_kib`."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | pap-4: No decision gives the event stream the match_kib of a world. D5 publishes only Names, which D4 defines as the two lists and the compiled patterns, and match_kib stays in the private settings of the session.; ped-5: The event stream has no source for match_kib. D5 gives out only Names, which holds the commands and the compiled patterns, and match_kib is a separate setting of each session. No task brings it to event_stream, and no test reads a line at the limit. |
| R-4 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/mux-commands/spec.md","Requirement: RhostMUSH doubles the backslash and pages a list with commas"],"put a name that holds a space in double quotes"] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.89 | On rhostmush, a page whose list holds a comma and a quoted name breaks: with D8, `p "Jo Ann",Bob=hi` becomes `p ""Jo Ann"",Bob=hi`. The same line passes unchanged today. Only the TinyMUX requirement excludes a list with a double quote. |
| R-5 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/command-completion/spec.md","Requirement: Completion offers the names that start with the word"],"IF the name list holds a name before the word and no comma, THEN a name with a space SHALL NOT be a match."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.75 | Completion of a spaced name before two or more names merges the later names. With the cursor after `jo`, `page jo Bob Carl=hi` becomes `page Jo Ann, Bob Carl=hi`, and the list then holds one receiver `Bob Carl`. The rule looks only at names before the word. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Scenario: A pattern that backtracks too much"],"stderr holds one line, which contains `names.patterns[0]` and `backtrack limit`, and the exit status is 0"] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | One match at the backtrack limit that also takes more than 250 ms gives two errors through the guards that D2 reuses, SlowMatch and SlowRule. So the single warning and the single stderr line of the scenarios do not hold on a busy machine. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D10: Tests, live games and docs"],"a page with no pose, and `p wizard,=` with a text, which proves the new script."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The live line `p wizard,=` does not prove the TinyMUX script. TinyMUX splits at commas itself, so the page arrives with no script too. The script matters only for a quoted name, and an earlier design says that TinyMUX does not read quotes in a list. No live line checks that fact. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"Untested on a live game: the patterns and the whisper script on PennMUSH and RhostMUSH."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The plan never shows how the whisper of TinyMUX splits its list or whether it reads double quotes. Context cites only the split of the page, and D10 sends no whisper on TinyMUX. The proposal names the whisper script as untested only on PennMUSH and RhostMUSH, and task 8.1 claims the whisper requirement. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A bad match turns its pattern off"],"The server SHALL write one warning to its log that names the world and the pattern"] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | A match that ends at the backtrack limit after more than 250 ms gives two errors with the guard that D2 reuses, but the spec allows one warning. The tests match_names_of_a_slow_pattern and the_warning_of_a_slow_name_pattern then fail on a busy machine. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"The character of the world SHALL NOT be in its list."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The client can leave out the own character only if its name equals the character part of the world id. That part holds only a-z, digits and hyphens, and login.name is free text, so a character `Jo Ann` or `Jo_Ann` stays in its own list. D6 names no source for the name, and ListWorlds carries none. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"The list SHALL hold at most 1000 names, and the oldest SHALL go first."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | No planned test names the edge of 1000 names or the name that goes out at 1001. A property test with generated lists of a usual size never reaches the limit, so known_names_are_unique_and_bounded passes with no limit in the code. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: The journal does not store names"],"An event of a world that the server does not hold SHALL carry no name."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The null case of the world has no scenario and no test: a journal event of a world that left the configuration. The scenarios of the requirement cover only a configured world. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Requirement: The client keeps the names of each world"],"For an event with several names, the last one SHALL be the first in the list."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The order of several names of one event has no scenario, and no named test covers it. A client that puts the first name of `page Bob Ann=hi` at the front passes each planned scenario. |
| R-14 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D8: TinyMUX gets `mux-page` and `mux-whisper`"],"`pennmush` and `rhostmush` inherit `mux-whisper` and replace `mux-page` with their own."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The new tinymux mux-page.lua rewrites a comma list to quoted names with mux.join(names, " ", true), which pennmush/mux-page.lua already does. D8 keeps both and does not say why PennMUSH cannot inherit the TinyMUX script. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["path","crates/mu-core/src/lua/mux.lua",62] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | The command words that take names now live in two places: the new `names.commands` list per type, and the word tables hard-coded in mux.lua (p/page, w/whisper). Nothing ties them. Evennia and AresMUSH add `tell` and `pm` to the list, and the scripts do not know them. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["proposal.md","Choices the owner will notice"],"The comma tells every built-in type that `Jo Ann` is one name."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  | severity? should-fix 0.72 | The comma after a spaced name relies on the scripts to clean the list, but no script reads `tell`. On Evennia, a completed `tell Jo Ann,=hi` reaches the game with the comma and an empty second receiver, and the plan does not say what Evennia does with it. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"The parser and the module `@mu/mux` split a list with no double quote in the same way."] | resolved | resolved in round 3 from fixed 88e162224e1af54633e1c3c5f5c40cf719930154 | 1 |  |  | I6 holds over every list with no double quote, and its test runs a fixed table. The two splits can differ on a space outside ASCII: the module splits by bytes, and a split at Unicode spaces in Rust also splits at a no-break space. A probe of `p Jo<U+00A0>Ann=hi` on pennmush kept one name. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","9. The whole change"],"9.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 421f9ec9be4f01c9f12e8b8958c783e0a386e7b6 | 3 |  |  | Task 9.2 is not done: the suite review of the branch and the run of every workspace check. No verification run holds `mise run check`. openspec/config.yaml puts the suite review after this review passes, so the task is open by order and not by a defect in the code. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","9. The whole change"],"- [ ] 9.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 421f9ec9be4f01c9f12e8b8958c783e0a386e7b6 | 3 |  |  | ver-2.2: Task 9.2 is not done: the suite review of the branch and the run of `mise run check` are open, and no verification run holds `mise run check`. The operation guidance of apply.json puts the suite review after this review passes, so the order explains the open box.; ver-3.2: Task 9.2 is not done: the suite review of the branch and `mise run check`. verification-runs.txt holds no run of `mise run check`. The guidance of the repository puts this task after this review passes, so it is open by order and not by neglect.; ver-4.1: Task 9.2 is not done: the suite review of the branch and the full `mise run check` have no tick, and the runs of the controller hold no `mise run check`.; ver-5.1: Task 9.2 is not done. It holds the suite review of the branch and the run of every check of the workspace with `mise run check`, and neither has a record at head. |
| R-20 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/mux-commands/spec.md","Requirement: PennMUSH pages a list with spaces"],"The game SHALL get the command word as typed, a space, the names, `=`, the mark and the text."] | resolved | resolved in round 4 from fixed 50331af06b445f4f343e7ac578fda1fc53407d58 | 3 |  |  | On pennmush, a page with no comma and with spaces around the `=` no longer gets the form that the PennMUSH requirement states. `p Bob= :waves` became `p Bob=:waves` with the deleted script, and now passes as typed, so the game gets a space before the mark. The TinyMUX requirement, which also holds for pennmush, asks for exactly that pass, so the two requirements contradict each other. D8 says that the deleted script did the same work with one difference, and this is a second one. No test or scenario shows it. |
| R-21 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",4418] | resolved | resolved in round 4 from fixed 50331af06b445f4f343e7ac578fda1fc53407d58 | 3 |  |  | The test of the scenario `The character part of the id` cannot fail for that reason. The fake world `alpha/aria` logs in as `aria`, so the login name already removes `Aria`. With the check of the character part deleted from `NameFinder::event`, every test still passes. No test has a world whose login name differs from the character part, or that has no login, and whose game sends a page of the character part. |
| R-22 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Tab at once"] | resolved | resolved in round 4 from fixed 421f9ec9be4f01c9f12e8b8958c783e0a386e7b6 | 3 |  |  | covered row 'Tab at once' has no verification run |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The own character gives no name"] | resolved | resolved in round 4 from fixed 50331af06b445f4f343e7ac578fda1fc53407d58 | 3 |  |  | the requirement 'The own character gives no name' is PARTIAL: The code meets both scenarios, and the test of the login name proves the first. The only test of `The character part of the id` is weak: its fake world logs in as `aria`, so the login name gives the same result, and the test passes with the check of the character part deleted (ver-1). |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A changed world takes its settings at the next connect"] | resolved | resolved in round 4 from fixed 421f9ec9be4f01c9f12e8b8958c783e0a386e7b6 | 3 |  |  | the requirement 'A changed world takes its settings at the next connect' is PARTIAL: No defect found in the code or in an assertion. The gap is the evidence: the tests of three scenarios are in crates/mu-core/tests/portal.rs (a_changed_connected_world_stays, a_reconnect_takes_the_new_setup, the_line_break_follows_the_session), and no line of verification-runs.txt runs that file. The change rewrote the code that they cover: the channel of the line break became `Published` in session.rs, portal.rs and registry.rs. To close it, record a passed run of `cargo nextest run -p mu-core --test portal --locked`. |
| R-25 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The fake world answers like a game"] | resolved | resolved in round 4 from fixed 421f9ec9be4f01c9f12e8b8958c783e0a386e7b6 | 3 |  |  | the requirement 'The fake world answers like a game' is PARTIAL: No defect found in the code or in an assertion. The gap is the evidence: the only test of the scenario `The fake world answers a mark in order` is fake_game_answers_mark_in_order in crates/mu-fake-server/src/memory.rs, and no line of verification-runs.txt runs the crate mu-fake-server. The change edits `serve` in the same file. To close it, record a passed run of `cargo nextest run -p mu-fake-server --lib --locked`. |

## Reviewed files

| path | content |
|---|---|
| .github/workflows/games.yml | 8eac573ea987cb9f7d9c2b80c833dcc801faba40 |
| crates/mu-cli/src/server.rs | b79232f20c0169c4189846f0b3f7c4d0aa8ea12a |
| crates/mu-cli/src/world.rs | 0cbbe81c8922c7b3a8ae95ac2736614d39f5df33 |
| crates/mu-cli/tests/client.rs | d62de534218b772dd7f57a0e3ce97a7fc020a09b |
| crates/mu-cli/tests/journal.rs | fe6a82d58c34ee76a95e87e84c92cca6c92a5580 |
| crates/mu-cli/tests/repo_config.rs | 04ac3ba34040ddf668939c65de738b305ed7dcae |
| crates/mu-cli/tests/telemetry_engine.rs | 3a87781d42a7088711cec8dd3020af4623145ce6 |
| crates/mu-cli/tests/world_config.rs | 1922c199213e6184385ccfda792084f8775c6925 |
| crates/mu-cli/tests/world_input.rs | 860f99fb5d40c53bae4d9daaf477b318963ebd0e |
| crates/mu-cli/tests/world_reload.rs | 30437bb9b2fba352c2998cd6a4e6a8e0eda0436e |
| crates/mu-cli/tests/worlds.rs | 5e40b1ec659b169b53a9066180b14e14c44a9a1e |
| crates/mu-config/src/lib.rs | 4e36d79f03c7a2476ebd8f455ebacbfdfc60a5c4 |
| crates/mu-config/src/player_name.rs | 0f0b306da1e96f1d008ea55589974ddf38e73fc1 |
| crates/mu-core/src/lib.rs | a9686896832ccf2fa10b163308a0a45d1189a28c |
| crates/mu-core/src/player_names.rs | f8e73ac78643da1163a3f7cf2ffba079fbe3cf02 |
| crates/mu-core/src/portal.rs | d05ecf86c98f2571fd430492825582e6d73a5f81 |
| crates/mu-core/src/registry.rs | 808573ae8055ee7097a54af9729b237b7cca5051 |
| crates/mu-core/src/rules.rs | 9c59527b331936b1e5e391772973ffa601774f90 |
| crates/mu-core/src/session.rs | bda06baa74dc560217ff2a577a10ff5ab4cf795c |
| crates/mu-core/src/world/builtin.rs | c483481b2269cf054a0bc6e4a373ce9685670c95 |
| crates/mu-core/src/world/check.rs | a755bda96c3872e86433ad01437eaaa18469bf03 |
| crates/mu-core/src/world/layer.rs | 8d6bc7b660abb761328206e503daa1be5547898b |
| crates/mu-core/src/world/mod.rs | 3d346f5fc8d7f59c400ee8b609df8a1d626d30da |
| crates/mu-core/src/world/names.rs | 41c636a0240fa02e44d8a8fde930d8858945e983 |
| crates/mu-core/src/world/resolve.rs | 870d0133e021d68f91364e7300853c2e95e85eb3 |
| crates/mu-core/src/world/types/aresmush.toml | a2587e5bf6a75591971b1d3ee2c4eec7feb1a37f |
| crates/mu-core/src/world/types/evennia.toml | 739f7724fbd39f11c8b2f8703ec24fcb471f9906 |
| crates/mu-core/src/world/types/pennmush.toml | c8899af9c88b5ec7db40055fe3ffc25b24d6e00c |
| crates/mu-core/src/world/types/pennmush/mux-page.lua | absent |
| crates/mu-core/src/world/types/rhostmush.toml | 225e96fdec4de858f033a8916096f3b2cf78966b |
| crates/mu-core/src/world/types/rhostmush/mux-page.lua | f3c52d717fb55444e4870a9524c252467d69a21a |
| crates/mu-core/src/world/types/tinymux.toml | 508973d66a852c90cd500f56b1b3aa7beda2a715 |
| crates/mu-core/src/world/types/tinymux/mux-page.lua | 50ca8cb6adac07e106083eae9161dc64c7190d69 |
| crates/mu-core/src/world/types/tinymux/mux-whisper.lua | 8f258f3ad8d032e2baa43a7f2a3c0d8854d580e0 |
| crates/mu-core/tests/world_config.rs | cb333f6c0f427c2f032c41650383532727e2eee7 |
| crates/mu-fake-server/src/memory.rs | 753e4cf7dd5e3098e4fe9937f24afaf679d95ae5 |
| crates/mu-proto/proto/mu/v1/portal.proto | 7e3e105446e01557376772b071a41cb76124a03c |
| crates/mu-server/src/convert.rs | e2f99baa25165b9d5c0bb29a40473d75e8a4b4d3 |
| crates/mu-server/src/service.rs | 9732263e4154af052b07a4381e08d27e0f415e67 |
| crates/mu-server/tests/live_games.rs | 1f4741557ebe947ae1ec1c8fa652b265c67d1d60 |
| crates/mu-tui/src/completion.rs | aaa3f305fb9c35ecf31ec667db7fde97f2388bcb |
| crates/mu-tui/src/keymap.rs | 59faf8bbd4771042ad53567457c9a9f064894411 |
| crates/mu-tui/src/lib.rs | 9218585d7363e763051bf6a3ca4e47132e1dcc94 |
| crates/mu-tui/src/model.rs | 828e5ce9f34399de1beba1ddc546a7b811d92878 |
| crates/mu-tui/src/names.rs | a4698def603ce0193c6eca53caf880a20d35fc18 |
| crates/mu-tui/src/registry.rs | a7537012ffe731f0771b0ab0020b1e5a0ce40b9f |
| crates/mu-tui/src/update.rs | ed60c79b3a2eadad1c14bb1faf221051770887b4 |
| crates/mu-tui/tests/app.rs | 442146538fed78d24a2c31712aaaabbe6de34e3e |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | cc9289f40abc5ca53b05762495c4838a03433eca |
| docs/src/content/docs/contributing/build.md | 5077e3c68f7da69bb13ce6a42d6e6bc570f1269c |
| docs/src/content/docs/decisions/world-type-profiles.md | c8b0ec6fa1ad35142cd4bbec530ef652b2cba130 |
| docs/src/content/docs/guides/client.md | e48ec4070171b1d8af943b54e27c1780b40b6cef |
| docs/src/content/docs/guides/configuration.md | effb921ae8395a905426bc27e91cc2fd545d9841 |
| openspec/changes/name-completion/.openspec.yaml | 6218242e82aacdc5ebadd4c862c6cfad09523842 |
| openspec/changes/name-completion/clarify.md | a7ec7193e7917dec96df13eaec89423a32a9b18a |
| openspec/changes/name-completion/design.md | aa83c344c292364e99042f9d1787e4aa28967b55 |
| openspec/changes/name-completion/proposal.md | 3823c1951a38797484e73896c6f92d59de68aadb |
| openspec/changes/name-completion/specs/command-completion/spec.md | 5a276b3ed312bbba4fa8ea35b397ccd0beecbee7 |
| openspec/changes/name-completion/specs/live-games/spec.md | 141654d6874ec920b3b1e3fd83dfda657393550c |
| openspec/changes/name-completion/specs/mux-commands/spec.md | c0c0854ad07ec0eec0030b7e3d638fdfd7daf419 |
| openspec/changes/name-completion/specs/player-names/spec.md | 88d8a465ba9e7082b6cee896deb1d702363b3f43 |
| openspec/changes/name-completion/specs/world-config/spec.md | 68e17b93fc55dced5c3ac7d31b248bb006a8db73 |
| openspec/changes/name-completion/specs/world-sessions/spec.md | 1aa2a449298ad2eecf24e38a74628d5ec264107a |
| openspec/changes/name-completion/tasks.md | sha256:f513ef1cde206c2c5eea903cb5cf0a15973d3ee31efec000004d1d569c33b603 |
| openspec/review.json | absent |
| openspec/specs/command-completion/spec.md | 3e976ecbc05bc2925d88afdd3112770b0130da9a |

## Plan review (2026-12-12)

Verdict approve at head 88e162224e1af54633e1c3c5f5c40cf719930154.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
