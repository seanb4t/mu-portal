---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-09T17:55:32+00:00
head: df9e0390ed22e9926c47a7eab2cd7d05f7cfc96d
round: 5
next_id: 31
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
| R-28 | verify | blocker | in-change | print converts each value with mlua Value::to_string, which fails on a Lua string that is not UTF-8. So print('\\255'), or print of line:sub(1, 1) on a line that starts with a character of 2 bytes, raises an error: the line is held with a lua-error note. mu.log.info with the same text cuts it with from_utf8_lossy and the line goes on. The requirement says print does what mu.log.info does, and that a log call does not change what the line does. No Not covered item lists this input, and no test passes print a text that is not UTF-8. | crates/mu-core/src/lua.rs:606 — "text.push_str(&value.to_string()?);" | In print, convert each value as Lua's tostring does and keep the bytes (for example coerce or luaL_tolstring into a LuaString and read as_bytes), join the bytes with a tab, and pass them to shared.log, which already cuts them lossily. Add a unit test in lua.rs: a function that calls print('\\255') and returns line .. '!' gives change("hi!") and one info note with the replacement character. |  | severity? should-fix 0.61 | wrong-behaviour |
| R-29 | verify | blocker | in-change | A dangling link under scripts is not ignored, whatever its name. Walker::link keeps the metadata error with no check of kept, so the Emacs lock file .#a.lua, which is a link to nothing, becomes an Error entry. WorldLoad::of then sets bad_global and drops every world, and DirSnapshot::layers fails, so mu world list and show exit 1 while the owner edits a global script. The test writes .#a.lua as a regular file, so it does not catch this. | crates/mu-core/src/world/snapshot.rs:222 — "self.keep(parts, SnapEntry::of_io(&error));" | In Walker::link, do not keep the metadata error of a link under scripts whose name is not a Lua name (check Self::kept(parts) first, as file() and other() do). Add a dangling link named .#a.lua to the_snapshot_drops_other_files_of_scripts. |  |  | wrong-behaviour |
| R-30 | verify | should-fix | in-change | bytecode_fails_the_load checks only that the load note starts with the path. load_script refuses non-UTF-8 text before the chunk mode is applied, and compiled Luau bytecode that uses GETIMPORT almost certainly has bytes of 0x80 and above, so the note is probably 'the file is not UTF-8'. If set_mode(ChunkMode::Text) were removed, this test would still pass. The dry-run test a_file_of_bytecode uses a short fixture that fails both as source text and as bytecode, so it cannot tell either. No test shows that Text mode is what refuses bytecode. | crates/mu-core/src/lua.rs:1024 — "assert!(error.starts_with("scripts/global/bin.lua:"), "{error}");" | In bytecode_fails_the_load, assert that the note does not hold 'not UTF-8'. If the compiled bytes are not UTF-8, pass bytecode that is valid UTF-8 through the Text-mode path, or assert the exact syntax-error text that Text mode gives. |  |  | false-test |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-27 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/383 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 127582a7f2ceac6b40b9079b1c1eeee37fd094f4 | 8d640a20c62f0d89d1238b05ae373f53b786bb0660761d8c1b9d5ec2541ec48e | 75bbad70a3ae | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 62b8ed55b0b44d1cd21afe981559342cafb35b7a | 7ecece151c0058176ef55cde61a9e74a32af15c0946b7d7f981cd2e3fbc5535d | b5c47a10146e | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 2864e6362a19183eb587eba25b3c89a4d7d0ddbb | 379a67425d98a1ede8046c250b08961dd0340ae452b419901d7e8f42853f6987 | 11b6943902a5 | changes-requested | 7 | 0 | 0 | 18 |  |
| 4 | implementation | pass | e59431c04a62d96993a599d02a3bd0b028eee161 | 5178b43bae380e6284b6c080d49c484a4f9edda85360d324912a5119b9da9023 | d81317a935a3 | approve-with-notes | 1 | 0 | 0 | 6 |  |
| 5 | implementation | pass | df9e0390ed22e9926c47a7eab2cd7d05f7cfc96d | 2f4256d18f611af625b0d41b600bcc586ab17eee1840de43099e5a0145595102 | 4b34f0baccbc | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A reload prints each change of a world | MET | crates/mu-cli/src/config_verb.rs:114 — "Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_SCRIPTS_APPLIED) => {"; crates/mu-server/src/service.rs:280 — "WorldChange::ScriptsApplied => proto::WorldChangeKind::WORLD_CHANGE_KIND_SCRIPTS_APPLIED,"; crates/mu-server/src/store.rs:1179 — ".extend(swapped.map(\|id\| (id, WorldChange::ScriptsApplied)));"; crates/mu-server/src/store.rs:824 — "if self.world.same_scripts(world) {"; crates/mu-cli/tests/world_reload.rs:269 — "assert_eq!("; crates/mu-cli/tests/world_reload.rs:316 — "assert_eq!(reload_lines(&server).await, Vec::<String>::new());"; crates/mu-cli/tests/world_reload.rs:667 — "assert_eq!(reload_lines(&server).await, [SCRIPTS_APPLIED]);"; crates/mu-cli/tests/world_reload.rs:679 — "assert_eq!(reload_lines(&server).await, [SCRIPTS_APPLIED, changed]);" |  | 5 |
| A reload reports a script that does not load | MET | crates/mu-server/src/store.rs:872 — "Notice::whole(&path, &format!("{}: {text}", world.id))"; crates/mu-server/src/store.rs:836 — "let _ = portal.set_hooks(&world.id, None, load.notes);"; crates/mu-server/src/store.rs:1196 — "script_notices.extend(done.scripts);"; crates/mu-cli/src/config_verb.rs:94 — "if reply.notices.is_empty() {"; crates/mu-core/src/lua.rs:476 — "text: format!("{name}:{text}"),"; crates/mu-cli/tests/world_reload.rs:750 — "assert_eq!((status, lines.as_str()), (Some(1), "beta/bryn: added\\n"));"; crates/mu-cli/tests/world_reload.rs:752 — "let named = format!("alpha/aria: {script}:2: ");"; crates/mu-cli/tests/world_reload.rs:764 — "assert_eq!((status, lines.as_str()), (Some(1), "alpha/amy: added\\n"));"; crates/mu-cli/tests/world_reload.rs:767 — "errors[0].contains(&format!("alpha/amy: {script}:2: "))," |  | 5 |
| A script registers one input function | MET | crates/mu-core/src/lua.rs:645 — "if slot.is_some() {"; crates/mu-core/src/lua.rs:619 — ".set_mode(mlua::chunk::ChunkMode::Text)"; crates/mu-cli/src/world.rs:347 — "if failed_load {"; crates/mu-cli/tests/world_input.rs:89 — "assert_eq!(status, Some(1));"; crates/mu-cli/tests/world_input.rs:82 — "assert_eq!(clean(&input(&config, &["hi"])), "hi\\n");" |  | 5 |
| The input function decides what the game gets | MET | crates/mu-core/src/lua.rs:397 — "Ok(Value::Boolean(false)) => Outcome::Drop,"; crates/mu-core/src/lua.rs:409 — "None => held(&format!("; crates/mu-core/src/script.rs:257 — "if has_line_break(&hooked.text) {"; crates/mu-cli/tests/world_input.rs:125 — "each_holds(&errors, 2, &["script a:"]);"; crates/mu-core/tests/scripts.rs:878 — "assert_eq!(input_kinds(&portal), [EventKind::ScriptError]);" |  | 5 |
| A refused line tells the player why | MET | crates/mu-core/src/session.rs:1420 — "let text = format!("{reason}: {line}");"; crates/mu-core/src/lua.rs:408 — "Some(text) => Outcome::Refuse(cut(&text.as_bytes(), REFUSAL_TEXT_MAX)),"; crates/mu-core/tests/scripts.rs:857 — "assert_eq!(echo.text, "no pose in a page here: p Bob=;'s hat");"; crates/mu-core/src/lua.rs:899 — "text: "é".repeat(1024),"; crates/mu-core/src/lua.rs:1232 — "assert_eq!(notes, []);" |  | 5 |
| The scripts run from the character to the built-in type | MET | crates/mu-core/src/world/resolve.rs:407 — ".sort_by(\|(a_rank, a), (b_rank, b)\| a_rank.cmp(b_rank).then_with(\|\| name(a).cmp(&name(b))));"; crates/mu-core/src/world/resolve.rs:391 — "Some(Item::Script(old, _)) => *old = script,"; crates/mu-cli/tests/world_input.rs:158 — "assert_eq!(clean(&input(&config, &["x"])), "x c g o t\\n");"; crates/mu-cli/tests/world_input.rs:190 — "assert_eq!(clean(&input(&config, &["x"])), "x a-x a\\n");" |  | 5 |
| The scripts run on each Send and on no other line | MET | crates/mu-core/src/session.rs:1414 — "let send = run_player_hooks(&self.settings.hooks, line, &mut notes);"; crates/mu-core/tests/scripts.rs:936 — "assert_eq!(game.lines(), [format!("connect aria {PW}")]);"; crates/mu-core/tests/scripts.rs:958 — "assert_eq!(game.wait_for_lines(2).await[1], "IDLE");" |  | 5 |
| A script knows its world and the origin of a line | MET | crates/mu-core/src/lua.rs:677 — "world_table.set("login", world.login.as_ref().map(crate::world::Login::name))?;"; crates/mu-core/src/lua.rs:331 — "script.function.call::<Value>((text, line.origin.name()))"; crates/mu-cli/tests/world_input.rs:206 — "assert_eq!(text, "alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria\\n");"; crates/mu-cli/tests/world_input.rs:224 — "assert_eq!(clean(&output), "character,game,id,login,types\\n");"; crates/mu-core/tests/scripts.rs:974 — "assert_eq!(game.wait_for_lines(2).await[1], "script");" |  | 5 |
| A script gets only the safe libraries | MET | crates/mu-core/src/lua.rs:436 — "let libraries = StdLib::STRING \| StdLib::TABLE \| StdLib::MATH \| StdLib::UTF8;"; crates/mu-core/src/lua.rs:562 — "base.set(*name, globals.get::<Value>(*name)?)?;"; crates/mu-cli/tests/world_input.rs:261 — "assert_eq!(" |  | 5 |
| Each script has its own global names | MET | crates/mu-core/src/lua.rs:582 — "metatable.set("__metatable", false)?;"; crates/mu-cli/tests/world_input.rs:277 — "assert_eq!(clean(&input(&seen_by_another("seen = 1"), &["x"])), "nil\\n");"; crates/mu-cli/tests/world_input.rs:283 — "assert_eq!(clean(&input(&seen_by_another(script), &["x"])), "nil\\n");" |  | 5 |
| A Lua error holds the line | MET | crates/mu-core/src/lua.rs:384 — "text: format!("script {id}: {what}, so the engine held the line: {line}"),"; crates/mu-cli/tests/world_input.rs:291 — "each_holds(&errors, 2, &["script a:", "bad", "boom"]);"; crates/mu-core/tests/scripts.rs:869 — ""script a: scripts/global/a.lua:1: bad, so the engine held the line: boom"" |  | 5 |
| A call has a step limit | MET | crates/mu-core/src/lua.rs:133 — "if count >= STEP_LIMIT {"; crates/mu-core/src/lua.rs:415 — "Err(_) if self.shared.over() => limit(&over_steps()),"; crates/mu-cli/tests/world_input.rs:328 — "assert_eq!(text, "low\\n");"; crates/mu-cli/tests/world_input.rs:344 — "assert_eq!(text, "two!\\n");"; crates/mu-cli/tests/world_input.rs:336 — "assert_eq!(clean(&input(&config, &["x"])), "xab\\n");" |  | 5 |
| A call has a time limit | MET | crates/mu-core/src/lua.rs:136 — "if count.is_multiple_of(CLOCK_STEPS)"; crates/mu-core/src/lua.rs:416 — "Err(_) if self.shared.late() => limit(&over_time()),"; crates/mu-core/src/lua.rs:817 — "(HookAction::Gag, format!("{TIME_STOP}high").as_str())"; crates/mu-core/src/lua.rs:859 — ""scripts/global/a.lua: the load ran for more than 1 second"" |  | 5 |
| The Lua state of a world has a memory limit | MET | crates/mu-core/src/lua.rs:266 — "lua.set_memory_limit(MEMORY_LIMIT)?;"; crates/mu-core/src/lua.rs:417 — "Err(error) if is_memory(&error) => limit(&over_memory()),"; crates/mu-cli/tests/world_input.rs:354 — "assert_eq!(text, "two\\n");"; crates/mu-cli/tests/world_input.rs:361 — "assert_eq!(clean(&input(&function(&body), &["one"])), "one!\\n");" |  | 5 |
| A slow call turns the script off | MET | crates/mu-core/src/lua.rs:336 — "let slow = (took > SLOW_CALL && !stopped).then(\|\| {"; crates/mu-core/src/lua.rs:1431 — ""script a: one call took more than 250 ms, so the script is off until the world connects again""; crates/mu-core/src/lua.rs:1462 — "assert_eq!(sent, (change(&format!("{line}!")), vec![]));"; crates/mu-core/src/lua.rs:927 — "over_the_budget_of(&action, &notes, "one");" |  | 5 |
| A script that is off skips its lines until it is on again | MET | crates/mu-core/src/lua.rs:325 — "if off.contains(&place) {"; crates/mu-core/src/session.rs:1111 — "hook.on_connect();"; crates/mu-core/tests/scripts.rs:1002 — "assert_eq!(over_the_limit(&portal), (2, 2));" |  | 5 |
| A script writes to the log through mu.log | MET | crates/mu-core/src/session.rs:895 — "let text = format!("script {script}: {text}");"; crates/mu-core/tests/scripts.rs:891 — "assert_eq!(error.text, "script a: careful");"; crates/mu-core/tests/scripts.rs:898 — "assert_eq!(input_kinds(&portal), [EventKind::Input]);"; crates/mu-cli/tests/world_input.rs:370 — "let expected = levels.map(\|level\| format!("mu world: warning: script a: {level}: t"));"; crates/mu-cli/tests/world_input.rs:379 — "assert_eq!(errors[0].matches('x').count(), 1024);" |  | 5 |
| A call writes 100 log lines at most | MET | crates/mu-core/src/lua.rs:151 — "let note = match notes.len().cmp(&LOG_NOTES_MAX) {"; crates/mu-core/src/lua.rs:600 — "if text.chars().nth(LOG_TEXT_MAX - 1).is_some() {"; crates/mu-core/src/lua.rs:892 — "assert_eq!((logs(&first), logs(&second)), (wanted.clone(), wanted));"; crates/mu-core/src/lua.rs:916 — "change("0")," |  | 5 |
| Warnings and errors of a script count against the rate | MET | crates/mu-core/src/session.rs:891 — "if self.limiter.check().is_err() {"; crates/mu-core/tests/scripts.rs:926 — "assert_eq!(warnings.count(), RATE);"; crates/mu-core/tests/scripts.rs:929 — "assert_eq!(errors[RATE].text, rate);" |  | 5 |
| A script reads the time through mu.time | MET | crates/mu-core/src/lua.rs:667 — "let now = SystemTime::now().duration_since(UNIX_EPOCH);"; crates/mu-cli/tests/world_input.rs:385 — "assert_eq!(clean(&input(&function(body), &["x"])), "number true\\n");" |  | 5 |
| A script that does not load at the start is left out | MET | crates/mu-core/src/lua.rs:288 — "notes.push(load_note(&name, &load_error(&shared, &name, &error)));"; crates/mu-server/src/host.rs:373 — "self.store.setup_new(&self.recipe, world).0"; crates/mu-core/src/session.rs:484 — "session.load_notes(notes).await;"; crates/mu-cli/tests/world_reload.rs:792 — "errors[0].starts_with("scripts/global/bad.lua:1: ")," |  | 5 |
| `mu world input` shows what the game gets | MET | crates/mu-cli/src/world.rs:330 — "origin: Origin::Player,"; crates/mu-cli/src/world.rs:347 — "if failed_load {"; crates/mu-cli/tests/world_input.rs:408 — "assert_eq!(clean(&input(&global("a", script), &["x", "x"])), "x1\\nx2\\n");"; crates/mu-cli/tests/world_input.rs:416 — "assert_eq!((status, text.as_str()), (Some(1), "hi!\\n"));"; crates/mu-cli/tests/world_input.rs:392 — "assert_eq!(status, Some(1));" |  | 5 |
| A script error names its kind | MET | crates/mu-core/src/script.rs:69 — "Self::Error => "lua-error","; crates/mu-core/src/script.rs:104 — "pub const LOG_KIND: &str = "lua-log";"; crates/mu-core/src/session.rs:869 — "Note::Error { kind, text } => self.script_error(kind.name(), &text, depth).await?,"; crates/mu-core/src/session.rs:896 — "self.script_error(LOG_KIND, &text, depth).await?;"; crates/mu-core/src/session.rs:484 — "session.load_notes(notes).await;"; crates/mu-core/src/session.rs:1426 — "self.script_error("line-break", LINE_BREAK_ERROR, depth)"; crates/mu-core/src/lua.rs:339 — "kind: NoteKind::Slow,"; crates/mu-core/src/lua.rs:389 — "kind: NoteKind::Limit,"; crates/mu-cli/tests/telemetry_engine.rs:567 — "for kind in ["lua-error", "lua-limit", "lua-slow", "lua-load", "lua-log"] {"; crates/mu-cli/tests/telemetry_engine.rs:569 — "assert_eq!(memory.value("mu.script.errors", &labels), Some(1), "{kind}");"; crates/mu-cli/tests/telemetry_engine.rs:527 — "("mu.script.error.kind", "line-break")"; crates/mu-cli/tests/telemetry_engine.rs:590 — "("mu.script.error.kind", "bad-name")"; crates/mu-core/src/lua.rs:1430 — "NoteKind::Slow,"; crates/mu-core/src/lua.rs:1403 — "NoteKind::Limit," |  | 5 |
| Rules and scripts accumulate | MET | crates/mu-core/src/world/resolve.rs:391 — "Some(Item::Script(old, _)) => *old = script,"; crates/mu-core/src/world/resolve.rs:361 — "items.remove(position);"; crates/mu-cli/tests/world_input.rs:429 — "assert_eq!(clean(&input(&config, &["hi"])), "hi\\n");"; crates/mu-cli/tests/world_input.rs:435 — "assert_eq!(clean(&input(&config, &["hi"])), "hi?\\n");"; crates/mu-cli/tests/world_config.rs:1074 — "assert_eq!(ids(&text, "rules"), ["hl-page", "hl-ooc", "hl-aria"]);" |  | 5 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:215 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/layer.rs:257 — "scripts: Vec::new(),"; crates/mu-cli/tests/world_config.rs:1171 — "fails_naming(&config.list(), &["games/alpha.toml", "scripts"]);"; crates/mu-cli/tests/world_config.rs:513 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 5 |
| What the configuration directory holds | MET | crates/mu-core/src/world/snapshot.rs:296 — "[first, .., name] if first == SCRIPTS_DIR => is_lua_name(name),"; crates/mu-core/src/world/dir.rs:233 — "[_, "games", game, file] => (LayerKey::Game((*game).to_owned()), *file),"; crates/mu-cli/tests/world_config.rs:1180 — "assert_eq!(succeeds(&config.list()), "scripts/aria\\n");"; crates/mu-cli/tests/world_config.rs:282 — "has_line(&succeeds(&config.list()), "alpha/aria");" |  | 5 |
| Built-in types set only quirks | MET | crates/mu-core/src/world/builtin.rs:58 — "let quirks: Quirks = parse(&origin, text, LAYER_HIDDEN)?;"; crates/mu-core/src/world/builtin.rs:82 — "layer.fields.scripts = built_in"; crates/mu-core/tests/world_config.rs:302 — "assert_eq!(rest, LayerFields::default(), "{}", layer.origin);"; crates/mu-cli/tests/world_config.rs:1277 — "fails_naming(&config.list(), &["types/tinymux.toml", "tinymux"]);"; crates/mu-cli/tests/world_config.rs:822 — "has_line(&text, "line_break = \\"%r\\"");" |  | 5 |
| A script is a file in the directory of its layer | MET | crates/mu-core/src/world/dir.rs:243 — "(1..=SCRIPT_ID_MAX).contains(&stem.len())"; crates/mu-core/src/world/dir.rs:101 — "if key != LayerKey::Global {"; crates/mu-core/src/world/snapshot.rs:24 — "!name.starts_with('.') && name.to_ascii_lowercase().ends_with(".lua")"; crates/mu-cli/tests/world_config.rs:1188 — "assert_eq!(scripts, ["c", "g", "o", "t"]);"; crates/mu-cli/tests/world_config.rs:1209 — "assert_eq!(ids(&text, "scripts"), Vec::<String>::new());"; crates/mu-cli/tests/world_input.rs:442 — "assert_eq!(clean(&input(&config, &["hi"])), "hi!\\n");" |  | 5 |
| A Lua file with no layer is an error | MET | crates/mu-core/src/world/dir.rs:240 — "_ => return Err(no_layer()),"; crates/mu-core/src/world/dir.rs:98 — "format!("{name} is a built-in type, which takes no script file"),"; crates/mu-cli/tests/world_config.rs:1225 — "fails_naming(&Config::base().file(&path, "").list(), &[&path]);"; crates/mu-cli/tests/world_config.rs:1253 — "fails_naming(&Config::base().file(path, "").list(), &[path]);" |  | 5 |
| Show lists the scripts of a world in their run order | MET | crates/mu-core/src/world/resolve.rs:407 — ".sort_by(\|(a_rank, a), (b_rank, b)\| a_rank.cmp(b_rank).then_with(\|\| name(a).cmp(&name(b))));"; crates/mu-cli/src/world.rs:402 — "text.push_str(&render_entry("scripts", &script_entry(script))?);"; crates/mu-cli/tests/world_config.rs:1194 — "assert_eq!(ids(&text, "scripts"), ["c", "g", "o", "t"]);"; crates/mu-cli/tests/world_config.rs:1199 — "assert!(entry.contains("# scripts/games/alpha/g.lua"), "{entry}");"; crates/mu-core/src/world/resolve.rs:806 — "prop_assert_eq!(script_ids(&world), want);" |  | 5 |
| A built-in type can hold scripts | MET | crates/mu-core/src/world/resolve.rs:84 — "resolve_layers(&layers, &built_in_layers()?)"; crates/mu-core/src/world/resolve.rs:385 — "origin => origin.clone(),"; crates/mu-core/src/world/resolve.rs:749 — "assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");"; crates/mu-core/src/world/resolve.rs:761 — "assert_eq!(script_ids(&world), Vec::<&str>::new());"; crates/mu-cli/tests/world_config.rs:1263 — "assert_eq!(ids(&text, "scripts"), Vec::<String>::new());" |  | 5 |
| A remove deletes the scripts of the character | MET | crates/mu-server/src/store/worlds.rs:242 — "remove_scripts(&root, &scripts)?;"; crates/mu-server/src/store/worlds.rs:416 — "let removed = match fs::symlink_metadata(&target) {"; crates/mu-server/src/store/worlds.rs:417 — "Ok(found) if found.is_dir() => fs::remove_dir_all(&target),"; crates/mu-core/src/world/new_files.rs:28 — "format!("{SCRIPTS_DIR}/characters/{}/{}", id.game(), id.character())"; crates/mu-cli/tests/world_edit.rs:595 — "(false, true, true)"; crates/mu-cli/tests/world_edit.rs:615 — "exists(dir.path(), "scripts/characters/alpha/aria"),"; crates/mu-cli/tests/world_edit.rs:65 — "fs::symlink_metadata(dir.join(path)).is_ok()" |  | 5 |
| A hook can change a line before the journal | MET | crates/mu-core/src/script.rs:257 — "if has_line_break(&hooked.text) {"; crates/mu-core/src/session.rs:1418 — "PlayerSend::Gagged => return Ok(None),"; crates/mu-core/tests/scripts.rs:116 — "assert_eq!(game.wait_for_lines(2).await[1], "say hi");"; crates/mu-core/tests/scripts.rs:330 — "assert_eq!(of_kind(&portal, EventKind::ScriptError).len(), 1);" |  | 5 |
| A changed world takes its settings at the next connect | MET | crates/mu-server/src/store.rs:952 — "let _ = portal.add(store.setup_served(recipe, world)).await;"; crates/mu-core/src/session.rs:856 — "pending.hooks.clone_from(&hooks);"; crates/mu-cli/tests/world_reload.rs:655 — "assert_eq!(game_gets(&server, &game_a, "hi").await, "hi?");"; crates/mu-core/tests/portal.rs:563 — "assert_eq!(lines, [format!("connect aria {PW}")]);" |  | 5 |
| A fake world takes the rules of global.toml | MET | crates/mu-cli/src/server.rs:284 — "scripts: host.global_scripts().to_vec(),"; crates/mu-server/src/host.rs:378 — "let load = load_scripts(&fake.world);"; crates/mu-cli/tests/world_reload.rs:802 — "session.line(WORLD, "You say, \\"hi!\\"").await;"; crates/mu-cli/tests/journal.rs:477 — "assert_eq!(streams_of(&line), ["chat"]);" |  | 5 |
| A reload applies changed scripts to the open session | MET | crates/mu-server/src/store.rs:824 — "if self.world.same_scripts(world) {"; crates/mu-server/src/store.rs:830 — "let _ = portal.set_hooks(&world.id, Some(load.hooks.clone()), load.notes);"; crates/mu-cli/tests/world_reload.rs:534 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/world_reload.rs:554 — "assert_eq!(game_gets(&server, &game, "x").await, "x2");"; crates/mu-cli/tests/world_reload.rs:594 — "assert_eq!(game_gets(&server, &game, "hi").await, "hi?");" |  | 5 |
| A changed script that does not load keeps the old scripts | MET | crates/mu-server/src/store.rs:836 — "let _ = portal.set_hooks(&world.id, None, load.notes);"; crates/mu-cli/tests/world_reload.rs:607 — "errors[0].starts_with("scripts/global/a.lua:2: "),"; crates/mu-cli/tests/world_reload.rs:620 — "assert_eq!(game_gets(&server, &game, "hi").await, "hi!.");"; crates/mu-cli/tests/world_reload.rs:643 — "assert_eq!(game_gets(&server, &game, "hi").await, "hi!");" |  | 5 |
| A hook can refuse a player line | MET | crates/mu-core/src/script.rs:202 — "HookAction::Refuse { .. } => HookAction::Pass,"; crates/mu-core/src/session.rs:1421 — "self.record(EventKind::Echo, Origin::Script, &text, depth)"; crates/mu-core/tests/scripts.rs:789 — "assert_eq!(input_kinds(&portal), [EventKind::Echo]);"; crates/mu-core/tests/scripts.rs:810 — "assert_eq!(input_kinds(&portal), []);" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each kind of change | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A change is listed once | crates/mu-cli/tests/world_reload.rs: each_kind_of_change_prints_once | covered | pass | 5 |
| A comment is no change | crates/mu-cli/tests/world_reload.rs: a_comment_is_no_change | covered | pass | 5 |
| A changed script | crates/mu-cli/tests/world_reload.rs: a_changed_script | covered | pass | 5 |
| A script and a field | crates/mu-cli/tests/world_reload.rs: a_script_and_a_field | covered | pass | 5 |
| A syntax error in a script | crates/mu-cli/tests/world_reload.rs: a_syntax_error_in_a_script | covered | pass | 5 |
| A new world with a script that does not load | crates/mu-cli/tests/world_reload.rs: a_new_world_with_a_script_that_does_not_load | covered | pass | 5 |
| A script changes a line | crates/mu-cli/tests/world_input.rs: a_script_changes_a_line | covered | pass | 5 |
| A script with no input function | crates/mu-cli/tests/world_input.rs: a_script_with_no_input_function | covered | pass | 5 |
| A second input function | crates/mu-cli/tests/world_input.rs: a_second_input_function | covered | pass | 5 |
| A file of bytecode | crates/mu-cli/tests/world_input.rs: a_file_of_bytecode | covered | pass | 5 |
| A function that returns nothing | crates/mu-cli/tests/world_input.rs: a_function_that_returns_nothing | covered | pass | 5 |
| A function that drops a line | crates/mu-cli/tests/world_input.rs: a_function_that_drops_a_line | covered | pass | 5 |
| A function that returns a number | crates/mu-cli/tests/world_input.rs: a_function_that_returns_a_number | covered | pass | 5 |
| A function that returns a line break | crates/mu-core/tests/scripts.rs: a_function_that_returns_a_line_break | covered | pass | 5 |
| A function that returns true or a table | crates/mu-cli/tests/world_input.rs: a_function_that_returns_true_or_a_table | covered | pass | 5 |
| A line break in the dry run | crates/mu-cli/tests/world_input.rs: a_line_break_in_the_dry_run | covered | pass | 5 |
| A long refusal | crates/mu-core/src/lua.rs: a_long_refusal_is_cut | covered | pass | 5 |
| A refusal in a session | crates/mu-core/tests/scripts.rs: a_refusal_in_a_session | covered | pass | 5 |
| A refusal in the dry run | crates/mu-cli/tests/world_input.rs: a_refusal_in_the_dry_run | covered | pass | 5 |
| One script in each layer | crates/mu-cli/tests/world_input.rs: one_script_in_each_layer | covered | pass | 5 |
| Two scripts in one layer | crates/mu-cli/tests/world_input.rs: two_scripts_in_one_layer | covered | pass | 5 |
| A script that replaces the script of a type runs in its place | crates/mu-cli/tests/world_input.rs: a_script_that_replaces_the_script_of_a_type_runs_in_its_place | covered | pass | 5 |
| A drop ends the run | crates/mu-cli/tests/world_input.rs: a_drop_ends_the_run | covered | pass | 5 |
| A name that is the start of another name | crates/mu-cli/tests/world_input.rs: a_name_that_is_the_start_of_another_name | covered | pass | 5 |
| A script does not see the login line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_the_login_line | covered | pass | 5 |
| A script does not see a keepalive line | crates/mu-core/tests/scripts.rs: a_script_does_not_see_a_keepalive_line | covered | pass | 5 |
| The fields of the world | crates/mu-cli/tests/world_input.rs: the_fields_of_the_world | covered | pass | 5 |
| A world with no login | crates/mu-cli/tests/world_input.rs: a_world_with_no_login | covered | pass | 5 |
| The keys of the world table | crates/mu-cli/tests/world_input.rs: the_keys_of_the_world_table | covered | pass | 5 |
| The origin of a line from a client | crates/mu-cli/tests/world_input.rs: the_origin_of_a_line_from_a_client | covered | pass | 5 |
| The origin of a line from a handler | crates/mu-core/tests/scripts.rs: a_script_sees_the_origin_of_a_handler_line | covered | pass | 5 |
| The names that a script has | crates/mu-cli/tests/world_input.rs: the_names_that_a_script_has | covered | pass | 5 |
| A global of another script | crates/mu-cli/tests/world_input.rs: a_global_of_another_script | covered | pass | 5 |
| A script cannot reach the names of another script | crates/mu-cli/tests/world_input.rs: a_script_cannot_reach_the_names_of_another_script | covered | pass | 5 |
| An error on one line | crates/mu-cli/tests/world_input.rs: an_error_on_one_line | covered | pass | 5 |
| An error in a session | crates/mu-core/tests/scripts.rs: an_error_in_a_session | covered | pass | 5 |
| An endless loop in a call | crates/mu-cli/tests/world_input.rs: an_endless_loop_in_a_call | covered | pass | 5 |
| An endless loop inside pcall | crates/mu-cli/tests/world_input.rs: an_endless_loop_inside_pcall | covered | pass | 5 |
| A call under the limit | crates/mu-cli/tests/world_input.rs: a_call_under_the_limit | covered | pass | 5 |
| An endless loop at the load | crates/mu-cli/tests/world_input.rs: an_endless_loop_at_the_load | covered | pass | 5 |
| A loop on each side of the limit | crates/mu-cli/tests/world_input.rs: a_loop_on_each_side_of_the_limit | covered | pass | 5 |
| Two scripts on one line each have the whole limit | crates/mu-cli/tests/world_input.rs: two_scripts_on_one_line_each_have_the_whole_limit | covered | pass | 5 |
| A slow pattern | crates/mu-cli/tests/world_input.rs: a_slow_pattern | covered | pass | 5 |
| A loop on each side of the time limit | crates/mu-core/src/lua.rs: a_loop_on_each_side_of_the_time_limit | covered | pass | 5 |
| An endless loop inside pcall on the test clock | crates/mu-core/src/lua.rs: pcall_does_not_end_the_time_stop | covered | pass | 5 |
| A load of more than 1 second | crates/mu-core/src/lua.rs: a_load_past_the_time_limit | covered | pass | 5 |
| An error after a stop is no stop | crates/mu-core/src/lua.rs: an_error_after_a_time_stop_is_no_time_stop | covered | pass | 5 |
| A call that takes too much memory | crates/mu-cli/tests/world_input.rs: a_call_that_takes_too_much_memory; crates/mu-core/src/lua.rs: a_call_over_the_memory_limit_holds_the_line | covered | pass | 5 |
| A script that catches the memory error | crates/mu-cli/tests/world_input.rs: a_script_that_catches_the_memory_error; crates/mu-core/src/lua.rs: a_caught_memory_error_passes | covered | pass | 5 |
| A stopped call that is also slow | crates/mu-core/src/lua.rs: a_stopped_call_that_is_also_slow_gives_one_error | covered | pass | 5 |
| A slow call keeps its result | crates/mu-core/src/lua.rs: a_slow_call_keeps_its_result | covered | pass | 5 |
| A call of exactly 250 ms | crates/mu-core/src/lua.rs: a_call_of_exactly_250_ms_is_not_slow | covered | pass | 5 |
| A connect turns the script on again | crates/mu-core/tests/scripts.rs: a_connect_turns_the_script_on_again | covered | pass | 5 |
| A warning is a script error | crates/mu-core/tests/scripts.rs: a_warning_is_a_script_error | covered | pass | 5 |
| An info line makes no event | crates/mu-core/tests/scripts.rs: an_info_line_makes_no_event | covered | pass | 5 |
| Each level in the dry run | crates/mu-cli/tests/world_input.rs: each_level_in_the_dry_run | covered | pass | 5 |
| A long text | crates/mu-cli/tests/world_input.rs: a_long_text; crates/mu-core/src/lua.rs: a_long_log_text_is_cut | covered | pass | 5 |
| A call that writes 150 log lines | crates/mu-core/src/lua.rs: a_call_writes_100_log_lines_at_most | covered | pass | 5 |
| A print of a long text | crates/mu-core/src/lua.rs: print_stops_at_a_long_text | covered | pass | 5 |
| Many warnings on one line | crates/mu-core/tests/scripts.rs: many_warnings_on_one_line | covered | pass | 5 |
| The time is a number | crates/mu-cli/tests/world_input.rs: the_time_is_a_number; crates/mu-core/src/lua.rs: the_time_is_a_number_of_seconds | covered | pass | 5 |
| A syntax error beside a good script | crates/mu-cli/tests/world_reload.rs: a_syntax_error_beside_a_good_script | covered | pass | 5 |
| An unknown world | crates/mu-cli/tests/world_input.rs: an_unknown_world | covered | pass | 5 |
| A world with no script | crates/mu-cli/tests/world_input.rs: a_world_with_no_script | covered | pass | 5 |
| A script that keeps a count | crates/mu-cli/tests/world_input.rs: a_script_that_keeps_a_count | covered | pass | 5 |
| A script that does not load | crates/mu-cli/tests/world_input.rs: a_script_that_does_not_load | covered | pass | 5 |
| A carriage return in a line | crates/mu-cli/tests/world_input.rs: a_carriage_return_in_a_line | covered | pass | 5 |
| A rule error names its kind | crates/mu-cli/tests/telemetry_engine.rs: rule_error_names_its_kind | covered | pass | 5 |
| A hook that adds a line break | crates/mu-cli/tests/telemetry_engine.rs: hook_line_break_names_its_kind | covered | pass | 5 |
| Each kind of a Lua script error | crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error; crates/mu-core/src/lua.rs: a_lua_error_holds_the_line, a_loop_of_1010000_steps_holds_the_line, a_call_over_the_memory_limit_holds_the_line, a_slow_call_keeps_its_result, an_endless_loop_fails_the_load, each_log_level_gives_its_note | covered | pass | 5 |
| Entries from each layer | crates/mu-cli/tests/world_config.rs: entries_from_each_layer | covered | pass | 5 |
| A layer disables an inherited rule | crates/mu-cli/tests/world_config.rs: layer_disables_an_inherited_rule | covered | pass | 5 |
| A layer replaces an inherited rule | crates/mu-cli/tests/world_config.rs: layer_replaces_an_inherited_rule | covered | pass | 5 |
| An entry with no id | crates/mu-cli/tests/world_config.rs: entry_with_no_id | covered | pass | 5 |
| A disable with no target | crates/mu-cli/tests/world_config.rs: disable_with_no_target | covered | pass | 5 |
| A layer disables an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_disables_an_inherited_script | covered | pass | 5 |
| A layer replaces an inherited script | crates/mu-cli/tests/world_input.rs: a_layer_replaces_an_inherited_script | covered | pass | 5 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 5 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 5 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 5 |
| The file of the server | crates/mu-cli/tests/world_config.rs: server_file_makes_no_world | covered | pass | 5 |
| A character named server | crates/mu-cli/tests/world_config.rs: character_named_server_is_a_world | covered | pass | 5 |
| The file of the client | crates/mu-cli/tests/world_config.rs: the_file_of_the_client | covered | pass | 5 |
| An unreadable server file leaves world list | crates/mu-cli/tests/world_config.rs: an_unreadable_server_file_leaves_world_list | covered | pass | 5 |
| A game named clients | crates/mu-cli/tests/world_config.rs: a_game_named_clients | covered | pass | 5 |
| A bad client layer does not stop the worlds | crates/mu-cli/tests/world_config.rs: a_bad_client_layer_does_not_stop_the_worlds | covered | pass | 5 |
| A game named scripts | crates/mu-cli/tests/world_config.rs: a_game_named_scripts | covered | pass | 5 |
| Each built-in type reads as quirks | crates/mu-core/tests/world_config.rs: built_in_types_hold_only_quirks | covered | pass | 5 |
| A global preference is not hidden by a type | crates/mu-cli/tests/world_config.rs: global_preference_is_not_hidden_by_a_type | covered | pass | 5 |
| A user type with a built-in name | crates/mu-cli/tests/world_config.rs: user_type_with_a_built_in_name | covered | pass | 5 |
| A built-in type that extends another | crates/mu-cli/tests/world_config.rs: built_in_type_that_extends_another | covered | pass | 5 |
| A built-in type extends only a built-in type | crates/mu-core/tests/world_config.rs: built_in_type_extends_only_a_built_in_type | covered | pass | 5 |
| A script of each layer | crates/mu-cli/tests/world_config.rs: a_script_of_each_layer | covered | pass | 5 |
| A global script with no global file | crates/mu-cli/tests/world_input.rs: a_global_script_with_no_global_file | covered | pass | 5 |
| Files that are not Lua files | crates/mu-cli/tests/world_config.rs: files_that_are_not_lua_files | covered | pass | 5 |
| The edges of an id | crates/mu-cli/tests/world_config.rs: the_edges_of_an_id | covered | pass | 5 |
| A name that is not an id | crates/mu-cli/tests/world_config.rs: a_name_that_is_not_an_id | covered | pass | 5 |
| A Lua file in no layer directory | crates/mu-cli/tests/world_config.rs: a_lua_file_in_no_layer_directory | covered | pass | 5 |
| A Lua file of a layer that does not exist | crates/mu-cli/tests/world_config.rs: a_lua_file_of_a_layer_that_does_not_exist | covered | pass | 5 |
| A Lua file for a built-in type | crates/mu-cli/tests/world_config.rs: a_lua_file_for_a_built_in_type | covered | pass | 5 |
| The run order and the sources | crates/mu-cli/tests/world_config.rs: the_run_order_and_the_sources; crates/mu-core/src/world/resolve.rs: the_run_order_holds_for_any_layers | covered | pass | 5 |
| A script of a built-in type | crates/mu-core/src/world/resolve.rs: a_script_of_a_built_in_type | covered | pass | 5 |
| A character disables the script of a built-in type | crates/mu-core/src/world/resolve.rs: a_character_disables_the_script_of_a_built_in_type | covered | pass | 5 |
| No built-in type ships a script | crates/mu-cli/tests/world_config.rs: no_built_in_type_ships_a_script | covered | pass | 5 |
| Remove a world with scripts | crates/mu-cli/tests/world_edit.rs: remove_a_world_with_scripts | covered | pass | 5 |
| Remove a linked scripts directory | crates/mu-cli/tests/world_edit.rs: remove_a_linked_scripts_directory | covered | pass | 5 |
| A hook gags a game line | crates/mu-core/tests/scripts.rs: hook_gags_game_line | covered | pass | 5 |
| A hook replaces a player line | crates/mu-core/tests/scripts.rs: hook_replaces_player_line | covered | pass | 5 |
| A hook puts a line break in a player line | crates/mu-core/tests/scripts.rs: hook_line_break_is_dropped | covered | pass | 5 |
| A hook gags a player line | crates/mu-core/tests/scripts.rs: hook_gags_player_line | covered | pass | 5 |
| A connected world with a new port | crates/mu-core/tests/portal.rs: a_changed_connected_world_stays | covered | pass | 5 |
| An automatic reconnect takes the new port | crates/mu-core/tests/portal.rs: a_reconnect_takes_the_new_setup | covered | pass | 5 |
| The line break of an open session | crates/mu-core/tests/portal.rs: the_line_break_follows_the_session | covered | pass | 5 |
| A new port beside a changed script | crates/mu-cli/tests/world_reload.rs: a_new_port_beside_a_changed_script | covered | pass | 5 |
| A fake world with a rule | crates/mu-cli/tests/journal.rs: a_fake_world_with_a_rule | covered | pass | 5 |
| A fake world with no rules | crates/mu-cli/tests/journal.rs: a_fake_world_with_no_rules | covered | pass | 5 |
| A fake world with a script | crates/mu-cli/tests/world_reload.rs: a_fake_world_with_a_script | covered | pass | 5 |
| A changed script with no reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_with_no_reconnect | covered | pass | 5 |
| A new script and a removed script | crates/mu-cli/tests/world_reload.rs: a_new_script_and_a_removed_script | covered | pass | 5 |
| A reload with no change of a script keeps the state | crates/mu-cli/tests/world_reload.rs: a_reload_with_no_change_of_a_script_keeps_the_state | covered | pass | 5 |
| A changed script starts with a new state | crates/mu-cli/tests/world_reload.rs: a_changed_script_starts_with_a_new_state | covered | pass | 5 |
| A world that is not connected | crates/mu-cli/tests/world_reload.rs: a_world_that_is_not_connected | covered | pass | 5 |
| A changed script beside a changed field, after a reconnect | crates/mu-cli/tests/world_reload.rs: a_changed_script_beside_a_changed_field_after_a_reconnect | covered | pass | 5 |
| A syntax error in a changed script | crates/mu-cli/tests/world_reload.rs: a_syntax_error_in_a_changed_script | covered | pass | 5 |
| A good change beside a bad one | crates/mu-cli/tests/world_reload.rs: a_good_change_beside_a_bad_one | covered | pass | 5 |
| The script loads again after a fix | crates/mu-cli/tests/world_reload.rs: the_script_loads_again_after_a_fix | covered | pass | 5 |
| A bad script beside a changed field, after a reconnect | crates/mu-cli/tests/world_reload.rs: a_bad_script_beside_a_changed_field_after_a_reconnect | covered | pass | 5 |
| A hook refuses a player line | crates/mu-core/tests/scripts.rs: a_hook_refuses_a_player_line | covered | pass | 5 |
| A hook refuses a line from the game | crates/mu-core/tests/scripts.rs: a_hook_refuses_a_line_from_the_game | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate lua-input-hooks --strict`
- exit 0: `mise run deny && cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/the_snapshot_/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/run_order|script_of_each_layer/)'`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/built_in_type/)' && mise run docs:check`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/lua::/)'`
- exit 0: `cargo nextest run -p mu-core --test hook_contract --test scripts --locked`
- exit 0: `cargo nextest run -p mu-core --lib --test hook_contract --locked -E 'test(/lua::|contract/)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked && mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(/script/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked`
- exit 0: `rg -n '^verdict:' openspec/changes/lua-input-hooks/review.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=each_kind_of_change_prints_once)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_comment_is_no_change)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_script_and_a_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_syntax_error_in_a_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_world_with_a_script_that_does_not_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_changes_a_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_with_no_input_function)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_second_input_function)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_file_of_bytecode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_function_that_returns_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_function_that_drops_a_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_function_that_returns_a_number)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_function_that_returns_a_line_break)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_function_that_returns_true_or_a_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_line_break_in_the_dry_run)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_long_refusal_is_cut$/)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_refusal_in_a_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_refusal_in_the_dry_run)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=one_script_in_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=two_scripts_in_one_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_replaces_the_script_of_a_type_runs_in_its_place)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_drop_ends_the_run)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_name_that_is_the_start_of_another_name)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_does_not_see_the_login_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_does_not_see_a_keepalive_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_fields_of_the_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_login)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_keys_of_the_world_table)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_origin_of_a_line_from_a_client)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_sees_the_origin_of_a_handler_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_names_that_a_script_has)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_global_of_another_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_cannot_reach_the_names_of_another_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_error_on_one_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_error_in_a_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_endless_loop_in_a_call)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_endless_loop_inside_pcall)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_call_under_the_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_endless_loop_at_the_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_loop_on_each_side_of_the_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=two_scripts_on_one_line_each_have_the_whole_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_slow_pattern)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_loop_on_each_side_of_the_time_limit$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)pcall_does_not_end_the_time_stop$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_load_past_the_time_limit$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)an_error_after_a_time_stop_is_no_time_stop$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_call_that_takes_too_much_memory)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_over_the_memory_limit_holds_the_line$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_catches_the_memory_error)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_caught_memory_error_passes$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_stopped_call_that_is_also_slow_gives_one_error$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_slow_call_keeps_its_result$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_of_exactly_250_ms_is_not_slow$/)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_connect_turns_the_script_on_again)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_warning_is_a_script_error)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=an_info_line_makes_no_event)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=each_level_in_the_dry_run)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_long_text)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_long_log_text_is_cut$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_call_writes_100_log_lines_at_most$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)print_stops_at_a_long_text$/)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=many_warnings_on_one_line)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_time_is_a_number)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_time_is_a_number_of_seconds$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_syntax_error_beside_a_good_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_keeps_a_count)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_script_that_does_not_load)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_carriage_return_in_a_line)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=rule_error_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=hook_line_break_names_its_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=each_kind_of_a_lua_script_error)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_lua_error_holds_the_line$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_loop_of_1010000_steps_holds_the_line$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)an_endless_loop_fails_the_load$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)each_log_level_gives_its_note$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entries_from_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_disables_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=layer_replaces_an_inherited_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=entry_with_no_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=disable_with_no_target)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_disables_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_layer_replaces_an_inherited_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_scripts_array_in_a_layer_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=server_file_makes_no_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=character_named_server_is_a_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_file_of_the_client)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=an_unreadable_server_file_leaves_world_list)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_named_clients)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_bad_client_layer_does_not_stop_the_worlds)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_game_named_scripts)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_types_hold_only_quirks)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=global_preference_is_not_hidden_by_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=user_type_with_a_built_in_name)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=built_in_type_that_extends_another)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=built_in_type_extends_only_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_script_of_each_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_global_script_with_no_global_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=files_that_are_not_lua_files)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_edges_of_an_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_name_that_is_not_an_id)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_lua_file_in_no_layer_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_lua_file_of_a_layer_that_does_not_exist)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_lua_file_for_a_built_in_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=the_run_order_and_the_sources)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_run_order_holds_for_any_layers$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_script_of_a_built_in_type$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_character_disables_the_script_of_a_built_in_type$/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=no_built_in_type_ships_a_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_world_with_scripts)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_linked_scripts_directory)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_gags_game_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_replaces_player_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_line_break_is_dropped)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=hook_gags_player_line)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_changed_connected_world_stays)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_reconnect_takes_the_new_setup)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_line_break_follows_the_session)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_port_beside_a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_fake_world_with_a_rule)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_fake_world_with_no_rules)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_fake_world_with_a_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_with_no_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_new_script_and_a_removed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_reload_with_no_change_of_a_script_keeps_the_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_starts_with_a_new_state)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_world_that_is_not_connected)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_changed_script_beside_a_changed_field_after_a_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_syntax_error_in_a_changed_script)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_good_change_beside_a_bad_one)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=the_script_loads_again_after_a_fix)'`
- exit 0: `cargo nextest run -p mu-cli --test world_reload --locked -E 'test(=a_bad_script_beside_a_changed_field_after_a_reconnect)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_refuses_a_player_line)'`
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_hook_refuses_a_line_from_the_game)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a world with two changed scripts that both fail to load gives two stderr lines for that world, one per script (load_scripts makes one notice per failed script). The requirement reads 'one line on stderr for that world'; the proposal's 'one line for each world' speaks of one bad global script, so this is read as one line per failed script and not raised.
- verify: prior R-20 (log notes of a load treated as a failure): Served::swap at crates/mu-server/src/store.rs:829 now tests load.notices, which holds only the failed scripts, and a_changed_script_that_logs_at_its_load asserts the ScriptsApplied line. The defect is gone.
- verify: prior R-25 (wrong path for a notice beside a script with no function): load_scripts at crates/mu-server/src/store.rs:860 now filters by host.failed(), and a_bad_script_after_a_script_with_no_function asserts the one notice path scripts/global/b.lua. The defect is gone.
- verify: All 17 verification runs exited 0, including cargo nextest run -p mu-cli --test world_reload --locked, which runs every test cited in this batch. All 21 tasks are done in apply.json.
- verify: unlisted-edge: a script that calls error('bad', 0), or that raises a value that is not a string, gives a held-line note with no line number, because the host prints only the Lua message (lua.rs line 418). The requirement 'A Lua error holds the line' asks for the line number, and D8 says the note holds the message of Lua with its line number. No scenario or Not covered entry names this input.
- verify: The held-line note for a numeric result says 'returned a integer', because outcome() uses value.type_name() and not kind_of(), which maps Integer to 'number' (lua.rs lines 409-411). Luau has no integer type. No scenario pins this text.
- verify: All verification runs exited 0. Tasks 1.1 to 7.3 are done in apply.json.
- verify: mlua 0.12.3 sets __metatable on userdata metatables (src/util/userdata.rs line 44), so the Refusal metatable is closed as D5 says.
- verify: unlisted-edge: print of a number that is not an integer of i64 goes through Rust f64 Display (for example 1e20 prints 100000000000000000000 and 0/0 prints NaN), while mu.log.info coerces it as Lua does (1e+20, nan). The fix of ver-1 removes this difference too. Not verified by a run.
- verify: The log notes over the rate call rate_drop only and not dropped("rate"), which counts mu.commands.dropped for a command. D9 states rate_drop alone, and a log line is no command, so no finding.
- verify: All 21 tasks of apply.json are done. The verification runs that cover this batch (lua::, scripts, world_input, world_reload) all exited 0.
- verify: The session side of each Lua kind is proved in the engine test with a test Hook, and the LuaHost side (which NoteKind each failure gives) in the unit tests of lua.rs. Both halves meet at Session::notes, which passes kind.name() to script_error; the engine test compares with literal kind strings, so a wrong mapping of NoteKind::name or a lua-slow counted as lua-limit fails it.
- verify: A call stopped by the time limit of 1 second also gives lua-limit (lua.rs outcome, over_time). This requirement names only the step and the memory limit for lua-limit; the time stop is graded with the limit requirements of another batch.
- verify: The ids c, g, o and t of the scenario The run order and the sources are also in byte order, so the CLI test alone does not tell a sort by rank from a sort by id. The proptest the_run_order_holds_for_any_layers covers the rank order, so the row stays covered.
- verify: Prior row R-27 (built_in_types_hold_only_quirks compares the scripts with the default) is deferred and is not raised again: at head every built-in type has an empty list of scripts, so the scenario holds.
- verify: No task of tasks.md names the requirement 'A remove deletes the scripts of the character' in its Covers list, and the requirement map gives it D2 alone, which does not mention a remove. The code and the tests exist at head, and the tests of crates/mu-cli/tests/world_edit.rs ran in 'mise run check' (cargo nextest run --workspace), which exited 0.
- verify: The three older scenarios of 'A changed world takes its settings at the next connect' are covered by tests of crates/mu-core/tests/portal.rs that call Portal::replace and Portal::line_break directly, not mu config reload and ListWorlds. The reload path of the requirement is exercised by a_new_port_beside_a_changed_script. These tests ran in the passing run of mise run check.
- verify: The rule 'The hooks after it SHALL NOT run on that line' of 'A hook can refuse a player line' is in no scenario. run_hooks in crates/mu-core/src/script.rs breaks at a refusal, and a_refusal_ends_the_run in lua.rs tests this for the scripts of one LuaHost. No session test puts two Hook values on one world for a refusal.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: The fields of the world"],"stdout is the line `alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria`"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D5 builds mu.world.types from ResolvedWorld, but ResolvedWorld holds no type chain at head, and no decision adds one. The resolver drops the chain after the merge. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: Each level in the dry run"],"stderr holds five lines, and each one holds `a`, its level and `t`"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.75 | A Note has only a kind and a text, and both warn and error give the kind lua-log. So the dry run cannot print the level warn or error that the scenario asks for. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Scenario: A file of bytecode"],"stderr names `scripts/global/bin.lua`"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.81 | Several load scenarios need the path of the script on stderr, but D12 prints the id, and no decision says that a lua-load note holds the path. The Lua message of a refused binary chunk or of a hook stop carries no chunk name. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The decision page for Lua and the guide for the configuration describe all of this."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? suggestion 0.64 | An item of What Changes asks for documentation pages that no requirement carries. D13 and tasks 2.4, 4.2, 5.2 and 6.3 produce the pages, and the project context says that no test reads a documentation page. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Scenario: A syntax error in a script"],"the exit status is 1"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D10 says config_verb.rs already exits with 1 for each failure. At head it prints failures but exits with 1 only when notices is not empty, so a script that does not load at a reload exits 0. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A built-in type holds scripts in the binary"],"`resolve` takes its layers as an argument, so a test gives it a built-in layer with a script."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | D4 says a test can give resolve a built-in layer because resolve takes its layers as an argument. At head resolve reads the built-in layers itself, and refuses a given type layer with the name of a built-in type. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q1: Where does the Lua file of a script live, and what names it?"],"The server takes each Lua file of a directory in the sort order of the file names, as the usual drop-in directories do."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Clarify Q1 and the proposal order scripts by file name, but D3 and the spec sort by the bytes of the id. The two differ when an id is a prefix followed by '-': a.lua runs after a-x.lua by file name, before it by id. No reason is recorded. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Risks / Trade-offs"],"Invariant I3 has a test for each path that Lua 5.4 gives: `pcall`, `xpcall` with a handler, `__close` and `__gc`."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The design relies on the count hook to stop a __gc method, but Lua 5.4 turns hooks off while it runs a finalizer (lgc.c GCTM sets allowhook to 0). An endless loop in __gc then never returns and blocks the session. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D12: `mu world input`"],"It does not apply the `line_break` of the world, and it has no rate limit. Both belong to the session."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The dry run prints a string result that holds LF as lines the game gets, while the session drops that line with a line-break error. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"It also puts one in a `__close` method and in a `__gc` method."] | duplicate | R-8 |  |  |  | Lua 5.4 turns debug hooks off inside a __gc finalizer, so the count hook cannot stop an endless loop there and I3 cannot hold. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: The input function decides what the game gets"],"IF it returns any other value, THEN the server SHALL treat the call as a Lua error."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | No test passes `true`, the other side of the `false` drop, so a host that drops on any boolean passes every planned test. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: A script knows its world and the origin of a line"],"The input function SHALL get the line and its origin: `player`, `script` or `system`."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Only the origin `player` is tested, and only through the dry run, which hard-codes it. A session that passes `player` for a handler line passes every planned test. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/lua-scripts/spec.md","Scenario: A call under the limit"],"runs a loop of 1000 steps in its input function"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The test below the instruction limit runs 1000 steps, deep inside the range of 1,000,000. No test sits near the limit or runs two scripts on one line. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The load, and the swap at a reload"],"`Request::Replace` of the same reload carries the hooks that are good at that time."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | No test sends a line after a reconnect that follows a reload with a field change. The Change path rebuilds the setup, so the pending Settings can take a host other than the served one. |
| R-15 | 1 | 3 | should-fix | in-change | unmet-requirement | ["path","crates/mu-cli/tests/world_config.rs",1143] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The one test of a rule and a script with one id uses the `[[scripts]]` array, which becomes an unknown field. No task plans that check again with a Lua file. |
| R-16 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/lua-scripts/spec.md","Requirement: Each script has its own global names"],"A global name that one script sets SHALL NOT be visible in another script of the same world."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | getmetatable is allowed and the metatable of an environment reads from the shared base table. A script can write a name there that each other script then sees. |
| R-17 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Scenario: Each kind of a Lua script error"],"a slow call gives the kind `lua-slow`"] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | Task 4.2 must prove that a slow call gives the kind lua-slow in an engine test, but the timer is private and no real slow call is planned. The task names no step that makes the note. |
| R-18 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`Timer` and `Stopwatch` follow `Guard` and `Watch` in `crates/mu-core/src/rules.rs`, with the same limit of 250 ms."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  |  | The design adds a second 250 ms slow-call limit and a second timing seam (Timer/Stopwatch) beside the existing SLOW_MATCH and Guard/Watch, so the two limits can drift apart. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: A reload reports a script that does not load"],"IF a script of a world does not load at a reload, THEN the command SHALL print one line on stderr for that world."] | resolved | resolved in round 3 from fixed 4b3ada1fa3b51a645ed76637d279d150e549a642 | 1 |  | severity? should-fix 0.69 | A world that a reload adds with a script that does not load can take the path of a start, which leaves the script out with no stderr line and an exit status of 0. |
| R-20 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",1090] | resolved | resolved in round 4 from fixed 8d8c002e0a73d05b45c20ebc2770bcea87c00eb5 | 3 |  |  | ver-1.1: swap_scripts treats any note of a load as a failure, and LuaHost::load returns a log note for each print or mu.log call at the top of a script. So a good changed script that logs at its load is not swapped: the session keeps the old scripts, the reload prints no 'scripts changed, applied' line, no notice is added and the exit status is 0. Each later reload repeats this, because the store keeps the old served scripts.; ver-3.1: swap_scripts treats any note of a load as a failed load, but LuaHost::load also returns the log notes of a load (D9). A changed script that calls print or mu.log at its top level loads, yet the reload keeps the old scripts, prints no line and exits 0.; ver-6.1: At a reload, swap_scripts treats any note of the load as a failure. A load also gives a log note for each mu.log or print call at the top level of a script (D9). So a changed script that logs at its load and loads fine is never swapped in: the session keeps the old scripts, the reload prints no ScriptsApplied line and no notice, and exits 0. The successful swap also drops the log notes of the load. |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 2a6b23ec91d04b54938bfa29eb350905dfc4fd8e | 3 |  |  | Task 7.2 is not done: apply.json lists it with done false. |
| R-22 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed 2a6b23ec91d04b54938bfa29eb350905dfc4fd8e | 3 |  | severity? should-fix 0.71 | Task 7.3 is not done: apply.json lists it with done false, although the controller's run of mise run check exited 0. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"- [ ] 7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 2a6b23ec91d04b54938bfa29eb350905dfc4fd8e | 3 |  |  | Task 7.2 is not done: apply.json lists it with done false, and its step is a suite review, not this review or the archive. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Reviews and the whole check"],"- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | resolved | resolved in round 4 from fixed 2a6b23ec91d04b54938bfa29eb350905dfc4fd8e | 3 |  | severity? should-fix 0.63 | Task 7.3 is not done: apply.json lists it with done false. The controller's run of mise run check exited 0, but the box is open. |
| R-25 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/store.rs",837] | resolved | resolved in round 4 from fixed 8d8c002e0a73d05b45c20ebc2770bcea87c00eb5 | 3 |  |  | ver-1.2: load_scripts zips every script that the host does not hold with the error texts. A script that loads but registers no input function is not held either, so when it runs before a failed script, the notice of the failure gets the path of the good script. The API sends that wrong path to the client; only the text, which carries the right path, is correct.; ver-3.2: load_scripts counts a script with no input function as failed, because holds sees only scripts with a function, and then zips that list with the error texts. A no-function script that runs before a bad one gets the notice, with its own path and the error of the bad script.; ver-6.2: load_scripts pairs each script that the host does not hold with the error texts by position. A script with no input function loads with no note but is not held, so beside a bad script it takes the first error text: the notice names the wrong path, and the bad script gets no notice. |
| R-26 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"Each kind of a Lua script error: crates/mu-cli/tests/telemetry_engine.rs: each_kind_of_a_lua_script_error; crates/mu-core/src/lua.rs: a_lua_error_holds_the_line, a_call_over_the_memory_limit_holds_the"] | refuted | load_error_of is a test helper in crates/mu-core/src/lua.rs and not a test, so its run collected no test. Each test that the row names passes. |  | operator override |  | covered row 'Each kind of a Lua script error' failed its verification run |
| R-27 | 4 | 4 | should-fix | in-change | next-change | ["path","crates/mu-core/tests/world_config.rs",302] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/383; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The test of the scenario 'Each built-in type reads as quirks' compares every field of a built-in layer but the quirks with the default, scripts included. The requirement says a built-in type can hold scripts, so the first built-in script that #370 ships fails this test. |
| R-28 | 5 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/lua.rs",606] | fixed | ed53c031c0407e86dc60f1f34aa6c7fadb0172d2 | 5 |  | severity? should-fix 0.61 | print converts each value with mlua Value::to_string, which fails on a Lua string that is not UTF-8. So print('\\255'), or print of line:sub(1, 1) on a line that starts with a character of 2 bytes, raises an error: the line is held with a lua-error note. mu.log.info with the same text cuts it with from_utf8_lossy and the line goes on. The requirement says print does what mu.log.info does, and that a log call does not change what the line does. No Not covered item lists this input, and no test passes print a text that is not UTF-8. |
| R-29 | 5 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-core/src/world/snapshot.rs",222] | fixed | baca645a6f8060a9903aaf4c7e1c83bc50c92007 | 5 |  |  | A dangling link under scripts is not ignored, whatever its name. Walker::link keeps the metadata error with no check of kept, so the Emacs lock file .#a.lua, which is a link to nothing, becomes an Error entry. WorldLoad::of then sets bad_global and drops every world, and DirSnapshot::layers fails, so mu world list and show exit 1 while the owner edits a global script. The test writes .#a.lua as a regular file, so it does not catch this. |
| R-30 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-core/src/lua.rs",1024] | fixed | 139b1bd6608989adb4f0e552c898f7b647384f4d | 5 |  |  | bytecode_fails_the_load checks only that the load note starts with the path. load_script refuses non-UTF-8 text before the chunk mode is applied, and compiled Luau bytecode that uses GETIMPORT almost certainly has bytes of 0x80 and above, so the note is probably 'the file is not UTF-8'. If set_mode(ChunkMode::Text) were removed, this test would still pass. The dry-run test a_file_of_bytecode uses a short fixture that fails both as source text and as bytecode, so it cannot tell either. No test shows that Text mode is what refuses bytecode. |

