---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-01T12:33:00+00:00
head: a49ee8a3f973cb29945138b7179875d612c0b2c6
round: 11
next_id: 40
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
| R-39 | verify | should-fix | in-change | D4 says the key event goes with Action::Complete into its handler, which gives it to the editor when no command is found. At head Action::Complete carries no key, and its handler act_completion ignores the result of complete. The fallback lives in on_input_key, which matches the entry name string "complete". So the Action::Complete path (any caller other than a key, such as a run from the palette) has no fallback, and design.md records no deviation. | design.md > D4: `complete` and `complete-next` are entries with a fallback — "So the key event goes with the action into its handler." | Either record in D4 that the fallback lives in on_input_key and is keyed on the entry name, or give Action::Complete the key event and move the fallback into its handler so both paths share it. |  |  | drift |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/248 |
| R-10 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/248 |
| R-15 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/248 |
| R-17 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/248 |
| R-18 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/248 |
| R-21 | blocker | accepted | Tasks 7.1 and 7.2 run after this implementation review by the workflow order, so they cannot be done before it passes; they are done before the PR. |  |
| R-22 | blocker | accepted | Tasks 7.1 and 7.2 run after this implementation review by the workflow order, so they cannot be done before it passes; they are done before the PR. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 029ae230859720a6834546d3791b1fb4952a10ac | e6b40bfe914068e5706bcdb0748148944757298b548dc363967fa9ae537e7b3a | c05285f22fdf | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | f8d4300d92e2205ab373e1fd7aa9c0ae70c63316 | d897e658f947e12d48f06672be5ba1b85c7dc121874d461517c254dceae8f52e | 483a75380817 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 325007dc8160825092c4b348278f0b6852335d5a | fc9d59b1f0400df7b8297d46f9c918b73d4c433154e742a9a2ac855b95e923de | d87e30d88765 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 29bedc830b86eef05eeceff64df5bd54c86176ae | 210211dab787ad91d30dc64511e096ae8b4c422ab485ef7d3744d94cde0b4bec | f0dcffe3d5d7 | changes-requested | 9 | 0 | 0 | 15 |  |
| 5 | implementation | retry | e10b14f9f9d095475729e55bc3b7c046307f3fdd | a1ec9e4db8f59ee866250e40429c3dd24552aaa4d0aa46c71d76cece03687f94 | f0dcffe3d5d7 | approve | 0 | 0 | 0 | 7 |  |
| 6 | implementation | pass | 30e52180d5cf26ab92de23b150663f22124aff49 | 2e742f992051c90b87f3be3fbfdfe501f9b22ecd9d21f0d8a3ed7cb3c690b47b | 075b68050560 | changes-requested | 2 | 0 | 0 | 0 |  |
| 7 | implementation | retry | c7af23220d4754707a5b654511c4a7bee7cd42a2 | 2e742f992051c90b87f3be3fbfdfe501f9b22ecd9d21f0d8a3ed7cb3c690b47b | 075b68050560 | approve | 0 | 0 | 0 | 2 |  |
| 8 | implementation | pass | 0be2bc2ebc94f31f06c25dd60dfa3f9545b52bd7 | 1e79a359f50359059a654da48643fb847f93486d072a23f0752b63789b61c151 | 221d351ff806 | changes-requested | 4 | 0 | 0 | 0 |  |
| 9 | implementation | pass | 6c777ce89859da1ec55dd30f02fc4a3dbe77a2a3 | 1ec5eb3ef7e10dbd0a1daf58ebafbd482afeb517a22fdfeaa8a4e38632cecd20 | b7971618e477 | changes-requested | 3 | 0 | 0 | 4 |  |
| 10 | implementation | retry | 7dbd7f4ac6c24e4904332544d4a4bea78da18bbe | 1ec5eb3ef7e10dbd0a1daf58ebafbd482afeb517a22fdfeaa8a4e38632cecd20 | b7971618e477 | approve | 0 | 0 | 0 | 3 |  |
| 11 | implementation | pass | a49ee8a3f973cb29945138b7179875d612c0b2c6 | df3595d6d59f3efff5a0e9b87e2b71ef401f48cec35a5b035121c4f4a88a57d5 | b7971618e477 | approve-with-notes | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:398 — "if !entry.contexts.has(context) {"; crates/mu-config/src/layer.rs:220 — ""{key} is no key context: the only tables in keys are modal and completion""; crates/mu-server/src/store.rs:369 — "format!("{}: {}", context.path(&error.key), error.reason)"; crates/mu-cli/tests/config_store.rs:418 — "&["clients/global.toml", "ctrl+n", "focus-next"],"; crates/mu-cli/tests/config_store.rs:427 — "&["clients/global.toml", "alt+x", "modal-run"],"; crates/mu-cli/tests/config_store.rs:434 — "stderr_has(&show_dir(&dir).await, &["clients/global.toml", "arrange"]);" |  | 11 |
| The keys table holds the panes context | MET | crates/mu-config/src/entries.rs:63 — "\| (Self::Both, KeyContext::Panes \| KeyContext::Modal)"; crates/mu-config/src/layer.rs:213 — "KeyValue::Table(table) if key == COMPLETION_TABLE => {"; crates/mu-cli/tests/client.rs:3986 — "rows.iter().any(\|row\| row.contains("╭Commands"))" |  | 11 |
| The table keys.completion binds the keys of the completion menu | MET | crates/mu-config/src/entries.rs:68 — "KeyContext::Modal \| KeyContext::Completion"; crates/mu-server/src/store.rs:632 — "completion_bindings: keys.completion.into_iter().collect(),"; crates/mu-tui/src/config.rs:80 — "KeyContext::Completion => self.completion_keymap = keymap,"; crates/mu-tui/src/update.rs:688 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/src/keymap.rs:323 — "Binding::None if context == KeyContext::Completion => keymap.unbind(chord),"; crates/mu-cli/tests/client.rs:4218 — ".kind("beta/bryn", EventKind::EVENT_KIND_DISCONNECTED, 0)"; crates/mu-cli/tests/config_store.rs:391 — "let line = "\\n\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml\\n";" |  | 11 |
| A bad binding of a completion key makes its layer bad | MET | crates/mu-config/src/layer.rs:407 — ""{value} does not run in the completion menu: keys.completion binds modal-up, modal-down, modal-run, modal-close, modal-"; crates/mu-server/src/store.rs:375 — "let bindings = check_keys(context, table).map_err(\|error\| notice_of(error, context))?;"; crates/mu-cli/tests/config_store.rs:406 — "&["clients/global.toml", "home", "modal-top"]," |  | 11 |
| A modal draws over the panes and moves none | MET | crates/mu-tui/src/view.rs:219 — "if open.menu().is_some() {"; crates/mu-tui/src/view.rs:365 — "frame.render_widget(Clear, area);"; crates/mu-tui/src/view.rs:234 — "crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);"; crates/mu-tui/tests/app.rs:5649 — ".any(\|at\| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));"; crates/mu-tui/tests/app.rs:4324 — "before_rects == after_rects && moved.is_empty() && !area.is_empty(),"; crates/mu-cli/tests/client.rs:3850 — "rows.iter().any(\|row\| row.contains("You say, \\"later\\""))" |  | 11 |
| The content of a modal gives its size | MET | crates/mu-tui/src/completion.rs:351 — ".chain([self.title.width()])"; crates/mu-tui/src/modal.rs:179 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/tests/app.rs:5685 — "assert_eq!(area.width, 11);"; crates/mu-tui/tests/app.rs:4349 — "("╭", "╯")"; crates/mu-tui/tests/app.rs:4364 — "corner.is_some_and(\|(x, y)\| x < 50 - 2 && y < 14 - 1)," |  | 11 |
| A modal has its own key context | MET | crates/mu-tui/src/update.rs:627 — "model.modal_keymap.get(&key)"; crates/mu-tui/src/update.rs:662 — "if let Some(c) = printable(&key)"; crates/mu-tui/tests/update.rs:2575 — "(true, vec![], "> xyzpasted", "draft")"; crates/mu-cli/tests/client.rs:3877 — "assert_eq!(event.text, "draft");"; crates/mu-tui/tests/update.rs:2587 — "(true, Some("alpha/aria"))" |  | 11 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/view.rs:164 — "(editor.x, rule.unwrap_or(editor.y))"; crates/mu-tui/src/modal.rs:255 — ".min(screen.width);"; crates/mu-tui/src/modal.rs:262 — "x: x.min(screen.right() - width).max(screen.x),"; crates/mu-tui/tests/app.rs:5605 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5619 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:6018 — "assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");"; crates/mu-tui/tests/app.rs:5630 — "assert_eq!((area.x, area.right()), (0, 10));" |  | 11 |
| The completion menu needs room above the editor | MET | crates/mu-tui/src/update.rs:731 — "if area.width < 3 \|\| area.height < 3 {"; crates/mu-tui/tests/app.rs:5992 — "assert!(app.modal().is_none());" |  | 11 |
| The completion menu has its own key context | MET | crates/mu-tui/src/update.rs:688 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/src/update.rs:691 — "if printable(&key).is_some() {"; crates/mu-tui/src/update.rs:703 — "on_input_key(model, key)"; crates/mu-tui/tests/app.rs:5776 — "("/disc".to_owned(), true)"; crates/mu-tui/tests/app.rs:5790 — "(true, "/disxc".to_owned())"; crates/mu-tui/tests/app.rs:5808 — "assert_eq!(after_up(true), after_up(false));" |  | 11 |
| The default keys of the completion context | MET | crates/mu-tui/src/keymap.rs:255 — "(Chord::plain(KeyCode::Tab), "modal-down"),"; crates/mu-tui/src/keymap.rs:259 — "(Self::ctrl_space(), "modal-close"),"; crates/mu-tui/tests/keymap.rs:312 — "assert!(same_pairs(&tables[2], &completion), "{:?}", tables[2]);"; crates/mu-tui/tests/app.rs:5820 — "assert_eq!((after_tab, menu_selected(&app)), (Some(1), Some(0)));"; crates/mu-tui/tests/app.rs:5832 — "(true, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:1769 — "Some(before)" |  | 11 |
| The ghost text has a style | MET | crates/mu-config/src/theme.rs:464 — "(Part::CompletionGhost, style("#5c6370", false, false)),"; crates/mu-tui/src/view.rs:639 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/src/editor.rs:102 — "buffer.set_stringn(x, cursor.y, cut, room, style);"; crates/mu-cli/tests/config_store.rs:1453 — "let line = "theme.completion-ghost.fg = \\"#5c6370\\" # default";"; crates/mu-tui/tests/app.rs:5345 — "assert_eq!(looks(&cells[5..]), vec![(Color::Red, Modifier::empty()); 6]);"; crates/mu-config/tests/theme.rs:151 — "Part::CompletionGhost," |  | 11 |
| Completion offers names and then values | MET | crates/mu-tui/src/completion.rs:116 — "!entry.edits && entry.runs_in(mu_config::KeyContext::Panes)"; crates/mu-tui/src/completion.rs:137 — ".map_or_else(Vec::new, \|arg\| candidates(model, arg.kind)),"; crates/mu-tui/src/entry_view.rs:685 — "!same_text(filter, texts[*place]),"; crates/mu-tui/tests/app.rs:5591 — "assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));"; crates/mu-tui/tests/app.rs:5105 — "assert_eq!(app.input(), "/pane-hide scratch");"; crates/mu-tui/tests/app.rs:5891 — "assert_eq!(app.input(), "/focus ");"; crates/mu-cli/tests/client.rs:4110 — "client.send(b"/disconnect be\\t\\r");"; crates/mu-tui/tests/app.rs:5712 — "(Vec::new(), true, "/disconnect ".to_owned())" |  | 11 |
| The ghost text shows the best match | MET | crates/mu-tui/src/completion.rs:47 — ".map_or_else(\|\| format!(" \\u{2192} {text}"), str::to_owned);"; crates/mu-tui/src/view.rs:639 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/src/view.rs:644 — "state.draw_ghost(frame.buffer_mut(), back, &text, style);"; crates/mu-tui/tests/app.rs:5317 — "("/disconnect", vec![ghost_fg(); 6], 5, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5325 — "assert_eq!(editor_row(&mut app), "/fon \\u{2192} focus-next");"; crates/mu-tui/tests/app.rs:5332 — "assert_eq!(editor_row(&mut app), "/focus beta/bryn");" |  | 11 |
| The ghost text waits for a pause | MET | crates/mu-tui/src/completion.rs:19 — "const GHOST_WORD: usize = 2;"; crates/mu-tui/src/update.rs:753 — "if crate::completion::wants_ghost(model) {"; crates/mu-tui/src/completion.rs:192 — "if model.completion.generation != generation {"; crates/mu-tui/src/update.rs:594 — "edited(model)"; crates/mu-tui/tests/app.rs:5063 — "assert_eq!(after, std::time::Duration::from_millis(250));"; crates/mu-tui/tests/app.rs:5220 — "assert_eq!(type_for_ghost(&mut app, "/d"), None);"; crates/mu-tui/tests/app.rs:5296 — "("/disco", "/disconnect")"; crates/mu-tui/tests/app.rs:5230 — "assert_eq!(editor_row(&mut app), "/disco");" |  | 11 |
| No ghost text outside a command | MET | crates/mu-tui/src/completion.rs:161 — "let [line] = area.lines() else {"; crates/mu-tui/src/completion.rs:177 — "if cursor != text.len() {"; crates/mu-tui/src/completion.rs:186 — "matches_at_end(model, GHOST_WORD).is_some_and(\|found\| !found.texts.is_empty())"; crates/mu-tui/tests/app.rs:5247 — "assert_eq!(editor_row(&mut app), "look");"; crates/mu-tui/tests/app.rs:5256 — "assert_eq!(editor_row(&mut app), "/disc");"; crates/mu-tui/tests/app.rs:5264 — "assert_eq!(editor_row(&mut app), "/quit no");"; crates/mu-tui/tests/app.rs:5273 — "assert_eq!(support::block_rows(&mut app, &id), ["x", "/disc"]);" |  | 11 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:423 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/view.rs:659 — "let (after_name, hint) = crate::completion::hint(&text, cursor)?;"; crates/mu-tui/src/editor.rs:101 — "let (cut, _) = self.caps.profile.cut(text, room, false);"; crates/mu-tui/tests/app.rs:5433 — ""/focus <world>  give the focus to a world","; crates/mu-tui/tests/app.rs:5446 — ""/connect [world]  connect a world, the world in focus by default""; crates/mu-tui/tests/app.rs:5464 — "assert_eq!(editor_row(&mut app), "/focus b");"; crates/mu-tui/tests/app.rs:5475 — "assert_eq!(row, "/connect [world]  connect a wo");"; crates/mu-tui/tests/app.rs:5483 — "assert_eq!(app.input(), "/quit");" |  | 11 |
| Complete accepts the best match | MET | crates/mu-tui/src/completion.rs:102 — "&& EntryId::named(text).is_some_and(\|id\| id.entry().arg.is_some());"; crates/mu-tui/src/completion.rs:139 — "let texts = if word.text.is_empty() {"; crates/mu-tui/src/completion.rs:243 — "let Some(replacement) = found.replacement(index) else {"; crates/mu-tui/tests/app.rs:5121 — "assert_eq!(app.input(), "/disconnect ");"; crates/mu-tui/tests/app.rs:5170 — "assert_eq!(undone, ["/fon", "/disc"]);"; crates/mu-tui/tests/app.rs:5129 — "assert_eq!(app.input(), "/focus alpha/aria");"; crates/mu-cli/tests/client.rs:4149 — "assert_eq!(event.text, "hello");" |  | 11 |
| Tab outside a command keeps its old effect | MET | crates/mu-tui/src/completion.rs:127 — "if word.name.is_empty() {"; crates/mu-tui/src/update.rs:644 — "model.pose().textarea().input(input_key(key));"; crates/mu-tui/tests/app.rs:5155 — "assert_eq!(app.input(), "/   ");"; crates/mu-tui/tests/app.rs:5147 — "assert_eq!(app.input(), "a   b");" |  | 11 |
| Complete-next cycles the ghost text | MET | crates/mu-tui/src/completion.rs:213 — "model.completion.shown = (model.completion.shown + 1) % matches.texts.len();"; crates/mu-tui/src/completion.rs:207 — "model.completion.matches = matches_at_end(model, 0);"; crates/mu-tui/src/update.rs:633 — "if model.modal.is_some() \|\| ["complete-next", "undo", "redo"].contains(&name) {"; crates/mu-tui/tests/app.rs:5398 — "("/focus a \\u{2192} beta/bryn", "/focus beta/bryn".to_owned())"; crates/mu-tui/tests/app.rs:5417 — ""/focus alpha/aria","; crates/mu-tui/tests/app.rs:5901 — "assert_eq!(editor_row(&mut app), "/focus a \\u{2192} beta/bryn");" |  | 11 |
| The completion menu lists the matches | MET | crates/mu-tui/src/completion.rs:292 — "matches.texts.truncate(MENU_ROWS);"; crates/mu-tui/src/completion.rs:385 — "return "command".to_owned();"; crates/mu-tui/src/view.rs:356 — "vec![Line::raw(crate::completion::NO_MATCH)]"; crates/mu-tui/tests/app.rs:5540 — "Some("command")"; crates/mu-tui/tests/app.rs:5560 — "Some("world"),"; crates/mu-tui/tests/app.rs:6001 — "assert!(app.modal().is_none());"; crates/mu-tui/tests/app.rs:5581 — "assert_eq!(menu_rows(&app).map(\|rows\| rows.len()), Some(8));" |  | 11 |
| Typing in the menu edits the command | MET | crates/mu-tui/src/update.rs:688 — "if let Some(entry) = model.completion_keymap.get_exact(&key) {"; crates/mu-tui/src/update.rs:691 — "if printable(&key).is_some() {"; crates/mu-tui/src/update.rs:700 — "if sends {"; crates/mu-tui/src/update.rs:714 — "model.modal = crate::completion::open_menu(model, anchor).map(Modal::completion);"; crates/mu-tui/src/update.rs:1237 — "model.pose().textarea().delete_char();"; crates/mu-tui/src/update.rs:1265 — "crate::completion::replace(model, &found, index, &text, cursor);"; crates/mu-tui/tests/app.rs:5699 — "("/layout-u".to_owned(), Some("layout-use".to_owned()))"; crates/mu-tui/tests/app.rs:5712 — "(Vec::new(), true, "/disconnect ".to_owned())"; crates/mu-tui/tests/app.rs:5750 — "assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));"; crates/mu-tui/tests/app.rs:5763 — "(Vec::new(), true, "/disconnect".to_owned())"; crates/mu-cli/tests/client.rs:4166 — "assert!(connected(&session, "alpha/aria").await);" |  | 11 |
| The completion entries | MET | crates/mu-tui/src/registry.rs:291 — ""complete","; crates/mu-tui/src/registry.rs:305 — ""complete-menu","; crates/mu-tui/src/keymap.rs:428 — "keymap.bind(Chord::plain(KeyCode::Tab), EntryId::of("complete"));"; crates/mu-tui/src/keymap.rs:430 — "keymap.bind(Self::ctrl_space(), EntryId::of("complete-menu"));"; crates/mu-tui/tests/app.rs:1745 — "("complete", editor),"; crates/mu-cli/tests/client.rs:4182 — ".any(\|row\| support::is_warning(row) && row.contains("not a command"))"; crates/mu-cli/tests/client.rs:4195 — "client.send(b"/disc\\x1b/beta/bryn\\r");" |  | 11 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An entry of the panes in the modal table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_modal_table | covered | pass | 11 |
| A modal entry in the keys table | crates/mu-cli/tests/config_store.rs: a_modal_entry_in_the_keys_table | covered | pass | 11 |
| An unknown key context | crates/mu-cli/tests/config_store.rs: an_unknown_key_context | covered | pass | 11 |
| The palette on a key of a layer | crates/mu-cli/tests/client.rs: the_palette_on_a_key_of_a_layer | covered | pass | 11 |
| A rebound key of the menu | crates/mu-cli/tests/client.rs: a_rebound_key_of_the_menu | covered | pass | 11 |
| The source of a completion key | crates/mu-cli/tests/config_store.rs: the_source_of_a_completion_key | covered | pass | 11 |
| A modal entry that the menu does not use | crates/mu-cli/tests/config_store.rs: a_modal_entry_that_the_menu_does_not_use | covered | pass | 11 |
| The panes keep their place | crates/mu-tui/tests/app.rs: the_panes_keep_their_place | covered | pass | 11 |
| Events still show under the modal | crates/mu-cli/tests/client.rs: events_still_show_under_the_modal | covered | pass | 11 |
| The completion menu has no backdrop | crates/mu-tui/tests/app.rs: the_completion_menu_has_no_backdrop | covered | pass | 11 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 11 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 11 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 11 |
| A menu narrower than its title | crates/mu-tui/tests/app.rs: the_menu_shows_its_whole_title | covered | pass | 11 |
| Typed text does not reach the editor | crates/mu-tui/tests/update.rs: typed_text_does_not_reach_the_editor; crates/mu-cli/tests/client.rs: typed_text_does_not_reach_the_editor | covered | pass | 11 |
| An entry of the panes does nothing | crates/mu-tui/tests/update.rs: an_entry_of_the_panes_does_nothing | covered | pass | 11 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 11 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen; a_short_menu_shows_the_rows_in_view | covered | pass | 11 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 11 |
| No room above the editor | crates/mu-tui/tests/app.rs: no_menu_without_room_above_the_editor | covered | pass | 11 |
| A letter reaches the editor | crates/mu-tui/tests/app.rs: a_letter_in_the_menu_reaches_the_editor | covered | pass | 11 |
| Left closes the menu | crates/mu-tui/tests/app.rs: left_closes_the_menu | covered | pass | 11 |
| Up closes the menu | crates/mu-tui/tests/app.rs: up_closes_the_menu | covered | pass | 11 |
| Tab moves the selection of the menu | crates/mu-tui/tests/app.rs: tab_moves_the_selection_of_the_menu | covered | pass | 11 |
| Ctrl+Space closes the menu | crates/mu-tui/tests/app.rs: ctrl_space_closes_the_menu | covered | pass | 11 |
| Tab in the help does nothing | crates/mu-tui/tests/app.rs: tab_in_the_help_does_nothing | covered | pass | 11 |
| The built-in style | crates/mu-cli/tests/config_store.rs: the_ghost_text_has_a_built_in_style | covered | pass | 11 |
| A layer sets the ghost text | crates/mu-tui/tests/app.rs: a_layer_sets_the_ghost_text | covered | pass | 11 |
| Names that run as a command | crates/mu-tui/tests/app.rs: undo_is_no_completion | covered | pass | 11 |
| The values of a world argument | crates/mu-cli/tests/client.rs: tab_completes_a_world | covered | pass | 11 |
| The values of a block argument | crates/mu-tui/tests/app.rs: tab_completes_a_block_id | covered | pass | 11 |
| A whole name ranks first | crates/mu-tui/tests/app.rs: tab_takes_a_whole_name_first | covered | pass | 11 |
| A prefix ranks first | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run; crates/mu-tui/tests/update.rs: a_prefix_ranks_first | covered | pass | 11 |
| The rest of a name | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_name | covered | pass | 11 |
| A match that is not a prefix | crates/mu-tui/tests/app.rs: the_ghost_text_names_a_match_that_is_not_a_prefix | covered | pass | 11 |
| The rest of a value | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_value | covered | pass | 11 |
| Before the pause | crates/mu-tui/tests/app.rs: no_ghost_text_before_the_pause | covered | pass | 11 |
| One character | crates/mu-tui/tests/app.rs: no_ghost_text_for_one_character | covered | pass | 11 |
| A paste hides the ghost text | crates/mu-tui/tests/app.rs: a_paste_hides_the_ghost_text | covered | pass | 11 |
| A key hides the ghost text | crates/mu-tui/tests/app.rs: a_key_hides_the_ghost_text; an_old_pause_shows_nothing | covered | pass | 11 |
| Text for the game | crates/mu-tui/tests/app.rs: no_ghost_text_for_game_text | covered | pass | 11 |
| The cursor inside the text | crates/mu-tui/tests/app.rs: no_ghost_text_with_the_cursor_inside | covered | pass | 11 |
| An entry with no argument | crates/mu-tui/tests/app.rs: no_ghost_text_for_an_entry_with_no_argument | covered | pass | 11 |
| Several lines | crates/mu-tui/tests/app.rs: no_ghost_text_on_several_lines | covered | pass | 11 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 11 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 11 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 11 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 11 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 11 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 11 |
| Tab before the pause | crates/mu-tui/tests/app.rs: tab_adds_a_space_after_a_name_with_an_argument; crates/mu-cli/tests/client.rs: tab_completes_before_the_pause | covered | pass | 11 |
| A space after a name with an argument | crates/mu-tui/tests/app.rs: tab_adds_a_space_after_a_name_with_an_argument | covered | pass | 11 |
| A match that is not a prefix | crates/mu-tui/tests/app.rs: tab_completes_a_match_that_is_not_a_prefix; one_undo_removes_a_completion | covered | pass | 11 |
| An empty argument | crates/mu-tui/tests/app.rs: tab_takes_the_first_value_of_an_empty_argument | covered | pass | 11 |
| No match | crates/mu-tui/tests/app.rs: tab_with_no_match_keeps_the_text; crates/mu-cli/tests/client.rs: tab_with_no_match_keeps_the_text | covered | pass | 11 |
| Tab on a slash alone | crates/mu-tui/tests/app.rs: tab_on_a_slash_alone_keeps_its_effect | covered | pass | 11 |
| Tab in text for the game | crates/mu-tui/tests/app.rs: tab_in_game_text_keeps_its_effect | covered | pass | 11 |
| The next match | crates/mu-tui/tests/app.rs: shift_tab_shows_the_next_match | covered | pass | 11 |
| Back to the first | crates/mu-tui/tests/app.rs: shift_tab_wraps_to_the_first | covered | pass | 11 |
| The menu of the names | crates/mu-tui/tests/app.rs: the_menu_of_the_names | covered | pass | 11 |
| The menu of the worlds | crates/mu-tui/tests/app.rs: the_menu_of_the_worlds | covered | pass | 11 |
| Only a slash | crates/mu-tui/tests/app.rs: no_menu_for_a_slash_alone | covered | pass | 11 |
| No name | crates/mu-tui/tests/app.rs: no_menu_for_an_empty_name | covered | pass | 11 |
| At most 8 rows | crates/mu-tui/tests/app.rs: the_menu_shows_at_most_8_rows | covered | pass | 11 |
| Typing filters the menu | crates/mu-tui/tests/app.rs: typing_filters_the_menu | covered | pass | 11 |
| Enter accepts and does not run | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run; crates/mu-cli/tests/client.rs: enter_in_the_menu_accepts_and_does_not_run | covered | pass | 11 |
| Esc keeps the text | crates/mu-tui/tests/app.rs: esc_in_the_menu_keeps_the_text | covered | pass | 11 |
| Backspace over the slash closes the menu | crates/mu-tui/tests/app.rs: backspace_over_the_slash_closes_the_menu | covered | pass | 11 |
| A send key in the menu sends nothing | crates/mu-tui/tests/app.rs: a_send_key_in_the_menu_sends_nothing; crates/mu-tui/tests/app.rs: no_key_sends_while_the_menu_is_open | covered | pass | 11 |
| Backspace edits the command | crates/mu-tui/tests/app.rs: backspace_in_the_menu_edits_the_command | covered | pass | 11 |
| Not a command | crates/mu-cli/tests/client.rs: complete_is_not_a_command | covered | pass | 11 |
| Another key | crates/mu-cli/tests/client.rs: complete_takes_another_key | covered | pass | 11 |
| The help lists them | crates/mu-tui/tests/app.rs: the_help_lists_the_completion_entries | covered | pass | 11 |

