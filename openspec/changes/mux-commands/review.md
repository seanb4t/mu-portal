---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-10T01:25:21+00:00
head: 621d538c6636284d58499c7c79441fd1386812c6
round: 3
next_id: 22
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
| R-15 | verify | blocker | in-change | ver-1.2: Task 5.2 is not done.; ver-3.2: Task 5.2 is not done in apply.json, and its only step is not this review or the archive. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.2: Run the suite review on the branch, fix or triage each blocker and major finding, and tick 5.2 once `mise run check` exits 0.; ver-3.2: Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run mise run check, and tick 5.2. |  |  | unmet-requirement |
| R-16 | verify | blocker | in-change | Task 5.3 is not done. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes." | Run `mise run check` on the branch and tick 5.3 when it exits 0. |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | trim strips trailing spaces with gsub '%s+$', which backtracks through each run of spaces at each start position: a name with an inner run of N spaces costs about N*N/2 pattern tries, and Luau counts each try as a step. So a page or whisper with a comma list and a name like 'a' + ~1,415 spaces + 'b' (e.g. 'p a<spaces>b,c=hi') passes 1,000,000 steps on pennmush, rhostmush, aresmush and evennia. The host gags the line and turns the page script off until reconnect, where the requirement asks for trimmed names. Neither the specs nor Not covered list this input, and a_long_line_on_each_type sends no run of spaces. | crates/mu-core/src/lua/mux.lua:8 — "return (string.gsub(string.gsub(text, "^%s+", ""), "%s+$", ""))" | Trim in linear steps: find the first non-space with string.find(name, '%S') (skip the name if nil), and find the last one with a backward string.byte loop, then string.sub. Add a line to a_long_line_on_each_type with a comma list whose name holds a long inner run of spaces. |  | severity? should-fix 0.63 | wrong-behaviour |
| R-18 | verify | blocker | in-change | Task 5.3 is not done in apply.json, and verification-runs.txt holds no run of mise run check. | tasks.md > 5. Reviews and the whole check — "- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none" | Run mise run check on the branch, and tick 5.3 when it exits 0. |  | severity? should-fix 0.71 | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'The commands in their TinyMUX form work on each live game' is PARTIAL: The live test now loads the type scripts with LuaHost::load and attaches the hook. The TinyMUX, AresMUSH and refusal scenarios are checked in a way that fails if the rewrite breaks, and `mise run test:games` passed. The Evennia scenario is not: its pose and page checks wait for any game line with the mark, and Evennia's unknown-command reply quotes the line, so they pass without the mux-pose and mux-page rewrites (ver-1). | review > requirement — "The commands in their TinyMUX form work on each live game" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'A script is a file in the directory of its layer' is PARTIAL: By reading, the code produces all four THEN steps and each test asserts its THEN step. But no verification run passed the tests of 'A script of each layer' (a_script_of_each_layer, which the change edited) and 'The edges of an id' (the_edges_of_an_id). Run 5's filter test(/built_in_type\|scripts_of_a\|not_lua_files/) matches neither name, and no run covers the mu-cli world_config binary. Fix: record a run of cargo nextest run -p mu-cli --test world_config --locked, or of mise run check (task 5.3). | review > requirement — "A script is a file in the directory of its layer" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-19 | verify | should-fix | in-change | The Evennia checks of the pose and the page wait only for a game line that holds the mark. Evennia has no command `p` or `;`, and its reply to an unknown command quotes the raw line (Command '<line>' is not available.), so that reply holds mux-pose-3 and mux-page-4 too. The live test passes with the Evennia mux-pose and mux-page rewrites broken. Only the refusal check shows that the scripts run on Evennia. | crates/mu-server/tests/live_games.rs:189 — "line: ";'s mux-pose-3"," | For the Evennia pose and page, set `shows` to a part of the game's answer that the unknown-command reply cannot hold. For the pose, that is the name joined to the text (`admin's mux-pose-3`). For the page, it is the posed text after the name (`admin mux-page-4`). Do as D7 does for AresMUSH, and state the same in the THEN of the Evennia scenario. |  |  | false-test |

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

## Judge

