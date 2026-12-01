---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T00:13:46+00:00
head: 29bedc830b86eef05eeceff64df5bd54c86176ae
round: 4
next_id: 30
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
| R-21 | verify | blocker | in-change | Task 7.1 is not done: apply.json lists it with done false, and it is not this review or the archive. | tasks.md > 7. Integration — "- [ ] 7.1 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage its blocker and major findings, run mise run check, and tick 7.1. |  |  | unmet-requirement |
| R-22 | verify | blocker | in-change | Task 7.2 is not done: apply.json lists it with done false, and it is not this review or the archive. | tasks.md > 7. Integration — "- [ ] 7.2 Run the client by hand in Rex: type `/disc`, wait, press Tab, then type `/la` and press Ctrl+Space." | Run the client by hand in Rex as 7.2 says, write in the pull request body whether Ctrl+Space reached the client, and tick 7.2. |  | severity? should-fix 0.64 | unmet-requirement |
| R-23 | verify | blocker | in-change | Keymap::get falls back from a key with modifiers to the plain key, so in the open menu Ctrl+Enter and Alt+Enter (send-lines in the panes) and Shift+Enter (newline) run modal-run and replace the word. The requirement says a send-lines key only closes the menu, and each other unbound key closes it and goes to the panes. The same fallback makes Alt+Tab, Ctrl+Backspace and Alt+Esc act as bound keys, against 'It SHALL bind no other key'. | crates/mu-tui/src/keymap.rs:336 — "self.find(Chord::of_key(key)).or_else(\|\| {" | In on_menu_key, look the key up in the completion keymap by its exact chord, with no plain-key fallback. Add a test that Ctrl+Enter on `/disc` in the open menu closes the menu and leaves `/disc`, and one that Shift+Enter closes it and inserts a line break. |  |  | unmet-requirement |
| R-24 | verify | blocker | in-change | A key that changes neither the text nor the cursor, such as a scroll key or a key bound to `none`, does not end the complete-next cycle: edited_since skips `edited`, so the held matches and the shown index stay, and the next Shift+Tab steps on from the old index. | specs/command-completion/spec.md > Requirement: Complete-next cycles the ghost text — "`complete` and `complete-next` SHALL keep the cycle. `complete` SHALL then accept the match that the ghost text shows. E" | In on_input_key, call forget_ghost for each key other than complete, complete-next, undo and redo, also when the text and the cursor do not change. Add a test: `/focus a`, Shift+Tab, PageUp, Shift+Tab shows ` → beta/bryn` again. |  | severity? should-fix 0.68 | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'Completion offers names and then values' is PARTIAL: The code produces each THEN, but the scenario 'A whole name ranks first' has only a unit test of rank_words on a made-up list. No test types `/focus`, presses Tab and asserts the editor holds `/focus ` and not `/focus-1`. | review > requirement — "Completion offers names and then values" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | Menu::size always counts the width of `no match` (8 columns), even when the menu lists matches, so a menu whose matches are all narrower than 8 columns is wider than its longest line plus 4. No test pins the width of the menu. | crates/mu-tui/src/completion.rs:307 — ".chain([NO_MATCH.width(), self.title.width()])" | Count NO_MATCH only when the menu has no rows. Add a test that the menu of a short value list is its longest row plus 4 columns wide. |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | D5 has Modal::area take the editor rectangle. The code keeps an anchor inside Menu, and view() writes it into the model on each draw, so area reads draw-time state. design.md records no deviation. | design.md > D5: The modal holds an enum of its content — "`Modal::area` takes the editor rectangle." | Pass the editor anchor to Modal::area as D5 says, or record the anchor kept in Menu as a deviation in D5. |  |  | drift |
| R-27 | verify | should-fix | in-change | The I1 property test passes with a leaked ghost rest: a leak such as `/disc` to `/disconnect` makes a known command, which runs with no Effect::Send and clears the editor, so both assertions hold. Only a leaked ` → ` match, which leaves an unknown command, can fail it. | crates/mu-tui/tests/app.rs:5341 — "prop_assert!(texts.iter().all(\|text\| typed.ends_with(text.as_str()) \|\| text.is_empty()), "{:?}", texts);" | Assert `app.input() == typed` after the Msg::Ghost and before the Enter, and give the generator game text too, so a Send effect can carry a leak. |  |  | false-test |
| R-28 | verify | should-fix | in-change | The I3 property test checks only that the text before the word stays and that no line break appears. It never checks the second half of I3, at most one added space, so a completion that adds two spaces or more text after the match passes. | crates/mu-tui/tests/app.rs:5201 — "prop_assert!(text.starts_with(&typed[..range.start]), "{:?} -> {:?}", typed, text);" | Also assert that `text[range.start..]` with one trailing space removed holds no space, and that it is the typed word or one of the matches of the word. |  |  | false-test |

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