### Not run

None.

## Verification runs

- exit 0: `rg -n 'NUL|Ctrl\+Space' openspec/changes/command-completion/design.md`
- exit 0: `rg -n 'Tab' openspec/changes/command-completion/design.md`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/command/)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_prefix_ranks_first) | test(=the_argument_step_ranks_prefixes_first) | test(=the_tiers_of_the_ranking)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_completion_entries)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-config --locked -E 'test(/completion_key|menu_does_not_use|an_entry_of_the_panes_in_the_modal_table|a_modal_entry_in_the_keys_table|an_unknown_key_context/)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --test app --locked -E 'test(=the_guide_lists_every_default_key) | test(=tab_in_the_help_does_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_ghost_text_has_a_built_in_style)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^tab_|a_completion_changes_only_the_word/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/ghost_text|old_pause/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/ghost_text/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/^shift_tab_/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked -E 'test(/hint|a_whole_name_ranks_first|the_tiers_of_the_ranking/)'`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/menu|undo_is_no_completion|a_modal_in_the_center|a_screen_too_small_for_the_help|the_size_follows_a_resize|the_panes_keep_their_place/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --test update --locked -E 'test(/menu|typed_text_does_not_reach_the_editor/)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(/^tab_|enter_in_the_menu|^complete_|rebound_key_of_the_menu|events_still_show_under_the_modal|the_panes_keep_their_place/)'`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_in_the_keys_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_context)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_on_a_key_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rebound_key_of_the_menu)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_completion_key)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_that_the_menu_does_not_use)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_panes_keep_their_place)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_panes_keep_their_place)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=events_still_show_under_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_completion_menu_has_no_backdrop)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_modal_in_the_center)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_screen_too_small_for_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_size_follows_a_resize)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_sits_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_short_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_on_a_narrow_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_letter_in_the_menu_reaches_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=left_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=up_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_moves_the_selection_of_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_space_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_in_the_help_does_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_ghost_text_has_a_built_in_style)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_layer_sets_the_ghost_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=undo_is_no_completion)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_completes_a_world)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_block_id)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_whole_name_ranks_first)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_in_the_menu_accepts_and_does_not_run)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_names_a_match_that_is_not_a_prefix)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_completes_a_match_that_is_not_a_prefix)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=one_undo_removes_a_completion)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_shows_the_rest_of_a_value)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_before_the_pause)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_one_character)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_hides_the_ghost_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_hides_the_ghost_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_game_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_with_the_cursor_inside)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_for_an_entry_with_no_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_ghost_text_on_several_lines)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_a_required_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_optional_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_of_an_entry_with_no_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_typed_argument_hides_the_hint)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_stops_at_the_edge)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hint_is_not_part_of_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_adds_a_space_after_a_name_with_an_argument)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_completes_before_the_pause)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_the_first_value_of_an_empty_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_with_no_match_keeps_the_text)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=tab_with_no_match_keeps_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_on_a_slash_alone_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_in_game_text_keeps_its_effect)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=shift_tab_shows_the_next_match)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=shift_tab_wraps_to_the_first)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_of_the_names)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_of_the_worlds)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_for_a_slash_alone)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_at_most_8_rows)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=typing_filters_the_menu)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=enter_in_the_menu_accepts_and_does_not_run)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_in_the_menu_keeps_the_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=backspace_over_the_slash_closes_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_key_in_the_menu_sends_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_key_sends_while_the_menu_is_open)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=backspace_in_the_menu_edits_the_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=complete_is_not_a_command)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=complete_takes_another_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_completion_entries)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_takes_a_whole_name_first)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_key_with_no_edit_ends_the_cycle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_enter_in_the_menu_only_closes_it)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=shift_enter_in_the_menu_closes_it_and_breaks_the_line)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_is_its_longest_line_and_4_columns_wide)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_completion_changes_only_the_word)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_send_never_holds_the_ghost_text)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=tab_over_a_selection_completes_the_whole_word)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=undo_takes_back_a_completion_into_an_empty_argument)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_ghost_text_comes_back_after_an_undo)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_without_room_above_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_for_an_empty_name)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_short_menu_shows_the_rows_in_view)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_name_with_text_after_it_gets_no_second_space)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_into_another_editor_forgets_the_completion)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_entry_of_the_panes_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=typed_text_does_not_reach_the_editor)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_pause_after_shift_tab_keeps_the_cycle)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_shows_its_whole_title)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_prefix_ranks_first)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_old_pause_shows_nothing)'`