## Reviewed files

| path | content |
|---|---|
| .config/nextest.toml | f7556e415ef4f20469f8625513d157e422316843 |
| Cargo.lock | f1606678e0a42df4c9bcf27e452f5171f00405b9 |
| Cargo.toml | b3ad18190340e71e7f36e5cd425b4fc80ec095be |
| crates/mu-cli/src/config_verb.rs | e5061f410a3b0573f733142e249baa1ba4d1e82f |
| crates/mu-cli/src/server.rs | c827f89b9448037991c1d30df2e71c87bd6e158d |
| crates/mu-cli/src/world.rs | 0c5c2261fc2726eac0b8a8ba1cd6e610409857cb |
| crates/mu-cli/tests/fixtures/base/Cargo.toml | b8d561f40b5747ba121c3495b7a1fba6406ecd5a |
| crates/mu-cli/tests/support/mod.rs | c1caf3cf1dbee6ae7d2663756daba5e6949ce916 |
| crates/mu-cli/tests/telemetry_engine.rs | 23c72839c9a7c2ae7a97cb6c2864f22dcd63ab7c |
| crates/mu-cli/tests/workspace_boundary.rs | 7ed16f3f3641119f7974fd4d09059f318bb55751 |
| crates/mu-cli/tests/world_config.rs | e18ab4a988e8826e49c636197747af295a40edad |
| crates/mu-cli/tests/world_edit.rs | 0866637b7fbb38998ef0ec46989df34fba2d5791 |
| crates/mu-cli/tests/world_input.rs | ef64a0041a49a46b2fc662602c5cbfd0ec7f6860 |
| crates/mu-cli/tests/world_reload.rs | c8b2dba4dad5a8d4f22776360206a7581cfb0fe7 |
| crates/mu-client/src/lib.rs | 607a662ede2fb2ad0ac246653900e770fd88d62b |
| crates/mu-core/Cargo.toml | b46f7a364cef57b31b3f4fa90032ae4465dbeac0 |
| crates/mu-core/src/lib.rs | 5ccdda6b6558ce949ba6a9d3df9dda5e1127e5e4 |
| crates/mu-core/src/lua.rs | bc4ff1bde37c98e1388ef2af0ced565c86d75839 |
| crates/mu-core/src/portal.rs | 869add2e025d82bab166b11193a8e49d419f6224 |
| crates/mu-core/src/registry.rs | 6eb5875d4ea8fa1826ff35f76024432adfe667df |
| crates/mu-core/src/rules.rs | 4916a461ab23868dff0d388f85e598a4acf14359 |
| crates/mu-core/src/script.rs | abcb9ba44f1e6866a6567c2537bf64e6bac6366e |
| crates/mu-core/src/session.rs | 4d100a6f738e516323396d04062ce8d8f63a9f9d |
| crates/mu-core/src/world/builtin.rs | 67133090b5ec74f2d8fa61d441c3f8367ce8b548 |
| crates/mu-core/src/world/check.rs | 7a90ae571d1b758af11f1b82b0560cb13c43a29f |
| crates/mu-core/src/world/dir.rs | d42f0175fabf479513e5ec367bd8c85a12e55498 |
| crates/mu-core/src/world/layer.rs | f5c71a41ec871c661968b6a0bf3ba8a948b27761 |
| crates/mu-core/src/world/mod.rs | 7288c97eda4d6565a3f1facc0daa11f15fc79826 |
| crates/mu-core/src/world/new_files.rs | 2632bc9f42bd8f3ac60f3226f0762cbf3609d070 |
| crates/mu-core/src/world/resolve.rs | 4335381424942657d64cf05b55b240c6b7209fb9 |
| crates/mu-core/src/world/snapshot.rs | c377f4173750eb4f6982373450d84ff58a8f9768 |
| crates/mu-core/tests/hook_contract.rs | 152c8b7e2d8aa045728f67ca6040da9e95e0993a |
| crates/mu-core/tests/scripts.rs | 355b9c55629a6e5676a2003461869d07d60af86f |
| crates/mu-core/tests/support/mod.rs | 43f24da95f8822bb097bb3350e5e265000dc2969 |
| crates/mu-core/tests/world_config.rs | c6135f1172d5f4411c9a51fa482dd69f9a14d738 |
| crates/mu-proto/proto/mu/v1/portal.proto | e9ba715da5dbf4e18cbb8954fa8d8b388f8aef8b |
| crates/mu-server/src/host.rs | 2b577c54d2998c66055ca6e6f0bc2419e195dae9 |
| crates/mu-server/src/service.rs | a132c569b8bde5ef18e1377c2691cb299e473829 |
| crates/mu-server/src/store.rs | d3d12e369695e5f587b5e0d42dfaefa2c69720e2 |
| crates/mu-server/src/store/worlds.rs | 0d4f6bd101d9377b825521feefb9d41e03dad44c |
| docs/src/content/docs/architecture/server-and-clients.mdx | 0888bfab589431515aaed58e5e65ecc067f34194 |
| docs/src/content/docs/decisions/lua-scripting.md | bc937635c8ef570fc69fb6fc98677f486363ab4a |
| docs/src/content/docs/decisions/telemetry.md | 7cd54f41da4f4e8a6e00e9f43a41aa31bfae7d30 |
| docs/src/content/docs/decisions/world-type-profiles.md | 99ef064d545cfae8ddc3160bc240148a2c9249c2 |
| docs/src/content/docs/guides/configuration.md | e25564d7a2b8b84ee9d1b6098ea83c0890b7005d |
| openspec/changes/lua-input-hooks/.openspec.yaml | a4747f2907ce69e61344156d80bfe5c897837751 |
| openspec/changes/lua-input-hooks/clarify.md | cd6f9ea45ac3292ecce16de70bdd4d1b6ee7d179 |
| openspec/changes/lua-input-hooks/design.md | e988f2cdfc9194590fe8e2b078d0fcf2f1137dbe |
| openspec/changes/lua-input-hooks/proposal.md | a43a4c8304428793512bea51c524bf2f1c85e9b2 |
| openspec/changes/lua-input-hooks/specs/config-store/spec.md | 5800c6e0d3772e9b544943cf5bcded4163495729 |
| openspec/changes/lua-input-hooks/specs/lua-scripts/spec.md | 44ecef968309cc48837db58ffc8e2bfb46bba17b |
| openspec/changes/lua-input-hooks/specs/telemetry/spec.md | 6b725fa778d6abf7d6614c12269cf95f8de1ca5a |
| openspec/changes/lua-input-hooks/specs/world-config/spec.md | 77e2c961fa41e684bef2f4cf5226ecf9261aae59 |
| openspec/changes/lua-input-hooks/specs/world-editing/spec.md | 53526c45f49c32f95ce6a0562c890a3784304b97 |
| openspec/changes/lua-input-hooks/specs/world-sessions/spec.md | fd5977d5b2693c5e75e605688e90f4b1f0f21419 |
| openspec/changes/lua-input-hooks/tasks.md | sha256:3ee4e76523e19e6df1cde94fcf36f42e7230e4d2a28a97a83251590defad70d8 |
| openspec/review.json | absent |

## Plan review (2026-12-09)

Verdict approve at head 62b8ed55b0b44d1cd21afe981559342cafb35b7a.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