## Judge

judge: 16 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:398 — "if !entry.contexts.has(context) {"; crates/mu-config/src/layer.rs:220 — ""{key} is no key context: the only tables in keys are modal and completion""; crates/mu-server/src/store.rs:375 — "let bindings = check_keys(context, table).map_err(\|error\| notice_of(error, context))?;"; crates/mu-cli/tests/config_store.rs:418 — "&["clients/global.toml", "ctrl+n", "focus-next"],"; crates/mu-cli/tests/config_store.rs:427 — "&["clients/global.toml", "alt+x", "modal-run"],"; crates/mu-cli/tests/config_store.rs:434 — "stderr_has(&show_dir(&dir).await, &["clients/global.toml", "arrange"]);" |  | 4 |
| The keys table holds the panes context | MET | crates/mu-config/src/layer.rs:213 — "KeyValue::Table(table) if key == COMPLETION_TABLE => {"; crates/mu-config/src/entries.rs:136 — "plain("complete-menu"),"; crates/mu-cli/tests/client.rs:3982 — "with_layer(&["alpha/aria"], "[keys]\\n\\"alt+p\\" = \\"commands\\"\\n").await;"; crates/mu-cli/tests/client.rs:3986 — "rows.iter().any(\|row\| row.contains("╭Commands"))" |  | 4 |
| The table keys.completion binds the keys of the completion menu | MET | crates/mu-config/src/entries.rs:67 — "Self::ModalAndMenu,"; crates/mu-tui/src/keymap.rs:323 — "Binding::None if context == KeyContext::Completion => keymap.unbind(chord),"; crates/mu-tui/src/config.rs:68 — "(KeyContext::Completion, &reply.completion_bindings),"; crates/mu-server/src/store.rs:632 — "completion_bindings: keys.completion.into_iter().collect(),"; crates/mu-cli/src/config_verb.rs:179 — "(KeyContext::Completion, &reply.completion_bindings),"; crates/mu-cli/tests/client.rs:4216 — "client.send(b"\\x1b[B\\r\\r");"; crates/mu-cli/tests/client.rs:4220 — "assert!(connected(&session, "alpha/aria").await);"; crates/mu-cli/tests/config_store.rs:391 — "let line = "\\n\\"q\\" = \\"modal-close\\" # clients/devices/laptop.toml\\n";" |  | 4 |
| A bad binding of a completion key makes its layer bad | MET | crates/mu-config/src/layer.rs:406 — "KeyContext::Completion => format!("; crates/mu-config/src/entries.rs:181 — "modal("modal-top"),"; crates/mu-cli/tests/config_store.rs:406 — "&["clients/global.toml", "home", "modal-top"]," |  | 4 |
| A modal draws over the panes and moves none | MET | crates/mu-tui/src/view.rs:140 — "draw_modal(model, frame);"; crates/mu-tui/src/view.rs:234 — "crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);"; crates/mu-tui/src/view.rs:356 — "frame.render_widget(Clear, area);"; crates/mu-tui/tests/app.rs:5603 — "assert!(!dim);"; crates/mu-tui/tests/app.rs:4324 — "before_rects == after_rects && moved.is_empty() && !area.is_empty()," |  | 4 |
| The content of a modal gives its size | MET | crates/mu-tui/src/modal.rs:179 — "let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));"; crates/mu-tui/tests/app.rs:4337 — "left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,"; crates/mu-tui/tests/app.rs:4349 — "("╭", "╯")" |  | 4 |
| The completion menu sits on the editor | MET | crates/mu-tui/src/view.rs:164 — "(editor.x, rule.unwrap_or(editor.y))"; crates/mu-tui/src/modal.rs:261 — "x: x.min(screen.right() - width).max(screen.x),"; crates/mu-tui/tests/app.rs:5559 — "(0, editor.y - 1, "─", "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5573 — "(0, editor.y - 1, "/la")"; crates/mu-tui/tests/app.rs:5584 — "assert_eq!((area.x, area.right()), (0, 10));" |  | 4 |
| The completion menu has its own key context | MET | crates/mu-tui/src/update.rs:690 — "if printable(&key).is_some() {"; crates/mu-tui/src/update.rs:702 — "on_input_key(model, key)"; crates/mu-tui/tests/app.rs:5712 — "(true, "/disxc".to_owned())"; crates/mu-tui/tests/app.rs:5728 — "assert_eq!(after_up(true), after_up(false));" |  | 4 |
| The default keys of the completion context | MET | crates/mu-tui/src/keymap.rs:255 — "(Chord::plain(KeyCode::Tab), "modal-down"),"; crates/mu-tui/src/keymap.rs:259 — "(Self::ctrl_space(), "modal-close"),"; crates/mu-tui/tests/app.rs:5739 — "assert_eq!((after_tab, menu_selected(&app)), (Some(1), Some(0)));"; crates/mu-tui/tests/keymap.rs:312 — "assert!(same_pairs(&tables[2], &completion), "{:?}", tables[2]);" |  | 4 |
| The ghost text has a style | MET | crates/mu-config/src/theme.rs:132 — "Self::CompletionGhost => "completion-ghost","; crates/mu-config/src/theme.rs:466 — "dim: Some(true),"; crates/mu-tui/src/view.rs:630 — "let style = model.part(Part::CompletionGhost);"; crates/mu-tui/src/editor.rs:102 — "buffer.set_stringn(x, cursor.y, cut, room, style);"; crates/mu-cli/tests/config_store.rs:1453 — "let line = "theme.completion-ghost.dim = true # default";"; crates/mu-tui/tests/app.rs:5322 — "assert_eq!(looks(&cells[5..]), vec![(Color::Red, Modifier::DIM); 6]);"; crates/mu-config/tests/theme.rs:151 — "Part::CompletionGhost," |  | 4 |
| Completion offers names and then values | PARTIAL | crates/mu-tui/src/completion.rs:98 — "let values: Vec<String> = match word.kind {"; crates/mu-tui/src/entry_view.rs:685 — "!same_text(filter, texts[*place]),"; crates/mu-tui/tests/update.rs:3636 — "assert_eq!(ranked.first(), Some(&"focus"));"; crates/mu-tui/tests/app.rs:5105 — "assert_eq!(app.input(), "/pane-hide scratch");" | The code produces each THEN, but the scenario 'A whole name ranks first' has only a unit test of rank_words on a made-up list. No test types `/focus`, presses Tab and asserts the editor holds `/focus ` and not `/focus-1`. | 4 |
| The ghost text shows the best match | MET | crates/mu-tui/src/completion.rs:45 — ".map_or_else(\|\| format!(" \\u{2192} {text}"), str::to_owned);"; crates/mu-tui/src/editor.rs:102 — "buffer.set_stringn(x, cursor.y, cut, room, style);"; crates/mu-tui/tests/app.rs:5294 — "("/disconnect", vec![true; 6], 5, "/disc".to_owned())"; crates/mu-tui/tests/app.rs:5302 — "assert_eq!(editor_row(&mut app), "/fon \\u{2192} focus-next");" |  | 4 |
| The ghost text waits for a pause | MET | crates/mu-tui/src/update.rs:743 — "if crate::completion::wants_ghost(model) {"; crates/mu-tui/src/completion.rs:159 — "if model.completion.generation != generation {"; crates/mu-tui/tests/app.rs:5063 — "assert_eq!(after, std::time::Duration::from_millis(250));"; crates/mu-tui/tests/app.rs:5277 — "assert_eq!(editor_row(&mut app), "/disco");" |  | 4 |
| No ghost text outside a command | MET | crates/mu-tui/src/completion.rs:144 — "if cursor != text.len() {"; crates/mu-tui/src/completion.rs:128 — "let [line] = area.lines() else {"; crates/mu-tui/tests/app.rs:5260 — "assert_eq!(editor_row(&mut app), "/quit no");"; crates/mu-tui/tests/app.rs:5269 — "assert_eq!(support::block_rows(&mut app, &id), ["x", "/disc"]);" |  | 4 |
| A whole name shows its argument and description | MET | crates/mu-tui/src/completion.rs:378 — "format!("{}  {}", crate::entry_view::arg_text(id), entry.description),"; crates/mu-tui/src/view.rs:651 — "let back = model.caps.profile.width_of(&text[after_name..]);"; crates/mu-tui/tests/app.rs:5392 — ""/focus <world>  give the focus to a world","; crates/mu-tui/tests/app.rs:5434 — "assert_eq!(row, "/connect [world]  connect a wo");" |  | 4 |
| Complete accepts the best match | MET | crates/mu-tui/src/completion.rs:69 — "let space = self.kind == WordKind::Name"; crates/mu-tui/src/update.rs:765 — "for _ in 0..steps.max(1) {"; crates/mu-tui/tests/app.rs:5121 — "assert_eq!(app.input(), "/disconnect ");"; crates/mu-tui/tests/app.rs:5170 — "assert_eq!(undone, ["/fon", "/disc"]);"; crates/mu-cli/tests/client.rs:4149 — "assert_eq!(event.text, "hello");" |  | 4 |
| Tab outside a command keeps its old effect | MET | crates/mu-tui/src/completion.rs:95 — "if word.name.is_empty() && word.kind == WordKind::Name && word.text.is_empty() {"; crates/mu-tui/src/update.rs:643 — "model.pose().textarea().input(input_key(key));"; crates/mu-tui/tests/app.rs:5147 — "assert_eq!(app.input(), "a   b");"; crates/mu-tui/tests/app.rs:5155 — "assert_eq!(app.input(), "/   ");" |  | 4 |
| Complete-next cycles the ghost text | MET | crates/mu-tui/src/completion.rs:170 — "model.completion.matches = matches_at_end(model, 0);"; crates/mu-tui/src/update.rs:632 — "if model.modal.is_some() \|\| ["complete-next", "undo", "redo"].contains(&name) {"; crates/mu-tui/tests/app.rs:5355 — "("/focus a \\u{2192} beta/bryn", "/focus beta/bryn".to_owned())"; crates/mu-tui/tests/app.rs:5372 — ""/focus beta/bryn"," |  | 4 |
| The completion menu lists the matches | MET | crates/mu-tui/src/completion.rs:249 — "matches.texts.truncate(MENU_ROWS);"; crates/mu-tui/src/completion.rs:340 — "return "command".to_owned();"; crates/mu-tui/tests/app.rs:5517 — "Some("world"),"; crates/mu-tui/tests/app.rs:5536 — "assert_eq!(menu_rows(&app).map(\|rows\| rows.len()), Some(8));" |  | 4 |
| Typing in the menu edits the command | MET | crates/mu-tui/src/update.rs:690 — "if printable(&key).is_some() {"; crates/mu-tui/src/update.rs:699 — "if sends {"; crates/mu-tui/src/update.rs:1210 — "model.pose().textarea().delete_char();"; crates/mu-tui/src/update.rs:1238 — "crate::completion::replace(model, &found, index, &text, cursor);"; crates/mu-tui/tests/app.rs:5627 — "(app.input(), first),"; crates/mu-tui/tests/app.rs:5687 — "(Vec::new(), true, "/disconnect".to_owned())"; crates/mu-tui/tests/app.rs:5675 — "assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));" |  | 4 |
| The completion entries | MET | crates/mu-tui/src/registry.rs:291 — ""complete","; crates/mu-tui/src/keymap.rs:421 — "keymap.bind(Chord::plain(KeyCode::Tab), EntryId::of("complete"));"; crates/mu-tui/src/update.rs:1136 — "if entry.edits {"; crates/mu-tui/tests/app.rs:1741 — "let editor = Some(mu_tui::Group::Editor);"; crates/mu-cli/tests/client.rs:4182 — ".any(\|row\| support::is_warning(row) && row.contains("not a command"))"; crates/mu-cli/tests/client.rs:4195 — "client.send(b"/disc\\x1b/beta/bryn\\r");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An entry of the panes in the modal table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_modal_table | covered | pass | 4 |
| A modal entry in the keys table | crates/mu-cli/tests/config_store.rs: a_modal_entry_in_the_keys_table | covered | pass | 4 |
| An unknown key context | crates/mu-cli/tests/config_store.rs: an_unknown_key_context | covered | pass | 4 |
| The palette on a key of a layer | crates/mu-cli/tests/client.rs: the_palette_on_a_key_of_a_layer | covered | pass | 4 |
| A rebound key of the menu | crates/mu-cli/tests/client.rs: a_rebound_key_of_the_menu | covered | pass | 4 |
| The source of a completion key | crates/mu-cli/tests/config_store.rs: the_source_of_a_completion_key | covered | pass | 4 |
| A modal entry that the menu does not use | crates/mu-cli/tests/config_store.rs: a_modal_entry_that_the_menu_does_not_use | covered | pass | 4 |
| The panes keep their place | crates/mu-tui/tests/app.rs: the_panes_keep_their_place; crates/mu-cli/tests/client.rs: the_panes_keep_their_place | covered | pass | 4 |
| Events still show under the modal | crates/mu-cli/tests/client.rs: events_still_show_under_the_modal | covered | pass | 4 |
| The completion menu has no backdrop | crates/mu-tui/tests/app.rs: the_completion_menu_has_no_backdrop | covered | pass | 4 |
| A modal in the center | crates/mu-tui/tests/app.rs: a_modal_in_the_center | covered | pass | 4 |
| A screen too small for the help | crates/mu-tui/tests/app.rs: a_screen_too_small_for_the_help | covered | pass | 4 |
| The size follows a resize | crates/mu-tui/tests/app.rs: the_size_follows_a_resize | covered | pass | 4 |
| Above the editor | crates/mu-tui/tests/app.rs: the_menu_sits_above_the_editor | covered | pass | 4 |
| A short screen | crates/mu-tui/tests/app.rs: the_menu_on_a_short_screen | covered | pass | 4 |
| A narrow screen | crates/mu-tui/tests/app.rs: the_menu_on_a_narrow_screen | covered | pass | 4 |
| A letter reaches the editor | crates/mu-tui/tests/app.rs: a_letter_in_the_menu_reaches_the_editor | covered | pass | 4 |
| Left closes the menu | crates/mu-tui/tests/app.rs: left_closes_the_menu | covered | pass | 4 |
| Up closes the menu | crates/mu-tui/tests/app.rs: up_closes_the_menu | covered | pass | 4 |
| Tab moves the selection of the menu | crates/mu-tui/tests/app.rs: tab_moves_the_selection_of_the_menu | covered | pass | 4 |
| Ctrl+Space closes the menu | crates/mu-tui/tests/app.rs: ctrl_space_closes_the_menu | covered | pass | 4 |
| Tab in the help does nothing | crates/mu-tui/tests/app.rs: tab_in_the_help_does_nothing | covered | pass | 4 |
| The built-in style | crates/mu-cli/tests/config_store.rs: the_ghost_text_has_a_built_in_style | covered | pass | 4 |
| A layer sets the ghost text | crates/mu-tui/tests/app.rs: a_layer_sets_the_ghost_text | covered | pass | 4 |
| Names that run as a command | crates/mu-tui/tests/app.rs: undo_is_no_completion | covered | pass | 4 |
| The values of a world argument | crates/mu-cli/tests/client.rs: tab_completes_a_world | covered | pass | 4 |
| The values of a block argument | crates/mu-tui/tests/app.rs: tab_completes_a_block_id | covered | pass | 4 |
| A whole name ranks first | crates/mu-tui/tests/update.rs: a_whole_name_ranks_first | partial | pass | 4 |
| A prefix ranks first | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run | covered | pass | 4 |
| The rest of a name | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_name | covered | pass | 4 |
| A match that is not a prefix | crates/mu-tui/tests/app.rs: the_ghost_text_names_a_match_that_is_not_a_prefix; tab_completes_a_match_that_is_not_a_prefix; one_undo_removes_a_completion | covered | pass | 4 |
| The rest of a value | crates/mu-tui/tests/app.rs: the_ghost_text_shows_the_rest_of_a_value | covered | pass | 4 |
| Before the pause | crates/mu-tui/tests/app.rs: no_ghost_text_before_the_pause | covered | pass | 4 |
| One character | crates/mu-tui/tests/app.rs: no_ghost_text_for_one_character | covered | pass | 4 |
| A paste hides the ghost text | crates/mu-tui/tests/app.rs: a_paste_hides_the_ghost_text | covered | pass | 4 |
| A key hides the ghost text | crates/mu-tui/tests/app.rs: a_key_hides_the_ghost_text | covered | pass | 4 |
| Text for the game | crates/mu-tui/tests/app.rs: no_ghost_text_for_game_text | covered | pass | 4 |
| The cursor inside the text | crates/mu-tui/tests/app.rs: no_ghost_text_with_the_cursor_inside | covered | pass | 4 |
| An entry with no argument | crates/mu-tui/tests/app.rs: no_ghost_text_for_an_entry_with_no_argument | covered | pass | 4 |
| Several lines | crates/mu-tui/tests/app.rs: no_ghost_text_on_several_lines | covered | pass | 4 |
| A required argument | crates/mu-tui/tests/app.rs: the_hint_of_a_required_argument | covered | pass | 4 |
| An optional argument with no space yet | crates/mu-tui/tests/app.rs: the_hint_of_an_optional_argument | covered | pass | 4 |
| No argument | crates/mu-tui/tests/app.rs: the_hint_of_an_entry_with_no_argument | covered | pass | 4 |
| A typed argument hides the hint | crates/mu-tui/tests/app.rs: a_typed_argument_hides_the_hint | covered | pass | 4 |
| The hint stops at the edge | crates/mu-tui/tests/app.rs: the_hint_stops_at_the_edge | covered | pass | 4 |
| A hint is not part of the text | crates/mu-tui/tests/app.rs: a_hint_is_not_part_of_the_text | covered | pass | 4 |
| Tab before the pause | crates/mu-tui/tests/app.rs: tab_adds_a_space_after_a_name_with_an_argument; crates/mu-cli/tests/client.rs: tab_completes_before_the_pause | covered | pass | 4 |
| A space after a name with an argument | crates/mu-tui/tests/app.rs: tab_adds_a_space_after_a_name_with_an_argument | covered | pass | 4 |
| An empty argument | crates/mu-tui/tests/app.rs: tab_takes_the_first_value_of_an_empty_argument | covered | pass | 4 |
| No match | crates/mu-tui/tests/app.rs: tab_with_no_match_keeps_the_text; crates/mu-cli/tests/client.rs: tab_with_no_match_keeps_the_text | covered | pass | 4 |
| Tab on a slash alone | crates/mu-tui/tests/app.rs: tab_on_a_slash_alone_keeps_its_effect | covered | pass | 4 |
| Tab in text for the game | crates/mu-tui/tests/app.rs: tab_in_game_text_keeps_its_effect | covered | pass | 4 |
| The next match | crates/mu-tui/tests/app.rs: shift_tab_shows_the_next_match | covered | pass | 4 |
| Back to the first | crates/mu-tui/tests/app.rs: shift_tab_wraps_to_the_first | covered | pass | 4 |
| The menu of the names | crates/mu-tui/tests/app.rs: the_menu_of_the_names | covered | pass | 4 |
| The menu of the worlds | crates/mu-tui/tests/app.rs: the_menu_of_the_worlds | covered | pass | 4 |
| Only a slash | crates/mu-tui/tests/app.rs: no_menu_for_a_slash_alone | covered | pass | 4 |
| At most 8 rows | crates/mu-tui/tests/app.rs: the_menu_shows_at_most_8_rows | covered | pass | 4 |
| Typing filters the menu | crates/mu-tui/tests/app.rs: typing_filters_the_menu | covered | pass | 4 |
| Enter accepts and does not run | crates/mu-tui/tests/app.rs: enter_in_the_menu_accepts_and_does_not_run; crates/mu-cli/tests/client.rs: enter_in_the_menu_accepts_and_does_not_run | covered | pass | 4 |
| Esc keeps the text | crates/mu-tui/tests/app.rs: esc_in_the_menu_keeps_the_text | covered | pass | 4 |
| Backspace over the slash closes the menu | crates/mu-tui/tests/app.rs: backspace_over_the_slash_closes_the_menu | covered | pass | 4 |
| A send key in the menu sends nothing | crates/mu-tui/tests/app.rs: a_send_key_in_the_menu_sends_nothing; no_key_sends_while_the_menu_is_open | covered | pass | 4 |
| Backspace edits the command | crates/mu-tui/tests/app.rs: backspace_in_the_menu_edits_the_command | covered | pass | 4 |
| Not a command | crates/mu-cli/tests/client.rs: complete_is_not_a_command | covered | pass | 4 |
| Another key | crates/mu-cli/tests/client.rs: complete_takes_another_key | covered | pass | 4 |
| The help lists them | crates/mu-tui/tests/app.rs: the_help_lists_the_completion_entries | covered | pass | 4 |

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

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a printable key bound to "none" in [keys.completion], such as "q" = "none", does not close the menu. with_bindings only unbinds it (crates/mu-tui/src/keymap.rs:323), and on_menu_key then types it into the editor with the menu open (crates/mu-tui/src/update.rs:690). The requirement says a key bound to none SHALL close the menu, but also 'as a key with no binding does', and a printable key with no binding goes to the editor, so the spec is ambiguous on this input.
- verify: Outside this batch: in the completion keymap, Keymap::get falls back from Ctrl+Enter or Alt+Enter to plain Enter (crates/mu-tui/src/keymap.rs:336), so those keys run modal-run instead of 'close only', as D6 asks for a key that the panes bind to send-lines. The batch that grades the completion key context should check it.
- verify: The open-task findings ver-1 and ver-2 name tasks of the final group that the workflow runs after this review passes; they are raised because the rule exempts only the review and the archive.
- verify: Tasks 7.1 and 7.2 are open. They form the final task group, which the apply instruction runs after this review, so this batch raises no open-task finding for them; 6.3 is the review itself.
- verify: I4 names a property test over screen sizes and layouts that also keeps the menu inside the screen. the_menu_never_covers_the_editor runs the default layout only and asserts only that the menu and the editor do not meet; the narrow-screen test covers the screen edge for one case.
- verify: Menu::size also counts the title width, so a title wider than every row widens the menu past its longest line. That keeps the title whole; the spec does not say which wins.
- verify: Batch 3 grades only 'The ghost text has a style'. The open tasks 7.1 and 7.2 of tasks.md (suite-review and the run by hand in Rex) are change-wide completeness items and are left to the batch that owns them; task 6.3 is this review and stays open.
- verify: The exact built-in style of completion-ghost (dim and no other field) is also pinned by crates/mu-config/tests/theme.rs, which compares the whole Style of each part of the built-in theme; it ran under mise run check.
- verify: The guide lists completion-ghost in the parts table and with its built-in style dim = true (docs/src/content/docs/guides/client.md lines 282 and 339).
- verify: Tasks 7.1 and 7.2 are open. Both come after this review by the apply instruction and the operation guidance (suite review after the implementation review passes; the Rex result goes in the pull request), so no open-task finding is raised; task 6.3 is this review.
- verify: Requirement 'Complete-next cycles the ghost text' is graded MET on its scenarios; ver-1 is a blocker on its sentence 'Each other key SHALL end the cycle.'
- verify: the_menu_of_the_names asserts with all() over the rows, which an empty list passes; the_menu_shows_at_most_8_rows asserts 8 rows for the same input, so the pair holds.
- verify: Typing in the menu: on_menu_key routes an open menu through the completion keymap, sends a printable character to the editor and ranks again (menu_edited), closes on any other key, and returns no effect for a key that the panes bind to send or send-lines. a_send_key_in_the_menu_sends_nothing asserts an empty effect list, which proves that no player event and no disconnect follow.
- verify: The completion entries: the registry holds complete, complete-next and complete-menu in Group::Editor with the editing mark, so check_command refuses them as a command. Keymap::default binds Tab, BackTab and Ctrl+Space to them (keymap.rs lines 421 to 423).
- verify: complete_is_not_a_command checks that the editor row starts with /complete, not that it equals it, because a ghost text can follow on the screen. A lost or cleared text still fails it, so the row stays covered.
- verify: Tasks 7.1 and 7.2 are not done in apply.json. They belong to no requirement of this batch, so this batch leaves the open-task findings to batch 1 and raises none, to keep the merge free of duplicates.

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
| R-23 | 4 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-tui/src/keymap.rs",336] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | Keymap::get falls back from a key with modifiers to the plain key, so in the open menu Ctrl+Enter and Alt+Enter (send-lines in the panes) and Shift+Enter (newline) run modal-run and replace the word. The requirement says a send-lines key only closes the menu, and each other unbound key closes it and goes to the panes. The same fallback makes Alt+Tab, Ctrl+Backspace and Alt+Esc act as bound keys, against 'It SHALL bind no other key'. |
| R-24 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/command-completion/spec.md","Requirement: Complete-next cycles the ghost text"],"`complete` and `complete-next` SHALL keep the cycle. `complete` SHALL then accept the match that the ghost text shows. Each other key SHALL end the cycle."] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  | severity? should-fix 0.68 | A key that changes neither the text nor the cursor, such as a scroll key or a key bound to `none`, does not end the complete-next cycle: edited_since skips `edited`, so the held matches and the shown index stay, and the next Shift+Tab steps on from the old index. |
| R-25 | 4 | 4 | should-fix | in-change | unmet-requirement | ["path","crates/mu-tui/src/completion.rs",307] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | Menu::size always counts the width of `no match` (8 columns), even when the menu lists matches, so a menu whose matches are all narrower than 8 columns is wider than its longest line plus 4. No test pins the width of the menu. |
| R-26 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D5: The modal holds an enum of its content"],"`Modal::area` takes the editor rectangle."] | fixed | cddced17362137abcf00f9d92540bd88ab1ac811 | 4 |  |  | D5 has Modal::area take the editor rectangle. The code keeps an anchor inside Menu, and view() writes it into the model on each draw, so area reads draw-time state. design.md records no deviation. |
| R-27 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5341] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | The I1 property test passes with a leaked ghost rest: a leak such as `/disc` to `/disconnect` makes a known command, which runs with no Effect::Send and clears the editor, so both assertions hold. Only a leaked ` → ` match, which leaves an unknown command, can fail it. |
| R-28 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",5201] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | The I3 property test checks only that the text before the word stays and that no line break appears. It never checks the second half of I3, at most one added space, so a completion that adds two spaces or more text after the match passes. |
| R-29 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Completion offers names and then values"] | fixed | 79223ae7ab9549ff2bb41d34b6872157df0c1576 | 4 |  |  | the requirement 'Completion offers names and then values' is PARTIAL: The code produces each THEN, but the scenario 'A whole name ranks first' has only a unit test of rank_words on a made-up list. No test types `/focus`, presses Tab and asserts the editor holds `/focus ` and not `/focus-1`. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | a038adca3e7676b75ed92b46cd3b194b5039c8ea |
| crates/mu-cli/tests/client.rs | 4b5a709e568626a2f1cee5ef18494fbee61db310 |
| crates/mu-cli/tests/config_store.rs | f022fc19af3e1a60593f546eb3a37a61c27eced6 |
| crates/mu-config/src/entries.rs | 6c891cc1fa65b43b6b321a5fbaca3ce7ae4a6f5e |
| crates/mu-config/src/layer.rs | 51b888adc1e3767e6038f89cee3c21b21620978a |
| crates/mu-config/src/lib.rs | 2c0ee8ec23b672bf197047d20770a8d9415a74b4 |
| crates/mu-config/src/theme.rs | e085179c2bc30973a41859c5a4c9f0820927efb4 |
| crates/mu-config/tests/theme.rs | f07ca994b03344e5f61b5988730e5894dbb46362 |
| crates/mu-proto/proto/mu/v1/portal.proto | 6b0a3bb4ba10459ae859ee3e6c3aada22af05914 |
| crates/mu-server/src/service.rs | 6e792e072d894803922ef2d2687bc3e76d7656ce |
| crates/mu-server/src/store.rs | 881f502e503ece6f2e1362c05864c06de0783c0a |
| crates/mu-tui/src/command.rs | bf673c871f2f57cbaa03f132e71ac77f7479c030 |
| crates/mu-tui/src/completion.rs | 7b5b887823d9f0d829581dfe2c33622940d11341 |
| crates/mu-tui/src/config.rs | a45a855af18b3a55f24e2b414d3faa58983b1f87 |
| crates/mu-tui/src/editor.rs | a7ec413ed03bec23623d1aee2e15b679d25195fe |
| crates/mu-tui/src/entry_view.rs | 40a2df570335eecb2639297dd96a56fd56e7e86b |
| crates/mu-tui/src/keymap.rs | 0006d807ba925df15fb85e6d922fbf67e654fee8 |
| crates/mu-tui/src/lib.rs | 58694ecbb4ef5cde8f159477568c3ab49d392294 |
| crates/mu-tui/src/modal.rs | 5691b92ce201e0bf2b6a733c83611138da6628a4 |
| crates/mu-tui/src/model.rs | 95ada62dd0fa311c7909dd3baea84bdc99b2ab04 |
| crates/mu-tui/src/registry.rs | f55d19886978579828ce5c99b0d73d1733ff7c04 |
| crates/mu-tui/src/run.rs | 86b5fa42fa66c62e26984cb6ce2d0d3bba71470b |
| crates/mu-tui/src/update.rs | 41ac4f83defd47e95004f4fab18f680294d77b36 |
| crates/mu-tui/src/view.rs | 9cdb7b1e45f939c25044e5b3cbc31033e9f06322 |
| crates/mu-tui/tests/app.proptest-regressions | c95be2277cc28b71b266cabc8bb42348e46c311f |
| crates/mu-tui/tests/app.rs | 2de61c3d5e09d5993ec57c38195cc60c94969aa4 |
| crates/mu-tui/tests/editor.proptest-regressions | ad6773ce65eab7605a9aa7a54f442633183bded7 |
| crates/mu-tui/tests/editor.rs | 1391e41c1b97f18cdca42d4a6b263bee532556ee |
| crates/mu-tui/tests/keymap.rs | 2070d46fcf2012a1bc6cac71c643f03adc0ac611 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | 377c1e915fdd268c546631186eb2b6df7306ebde |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 8e0ec6d65e6054af64e90315756b7cece63b3ee6 |
| crates/mu-tui/tests/support/mod.rs | 17116f511584ed06e14d02da005b247a7a4ac387 |
| crates/mu-tui/tests/update.rs | 688c54ae1b5884be0db98f82d64f4418be1e0fc3 |
| docs/src/content/docs/guides/client.md | ad851224a7a089ce4f8326995c95f30203a53875 |
| openspec/changes/command-completion/.openspec.yaml | c8c839a405e5634b92ccec2e6350d3c9cc9b3950 |
| openspec/changes/command-completion/clarify.md | 9d8b2a13c54378ceee207573b7e747b2a8320990 |
| openspec/changes/command-completion/design.md | 2a5c115a3b7699f6cb0a903a4e2251d85881276f |
| openspec/changes/command-completion/proposal.md | 7d5c6f40b955d93f494d76eed64376bb242548f7 |
| openspec/changes/command-completion/specs/client-config/spec.md | 46dd28514a421b5b6e00937345381a3b2f5da0e5 |
| openspec/changes/command-completion/specs/client-overlay/spec.md | 6230f9350725338a4b368479f170b641a3c2ea44 |
| openspec/changes/command-completion/specs/client-theme/spec.md | 847e70db77b6fccceb4c9f57b58a38c44c83ebb2 |
| openspec/changes/command-completion/specs/command-completion/spec.md | a4fd2411b5faa30814b94733021726ade37df14b |
| openspec/changes/command-completion/tasks.md | sha256:8763f07464f956ea7b2195f541705721518f56efef652054663fd5070b0df648 |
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