## Dropped

None.

## Lens notes

- verify: The clause of 'The table keys.completion binds the keys of the completion menu' that a key bound to none closes the menu and goes to the panes keymap has no scenario and no test. The code holds it: Keymap::with_bindings unbinds the chord for the completion context (crates/mu-tui/src/keymap.rs:323), and on_menu_key then closes the menu and calls on_input_key (crates/mu-tui/src/update.rs:695-703).
- verify: No test merges [keys.completion] from two layers. The merge is the generic one that already merges [keys.modal] key by key (the_source_of_a_modal_key), and store.rs merge_paths walks KeyContext::ALL, so the completion table takes the same path.
- verify: The clause 'A paste SHALL close the menu and go to the editor' of 'The completion menu has its own key context' has no scenario and no test; on_paste in crates/mu-tui/src/update.rs:582 closes the menu and inserts the paste, so the code holds it.
- verify: unlisted-edge: a resize that leaves fewer than 3 rows above the editor while the menu is open keeps the menu open, but draw_menu (crates/mu-tui/src/view.rs:334) draws nothing, so an unseen menu still takes Enter, Tab and Backspace. No scenario or Not covered entry names it.
- verify: The geometry tests read Modal::area after a draw, which is the box draw_menu uses; the_menu_sits_above_the_editor also reads the rule cell from the buffer.
- verify: The completion table of the guide matches the requirement key for key, and the_guide_lists_every_default_key compares it with Keymap::completion as a set, so a key past the six bindings fails it.
- verify: D9 holds: theme.rs adds Part::CompletionGhost with the built-in style fg #5c6370 and no other field, and the_built_in_values in crates/mu-config/tests/theme.rs pins the whole Style, which covers 'and no other field'.
- verify: D7 holds: draw_editor takes model.part(Part::CompletionGhost) and Editor::draw_ghost writes the ghost text with that style after the cursor, cut at the right edge.
- verify: The test of 'A layer sets the ghost text' drives the client through GetClientConfigResponse with red, where the scenario names a layer file and green; Theme::from_table accepts the part through Part::named over Part::ALL, as for every other part.
- verify: unlisted-edge: complete-menu on a command whose name is no entry, with the cursor in the argument (such as `/zzz ab`), opens a menu titled `value` with `no match` (menu_title fallback in crates/mu-tui/src/completion.rs:390). No scenario covers it and no requirement gives it a different result.
- verify: The scenario 'A space after a name with an argument' is asserted through /disc and not /conn; both entries take an optional world argument and share one branch of Matches::replacement.
- verify: The decision drift of ver-1 has no effect on a key press: the key path in on_input_key gives Tab to the editor outside a command, as the requirement asks.
- verify: complete_is_not_a_command in crates/mu-cli/tests/client.rs checks that the editor row starts with /complete, not that it holds exactly /complete; no ghost text or hint can follow /complete, so the check is near exact and no finding is raised.
- verify: All tasks of apply.json are done; the open-task rows R-21 and R-22 of prior.json do not recur.
- verify: Every test named in the matrix has a passing verification run (lines 5, 48, 81 to 90 of verification-runs.txt).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Complete-next cycles the ghost text"],"WHEN `complete-next` runs in a command that has a match, the ghost text SHALL show the next match in rank order, at once."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | No decision says what Action::CompleteNext does, and D3 makes every panes key, Shift+Tab and Tab included, clear the shown match and start a new pause whose Msg::Ghost shows the best match again. So the cycle is lost on the key that makes it and on the pause after it. For `/focus a` the word has 1 character, so no pause ever ranked the matches that complete-next should step through, and the 2-character rule of 'The ghost text waits for a pause' forbids the ghost text the scenario needs. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Complete accepts the best match"],"After a name whose entry takes an argument, it SHALL add one space."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  | severity? should-fix 0.73 | `disconnect` takes a world argument, so by D4 and the requirement Tab on `/disc` gives `/disconnect ` with a trailing space, while the scenario expects `/disconnect` with none. The scenario of `/conn` expects the space for the same kind of entry. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Scenario: Another key"],"**THEN** the editor holds `/disconnect`"] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  | severity? should-fix 0.61 | Alt+/ bound to `complete` on `/disc` runs the same completion as Tab, so D4 gives `/disconnect ` with a trailing space, while the scenario expects `/disconnect`. |
| R-4 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Scenario: Enter accepts and does not run"],"**THEN** no modal shows, and the editor holds `/disconnect`"] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | D6 makes Enter in the menu replace the word as `complete` does, which adds a space after `disconnect`, while the scenario expects `/disconnect` with none. |
| R-5 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Scenario: Above the editor"],"the bottom row of the frame of the modal is row 21, the row above the rule of the editor"] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  | severity? should-fix 0.72 | D5 puts the bottom row of the menu frame on the row above the editor block. A pane area holds no divider, so in the layout `default` that row is the rule of the editor, row 22, and not row 21 above the rule, which the scenarios ask for. |
| R-6 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: The content of a modal gives its size"],"The modal SHALL leave at least 2 columns on the left and on the right, and 1 row above and below."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | The MODIFIED requirement still asks every modal for a margin of 2 columns and 1 row. D5 and the completion scenarios put the menu at column 1 and from row 1, so no completion menu meets that requirement, and no decision says it is exempt. |
| R-7 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Typing in the menu edits the command"],"No key in the menu SHALL send a text to a world."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | Ctrl+M in the open completion menu reaches the panes keymap and runs send, so a text can go to a world while the menu is open. |
| R-8 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",[".openspec.yaml","goal"],"typing still goes to the editor; only Tab, Shift+Tab, Enter and Esc act on the menu"] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | The goal says only Tab, Shift+Tab, Enter and Esc act on the menu. D6 keeps the whole modal keymap, so Up, Down, PageUp, PageDown, Home, End and Ctrl+Space act on the menu too. The only recorded reason is 'as in the palette', which follows the existing pattern against the asked behaviour. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. Complete and the ghost text"],"Make sure that `tab_in_game_text_keeps_its_effect` compares the text with the text of a keymap where Tab is `none`."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/248; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | Task 4.1 treats a keymap with Tab set to `none` as Tab with no binding, but at head `none` binds `ignore` and the key never reaches the editor. The test then pins Tab to do nothing, not to keep the editor's own effect that the requirement and D4 ask for. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","5. The completion menu"],"Make sure that `typed_text_does_not_reach_the_editor` still passes for the help."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/248; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | pap-8: Task 5.3 asks that `typed_text_does_not_reach_the_editor` still passes, but its verify command runs `--test app` only, and that test lives in tests/update.rs of mu-tui. The verify passes without running it.; ped-9: Task 5.3 changes the routing for both modal kinds, but its verify command cannot run the help-kind guards it names. |
| R-11 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Completion offers names and then values"],"The client SHALL rank the matches as the palette ranks them."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | The requirement ranks matches as the palette ranks them, and the proposal names the function `rank`. But the palette ranks values with `rank` (score only), and the non-goal keeps it, while D2 ranks completion values with `rank_words`. So for values, completion and the palette order differently, and the requirement's wording does not hold. |
| R-12 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Scenario: No match"],"**AND** the server records no player event"] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | The no-match scenario asserts that the server records no player event, and task 6.1 names no step that checks it. |
| R-13 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/command-completion/spec.md","Requirement: The ghost text waits for a pause"],"Each key that changes the text or moves the cursor SHALL hide the ghost text until the next pause."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | D3 hides the ghost text only on keys of the panes context, so a paste or an edit made in the open menu leaves a stale ghost text. |
| R-14 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: `complete` and `complete-next` are entries with a fallback"],"The edit goes through the editor as one edit, so one undo removes it."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | D4 says one undo removes a completion, but a replace through this text area takes two undos and no task tests it. |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/command-completion/spec.md","Scenario: Back to the first"],"the editor shows `/disc` with the ghost text `onnect`, and `disconnect` is the only match"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/248; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The wrap test uses a list of one match, which a cycle that never advances or never wraps also passes. |
| R-16 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Tab outside a command keeps its old effect"],"The same SHALL hold for the text `/` alone."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | No task tests Tab on the text `/` alone, and command::parse returns a command with an empty name for it. |
| R-17 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/command-completion/spec.md","Requirement: The ghost text waits for a pause"],"IF the word under the cursor has fewer than 2 characters, THEN the editor SHALL show no ghost text."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/248; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The ghost threshold is tested at 1 and 4 characters, never at exactly 2, and never for an argument word. |
| R-18 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/command-completion/spec.md","Requirement: The completion menu lists the matches"],"WHEN `complete-menu` runs in a command of at least 2 characters, the client SHALL open a modal of the kind `completion`."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/248; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The menu threshold is tested at `/` and `/la`, never at exactly 2 characters such as `/c`. |
| R-19 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: The completion menu sits on the editor"],"It SHALL fit inside the screen width."] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  | severity? blocker 0.91 | No task tests a completion menu wider than the screen, and D5 only moves the box left without shrinking it. |
| R-20 | 1 | 4 | should-fix | deviates-design | drift | ["path","crates/mu-tui/src/entry_view.rs",577] | resolved | resolved in round 4 from fixed bbbc0f3fdcb2eca393c9dbcd22086f8bbc90bea7 | 1 |  |  | Values of registry::candidates get two rankings: the palette argument step keeps score-only rank, completion values use tiered rank_words, so one value list orders two ways. |
| R-21 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.1 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | accepted | ticket: none; reason: Tasks 7.1 and 7.2 run after this implementation review by the workflow order, so they cannot be done before it passes; they are done before the PR. |  | operator override |  | Task 7.1 is not done: apply.json lists it with done false, and it is not this review or the archive. |
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","7. Integration"],"- [ ] 7.2 Run the client by hand in Rex: type `/disc`, wait, press Tab, then type `/la` and press Ctrl+Space."] | accepted | ticket: none; reason: Tasks 7.1 and 7.2 run after this implementation review by the workflow order, so they cannot be done before it passes; they are done before the PR. |  | operator override | severity? should-fix 0.64 | Task 7.2 is not done: apply.json lists it with done false, and it is not this review or the archive. |
| R-23 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/keymap.rs",336] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | Keymap::get falls back from a key with modifiers to the plain key, so in the open menu Ctrl+Enter and Alt+Enter (send-lines in the panes) and Shift+Enter (newline) run modal-run and replace the word. The requirement says a send-lines key only closes the menu, and each other unbound key closes it and goes to the panes. The same fallback makes Alt+Tab, Ctrl+Backspace and Alt+Esc act as bound keys, against 'It SHALL bind no other key'. |
| R-24 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Complete-next cycles the ghost text"],"`complete` and `complete-next` SHALL keep the cycle. `complete` SHALL then accept the match that the ghost text shows. Each other key SHALL end the cycle."] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  | severity? should-fix 0.68 | A key that changes neither the text nor the cursor, such as a scroll key or a key bound to `none`, does not end the complete-next cycle: edited_since skips `edited`, so the held matches and the shown index stay, and the next Shift+Tab steps on from the old index. |
| R-25 | 4 | 5 | should-fix | in-change | unmet-requirement | ["path","crates/mu-tui/src/completion.rs",307] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | Menu::size always counts the width of `no match` (8 columns), even when the menu lists matches, so a menu whose matches are all narrower than 8 columns is wider than its longest line plus 4. No test pins the width of the menu. |
| R-26 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D5: The modal holds an enum of its content"],"`Modal::area` takes the editor rectangle."] | resolved | resolved in round 5 from fixed cddced17362137abcf00f9d92540bd88ab1ac811 | 4 |  |  | D5 has Modal::area take the editor rectangle. The code keeps an anchor inside Menu, and view() writes it into the model on each draw, so area reads draw-time state. design.md records no deviation. |
| R-27 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5341] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | The I1 property test passes with a leaked ghost rest: a leak such as `/disc` to `/disconnect` makes a known command, which runs with no Effect::Send and clears the editor, so both assertions hold. Only a leaked ` → ` match, which leaves an unknown command, can fail it. |
| R-28 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5201] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | The I3 property test checks only that the text before the word stays and that no line break appears. It never checks the second half of I3, at most one added space, so a completion that adds two spaces or more text after the match passes. |
| R-29 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Completion offers names and then values"] | resolved | resolved in round 5 from fixed 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | the requirement 'Completion offers names and then values' is PARTIAL: The code produces each THEN, but the scenario 'A whole name ranks first' has only a unit test of rank_words on a made-up list. No test types `/focus`, presses Tab and asserts the editor holds `/focus ` and not `/focus-1`. |
| R-30 | 6 | 7 | blocker | in-change | wrong-behaviour | ["artifact",["specs/command-completion/spec.md","Requirement: Complete-next cycles the ghost text"],"`complete` and `complete-next` SHALL keep the cycle. `complete` SHALL then accept the match that the ghost text shows. Each other key SHALL end the cycle."] | resolved | resolved in round 7 from fixed 0e9e7479c5ba5994e698517ef5e5c7ffe5b5943a | 6 |  |  | complete-next does not advance the generation, so a ghost pause that a key asked for before Shift+Tab still matches when it ends. show_ghost then ranks again and sets shown to 0, so the ghost text jumps back to the best match and the cycle ends with no key. Example: with alpha/aria and beta/bryn, type /focus ar, press Shift+Tab within 250 ms (ghost shows beta/bryn), and after the pause the ghost shows alpha/aria again, which Tab then accepts. D3 gives Completion a flag for a running cycle, and the struct has none. |
| R-31 | 6 | 7 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5781] | resolved | resolved in round 7 from fixed 0e9e7479c5ba5994e698517ef5e5c7ffe5b5943a | 6 |  |  | an_edit_in_the_menu_hides_the_ghost_text cannot fail for the reason it names. Ctrl+Space already hides the ghost text in open_menu (forget_ghost), so the menu opens with no held matches. The typed `o` then finds no ghost text to hide, and the test passes even if menu_edited no longer calls edited. It is the only test of I7 for an edit in the menu. |
| R-32 | 8 | 9 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/completion.rs",351] | resolved | resolved in round 9 from fixed 7ee0e2fa24fba0aab3b4e0e941119ed69b65ba60 | 8 |  |  | Menu::size counts the width of the frame title as a content line, so a menu whose matches are narrower than its title (block ids such as `main` under the title `block`, or `quit` under `command`) is wider than its longest line plus 4. The requirement sizes every modal by its longest line, and the entry view counts no title. |
| R-33 | 8 | 9 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5645] | resolved | resolved in round 9 from fixed 7ee0e2fa24fba0aab3b4e0e941119ed69b65ba60 | 8 |  |  | The I4 property test asserts only that the menu box does not intersect the editor. It never asserts the second half of I4, that the box stays inside the screen, and it draws only the default layout, though design.md names it as the test over layouts too. A menu_area that lets the box pass the right edge on widths between 11 and 19 passes it. |
| R-34 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The ghost text shows the best match"] | resolved | resolved in round 9 from fixed 7ee0e2fa24fba0aab3b4e0e941119ed69b65ba60 | 8 |  |  | the requirement 'The ghost text shows the best match' is PARTIAL: The scenario 'The rest of a name' asks that the cells of onnect have the attribute dim. At head the ghost text takes completion-ghost, whose built-in style is fg #5c6370 with no dim, and the test asserts that foreground. The two other scenarios hold and are asserted. The spec scenario contradicts 'The ghost text has a style' and D9; fix its THEN to the foreground of completion-ghost. |
| R-35 | 8 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A whole name shows its argument and description"] | resolved | resolved in round 9 from fixed 7ee0e2fa24fba0aab3b4e0e941119ed69b65ba60 | 8 |  |  | the requirement 'A whole name shows its argument and description' is PARTIAL: The scenario 'A required argument' asks that the cells after /focus have the attribute dim. At head the hint takes completion-ghost, fg #5c6370 with no dim, and the test asserts that foreground. The five other scenarios hold and are asserted. Fix the THEN of the scenario to the foreground of completion-ghost, as 'The ghost text has a style' states. |
| R-36 | 9 | 10 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5280] | resolved | resolved in round 10 from fixed 05904804f5e6c39af1c1f4d8aee46bb60e1f73d1 | 9 |  |  | a_paste_hides_the_ghost_text passes with the call to edited removed from on_paste. After the paste the cursor is past the held word, so Completion::held hides the ghost anyway. The test reads no Wait effect of the paste and sends no old pause, so it cannot see the generation that I7 names it for, nor the ghost text coming back after the next pause. The paste helper of tests/editor.rs also accepts an empty effect list. |
| R-37 | 9 | 10 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A key hides the ghost text"] | resolved | resolved in round 10 from fixed 05904804f5e6c39af1c1f4d8aee46bb60e1f73d1 | 9 |  |  | covered row 'A key hides the ghost text' has no verification run |
| R-38 | 9 | 10 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The ghost text waits for a pause"] | resolved | resolved in round 10 from fixed 05904804f5e6c39af1c1f4d8aee46bb60e1f73d1 | 9 |  |  | the requirement 'The ghost text waits for a pause' is PARTIAL: The code holds each scenario, and three scenarios are asserted. The only test of 'A paste hides the ghost text' passes with the paste neither changing the generation nor asking for a new pause, because the moved cursor hides the held ghost anyway (ver-1). |
| R-39 | 11 | 11 | should-fix | in-change | drift | ["artifact",["design.md","D4: `complete` and `complete-next` are entries with a fallback"],"So the key event goes with the action into its handler."] | fixed | 22ea65336fb8b389b0c0b12555dc840f4c9f3ca2 | 11 |  |  | D4 says the key event goes with Action::Complete into its handler, which gives it to the editor when no command is found. At head Action::Complete carries no key, and its handler act_completion ignores the result of complete. The fallback lives in on_input_key, which matches the entry name string "complete". So the Action::Complete path (any caller other than a key, such as a run from the palette) has no fallback, and design.md records no deviation. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | a038adca3e7676b75ed92b46cd3b194b5039c8ea |
| crates/mu-cli/tests/client.rs | 4b5a709e568626a2f1cee5ef18494fbee61db310 |
| crates/mu-cli/tests/config_store.rs | 81f269f00dec33c69b7f7de891357d73d7169ab9 |
| crates/mu-config/src/entries.rs | e71e38774fb0e06fc717fa3337ef8820287cf591 |
| crates/mu-config/src/layer.rs | 51b888adc1e3767e6038f89cee3c21b21620978a |
| crates/mu-config/src/lib.rs | 2c0ee8ec23b672bf197047d20770a8d9415a74b4 |
| crates/mu-config/src/theme.rs | b7d4d7010ec251f3b2a283f233fbc3b0b98f4879 |
| crates/mu-config/tests/theme.rs | 350eb97594f489ac2f9ee40a7e15b3922a3e53d9 |
| crates/mu-proto/proto/mu/v1/portal.proto | 6b0a3bb4ba10459ae859ee3e6c3aada22af05914 |
| crates/mu-server/src/service.rs | 6e792e072d894803922ef2d2687bc3e76d7656ce |
| crates/mu-server/src/store.rs | 881f502e503ece6f2e1362c05864c06de0783c0a |
| crates/mu-tui/src/command.rs | bf673c871f2f57cbaa03f132e71ac77f7479c030 |
| crates/mu-tui/src/completion.rs | 95fee820a5d7030044c73187f2b49b7917928050 |
| crates/mu-tui/src/config.rs | a45a855af18b3a55f24e2b414d3faa58983b1f87 |
| crates/mu-tui/src/editor.rs | a7ec413ed03bec23623d1aee2e15b679d25195fe |
| crates/mu-tui/src/entry_view.rs | 40a2df570335eecb2639297dd96a56fd56e7e86b |
| crates/mu-tui/src/keymap.rs | dfaa1393a0db4dad03da6949da9c7e9b1cff1663 |
| crates/mu-tui/src/lib.rs | 58694ecbb4ef5cde8f159477568c3ab49d392294 |
| crates/mu-tui/src/modal.rs | e2180e76ed99b601f7ad41f90c9dcc98eb73a9bf |
| crates/mu-tui/src/model.rs | eea2c4e05fcc6463d94766bd2835f45d80dc5ab1 |
| crates/mu-tui/src/registry.rs | f55d19886978579828ce5c99b0d73d1733ff7c04 |
| crates/mu-tui/src/run.rs | 86b5fa42fa66c62e26984cb6ce2d0d3bba71470b |
| crates/mu-tui/src/update.rs | 5e3909cb0e44200db705a72ab37e6fd5aedf7745 |
| crates/mu-tui/src/view.rs | 45b23857e4ecbb25f82bfcd39eda9cfd29941f9c |
| crates/mu-tui/tests/app.proptest-regressions | c95be2277cc28b71b266cabc8bb42348e46c311f |
| crates/mu-tui/tests/app.rs | 789b7c6a728c868cabbf8c1d9227d2fc8dfa3412 |
| crates/mu-tui/tests/editor.proptest-regressions | ad6773ce65eab7605a9aa7a54f442633183bded7 |
| crates/mu-tui/tests/editor.rs | 1391e41c1b97f18cdca42d4a6b263bee532556ee |
| crates/mu-tui/tests/keymap.rs | 2070d46fcf2012a1bc6cac71c643f03adc0ac611 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 377c1e915fdd268c546631186eb2b6df7306ebde |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 8e0ec6d65e6054af64e90315756b7cece63b3ee6 |
| crates/mu-tui/tests/support/mod.rs | 17116f511584ed06e14d02da005b247a7a4ac387 |
| crates/mu-tui/tests/update.rs | 6789c88a4d242859ef1da17a90a9ce9a8119303f |
| docs/src/content/docs/architecture/terminal-client.mdx | 017eecedbb5b28426fffebcb01b0cb5a6e7ab141 |
| docs/src/content/docs/contributing/tui-style.md | 5b3f9ba7f88383127a22a2814522d8072ccae62f |
| docs/src/content/docs/guides/client.md | a0f51941bfeab8a497d26fc516bd251420c0e12a |
| openspec/changes/command-completion/.openspec.yaml | c8c839a405e5634b92ccec2e6350d3c9cc9b3950 |
| openspec/changes/command-completion/clarify.md | 9d8b2a13c54378ceee207573b7e747b2a8320990 |
| openspec/changes/command-completion/design.md | acb9a4c0669e331522cea4624e57a0d0fa077ce5 |
| openspec/changes/command-completion/proposal.md | 7d5c6f40b955d93f494d76eed64376bb242548f7 |
| openspec/changes/command-completion/specs/client-config/spec.md | 46dd28514a421b5b6e00937345381a3b2f5da0e5 |
| openspec/changes/command-completion/specs/client-overlay/spec.md | 863abb7b132e0983ffc1979f44475c7ac1ebaf77 |
| openspec/changes/command-completion/specs/client-theme/spec.md | aec939244618c9746246178647076b2a43a70439 |
| openspec/changes/command-completion/specs/command-completion/spec.md | 76c6e48bf5efa3e56819f746bbe676dae4f859d6 |
| openspec/changes/command-completion/tasks.md | sha256:c9e02903edd1188e88b416cc2ce762b6ce82684c2112e64fece81de10aca3439 |
| openspec/review.json | absent |

## Plan review (2026-11-30)

Verdict approve at head 325007dc8160825092c4b348278f0b6852335d5a.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
