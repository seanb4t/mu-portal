---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-10T01:57:00+00:00
head: d1c1ffb2edf5a0948961c0d2738500b98b02f463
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
| R-22 | verify | should-fix | in-change | covered row 'The commands on TinyMUX' has no verification run | review > not-run — "The commands on TinyMUX" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-23 | verify | should-fix | in-change | covered row 'The commands on AresMUSH' has no verification run | review > not-run — "The commands on AresMUSH" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-24 | verify | should-fix | in-change | covered row 'The commands on Evennia' has no verification run | review > not-run — "The commands on Evennia" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | covered row 'A refused page on Evennia reaches no game' has no verification run | review > not-run — "A refused page on Evennia reaches no game" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | accepted | Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  |
| R-3 | blocker | accepted | Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0bbdbbcc66f4eb85851ed7b742aa5fc012beb38a | e3a1c85adb35b8743af99f2ca86f7533fcf6d2ae66e63d114ce4eaca815a1d50 | b3de878efb86 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | 7d1c1f285da260b01af0687757e89f44c7ee5ec7 | 919d205629d71e765b38fa0514fc801a85228f9bbe27f048ad2864bb59fbed19 | 4c79951d4ab2 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 621d538c6636284d58499c7c79441fd1386812c6 | 6a21d6a1339d7ac641880bc7de78d33b70c85c82dbe8a2be3f19bfd5e58b93aa | a60fb97631e1 | changes-requested | 7 | 0 | 0 | 12 |  |
| 4 | implementation | pass | d1c1ffb2edf5a0948961c0d2738500b98b02f463 | 6c24c12c025f499a7d75bea907e1db9e8965d9f320311e078ccbeddeb22e7454 | 199e302f0bcf | approve-with-notes | 4 | 0 | 0 | 7 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The commands in their TinyMUX form work on each live game | MET | crates/mu-server/tests/live_games.rs:255 — "let (host, notes) = LuaHost::load(&world);"; crates/mu-server/tests/live_games.rs:256 — "assert_eq!(notes, [], "{}: the scripts load", game.family);"; crates/mu-server/tests/live_games.rs:259 — ".with_hook(Arc::new(host))"; crates/mu-server/tests/live_games.rs:335 — "event.kind == EventKind::Line && text.contains(shows) && !text.contains(line)"; crates/mu-server/tests/live_games.rs:159 — "shows: "You can't PM just yourself.","; crates/mu-server/tests/live_games.rs:193 — "shows: "admin's mux-pose-3","; crates/mu-server/tests/live_games.rs:197 — "shows: "admin mux-page-4","; crates/mu-server/tests/live_games.rs:353 — "assert_eq!(echoes, 1, "{}: one refusal\\n{}", game.family, watch.tail());"; crates/mu-server/tests/live_games.rs:357 — ".any(\|event\| visible(&event.text).contains(refused.mark)),"; crates/mu-core/src/world/types/evennia/mux-page.lua:11 — "return mu.refuse("Evennia has no pose with no space in a page.")"; crates/mu-core/src/world/types/evennia/mux-page.lua:13 — "return "page " .. mux.join(page.names, ",", false) .. " = " .. (page.mark or "") .. page.text"; crates/mu-core/src/world/types/aresmush/mux-page.lua:13 — "return page.command .. " " .. mux.join(page.names, " ", false) .. "=" .. (page.mark or "") .. page.text" |  | 4 |
| A script gets only the safe libraries | MET | crates/mu-core/src/lua.rs:651 — "environment.set("require", require_function(lua, base, modules)?)?;"; crates/mu-core/src/lua.rs:448 — "let libraries = StdLib::STRING \| StdLib::TABLE \| StdLib::MATH \| StdLib::UTF8;"; crates/mu-cli/tests/world_input.rs:261 — ""require=function".to_owned()," |  | 4 |
| A script loads a built-in module with require | MET | crates/mu-core/src/lua.rs:74 — "pub const BUILT_IN_MODULES: &[Module] = &[("@mu/mux", include_str!("lua/mux.lua"))];"; crates/mu-core/src/lua.rs:615 — "let Some((_, text)) = modules.iter().find(\|(known, _)\| *known == name) else {"; crates/mu-core/src/lua.rs:608 — "let text = format!("require takes the name of a built-in module, but it got {kind}");"; crates/mu-cli/tests/world_input.rs:467 — "each_holds(&errors, 1, &["scripts/global/a.lua", "./lib"]);"; crates/mu-cli/tests/world_input.rs:483 — "assert!(errors[0].contains("number"), "{}", errors[0]);" |  | 4 |
| Each script gets its own copy of a module | MET | crates/mu-core/src/lua.rs:604 — "let (base, cache) = (base.clone(), lua.create_table()?);"; crates/mu-core/src/lua.rs:612 — "if let Some(kept) = cache.raw_get::<Option<Table>>(name.as_str())? {"; crates/mu-cli/tests/world_input.rs:490 — "assert_eq!(clean(&input(&config, &["x"])), "true\\n");"; crates/mu-cli/tests/world_input.rs:504 — "assert_eq!(clean(&input(&config, &["x"])), "nil\\n");" |  | 4 |
| A module has the names of a script but mu and require | MET | crates/mu-core/src/lua.rs:625 — ".set_environment(environment(lua, &base)?)"; crates/mu-core/src/lua.rs:1611 — ""leaked = 1 return type(mu) .. ' ' .. type(require)","; crates/mu-core/src/lua.rs:1645 — "assert_eq!(send(&host, "x"), (change("nil nil nil"), vec![]));" |  | 4 |
| A module runs under the limits of its script | MET | crates/mu-core/src/lua.rs:626 — ".eval()?;"; crates/mu-core/src/lua.rs:627 — "cache.raw_set(name.as_str(), lua.create_sequence_from([&value])?)?;"; crates/mu-core/src/lua.rs:1654 — "assert!(text.contains("the step limit"), "{text}");"; crates/mu-core/src/lua.rs:1680 — "for line in ["x", "y"] {"; crates/mu-core/src/lua.rs:1737 — "let host = counted!(600_000);"; crates/mu-core/src/lua.rs:1750 — "assert_eq!(send(&host, "x"), (change("x!"), vec![]));" |  | 4 |
| The module mux reads a page | MET | crates/mu-core/src/lua/mux.lua:41 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-core/src/lua/mux.lua:54 — "local mark = string.match(text, "^[:;]")"; crates/mu-cli/tests/world_input.rs:541 — "lines_of(&fields_of("page"), &["p Bob = ;'s hat"]),"; crates/mu-cli/tests/world_input.rs:558 — "assert_eq!(lines_of(&config, &lines), ["nil"; 5]);" |  | 4 |
| The module mux splits a list of names | MET | crates/mu-core/src/lua/mux.lua:28 — "local pattern = if string.find(list, ",", 1, true) then "[^,]+" else "%S+""; crates/mu-core/src/lua/mux.lua:19 — "while is_space(string.byte(text, last)) do"; crates/mu-cli/tests/world_input.rs:565 — "assert_eq!(lines_of(&config, &lines), ["Bob\|Ann", "Jo Ann\|Bob", "Bob"]);"; crates/mu-cli/tests/world_input.rs:573 — "assert_eq!(lines_of(&config, &[&line]), [format!("a{spaces}b\|c")]);"; crates/mu-cli/tests/world_input.rs:579 — "assert_eq!(lines_of(&config, &["p , ,=hi"]), ["nil"]);" |  | 4 |
| The module mux joins a list of names | MET | crates/mu-core/src/lua/mux.lua:97 — "if quote and string.find(name, " ", 1, true) then"; crates/mu-cli/tests/world_input.rs:585 — "assert_eq!(lines_of(&config, &["x"]), [r#""Jo Ann" Bob"#]);"; crates/mu-cli/tests/world_input.rs:591 — "assert_eq!(lines_of(&config, &["x"]), ["Jo Ann,Bob"]);" |  | 4 |
| The module mux reads a whisper | MET | crates/mu-core/src/lua/mux.lua:66 — "return directed(line, { w = true, whisper = true })"; crates/mu-cli/tests/world_input.rs:598 — "["whisper/Bob\|Ann/;/'s here"]"; crates/mu-cli/tests/world_input.rs:605 — "assert_eq!(lines_of(&config, &["w", "w hi"]), ["nil"; 2]);" |  | 4 |
| The module mux reads a pose | MET | crates/mu-core/src/lua/mux.lua:70 — "local mark, text = string.match(line, "^([:;])(.*)$")"; crates/mu-cli/tests/world_input.rs:611 — "assert_eq!(lines_of(&config, &[";'s here"]), [";/'s here"]);" |  | 4 |
| The module mux reads an emit | MET | crates/mu-core/src/lua/mux.lua:78 — "local after = string.match(line, "^\\\\\\\\?(.*)$")"; crates/mu-core/src/lua/mux.lua:87 — "if word ~= "emit" and word ~= "@emit" then"; crates/mu-cli/tests/world_input.rs:623 — "assert_eq!(lines_of(&emit_fields(), &lines), [r"\\/hi"; 4]);"; crates/mu-cli/tests/world_input.rs:630 — "["emit/hi", "@emit/hi"]"; crates/mu-cli/tests/world_input.rs:638 — "assert_eq!(lines_of(&config, &lines), ["nil"; 3]);" |  | 4 |
| Each built-in type holds its command scripts | MET | crates/mu-core/src/world/builtin.rs:39 — "scripts: &[("mux-page", include_str!("types/pennmush/mux-page.lua"))],"; crates/mu-core/src/world/builtin.rs:45 — "("mux-emit", include_str!("types/rhostmush/mux-emit.lua")),"; crates/mu-cli/tests/world_config.rs:1290 — "assert_eq!(script_ids_of_type("pennmush"), ["mux-page", "mux-emit"]);"; crates/mu-cli/tests/world_config.rs:1295 — "assert_eq!(script_ids_of_type("rhostmush"), ["mux-page", "mux-emit"]);" |  | 4 |
| TinyMUX and its children turn emit into @emit | MET | crates/mu-core/src/world/types/tinymux/mux-emit.lua:6 — "if emit and emit.form == "emit" then"; crates/mu-core/src/world/types/rhostmush/mux-emit.lua:13 — "return "@emit " .. emit.text"; crates/mu-cli/tests/world_input.rs:656 — "["@emit hi", "@emit hi", r"\\hi"]"; crates/mu-cli/tests/world_input.rs:662 — "assert_eq!(lines_of(&of_type("pennmush"), &["Emit hi"]), ["@emit hi"]);" |  | 4 |
| PennMUSH pages a list with spaces | MET | crates/mu-core/src/world/types/pennmush/mux-page.lua:7 — "return page.command .. " " .. mux.join(page.names, " ", true) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:672 — "[r#"p "Jo Ann" Bob=:waves"#, "page Bob Ann=hi"]" |  | 4 |
| RhostMUSH doubles the backslash and pages a list with commas | MET | crates/mu-core/src/world/types/rhostmush/mux-emit.lua:10 — "return "\\\\\\\\" .. emit.text"; crates/mu-core/src/world/types/rhostmush/mux-page.lua:10 — "if comma and comma < string.find(line, "=", 1, true) then"; crates/mu-cli/tests/world_input.rs:680 — "[r"\\\\hi", r"\\\\hi", "@emit hi"]"; crates/mu-cli/tests/world_input.rs:688 — "["p Bob,Ann=hi", "p Bob Ann=hi"]" |  | 4 |
| AresMUSH pages a list with spaces | MET | crates/mu-core/src/world/types/aresmush/mux-page.lua:10 — "return mu.refuse("AresMUSH has no name with a space.")"; crates/mu-core/src/world/types/aresmush/mux-page.lua:13 — "return page.command .. " " .. mux.join(page.names, " ", false) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:706 — "["p Bob Ann=;'s here", "emit hi", "@emit hi", "w Bob=hi"]"; crates/mu-cli/tests/world_input.rs:697 — "each_holds(&errors, 1, &["AresMUSH has no name with a space."]);" |  | 4 |
| Evennia gets a pose with no space only where it has one | MET | crates/mu-core/src/world/types/evennia/mux-pose.lua:8 — "if pose and pose.mark == ";" and joined[string.sub(pose.text, 1, 1)] then"; crates/mu-cli/tests/world_input.rs:717 — "[":'s here", ":,", ";s here", ":waves"]" |  | 4 |
| Evennia gets the page command it reads | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:11 — "return mu.refuse("Evennia has no pose with no space in a page.")"; crates/mu-core/src/world/types/evennia/mux-page.lua:13 — "return "page " .. mux.join(page.names, ",", false) .. " = " .. (page.mark or "") .. page.text"; crates/mu-core/src/lua/mux.lua:53 — "local text = string.gsub(string.sub(rest, equals + 1), "^%s+", "")"; crates/mu-cli/tests/world_input.rs:726 — "["page Bob,Ann = hi", "page Bob = :waves", "p hi", "p"]"; crates/mu-cli/tests/world_input.rs:734 — "assert_eq!((status, text.as_str()), (Some(0), "look\\n"));"; crates/mu-cli/tests/world_input.rs:741 — "assert!(errors[1].contains(lines[1]), "{}", errors[1]);" |  | 4 |
| Evennia gets the whisper command it reads | MET | crates/mu-core/src/world/types/evennia/mux-whisper.lua:10 — "return mu.refuse("Evennia has no pose in a whisper.")"; crates/mu-core/src/world/types/evennia/mux-whisper.lua:12 — "return "whisper " .. mux.join(whisper.names, ",", false) .. " = " .. whisper.text"; crates/mu-cli/tests/world_input.rs:748 — "["whisper Bob,Ann = hi", "w", "whisper hi"]"; crates/mu-cli/tests/world_input.rs:757 — "each_holds(&errors, 3, &["Evennia has no pose in a whisper."]);" |  | 4 |
| Evennia leaves the emit forms as typed | MET | crates/mu-core/src/world/builtin.rs:30 — "scripts: &["; crates/mu-core/src/world/types/evennia.toml:1 — "line_break = "\|/""; crates/mu-cli/tests/world_input.rs:764 — "[r"\\hi", "emit hi", "@emit hi"]" |  | 4 |
| A line that is not a clear form passes each type | MET | crates/mu-core/src/lua/mux.lua:41 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-core/src/lua/mux.lua:50 — "if #names == 0 then"; crates/mu-core/src/lua/mux.lua:87 — "if word ~= "emit" and word ~= "@emit" then"; crates/mu-cli/tests/world_input.rs:785 — "assert_eq!(lines_of(&of_type(name), &lines), lines, "{name}");"; crates/mu-cli/tests/world_input.rs:53 — "assert_eq!((status, errors), (Some(0), Vec::new()));"; crates/mu-cli/tests/world_input.rs:800 — "assert_eq!(&lines[1], expected, "{name}");" |  | 4 |
| A layer turns a command script off or replaces it | MET | crates/mu-core/src/world/resolve.rs:353 — "for id in &layer.fields.disable {"; crates/mu-core/src/world/resolve.rs:361 — "items.remove(position);"; crates/mu-core/src/world/types/pennmush.toml:1 — "extends = "tinymux""; crates/mu-cli/tests/world_input.rs:812 — "["p Bob=hi", "whisper Bob = hi"]"; crates/mu-cli/tests/world_input.rs:832 — "[r"\\\\ hi", r"\\\\ hi", "emit hi"]"; crates/mu-cli/tests/world_input.rs:842 — "assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);" |  | 4 |
| A script is a file in the directory of its layer | MET | crates/mu-core/src/world/snapshot.rs:24 — "!name.starts_with('.') && name.to_ascii_lowercase().ends_with(".lua")"; crates/mu-core/src/world/builtin.rs:52 — "scripts: &[("mux-emit", include_str!("types/tinymux/mux-emit.lua"))],"; crates/mu-cli/tests/world_config.rs:1188 — "assert_eq!(scripts, ["c", "g", "mux-emit", "o", "t"]);"; crates/mu-cli/tests/world_input.rs:446 — "assert_eq!(clean(&input(&config, &["hi"])), "hi!\\n");"; crates/mu-cli/tests/world_config.rs:1211 — "[("mux-emit".to_owned(), "built-in tinymux".to_owned())]"; crates/mu-cli/tests/world_config.rs:1217 — "for id in ["10-a_b".to_owned(), "a".repeat(64)] {" |  | 4 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/builtin.rs:89 — "layer.fields.scripts = built_in"; crates/mu-core/src/world/layer.rs:55 — "Self::BuiltIn(name) => write!(f, "built-in {name}"),"; crates/mu-cli/src/world.rs:464 — "Ok(format!("\\n# {}\\n{body}", entry.origin))"; crates/mu-core/src/world/resolve.rs:749 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:761 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1304 — "assert!(!config.path().join("scripts").exists());"; crates/mu-cli/tests/world_config.rs:1309 — "("mux-page".to_owned(), source.clone())," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commands on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux (TINYMUX.commands via commands()) | covered | not-run | 4 |
| The commands on AresMUSH | crates/mu-server/tests/live_games.rs: aresmush (ARESMUSH.commands via commands()) | covered | not-run | 4 |
| The commands on Evennia | crates/mu-server/tests/live_games.rs: evennia (EVENNIA.commands via commands()) | covered | not-run | 4 |
| A refused page on Evennia reaches no game | crates/mu-server/tests/live_games.rs: evennia (EVENNIA.refused via commands() and send_refused()) | covered | not-run | 4 |
| The names that a script has | crates/mu-cli/tests/world_input.rs: the_names_that_a_script_has | covered | pass | 4 |
| A script requires the module mux | crates/mu-cli/tests/world_input.rs: a_script_requires_the_module_mux | covered | pass | 4 |
| An unknown module at the load | crates/mu-cli/tests/world_input.rs: an_unknown_module_at_the_load | covered | pass | 4 |
| A path of the configuration directory | crates/mu-cli/tests/world_input.rs: a_path_of_the_configuration_directory | covered | pass | 4 |
| An unknown module in a call | crates/mu-cli/tests/world_input.rs: an_unknown_module_in_a_call | covered | pass | 4 |
| A name that is not a string | crates/mu-cli/tests/world_input.rs: a_name_that_is_not_a_string | covered | pass | 4 |
| Two calls in one script | crates/mu-cli/tests/world_input.rs: two_calls_in_one_script | covered | pass | 4 |
| A value set in the copy of another script | crates/mu-cli/tests/world_input.rs: a_value_set_in_the_copy_of_another_script | covered | pass | 4 |
| The names of a module | crates/mu-core/src/lua.rs: the_names_of_a_module | covered | pass | 4 |
| The steps of a module count against the load | crates/mu-core/src/lua.rs: the_steps_of_a_module_count_against_the_load | covered | pass | 4 |
| The steps of a module count against a call | crates/mu-core/src/lua.rs: the_steps_of_a_module_count_against_a_call | covered | pass | 4 |
| An error in a module | crates/mu-core/src/lua.rs: an_error_in_a_module | covered | pass | 4 |
| The steps of a module and of its call add up | crates/mu-core/src/lua.rs: the_steps_of_a_module_and_of_its_call_add_up | covered | pass | 4 |
| The steps of a module and of its call under the limit | crates/mu-core/src/lua.rs: the_steps_of_a_module_and_of_its_call_under_the_limit | covered | pass | 4 |
| A page with a pose | crates/mu-cli/tests/world_input.rs: a_page_with_a_pose | covered | pass | 4 |
| A mark after spaces | crates/mu-cli/tests/world_input.rs: a_mark_after_spaces | covered | pass | 4 |
| A text with a second equals sign | crates/mu-cli/tests/world_input.rs: a_text_with_a_second_equals_sign | covered | pass | 4 |
| Lines that are not a page | crates/mu-cli/tests/world_input.rs: lines_that_are_not_a_page | covered | pass | 4 |
| Names with spaces | crates/mu-cli/tests/world_input.rs: names_with_spaces | covered | pass | 4 |
| A name with a long run of spaces | crates/mu-cli/tests/world_input.rs: a_name_with_a_long_run_of_spaces | covered | pass | 4 |
| A list of commas | crates/mu-cli/tests/world_input.rs: a_list_of_commas | covered | pass | 4 |
| Names joined for PennMUSH | crates/mu-cli/tests/world_input.rs: names_joined_for_pennmush | covered | pass | 4 |
| Names joined with commas | crates/mu-cli/tests/world_input.rs: names_joined_with_commas | covered | pass | 4 |
| A whisper with a pose | crates/mu-cli/tests/world_input.rs: a_whisper_with_a_pose | covered | pass | 4 |
| A bare w | crates/mu-cli/tests/world_input.rs: a_bare_w | covered | pass | 4 |
| A pose with no space | crates/mu-cli/tests/world_input.rs: a_pose_with_no_space | covered | pass | 4 |
| The backslash forms | crates/mu-cli/tests/world_input.rs: the_backslash_forms | covered | pass | 4 |
| The word forms | crates/mu-cli/tests/world_input.rs: the_word_forms | covered | pass | 4 |
| Lines that are not an emit | crates/mu-cli/tests/world_input.rs: lines_that_are_not_an_emit | covered | pass | 4 |
| The scripts of a PennMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_pennmush_world | covered | pass | 4 |
| The scripts of a RhostMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_rhostmush_world | covered | pass | 4 |
| Emit on TinyMUX | crates/mu-cli/tests/world_input.rs: emit_on_tinymux | covered | pass | 4 |
| Emit on PennMUSH | crates/mu-cli/tests/world_input.rs: emit_on_pennmush | covered | pass | 4 |
| A list with commas on PennMUSH | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_pennmush | covered | pass | 4 |
| Emit on RhostMUSH | crates/mu-cli/tests/world_input.rs: emit_on_rhostmush | covered | pass | 4 |
| A page on RhostMUSH | crates/mu-cli/tests/world_input.rs: a_page_on_rhostmush | covered | pass | 4 |
| A list with commas on AresMUSH | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_aresmush | covered | pass | 4 |
| A name with a space on AresMUSH | crates/mu-cli/tests/world_input.rs: a_name_with_a_space_on_aresmush | covered | pass | 4 |
| Poses on Evennia | crates/mu-cli/tests/world_input.rs: poses_on_evennia | covered | pass | 4 |
| Pages on Evennia | crates/mu-cli/tests/world_input.rs: pages_on_evennia | covered | pass | 4 |
| A pose with no space in a page on Evennia | crates/mu-cli/tests/world_input.rs: a_pose_with_no_space_in_a_page_on_evennia | covered | pass | 4 |
| Whispers on Evennia | crates/mu-cli/tests/world_input.rs: whispers_on_evennia | covered | pass | 4 |
| A pose in a whisper on Evennia | crates/mu-cli/tests/world_input.rs: a_pose_in_a_whisper_on_evennia | covered | pass | 4 |
| Emits on Evennia | crates/mu-cli/tests/world_input.rs: emits_on_evennia | covered | pass | 4 |
| Other lines on each type | crates/mu-cli/tests/world_input.rs: other_lines_on_each_type | covered | pass | 4 |
| A long line on each type | crates/mu-cli/tests/world_input.rs: a_long_line_on_each_type | covered | pass | 4 |
| A game turns the page script off | crates/mu-cli/tests/world_input.rs: a_game_turns_the_page_script_off | covered | pass | 4 |
| A game replaces the emit script | crates/mu-cli/tests/world_input.rs: a_game_replaces_the_emit_script | covered | pass | 4 |
| A PennMUSH game replaces the emit script of TinyMUX | crates/mu-cli/tests/world_input.rs: a_pennmush_game_replaces_the_emit_script_of_tinymux | covered | pass | 4 |
| A script of each layer | crates/mu-cli/tests/world_config.rs: a_script_of_each_layer | covered | pass | 4 |
| A global script with no global file | crates/mu-cli/tests/world_input.rs: a_global_script_with_no_global_file | covered | pass | 4 |
| Files that are not Lua files | crates/mu-cli/tests/world_config.rs: files_that_are_not_lua_files | covered | pass | 4 |
| The edges of an id | crates/mu-cli/tests/world_config.rs: the_edges_of_an_id | covered | pass | 4 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: tests::a_script_of_a_built_in_type | covered | pass | 4 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: tests::a_character_disables_the_script_of_a_built_in_type | covered | pass | 4 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 4 |

### Not run

- The commands on TinyMUX: no verification run names this row
- The commands on AresMUSH: no verification run names this row
- The commands on Evennia: no verification run names this row
- A refused page on Evennia reaches no game: no verification run names this row

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/turns_the_page|replaces_the_emit/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/lua::/)'`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type|scripts_of_a|not_lua_files|script_of_each_layer|run_order_and_the_sources|edges_of_an_id/) | binary(world_input)'`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `mise run test:games`
- exit 0: `openspec validate mux-commands --strict`
- exit 0: `rg -n '^verdict:' openspec/changes/mux-commands/review.md`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_names_that_a_script_has)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_requires_the_module_mux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_module_at_the_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_path_of_the_configuration_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_module_in_a_call)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_that_is_not_a_string)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=two_calls_in_one_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_value_set_in_the_copy_of_another_script)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_names_of_a_module)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_count_against_the_load)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_count_against_a_call)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::an_error_in_a_module)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_and_of_its_call_add_up)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_and_of_its_call_under_the_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_page_with_a_pose)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_mark_after_spaces)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_text_with_a_second_equals_sign)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=lines_that_are_not_a_page)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_with_spaces)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_of_commas)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_joined_for_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_joined_with_commas)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_whisper_with_a_pose)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_bare_w)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_with_no_space)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_backslash_forms)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_word_forms)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=lines_that_are_not_an_emit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_pennmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_rhostmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_page_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=poses_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=pages_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_with_no_space_in_a_page_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=whispers_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_in_a_whisper_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emits_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=other_lines_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_long_line_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_turns_the_page_script_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_replaces_the_emit_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pennmush_game_replaces_the_emit_script_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_script_of_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_global_script_with_no_global_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=files_that_are_not_lua_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_id)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_character_disables_the_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_shipped_scripts_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_with_a_long_run_of_spaces)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_with_a_space_on_aresmush)'`