judge: 10 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The commands in their TinyMUX form work on each live game | PARTIAL | crates/mu-server/tests/live_games.rs:252 — "let (host, notes) = LuaHost::load(&world);"; crates/mu-server/tests/live_games.rs:256 — ".with_hook(Arc::new(host))"; crates/mu-core/src/world/types/evennia/mux-page.lua:13 — "return "page " .. mux.join(page.names, ",", false) .. " = " .. (page.mark or "") .. page.text"; crates/mu-server/tests/live_games.rs:333 — "watch.wait(command.line, sent, shows(command.shows)).await;"; crates/mu-server/tests/live_games.rs:345 — "assert_eq!(echoes, 1, "{}: one refusal\\n{}", game.family, watch.tail());" | The live test now loads the type scripts with LuaHost::load and attaches the hook. The TinyMUX, AresMUSH and refusal scenarios are checked in a way that fails if the rewrite breaks, and `mise run test:games` passed. The Evennia scenario is not: its pose and page checks wait for any game line with the mark, and Evennia's unknown-command reply quotes the line, so they pass without the mux-pose and mux-page rewrites (ver-1). | 3 |
| A script gets only the safe libraries | MET | crates/mu-core/src/lua.rs:652 — "environment.set("require", require_function(lua, base, modules)?)?;"; crates/mu-core/src/lua.rs:588 — "for name in LIBRARIES {"; crates/mu-cli/tests/world_input.rs:261 — ""require=function".to_owned(),"; crates/mu-cli/tests/world_input.rs:258 — "let absent = absent.map(\|name\| format!("{name}=nil"));" |  | 3 |
| A script loads a built-in module with require | MET | crates/mu-core/src/lua.rs:74 — "pub const BUILT_IN_MODULES: &[Module] = &[("@mu/mux", include_str!("lua/mux.lua"))];"; crates/mu-core/src/lua.rs:616 — "let Some((_, text)) = modules.iter().find(\|(known, _)\| *known == name) else {"; crates/mu-core/src/lua.rs:608 — "let text = format!("require takes the name of a built-in module, but it got {kind}");"; crates/mu-cli/tests/world_input.rs:452 — "assert_eq!(clean(&input(&config, &["x"])), "table\\n");"; crates/mu-cli/tests/world_input.rs:467 — "each_holds(&errors, 1, &["scripts/global/a.lua", "./lib"]);"; crates/mu-cli/tests/world_input.rs:483 — "assert!(errors[0].contains("number"), "{}", errors[0]);" |  | 3 |
| Each script gets its own copy of a module | MET | crates/mu-core/src/lua.rs:604 — "let (base, cache) = (base.clone(), lua.create_table()?);"; crates/mu-core/src/lua.rs:628 — "cache.raw_set(name.as_str(), &value)?;"; crates/mu-cli/tests/world_input.rs:490 — "assert_eq!(clean(&input(&config, &["x"])), "true\\n");"; crates/mu-cli/tests/world_input.rs:504 — "assert_eq!(clean(&input(&config, &["x"])), "nil\\n");" |  | 3 |
| A module has the names of a script but mu and require | MET | crates/mu-core/src/lua.rs:626 — ".set_environment(environment(lua, &base)?)"; crates/mu-core/src/lua.rs:587 — "environment.set("_G", &environment)?;"; crates/mu-core/src/lua.rs:1645 — "assert_eq!(send(&host, "x"), (change("nil nil nil"), vec![]));" |  | 3 |
| A module runs under the limits of its script | MET | crates/mu-core/src/lua.rs:277 — "lua.set_interrupt(move \|_\| counter.step());"; crates/mu-core/src/lua.rs:622 — "let value: Value = lua"; crates/mu-core/src/lua.rs:1654 — "assert!(text.contains("the step limit"), "{text}");"; crates/mu-core/src/lua.rs:1674 — "assert_eq!(send(&host, "two"), (change("two!"), vec![]));"; crates/mu-core/src/lua.rs:1685 — "text.starts_with("script a:") && text.contains("broken"),"; crates/mu-core/src/lua.rs:1712 — "let host = counted!(600_000);"; crates/mu-core/src/lua.rs:1725 — "assert_eq!(send(&host, "x"), (change("x!"), vec![]));" |  | 3 |
| The module mux reads a page | MET | crates/mu-core/src/lua/mux.lua:27 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-core/src/lua/mux.lua:40 — "local mark = string.match(text, "^[:;]")"; crates/mu-cli/tests/world_input.rs:541 — "lines_of(&fields_of("page"), &["p Bob = ;'s hat"]),"; crates/mu-cli/tests/world_input.rs:558 — "assert_eq!(lines_of(&config, &lines), ["nil"; 5]);" |  | 3 |
| The module mux splits a list of names | MET | crates/mu-core/src/lua/mux.lua:14 — "local pattern = if string.find(list, ",", 1, true) then "[^,]+" else "%S+""; crates/mu-core/src/lua/mux.lua:36 — "if #names == 0 then"; crates/mu-cli/tests/world_input.rs:565 — "assert_eq!(lines_of(&config, &lines), ["Bob\|Ann", "Jo Ann\|Bob", "Bob"]);"; crates/mu-cli/tests/world_input.rs:571 — "assert_eq!(lines_of(&config, &["p , ,=hi"]), ["nil"]);" |  | 3 |
| The module mux joins a list of names | MET | crates/mu-core/src/lua/mux.lua:83 — "if quote and string.find(name, " ", 1, true) then"; crates/mu-cli/tests/world_input.rs:577 — "assert_eq!(lines_of(&config, &["x"]), [r#""Jo Ann" Bob"#]);"; crates/mu-cli/tests/world_input.rs:583 — "assert_eq!(lines_of(&config, &["x"]), ["Jo Ann,Bob"]);" |  | 3 |
| The module mux reads a whisper | MET | crates/mu-core/src/lua/mux.lua:52 — "return directed(line, { w = true, whisper = true })"; crates/mu-cli/tests/world_input.rs:589 — "lines_of(&fields_of("whisper"), &["whisper Bob,Ann=;'s here"]),"; crates/mu-cli/tests/world_input.rs:597 — "assert_eq!(lines_of(&config, &["w", "w hi"]), ["nil"; 2]);" |  | 3 |
| The module mux reads a pose | MET | crates/mu-core/src/lua/mux.lua:56 — "local mark, text = string.match(line, "^([:;])(.*)$")"; crates/mu-cli/tests/world_input.rs:603 — "assert_eq!(lines_of(&config, &[";'s here"]), [";/'s here"]);" |  | 3 |
| The module mux reads an emit | MET | crates/mu-core/src/lua/mux.lua:64 — "local after = string.match(line, "^\\\\\\\\?(.*)$")"; crates/mu-core/src/lua/mux.lua:68 — "local word, text = string.match(line, "^(@?%a+)%s+(.*)$")"; crates/mu-cli/tests/world_input.rs:615 — "assert_eq!(lines_of(&emit_fields(), &lines), [r"\\/hi"; 4]);"; crates/mu-cli/tests/world_input.rs:630 — "assert_eq!(lines_of(&config, &lines), ["nil"; 3]);" |  | 3 |
| Each built-in type holds its command scripts | MET | crates/mu-core/src/world/builtin.rs:45 — "("mux-emit", include_str!("types/rhostmush/mux-emit.lua")),"; crates/mu-core/src/world/builtin.rs:39 — "scripts: &[("mux-page", include_str!("types/pennmush/mux-page.lua"))],"; crates/mu-cli/tests/world_config.rs:1290 — "assert_eq!(script_ids_of_type("pennmush"), ["mux-page", "mux-emit"]);"; crates/mu-cli/tests/world_config.rs:1295 — "assert_eq!(script_ids_of_type("rhostmush"), ["mux-page", "mux-emit"]);" |  | 3 |
| TinyMUX and its children turn emit into @emit | MET | crates/mu-core/src/world/types/tinymux/mux-emit.lua:7 — "return "@emit " .. emit.text"; crates/mu-cli/tests/world_input.rs:648 — "["@emit hi", "@emit hi", r"\\hi"]"; crates/mu-cli/tests/world_input.rs:654 — "assert_eq!(lines_of(&of_type("pennmush"), &["Emit hi"]), ["@emit hi"]);" |  | 3 |
| PennMUSH pages a list with spaces | MET | crates/mu-core/src/world/types/pennmush/mux-page.lua:7 — "return page.command .. " " .. mux.join(page.names, " ", true) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:664 — "[r#"p "Jo Ann" Bob=:waves"#, "page Bob Ann=hi"]" |  | 3 |
| RhostMUSH doubles the backslash and pages a list with commas | MET | crates/mu-core/src/world/types/rhostmush/mux-emit.lua:10 — "return "\\\\\\\\" .. emit.text"; crates/mu-core/src/world/types/rhostmush/mux-page.lua:11 — "return page.command .. " " .. mux.join(page.names, ",", false) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:672 — "[r"\\\\hi", r"\\\\hi", "@emit hi"]"; crates/mu-cli/tests/world_input.rs:680 — "["p Bob,Ann=hi", "p Bob Ann=hi"]" |  | 3 |
| AresMUSH pages a list with spaces | MET | crates/mu-core/src/world/types/aresmush/mux-page.lua:7 — "return page.command .. " " .. mux.join(page.names, " ", false) .. "=" .. (page.mark or "") .. page.text"; crates/mu-cli/tests/world_input.rs:689 — "["p Bob Ann=;'s here", "emit hi", "@emit hi", "w Bob=hi"]" |  | 3 |
| Evennia gets a pose with no space only where it has one | MET | crates/mu-core/src/world/types/evennia/mux-pose.lua:8 — "if pose and pose.mark == ";" and joined[string.sub(pose.text, 1, 1)] then"; crates/mu-cli/tests/world_input.rs:700 — "[":'s here", ":,", ";s here", ":waves"]" |  | 3 |
| Evennia gets the page command it reads | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:10 — "if page.mark == ";" then"; crates/mu-core/src/world/types/evennia/mux-page.lua:13 — "return "page " .. mux.join(page.names, ",", false) .. " = " .. (page.mark or "") .. page.text"; crates/mu-core/src/lua/mux.lua:39 — "local text = string.gsub(string.sub(rest, equals + 1), "^%s+", "")"; crates/mu-cli/tests/world_input.rs:709 — "["page Bob,Ann = hi", "page Bob = :waves", "p hi", "p"]"; crates/mu-cli/tests/world_input.rs:717 — "assert_eq!((status, text.as_str()), (Some(0), "look\\n"));"; crates/mu-cli/tests/world_input.rs:723 — "assert!(errors[0].contains(lines[0]), "{}", errors[0]);" |  | 3 |
| Evennia gets the whisper command it reads | MET | crates/mu-core/src/world/types/evennia/mux-whisper.lua:9 — "if whisper.mark then"; crates/mu-core/src/world/types/evennia/mux-whisper.lua:12 — "return "whisper " .. mux.join(whisper.names, ",", false) .. " = " .. whisper.text"; crates/mu-cli/tests/world_input.rs:731 — "["whisper Bob,Ann = hi", "w", "whisper hi"]"; crates/mu-cli/tests/world_input.rs:740 — "each_holds(&errors, 3, &["Evennia has no pose in a whisper."]);" |  | 3 |
| Evennia leaves the emit forms as typed | MET | crates/mu-core/src/world/builtin.rs:30 — "scripts: &["; crates/mu-core/src/world/builtin.rs:33 — "("mux-whisper", include_str!("types/evennia/mux-whisper.lua")),"; crates/mu-cli/tests/world_input.rs:746 — "lines_of(&of_type("evennia"), &[r"\\hi", "emit hi", "@emit hi"]),"; crates/mu-cli/tests/world_input.rs:747 — "[r"\\hi", "emit hi", "@emit hi"]" |  | 3 |
| A line that is not a clear form passes each type | MET | crates/mu-core/src/lua/mux.lua:27 — "local word, rest = string.match(line, "^(%a+)%s+(.*)$")"; crates/mu-core/src/lua/mux.lua:36 — "if #names == 0 then"; crates/mu-cli/tests/world_input.rs:768 — "assert_eq!(lines_of(&of_type(name), &lines), lines, "{name}");"; crates/mu-cli/tests/world_input.rs:782 — "assert!(lines[1] == page \|\| lines[1] == rewritten, "{name}");"; crates/mu-cli/tests/world_input.rs:53 — "assert_eq!((status, errors), (Some(0), Vec::new()));" |  | 3 |
| A layer turns a command script off or replaces it | MET | crates/mu-core/src/world/resolve.rs:353 — "for id in &layer.fields.disable {"; crates/mu-core/src/world/builtin.rs:52 — "scripts: &[("mux-emit", include_str!("types/tinymux/mux-emit.lua"))],"; crates/mu-cli/tests/world_input.rs:794 — "["p Bob=hi", "whisper Bob = hi"]"; crates/mu-cli/tests/world_input.rs:814 — "[r"\\\\ hi", r"\\\\ hi", "emit hi"]"; crates/mu-cli/tests/world_input.rs:824 — "assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);" |  | 3 |
| A script is a file in the directory of its layer | PARTIAL | crates/mu-core/src/world/resolve.rs:380 — "for file in &layer.fields.scripts {"; crates/mu-core/src/world/builtin.rs:52 — "scripts: &[("mux-emit", include_str!("types/tinymux/mux-emit.lua"))],"; crates/mu-cli/tests/world_config.rs:1188 — "assert_eq!(scripts, ["c", "g", "mux-emit", "o", "t"]);"; crates/mu-cli/tests/world_config.rs:1211 — "[("mux-emit".to_owned(), "built-in tinymux".to_owned())]"; crates/mu-cli/tests/world_input.rs:446 — "assert_eq!(clean(&input(&config, &["hi"])), "hi!\\n");"; crates/mu-cli/tests/world_config.rs:1219 — "succeeds(&config.list());" | By reading, the code produces all four THEN steps and each test asserts its THEN step. But no verification run passed the tests of 'A script of each layer' (a_script_of_each_layer, which the change edited) and 'The edges of an id' (the_edges_of_an_id). Run 5's filter test(/built_in_type\|scripts_of_a\|not_lua_files/) matches neither name, and no run covers the mu-cli world_config binary. Fix: record a run of cargo nextest run -p mu-cli --test world_config --locked, or of mise run check (task 5.3). | 3 |
| A built-in type holds scripts | MET | crates/mu-core/src/world/builtin.rs:89 — "layer.fields.scripts = built_in"; crates/mu-core/src/world/resolve.rs:383 — "origin: match &layer.origin {"; crates/mu-core/src/world/layer.rs:55 — "Self::BuiltIn(name) => write!(f, "built-in {name}"),"; crates/mu-core/src/world/resolve.rs:353 — "for id in &layer.fields.disable {"; crates/mu-core/src/world/resolve.rs:749 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:761 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1304 — "assert!(!config.path().join("scripts").exists());"; crates/mu-cli/tests/world_config.rs:1309 — "("mux-page".to_owned(), source.clone())," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commands on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 3 |
| The commands on AresMUSH | crates/mu-server/tests/live_games.rs: aresmush | covered | pass | 3 |
| The commands on Evennia | crates/mu-server/tests/live_games.rs: evennia | partial | pass | 3 |
| A refused page on Evennia reaches no game | crates/mu-server/tests/live_games.rs: evennia (commands, send_refused) | covered | pass | 3 |
| The names that a script has | crates/mu-cli/tests/world_input.rs: the_names_that_a_script_has | covered | pass | 3 |
| A script requires the module mux | crates/mu-cli/tests/world_input.rs: a_script_requires_the_module_mux | covered | pass | 3 |
| An unknown module at the load | crates/mu-cli/tests/world_input.rs: an_unknown_module_at_the_load | covered | pass | 3 |
| A path of the configuration directory | crates/mu-cli/tests/world_input.rs: a_path_of_the_configuration_directory | covered | pass | 3 |
| An unknown module in a call | crates/mu-cli/tests/world_input.rs: an_unknown_module_in_a_call | covered | pass | 3 |
| A name that is not a string | crates/mu-cli/tests/world_input.rs: a_name_that_is_not_a_string | covered | pass | 3 |
| Two calls in one script | crates/mu-cli/tests/world_input.rs: two_calls_in_one_script | covered | pass | 3 |
| A value set in the copy of another script | crates/mu-cli/tests/world_input.rs: a_value_set_in_the_copy_of_another_script | covered | pass | 3 |
| The names of a module | crates/mu-core/src/lua.rs: the_names_of_a_module | covered | pass | 3 |
| The steps of a module count against the load | crates/mu-core/src/lua.rs: the_steps_of_a_module_count_against_the_load | covered | pass | 3 |
| The steps of a module count against a call | crates/mu-core/src/lua.rs: the_steps_of_a_module_count_against_a_call | covered | pass | 3 |
| An error in a module | crates/mu-core/src/lua.rs: an_error_in_a_module | covered | pass | 3 |
| The steps of a module and of its call add up | crates/mu-core/src/lua.rs: the_steps_of_a_module_and_of_its_call_add_up | covered | pass | 3 |
| The steps of a module and of its call under the limit | crates/mu-core/src/lua.rs: the_steps_of_a_module_and_of_its_call_under_the_limit | covered | pass | 3 |
| A page with a pose | crates/mu-cli/tests/world_input.rs: a_page_with_a_pose | covered | pass | 3 |
| A mark after spaces | crates/mu-cli/tests/world_input.rs: a_mark_after_spaces | covered | pass | 3 |
| A text with a second equals sign | crates/mu-cli/tests/world_input.rs: a_text_with_a_second_equals_sign | covered | pass | 3 |
| Lines that are not a page | crates/mu-cli/tests/world_input.rs: lines_that_are_not_a_page | covered | pass | 3 |
| Names with spaces | crates/mu-cli/tests/world_input.rs: names_with_spaces | covered | pass | 3 |
| A list of commas | crates/mu-cli/tests/world_input.rs: a_list_of_commas | covered | pass | 3 |
| Names joined for PennMUSH | crates/mu-cli/tests/world_input.rs: names_joined_for_pennmush | covered | pass | 3 |
| Names joined with commas | crates/mu-cli/tests/world_input.rs: names_joined_with_commas | covered | pass | 3 |
| A whisper with a pose | crates/mu-cli/tests/world_input.rs: a_whisper_with_a_pose | covered | pass | 3 |
| A bare w | crates/mu-cli/tests/world_input.rs: a_bare_w | covered | pass | 3 |
| A pose with no space | crates/mu-cli/tests/world_input.rs: a_pose_with_no_space | covered | pass | 3 |
| The backslash forms | crates/mu-cli/tests/world_input.rs: the_backslash_forms | covered | pass | 3 |
| The word forms | crates/mu-cli/tests/world_input.rs: the_word_forms | covered | pass | 3 |
| Lines that are not an emit | crates/mu-cli/tests/world_input.rs: lines_that_are_not_an_emit | covered | pass | 3 |
| The scripts of a PennMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_pennmush_world | covered | pass | 3 |
| The scripts of a RhostMUSH world | crates/mu-cli/tests/world_config.rs: the_scripts_of_a_rhostmush_world | covered | pass | 3 |
| Emit on TinyMUX | crates/mu-cli/tests/world_input.rs: emit_on_tinymux | covered | pass | 3 |
| Emit on PennMUSH | crates/mu-cli/tests/world_input.rs: emit_on_pennmush | covered | pass | 3 |
| A list with commas on PennMUSH | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_pennmush | covered | pass | 3 |
| Emit on RhostMUSH | crates/mu-cli/tests/world_input.rs: emit_on_rhostmush | covered | pass | 3 |
| A page on RhostMUSH | crates/mu-cli/tests/world_input.rs: a_page_on_rhostmush | covered | pass | 3 |
| A list with commas on AresMUSH | crates/mu-cli/tests/world_input.rs: a_list_with_commas_on_aresmush | covered | pass | 3 |
| Poses on Evennia | crates/mu-cli/tests/world_input.rs: poses_on_evennia | covered | pass | 3 |
| Pages on Evennia | crates/mu-cli/tests/world_input.rs: pages_on_evennia | covered | pass | 3 |
| A pose with no space in a page on Evennia | crates/mu-cli/tests/world_input.rs: a_pose_with_no_space_in_a_page_on_evennia | covered | pass | 3 |
| Whispers on Evennia | crates/mu-cli/tests/world_input.rs: whispers_on_evennia | covered | pass | 3 |
| A pose in a whisper on Evennia | crates/mu-cli/tests/world_input.rs: a_pose_in_a_whisper_on_evennia | covered | pass | 3 |
| Emits on Evennia | crates/mu-cli/tests/world_input.rs: emits_on_evennia | covered | pass | 3 |
| Other lines on each type | crates/mu-cli/tests/world_input.rs: other_lines_on_each_type | covered | pass | 3 |
| A long line on each type | crates/mu-cli/tests/world_input.rs: a_long_line_on_each_type | covered | pass | 3 |
| A game turns the page script off | crates/mu-cli/tests/world_input.rs: a_game_turns_the_page_script_off | covered | pass | 3 |
| A game replaces the emit script | crates/mu-cli/tests/world_input.rs: a_game_replaces_the_emit_script | covered | pass | 3 |
| A PennMUSH game replaces the emit script of TinyMUX | crates/mu-cli/tests/world_input.rs: a_pennmush_game_replaces_the_emit_script_of_tinymux | covered | pass | 3 |
| A script of each layer | crates/mu-cli/tests/world_config.rs: a_script_of_each_layer | covered | pass | 3 |
| A global script with no global file | crates/mu-cli/tests/world_input.rs: a_global_script_with_no_global_file | covered | pass | 3 |
| Files that are not Lua files | crates/mu-cli/tests/world_config.rs: files_that_are_not_lua_files | covered | pass | 3 |
| The edges of an id | crates/mu-cli/tests/world_config.rs: the_edges_of_an_id | covered | pass | 3 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 3 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 3 |
| The shipped scripts of a built-in type | crates/mu-cli/tests/world_config.rs: the_shipped_scripts_of_a_built_in_type | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate mux-commands --strict`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/lua::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type|scripts_of_a|not_lua_files/) | binary(world_input)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/turns_the_page|replaces_the_emit/)'`
- exit 0: `mise run test:games`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_script_of_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=files_that_are_not_lua_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_pennmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_scripts_of_a_rhostmush_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_shipped_scripts_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_bare_w)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_replaces_the_emit_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_game_turns_the_page_script_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_global_script_with_no_global_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_of_commas)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_aresmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_list_with_commas_on_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_long_line_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_mark_after_spaces)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_that_is_not_a_string)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_page_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_page_with_a_pose)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_path_of_the_configuration_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pennmush_game_replaces_the_emit_script_of_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_in_a_whisper_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_with_no_space)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_with_no_space_in_a_page_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_requires_the_module_mux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_text_with_a_second_equals_sign)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_value_set_in_the_copy_of_another_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_whisper_with_a_pose)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_module_at_the_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_module_in_a_call)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_rhostmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emit_on_tinymux)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=emits_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=lines_that_are_not_a_page)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=lines_that_are_not_an_emit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_joined_for_pennmush)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_joined_with_commas)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=names_with_spaces)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=other_lines_on_each_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=pages_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=poses_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_backslash_forms)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_names_that_a_script_has)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_word_forms)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=two_calls_in_one_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=whispers_on_evennia)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::an_error_in_a_module)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_names_of_a_module)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_and_of_its_call_add_up)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_and_of_its_call_under_the_limit)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_count_against_a_call)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=lua::tests::the_steps_of_a_module_count_against_the_load)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_character_disables_the_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world::resolve::tests::a_script_of_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `mise run check`