## Dropped

None.

## Lens notes

- verify: Task 5.1 is open in apply.json, but its only step is this review, so it gets no open-task finding.
- verify: Prior rows R-19 and R-20 are gone at head: the answers closure of commands() now rejects a game line that holds the line as sent, and the Evennia shows are 'admin's mux-pose-3' and 'admin mux-page-4', so Evennia's unknown-command reply cannot pass the check.
- verify: Prior rows R-15, R-16 and R-18 are gone at head: tasks 5.2 and 5.3 are done in apply.json, and verification-runs.txt records mise run check with exit 0.
- verify: Prior row R-17 (trim in mux.lua) belongs to a mux-module requirement of another batch, so this batch did not grade it.
- verify: Task 5.1 is open in apply.json, but its only step is this review, so it is no open-task finding.
- verify: Invariants I1, I2, I5 and I6 are enforced in crates/mu-core/src/lua.rs (require_function), and each named test exists and discriminates: a state-wide cache, a file read, a cached failed load or a counter reset each makes its test fail.
- verify: The unit test module list of lua.rs names a test module @mu/none, the same name the CLI tests use for an unknown module. The two test sets use different module tables, so no result changes.
- verify: Prior row R-17 (quadratic trim in mux.lua) is gone at head: trim now finds the end with a loop from the last byte, and a_name_with_a_long_run_of_spaces sends 5,000 spaces and asserts empty stderr. No finding raised.
- verify: Task 5.1 is the only open task, and its only step is this review, so it gets no open-task finding.
- verify: a_name_with_a_long_run_of_spaces and a_name_with_a_space_on_aresmush have no one-test run, but run 1 (the whole world_input binary) exited 0.
- verify: unlisted-edge: the line `emit ` (the word and a space with no text) is an emit by the spec, so the TinyMUX family sends `@emit ` with an empty text; no scenario covers it and Not covered does not list it. No requirement gives a wrong result on it.
- verify: Task 5.1 is open, and its only step is this review, so it is no open-task finding.
- verify: The evennia type has no extends and no mux-emit, so no emit script runs on it; emits_on_evennia asserts all three forms pass as typed.
- verify: unlisted-edge: a line `emit ` with a trailing space and no text matches mux.emit (word and a space, text empty), so tinymux, pennmush and rhostmush send `@emit `. The proposal says an emit with text is a clear form; the mux-commands spec defines an emit as the word and a space, so no stated scenario gives a wrong result. Not covered of design.md does not list it.
- verify: R-21 (fixed) is closed: verification runs now pass a_script_of_each_layer (run 60) and the_edges_of_an_id (run 63), and the code and assertions of the requirement hold at head.
- verify: a_script_of_each_layer asserts the ids c, g, mux-emit, o and t but not the source of mux-emit; the source built-in tinymux is asserted by files_that_are_not_lua_files on the same base type, so no finding.
- verify: D3 holds for the order of ids: each list in BUILT_IN_TYPES names its scripts in byte order (evennia: mux-page, mux-pose, mux-whisper; rhostmush: mux-emit, mux-page).
- verify: Task 5.1 is open, but its only step is this review, so it is no open-task finding.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/live-games/spec.md","Requirement: The commands in their TinyMUX form work on each live game"],"Each line SHALL go through the scripts of the built-in type."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The live test builds its world with WorldRecipe::setup, which attaches no hook, so the lines never go through the type scripts; D7 and task 4.1 add no step that loads the Lua host into the live world. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guide shows the commands of each built-in type, `require`, and an example script for one game that rewrites `\\\\text` to `\\\\\\\\ text`."] | accepted | ticket: none; reason: Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  | operator override | severity? should-fix 0.62 | The What Changes item on the guide maps to no requirement. Only D8 and tasks 2.3 and 3.4 produce it, and the project's config says review alone covers documentation prose. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page on Lua scripting allows built-in modules."] | accepted | ticket: none; reason: Documentation prose is covered by review alone under openspec/config.yaml; D8 and tasks 2.3 and 3.4 produce it. |  | operator override |  | The What Changes item on the decision page maps to no requirement. Only D8 and task 2.3 produce it, and the change is a documentation page that review alone covers. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Remove the test `no_built_in_type_ships_a_script` of `crates/mu-cli/tests/world_config.rs`."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.68 | Task 3.2 deletes the test of the world-config scenario 'No built-in type ships a script', and no delta spec modifies that requirement, so the archived spec keeps a scenario the change makes false. |
| R-5 | 1 | 3 | blocker | in-change | unmet-requirement | ["path","openspec/specs/world-config/spec.md",6] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.71 | The world-config scenario 'Files that are not Lua files' runs on the base world, which extends tinymux, and says stdout lists no script; after the change that world lists mux-emit, and task 3.2 only corrects the test, not the scenario. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Verify with `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/page\|whisper\|pose\|emit\|names\|commas/)'`"] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The Verify filter of task 3.1 matches no test named after the scenarios 'A text with a second equals sign', 'A bare w', 'The backslash forms' and 'The word forms', so the task passes with those THEN steps unproven. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The module `@mu/mux` and the scripts of the types"],"Verify with `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type\|world_input\|scripts_of_a/)'`"] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | The nextest filter test() of task 3.2 matches test names, not the binary, so 'world_input' matches none of the type-scenario tests or other_lines_pass_each_type; the Verify step runs only the load test and the world show tests. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D1: `require` is a function of each environment, with a fixed table of modules"],"The load runs inside the call or the load of the script, and the interrupt counts its steps. The counter is not reset."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | D1 says the step counter is not reset by a module load, but both step scenarios use an endless loop, which hits the limit even if require calls Shared::start and resets the count. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D1: `require` is a function of each environment, with a fixed table of modules"],"If the value is not a string, the error holds its type."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | D1 says a name that is not a string gives an error with its type, but the scenario only asks that stderr names a; a require built on text_of coerces 7 to the text 7 and still passes. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: A module runs under the limits of its script"],"IF the text of a module ends with a Lua error, THEN `require` SHALL end with that error."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? blocker 0.73 | The scenario of a module error sends one line, so a cache that keeps an entry for a failed load (a placeholder set before the text runs) passes the test and lets a later require return that placeholder. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"a test in `crates/mu-cli/tests/world_input.rs` that sends a fixed list of other lines to a world of each built-in type."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | I4's test sends 'a fixed list of other lines' that no artifact names, so the boundary lines of a clear form may be missing from it. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/lua.rs",18] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  |  | Each type script runs Luau patterns on every line, and each pattern try is a step; a long line can reach the step limit, which holds the line and turns the type script off, and no task sends a long line. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The scripts of each type"],"Names joined by spaces"] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? suggestion 0.89 | The page scripts of pennmush, aresmush, rhostmush and evennia (and evennia's whisper) each rebuild a line from the parsed names. Only the joiner and quoting differ, so the plan has 5 near copies of one block. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/mux-commands/spec.md","Requirement: The module mux reads a page"],"IF the text starts with `:` or `;`, THEN `mark` SHALL be that character and `text` the rest."] | resolved | resolved in round 3 from fixed 9ff9d1e06958251744876e45caa82753812a5218 | 1 |  | severity? should-fix 0.81 | A mark after a space, such as `p Bob= ;'s hat` or `w Bob = :waves`, gives mark nil, so on Evennia the refusal is skipped and the game gets the text as typed; Not covered does not list it. |
| R-15 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  |  | ver-1.2: Task 5.2 is not done.; ver-3.2: Task 5.2 is not done in apply.json, and its only step is not this review or the archive. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes."] | resolved | resolved in round 4 from fixed 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  |  | Task 5.3 is not done. |
| R-17 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/lua/mux.lua",8] | resolved | resolved in round 4 from fixed 8ba4174475ba70b67fb0de17dbc69a69b4402d4d | 3 |  | severity? should-fix 0.63 | trim strips trailing spaces with gsub '%s+$', which backtracks through each run of spaces at each start position: a name with an inner run of N spaces costs about N*N/2 pattern tries, and Luau counts each try as a step. So a page or whisper with a comma list and a name like 'a' + ~1,415 spaces + 'b' (e.g. 'p a<spaces>b,c=hi') passes 1,000,000 steps on pennmush, rhostmush, aresmush and evennia. The host gags the line and turns the page script off until reconnect, where the requirement asks for trimmed names. Neither the specs nor Not covered list this input, and a_long_line_on_each_type sends no run of spaces. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  | severity? should-fix 0.71 | Task 5.3 is not done in apply.json, and verification-runs.txt holds no run of mise run check. |
| R-19 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/tests/live_games.rs",189] | resolved | resolved in round 4 from fixed 2da435f1daad866f2d70f75536c907ae48f0a49f | 3 |  |  | The Evennia checks of the pose and the page wait only for a game line that holds the mark. Evennia has no command `p` or `;`, and its reply to an unknown command quotes the raw line (Command '<line>' is not available.), so that reply holds mux-pose-3 and mux-page-4 too. The live test passes with the Evennia mux-pose and mux-page rewrites broken. Only the refusal check shows that the scripts run on Evennia. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The commands in their TinyMUX form work on each live game"] | resolved | resolved in round 4 from fixed 2da435f1daad866f2d70f75536c907ae48f0a49f | 3 |  |  | the requirement 'The commands in their TinyMUX form work on each live game' is PARTIAL: The live test now loads the type scripts with LuaHost::load and attaches the hook. The TinyMUX, AresMUSH and refusal scenarios are checked in a way that fails if the rewrite breaks, and `mise run test:games` passed. The Evennia scenario is not: its pose and page checks wait for any game line with the mark, and Evennia's unknown-command reply quotes the line, so they pass without the mux-pose and mux-page rewrites (ver-1). |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A script is a file in the directory of its layer"] | resolved | resolved in round 4 from fixed b3600a745e9a03f1b5445ee0c4dcdf1b12cd9993 | 3 |  |  | the requirement 'A script is a file in the directory of its layer' is PARTIAL: By reading, the code produces all four THEN steps and each test asserts its THEN step. But no verification run passed the tests of 'A script of each layer' (a_script_of_each_layer, which the change edited) and 'The edges of an id' (the_edges_of_an_id). Run 5's filter test(/built_in_type\|scripts_of_a\|not_lua_files/) matches neither name, and no run covers the mu-cli world_config binary. Fix: record a run of cargo nextest run -p mu-cli --test world_config --locked, or of mise run check (task 5.3). |
| R-22 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on TinyMUX"] | refuted | Each live test ran alone at d1c1ffb2 with exit 0: test(=tinymux), test(=aresmush) and test(=evennia) are lines 10 to 12 of verification-runs.txt. The merge cannot strip a covered_by note with nested brackets, so it found no run for these rows. |  |  |  | covered row 'The commands on TinyMUX' has no verification run |
| R-23 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on AresMUSH"] | refuted | Each live test ran alone at d1c1ffb2 with exit 0: test(=tinymux), test(=aresmush) and test(=evennia) are lines 10 to 12 of verification-runs.txt. The merge cannot strip a covered_by note with nested brackets, so it found no run for these rows. |  |  |  | covered row 'The commands on AresMUSH' has no verification run |
| R-24 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The commands on Evennia"] | refuted | Each live test ran alone at d1c1ffb2 with exit 0: test(=tinymux), test(=aresmush) and test(=evennia) are lines 10 to 12 of verification-runs.txt. The merge cannot strip a covered_by note with nested brackets, so it found no run for these rows. |  |  |  | covered row 'The commands on Evennia' has no verification run |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A refused page on Evennia reaches no game"] | refuted | Each live test ran alone at d1c1ffb2 with exit 0: test(=tinymux), test(=aresmush) and test(=evennia) are lines 10 to 12 of verification-runs.txt. The merge cannot strip a covered_by note with nested brackets, so it found no run for these rows. |  |  |  | covered row 'A refused page on Evennia reaches no game' has no verification run |