## Dropped

None.

## Lens notes

- verify: Prior row R-1 (the live world attached no hook) is fixed: live_games.rs lines 252-257 load the scripts with LuaHost::load, fail on a load note, and attach the host with with_hook and with_notes.
- verify: ver-1 rests on Evennia's default reply to an unmatched command, which quotes the raw input (cmdhandler of Evennia). That source is not in the repository, so the finding has confidence 0.6.
- verify: Tasks 5.2 and 5.3 are raised as open-task findings under the agent rule. The project's operation guidance runs the suite review after the implementation review passes, so these rows clash with that order.
- verify: Task 5.1 is this review, so it is not a finding.
- verify: Tasks 5.2 and 5.3 are open in apply.json (5.1 is this review). They belong to no requirement of this batch, so this batch leaves the open-task findings to batch 1.
- verify: require_function keeps a value only when it is not nil (crates/mu-core/src/lua.rs:612-614), so a module that returns nil would run its text at each call. No built-in module returns nil, and only the binary adds modules, so no scenario is affected.
- verify: The scenario 'The steps of a module count against the load' would also pass if require reset the step counter, because its module loops forever. I6 is proven by the_steps_of_a_module_and_of_its_call_add_up instead (600,000 + 600,000 over a limit of 1,000,000).
- verify: Every test of this batch goes through clean(), which also asserts exit status 0 and an empty stderr, and compares the full stdout with the exact lines of the THEN step.
- verify: verification-runs.txt line 3 (world_input, all tests) and line 5 (test(/built_in_type\|scripts_of_a\|not_lua_files/), which matches the_scripts_of_a_pennmush_world and the_scripts_of_a_rhostmush_world) exited 0.
- verify: The order mux-page then mux-emit for pennmush and rhostmush comes from the resolver: the child type's script runs first, and rhostmush's mux-emit takes the place of tinymux's. ids() compares the whole list, so the RhostMUSH scenario's 'mux-emit once' holds.
- verify: ver-1 also touches the requirements of other batches that rewrite a page or a whisper (the Evennia page and whisper requirements), which use the same names_of and trim.
- verify: Tasks 5.2 and 5.3 of tasks.md are open in apply.json. This batch leaves the open-task findings to batch 1, which owns the rows of no requirement; task 5.1 is this review and stays open.
- verify: unlisted-edge: trim in crates/mu-core/src/lua/mux.lua line 8 runs the unanchored pattern %s+$ over each name; a name in a comma list with a long run of inner spaces, such as p a<60000 spaces>b,c=hi, backtracks quadratically inside one C call where no step interrupt fires. The line is a clear form, so no requirement of this batch states its result; D4 says each pattern is anchored or runs once over the line. Confidence 0.6: not run.
- verify: Prior row R-14 (a mark after a space skips the Evennia refusal) no longer holds at head: directed() strips the leading spaces of the text before it reads the mark, and a_pose_with_no_space_in_a_page_on_evennia and a_pose_in_a_whisper_on_evennia send p Bob= ;'s hat and w Bob = :waves.
- verify: All five requirements of this batch are covered by cargo nextest run -p mu-cli --test world_input --locked, which exited 0 in verification-runs.txt; clean() asserts status 0 and an empty stderr, so each scenario's stderr-is-empty step is asserted too.
- verify: No verification run executes a_script_of_each_layer or the_edges_of_an_id. Run 5 filters on built_in_type, scripts_of_a and not_lua_files, and neither name matches. The Verify filter of task 3.2 also misses the_run_order_and_the_sources, a test that task 3.2 corrected. Open task 5.3 (mise run check) would run them. A recorded run of cargo nextest run -p mu-cli --test world_config --locked closes the gap.
- verify: a_script_of_each_layer checks that mux-emit is listed, but not that its source is built-in tinymux. In this fixture no other layer can supply mux-emit, and files_that_are_not_lua_files asserts the source text, so this note asks for no change.
- verify: Tasks 5.1, 5.2 and 5.3 are open. They belong to every batch of this round, so the batch that grades them raises them, not batch 5.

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
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  |  | ver-1.2: Task 5.2 is not done.; ver-3.2: Task 5.2 is not done in apply.json, and its only step is not this review or the archive. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes."] | fixed | 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  |  | Task 5.3 is not done. |
| R-17 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/lua/mux.lua",8] | fixed | 8ba4174475ba70b67fb0de17dbc69a69b4402d4d | 3 |  | severity? should-fix 0.63 | trim strips trailing spaces with gsub '%s+$', which backtracks through each run of spaces at each start position: a name with an inner run of N spaces costs about N*N/2 pattern tries, and Luau counts each try as a step. So a page or whisper with a comma list and a name like 'a' + ~1,415 spaces + 'b' (e.g. 'p a<spaces>b,c=hi') passes 1,000,000 steps on pennmush, rhostmush, aresmush and evennia. The host gags the line and turns the page script off until reconnect, where the requirement asks for trimmed names. Neither the specs nor Not covered list this input, and a_long_line_on_each_type sends no run of spaces. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","5. Reviews and the whole check"],"- [ ] 5.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | 270fbeaffbada8a362f81a61fa459ef26ab703f6 | 3 |  | severity? should-fix 0.71 | Task 5.3 is not done in apply.json, and verification-runs.txt holds no run of mise run check. |
| R-19 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-server/tests/live_games.rs",189] | fixed | 2da435f1daad866f2d70f75536c907ae48f0a49f | 3 |  |  | The Evennia checks of the pose and the page wait only for a game line that holds the mark. Evennia has no command `p` or `;`, and its reply to an unknown command quotes the raw line (Command '<line>' is not available.), so that reply holds mux-pose-3 and mux-page-4 too. The live test passes with the Evennia mux-pose and mux-page rewrites broken. Only the refusal check shows that the scripts run on Evennia. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The commands in their TinyMUX form work on each live game"] | fixed | 2da435f1daad866f2d70f75536c907ae48f0a49f | 3 |  |  | the requirement 'The commands in their TinyMUX form work on each live game' is PARTIAL: The live test now loads the type scripts with LuaHost::load and attaches the hook. The TinyMUX, AresMUSH and refusal scenarios are checked in a way that fails if the rewrite breaks, and `mise run test:games` passed. The Evennia scenario is not: its pose and page checks wait for any game line with the mark, and Evennia's unknown-command reply quotes the line, so they pass without the mux-pose and mux-page rewrites (ver-1). |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A script is a file in the directory of its layer"] | fixed | b3600a745e9a03f1b5445ee0c4dcdf1b12cd9993 | 3 |  |  | the requirement 'A script is a file in the directory of its layer' is PARTIAL: By reading, the code produces all four THEN steps and each test asserts its THEN step. But no verification run passed the tests of 'A script of each layer' (a_script_of_each_layer, which the change edited) and 'The edges of an id' (the_edges_of_an_id). Run 5's filter test(/built_in_type\|scripts_of_a\|not_lua_files/) matches neither name, and no run covers the mu-cli world_config binary. Fix: record a run of cargo nextest run -p mu-cli --test world_config --locked, or of mise run check (task 5.3). |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_config.rs | 61a6d3eb3714e50897b92310997c5f7de4d6b1c2 |
| crates/mu-cli/tests/world_input.rs | d6670965575ab452b58e0d1e24c9101827dae229 |
| crates/mu-core/src/lua.rs | 5af6b5966f92971d8464b63e6230e46e3ebe1566 |
| crates/mu-core/src/lua/mux.lua | eb3bc0218732f08c867847ce892765f778032769 |
| crates/mu-core/src/world/builtin.rs | c0f9e984aed90835de832ce5792615d207afcc68 |
| crates/mu-core/src/world/types/aresmush/mux-page.lua | e3a4fd10ff41d7fe8a6b95a40385df9beeb15855 |
| crates/mu-core/src/world/types/evennia/mux-page.lua | f7bafe06a65068da38943eaa3f603a915ac688dc |
| crates/mu-core/src/world/types/evennia/mux-pose.lua | 0463d981973436bed9498c0b2516d1e46e5311bd |
| crates/mu-core/src/world/types/evennia/mux-whisper.lua | 2e2089db51da4541c4f294ed90412bc3bf661b3c |
| crates/mu-core/src/world/types/pennmush/mux-page.lua | 14e8c63c24989fc9c216a223efcb2bbd15532b72 |
| crates/mu-core/src/world/types/rhostmush/mux-emit.lua | ad6e1738afe2ff76484ee05049430f7644a07baf |
| crates/mu-core/src/world/types/rhostmush/mux-page.lua | 8b292a753a69c68f53060955ab92193d65af8414 |
| crates/mu-core/src/world/types/tinymux/mux-emit.lua | afb41b5cbc407a9cebd88a696bd1322a8c152b41 |
| crates/mu-core/tests/world_config.rs | c4493f8e5206cdcf49405165b884b973bc9fff0b |
| crates/mu-server/tests/live_games.rs | 7951397f340057ea822a90aceacb53f71caa78cc |
| docs/src/content/docs/decisions/lua-scripting.md | 8b5bfe289154135ee8c8ecfae7afa87b076af618 |
| docs/src/content/docs/guides/configuration.md | cda0a4f772f5df61fa8a90ec8eade10a4867748d |
| openspec/changes/mux-commands/.openspec.yaml | 559c8341094b76b61cc65cec311ca35164e95a79 |
| openspec/changes/mux-commands/clarify.md | 4978f208fa968e0f1b3189ef14bd65cd7068347b |
| openspec/changes/mux-commands/design.md | 0e1cca38789a2ebeb5ae06c9d5eb2db21a9f15a5 |
| openspec/changes/mux-commands/proposal.md | dd521e577c5cbd2d2a80ed44ef4fb4425691e6f8 |
| openspec/changes/mux-commands/specs/live-games/spec.md | 03a0b375a6f619def3be2fb5087ae1dab6272abe |
| openspec/changes/mux-commands/specs/lua-scripts/spec.md | 7a412b5467378a278f83091c40b5cc2f371f9ee6 |
| openspec/changes/mux-commands/specs/mux-commands/spec.md | 81150a5faef467489664def652454bdae9161784 |
| openspec/changes/mux-commands/specs/world-config/spec.md | f3fac31fbfd8e4e45102966813e28c05f1184b14 |
| openspec/changes/mux-commands/tasks.md | sha256:91c1b2f7caa688bddc16056a9bca437478b74e6ca7ad55b6e4ea5acceee63a43 |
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