## Reviewed files

| path | content |
|---|---|
| .github/workflows/games.yml | 4f1a77f27a2fed8dfe55803d075f1f92d2bd65c5 |
| crates/mu-cli/tests/world_config.rs | 61a6d3eb3714e50897b92310997c5f7de4d6b1c2 |
| crates/mu-cli/tests/world_input.rs | cc18faa362754e6e7d4c621946a8402282d3f12b |
| crates/mu-core/src/lua.rs | 5e439ee98e24ad584243ed6884ea7dee3b41a31f |
| crates/mu-core/src/lua/mux.lua | 776a4d80df080f089cf2c9ec3d282cde1e41f6e6 |
| crates/mu-core/src/world/builtin.rs | c0f9e984aed90835de832ce5792615d207afcc68 |
| crates/mu-core/src/world/types/aresmush/mux-page.lua | 71e9deeb85ff5be00c10b56b5989174daa6e56b6 |
| crates/mu-core/src/world/types/evennia/mux-page.lua | f7bafe06a65068da38943eaa3f603a915ac688dc |
| crates/mu-core/src/world/types/evennia/mux-pose.lua | 0463d981973436bed9498c0b2516d1e46e5311bd |
| crates/mu-core/src/world/types/evennia/mux-whisper.lua | 2e2089db51da4541c4f294ed90412bc3bf661b3c |
| crates/mu-core/src/world/types/pennmush/mux-page.lua | 14e8c63c24989fc9c216a223efcb2bbd15532b72 |
| crates/mu-core/src/world/types/rhostmush/mux-emit.lua | ad6e1738afe2ff76484ee05049430f7644a07baf |
| crates/mu-core/src/world/types/rhostmush/mux-page.lua | 8b292a753a69c68f53060955ab92193d65af8414 |
| crates/mu-core/src/world/types/tinymux/mux-emit.lua | afb41b5cbc407a9cebd88a696bd1322a8c152b41 |
| crates/mu-core/tests/world_config.rs | f32e76589112e1e5dd9a294339f48d41535bf92b |
| crates/mu-server/tests/live_games.rs | eeb6734d101f274a44669627016d8a96eabf41ff |
| docs/src/content/docs/contributing/build.md | af90a711cf5558dbf8f43415cfc9d71071dc2691 |
| docs/src/content/docs/decisions/lua-scripting.md | 8b5bfe289154135ee8c8ecfae7afa87b076af618 |
| docs/src/content/docs/guides/configuration.md | 1a097496816dd19041258b3989f6228f142b0878 |
| openspec/changes/mux-commands/.openspec.yaml | 559c8341094b76b61cc65cec311ca35164e95a79 |
| openspec/changes/mux-commands/clarify.md | 4978f208fa968e0f1b3189ef14bd65cd7068347b |
| openspec/changes/mux-commands/design.md | 28d5f2f31713075335320c40e8b697d4737d5d79 |
| openspec/changes/mux-commands/proposal.md | bc7c089066cf1bb359fcfb04a10fc25e8861d743 |
| openspec/changes/mux-commands/specs/live-games/spec.md | a5198b2d8b87a22e19111f5c57125e1ab767fb4d |
| openspec/changes/mux-commands/specs/lua-scripts/spec.md | 7a412b5467378a278f83091c40b5cc2f371f9ee6 |
| openspec/changes/mux-commands/specs/mux-commands/spec.md | c708d95e775e165ffcf60d93d4daf0844b992b1a |
| openspec/changes/mux-commands/specs/world-config/spec.md | f3fac31fbfd8e4e45102966813e28c05f1184b14 |
| openspec/changes/mux-commands/tasks.md | sha256:61dcea71d7a2d3687a691dcffc7610f5dd631de65f011249bf4341172577d6f6 |
| openspec/review.json | absent |

## Plan review (2026-12-10)

Verdict approve at head 7d1c1f285da260b01af0687757e89f44c7ee5ec7.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
