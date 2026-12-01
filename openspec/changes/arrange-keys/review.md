---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T17:24:20+00:00
head: 79ee1b15c37ef35d5ef0b24ff9c9624dc97e3dc8
round: 5
next_id: 20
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
| R-19 | verify | blocker | deviates-design | The help and the detail area show a bound wheel step as `wheel up` or `wheel down`, but this change makes `wheel-up` and `wheel-down` the key names of the configuration. The requirement says the keys show in the key names of the configuration, so the row of scroll-up shows a name that a layer cannot bind, and the guide table names the same binding `wheel-up`. No scenario covers a wheel step in the help, and Not covered does not list it. | specs/entry-view/spec.md > Requirement: The keys of an entry come from the keymaps in use — "The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined "; scope basis: design.md > D7: The help shows the keys of an arrange entry — "The wheel steps show as `wheel up` and `wheel down`, as today." | Show a wheel step in the entry view by its key name (`wheel-up`, `wheel-down`), for example by taking the name from the mu-config key name, change a_wheel_bind_is_a_key to read `wheel-up`, and change the last sentence of D7. If the owner keeps `wheel up`, state the exception in the requirement instead. |  | scope? in-change 0.84; severity? should-fix 0.65 | wrong-behaviour |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-12 | suggestion | deferred | A proptest that the four key tables read back through key_tables and to_keys; the plan covers each table with one example. | https://github.com/seanb4t/mu-portal/issues/266 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0a6397225c2dacb2e92b9101e4d615d7e6c8c739 | 3cd5f688cb6026822e0a671f75646d0cbf806e5133c4f8037e99c35c2738bd77 | d6c64c5487a6 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 250f7a6181c5a839b17dc4803233f443fa263a391be5ad97051df6219590a7a2 | 78cb1fd93bd6 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 7fae7951dbcb2bb33e2d344843a31dbfb99af28c | 95a19e0837bade3b47e8dae65d89d0b2ecac89324b36a2a9343ef6267db94b6c | 78cb1fd93bd6 | changes-requested | 4 | 0 | 0 | 13 |  |
| 4 | implementation | retry | 794800f454ecb511b658b1b2986142f76043dd46 | 95a19e0837bade3b47e8dae65d89d0b2ecac89324b36a2a9343ef6267db94b6c | 78cb1fd93bd6 | approve | 0 | 0 | 0 | 4 |  |
| 5 | implementation | pass | 79ee1b15c37ef35d5ef0b24ff9c9624dc97e3dc8 | b5eb9873912740ee820f08f07a0553943d4f7c727cfdda444497d187e8d33567 | 9d517c06a829 | changes-requested | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each entry has one group | MET | crates/mu-tui/src/registry.rs:74 — "pub const ALL: [Self; 10] = ["; crates/mu-tui/src/registry.rs:82 — "Self::Arrange,"; crates/mu-tui/src/registry.rs:109 — "pub group: Group,"; crates/mu-tui/src/registry.rs:557 — "Group::Arrange,"; crates/mu-tui/src/entry_view.rs:745 — ".filter(\|id\| id.entry().group == group)"; crates/mu-tui/tests/app.rs:1778 — "mu_tui::ENTRIES.iter().any(\|entry\| entry.group == group),"; crates/mu-tui/tests/app.rs:1795 — "Some(mu_tui::Group::Modal),"; crates/mu-tui/tests/update.rs:3030 — ""Editor", "History", "Scroll", "Focus", "Worlds", "Panes", "Layouts", "Arrange"," |  | 5 |
| A bad binding of a modal key makes its layer bad | MET | crates/mu-config/src/layer.rs:228 — ""{key} is no key context: the only tables in keys are modal, completion and arrange""; crates/mu-config/src/layer.rs:411 — "KeyContext::Panes => {"; crates/mu-server/src/store.rs:372 — "format!("{}: {}", context.path(&error.key), error.reason)"; crates/mu-cli/tests/config_store.rs:433 — "let dir = ConfigDir::empty().file("clients/global.toml", "[keys.editor]\\n\\"q\\" = \\"quit\\"\\n");"; crates/mu-cli/tests/config_store.rs:418 — "&["clients/global.toml", "ctrl+n", "focus-next"],"; crates/mu-cli/tests/config_store.rs:427 — "&["clients/global.toml", "alt+x", "modal-run"]," |  | 5 |
| The keys table holds the panes context | MET | crates/mu-config/src/layer.rs:409 — "format!("{value} runs only in arrange mode, so bind it in keys.arrange")"; crates/mu-config/src/entries.rs:208 — "arrange("arrange-save"),"; crates/mu-cli/tests/config_store.rs:463 — "&["clients/global.toml", "alt+s", "arrange-save"],"; crates/mu-cli/tests/client.rs:3988 — "rows.iter().any(\|row\| row.contains("╭Commands"))"; crates/mu-config/tests/keys.rs:286 — "panes.starts_with("arrange-save runs only in arrange mode, so bind it in keys.arrange")," |  | 5 |
| The table keys.arrange binds the keys of arrange mode | MET | crates/mu-tui/src/config.rs:82 — "KeyContext::Arrange => self.arrange_keymap = keymap,"; crates/mu-tui/src/arrange.rs:448 — "match self.arrange_keymap.get(&key) {"; crates/mu-tui/src/keymap.rs:395 — "Binding::None => keymap.bind(chord, EntryId::of("ignore")),"; crates/mu-cli/src/config_verb.rs:180 — "(KeyContext::Arrange, &reply.arrange_bindings),"; crates/mu-cli/tests/client.rs:4017 — "\|shown\| has_config_line(shown, "layout = \\"laptop\\" # clients/devices/laptop.toml"),"; crates/mu-cli/tests/client.rs:4044 — "row.starts_with("tabs: ")"; crates/mu-cli/tests/config_store.rs:446 — "let line = "\\n\\"q\\" = \\"arrange-cancel\\" # clients/devices/laptop.toml\\n";" |  | 5 |
| A bad binding of an arrange key makes its layer bad | MET | crates/mu-config/src/layer.rs:421 — ""{value} does not run in arrange mode: keys.arrange binds the arrange entries, undo and quit""; crates/mu-config/src/entries.rs:163 — "contexts: Contexts::PANES.union(Contexts::ARRANGE),"; crates/mu-cli/tests/config_store.rs:475 — "&["clients/global.toml", "ctrl+n", "focus-next"],"; crates/mu-cli/tests/config_store.rs:487 — "&["clients/global.toml", "q", "arrange-cancel"],"; crates/mu-config/tests/keys.rs:289 — "for context in [KeyContext::Modal, KeyContext::Completion] {" |  | 5 |
| A wheel name binds a step of the mouse wheel | MET | crates/mu-config/src/key.rs:110 — "("wheel-up", Key::WheelUp),"; crates/mu-tui/src/keymap.rs:385 — "Binding::None => keymap.unbind_wheel(step),"; crates/mu-tui/src/update.rs:891 — "return match step.and_then(\|step\| keymap.wheel(step)) {"; crates/mu-tui/src/update.rs:1099 — "let Some(entry) = model.keymap.wheel(step) else {"; crates/mu-cli/tests/client.rs:4061 — ".wait_top("the focus on beta/bryn", \|top\| top.contains("[beta/bryn]"))"; crates/mu-cli/tests/client.rs:4076 — "detail_shows(&client, "· send the text of the editor as one line").await;"; crates/mu-cli/tests/config_store.rs:500 — "let line = "\\n\\"wheel-up\\" = \\"scroll-page-up\\" # clients/devices/laptop.toml\\n";" |  | 5 |
| A wheel name takes no modifier | MET | crates/mu-config/src/key.rs:172 — "if matches!(key, Key::WheelUp \| Key::WheelDown) && modifiers != Modifiers::default() {"; crates/mu-cli/tests/config_store.rs:515 — "&["clients/global.toml", "ctrl+wheel-up"],"; crates/mu-config/tests/keys.rs:394 — "for modifier in ["ctrl", "alt", "shift", "super"] {" |  | 5 |
| The guide lists the default keys of each context | MET | docs/src/content/docs/guides/client.md:515 — "The keys of arrange mode, which `[keys.arrange]` changes. No step of the mouse wheel has a binding:"; docs/src/content/docs/guides/client.md:556 — "\| `ctrl+z` \| `undo` \|"; docs/src/content/docs/guides/client.md:479 — "\| `wheel-up` \| `scroll-up` \|"; crates/mu-tui/src/keymap.rs:299 — "keymap.bind(Chord::ctrl('z'), EntryId::of("undo"));"; crates/mu-tui/tests/keymap.rs:379 — "assert_eq!(tables.len(), keymaps.len());"; crates/mu-tui/tests/keymap.rs:381 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");" |  | 5 |
| A modal takes the mouse while it is open | MET | crates/mu-tui/src/update.rs:886 — "let keymap = if open.menu().is_some() {"; crates/mu-tui/src/update.rs:891 — "return match step.and_then(\|step\| keymap.wheel(step)) {"; crates/mu-tui/src/keymap.rs:385 — "Binding::None => keymap.unbind_wheel(step),"; crates/mu-tui/src/keymap.rs:324 — "keymap.bind_wheel(Wheel::Down, EntryId::of("modal-down"));"; crates/mu-tui/src/config.rs:81 — "KeyContext::Completion => self.completion_keymap = keymap,"; crates/mu-tui/tests/app.rs:5867 — "&[(mu_config::KeyContext::Completion, &[("wheel-down", "none")])],"; crates/mu-tui/tests/app.rs:5875 — "assert_eq!(menu_selected(&app), Some(0));"; crates/mu-tui/tests/app.rs:5859 — "assert_eq!((after_down, menu_selected(&app)), (Some(1), Some(0)));"; crates/mu-tui/tests/update.rs:2745 — "assert_eq!((effects, open, model.input_id()), (vec![], true, first));"; crates/mu-tui/tests/app.rs:4492 — "before == after && !after.modifier.contains(Modifier::BOLD),"; crates/mu-tui/tests/update.rs:2753 — "selected(&model).starts_with("send-lines ")," |  | 5 |
| Help opens the entry view in the help layout | MET | crates/mu-tui/src/registry.rs:82 — "Self::Arrange,"; crates/mu-tui/src/entry_view.rs:738 — "for group in Group::ALL {"; crates/mu-tui/tests/update.rs:2998 — "let worlds = rows.iter().position(\|row\| row == "── Worlds ");"; crates/mu-tui/tests/update.rs:3030 — ""Editor", "History", "Scroll", "Focus", "Worlds", "Panes", "Layouts", "Arrange"," |  | 5 |
| Palette opens the entry view in the palette layout | MET | crates/mu-tui/src/entry_view.rs:537 — ".filter(\|id\| !(palette && is_modal(*id)))"; crates/mu-tui/src/entry_view.rs:732 — "!id.entry().runs_in(KeyContext::Panes)"; crates/mu-tui/tests/update.rs:3097 — ".any(\|row\| row.starts_with("modal-") \|\| row.starts_with("arrange-"))"; crates/mu-tui/tests/update.rs:3100 — "&& help.iter().any(\|row\| row.starts_with("arrange-save")),"; crates/mu-tui/tests/update.rs:3078 — "&& first_entry(&model).starts_with("send ")" |  | 5 |
| The keys of an entry come from the keymaps in use | MET | crates/mu-tui/src/entry_view.rs:143 — "} else if id.entry().runs_in(KeyContext::Arrange) {"; crates/mu-tui/src/update.rs:1602 — "&model.arrange_keymap,"; crates/mu-tui/src/keymap.rs:279 — "(KeyCode::Enter, "arrange-save"),"; crates/mu-tui/tests/app.rs:4302 — "assert!(row.contains("enter"), "{row}");"; crates/mu-tui/tests/update.rs:3049 — "send.contains("enter, ctrl+m") && next.contains("ctrl+n") && !next.contains("ctrl+n,"),"; crates/mu-cli/tests/client.rs:3951 — ".is_some_and(\|row\| row.contains("ctrl+n") && row.contains("alt+n"))"; crates/mu-cli/tests/client.rs:3969 — "assert!(!row.contains("ctrl+n"), "{row}");" |  | 5 |
| Arrange mode marks each block | MET | crates/mu-tui/src/arrange.rs:173 — "pick_key(keymap, index + 1).map(\|key\| key.to_uppercase())"; crates/mu-tui/src/arrange.rs:447 — "pub(crate) fn arrange_key(&mut self, key: KeyEvent) -> Vec<Effect> {"; crates/mu-tui/tests/arrange.rs:138 — "rows[23].starts_with("enter save  esc cancel  a-z pick"),"; crates/mu-tui/tests/arrange.rs:151 — "assert_eq!(app.input(), "draft");" |  | 5 |
| Arrange mode moves a block with three keys | MET | crates/mu-tui/src/arrange.rs:486 — "ArrangeAct::Place(side) => {"; crates/mu-tui/src/arrange.rs:497 — "ArrangeAct::Stack => {"; crates/mu-tui/tests/arrange.rs:181 — "assert!(rows[18].contains("alpha/aria]"), "{rows:?}");"; crates/mu-tui/tests/arrange.rs:191 — "assert!(rows[23].contains("editor"), "{rows:?}");" |  | 5 |
| Arrange mode adds, hides and resizes | MET | crates/mu-tui/src/arrange.rs:457 — "if entry == EntryId::of("undo") {"; crates/mu-tui/src/arrange.rs:278 — "pick_key(keymap, count + index + 1)?,"; crates/mu-tui/tests/arrange.rs:205 — "assert_eq!(area_of(&app, "statusline"), (0, 22, 80, 1));"; crates/mu-tui/tests/arrange.rs:671 — "assert!(app.arranges() && app.layout().lines() == DEFAULT);"; crates/mu-tui/tests/arrange.rs:299 — "assert_eq!(app.layout().lines()[3], "tabs below main");" |  | 5 |
| Enter saves and Esc restores | MET | crates/mu-tui/src/arrange.rs:437 — "if &mode.before == self.layout() {"; crates/mu-tui/src/arrange.rs:475 — "if mode.picked.is_some() \|\| mode.adding {"; crates/mu-tui/tests/arrange.rs:354 — "assert_eq!(key(&mut app, KeyCode::Enter, Modifiers::NONE), []);"; crates/mu-tui/tests/arrange.rs:325 — "assert_eq!(app.layout().lines(), DEFAULT);" |  | 5 |
| Arrange mode has its own key context | MET | crates/mu-tui/src/update.rs:898 — "return match model.arrange_keymap.wheel(step) {"; crates/mu-tui/src/update.rs:1215 — "if entry.runs_in(KeyContext::Arrange) && !entry.runs_in(KeyContext::Panes) {"; crates/mu-tui/tests/arrange.rs:661 — "assert!(app.arranges() && app.focused().map(str::to_owned) == focused);"; crates/mu-tui/tests/arrange.rs:642 — ".contains("/arrange-save is not a command, because it acts only in arrange mode"),"; crates/mu-tui/tests/arrange.rs:717 — "assert!(app.arranges() && app.layout().lines() == DEFAULT);" |  | 5 |
| The default keys of arrange mode | MET | crates/mu-tui/src/keymap.rs:299 — "keymap.bind(Chord::ctrl('z'), EntryId::of("undo"));"; crates/mu-tui/tests/keymap.rs:381 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");"; crates/mu-tui/tests/arrange.rs:692 — "[Effect::Quit]"; crates/mu-tui/tests/arrange.rs:707 — "assert_eq!(rows(&mut app), before, "{kind:?}");" |  | 5 |
| The marks and the last row show the keys of the arrange keymap | MET | crates/mu-tui/src/arrange.rs:112 — "(keys_part(keymap, &["arrange-save"]), "save"),"; crates/mu-tui/src/arrange.rs:173 — "pick_key(keymap, index + 1).map(\|key\| key.to_uppercase())"; crates/mu-tui/tests/arrange.rs:754 — "assert!(rows[2].starts_with("F2"), "{rows:?}");"; crates/mu-tui/tests/arrange.rs:763 — "rows[0].starts_with('A') && rows[2].starts_with("Welcome"),"; crates/mu-tui/tests/arrange.rs:789 — "&& rebound.starts_with("s save  esc cancel  marks pick")" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Each group holds an entry | crates/mu-tui/tests/app.rs: each_group_holds_an_entry; crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 5 |
| An entry of the panes in the modal table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_modal_table | covered | pass | 5 |
| A modal entry in the keys table | crates/mu-cli/tests/config_store.rs: a_modal_entry_in_the_keys_table | covered | pass | 5 |
| An unknown key context | crates/mu-cli/tests/config_store.rs: an_unknown_key_context | covered | pass | 5 |
| The palette on a key of a layer | crates/mu-cli/tests/client.rs: the_palette_on_a_key_of_a_layer | covered | pass | 5 |
| An arrange entry in the keys table | crates/mu-cli/tests/config_store.rs: an_arrange_entry_in_the_keys_table | covered | pass | 5 |
| A rebound save key | crates/mu-cli/tests/client.rs: a_rebound_save_key | covered | pass | 5 |
| A removed arrange key | crates/mu-cli/tests/client.rs: a_removed_arrange_key | covered | pass | 5 |
| The source of an arrange key | crates/mu-cli/tests/config_store.rs: the_source_of_an_arrange_key | covered | pass | 5 |
| An entry of the panes in the arrange table | crates/mu-cli/tests/config_store.rs: an_entry_of_the_panes_in_the_arrange_table | covered | pass | 5 |
| An arrange entry in the modal table | crates/mu-cli/tests/config_store.rs: an_arrange_entry_in_the_modal_table | covered | pass | 5 |
| The wheel focuses the next world | crates/mu-cli/tests/client.rs: the_wheel_focuses_the_next_world | covered | pass | 5 |
| A removed wheel step in a modal | crates/mu-cli/tests/client.rs: a_removed_wheel_step_in_a_modal | covered | pass | 5 |
| The source of a wheel binding | crates/mu-cli/tests/config_store.rs: the_source_of_a_wheel_binding | covered | pass | 5 |
| Ctrl with the wheel | crates/mu-cli/tests/config_store.rs: ctrl_with_the_wheel | covered | pass | 5 |
| The arrange table of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 5 |
| The wheel rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 5 |
| A click under the modal | crates/mu-tui/tests/update.rs: a_click_under_the_modal | covered | pass | 5 |
| A move over a rule | crates/mu-tui/tests/app.rs: a_move_over_a_rule | covered | pass | 5 |
| The wheel scrolls the modal | crates/mu-tui/tests/update.rs: the_wheel_scrolls_the_modal | covered | pass | 5 |
| The wheel moves the completion menu | crates/mu-tui/tests/app.rs: the_wheel_moves_the_completion_menu | covered | pass | 5 |
| The completion table binds the wheel of the menu | crates/mu-tui/tests/app.rs: the_completion_table_binds_the_wheel_of_the_menu | covered | pass | 5 |
| /help opens the help layout | crates/mu-tui/tests/update.rs: slash_help_opens_the_help_layout | covered | pass | 5 |
| The groups are in order | crates/mu-tui/tests/update.rs: the_groups_are_in_order | covered | pass | 5 |
| Ctrl+Shift+P opens the palette | crates/mu-tui/tests/update.rs: ctrl_shift_p_opens_the_palette | covered | pass | 5 |
| The palette lists no modal entry | crates/mu-tui/tests/update.rs: the_palette_lists_no_modal_entry | covered | pass | 5 |
| The keys of an entry | crates/mu-tui/tests/update.rs: the_keys_of_an_entry | covered | pass | 5 |
| The keys of an arrange entry | crates/mu-tui/tests/app.rs: the_help_lists_the_keys_of_arrange_mode | covered | pass | 5 |
| The keys of a layer | crates/mu-cli/tests/client.rs: the_keys_of_a_layer | covered | pass | 5 |
| A removed key does not show | crates/mu-cli/tests/client.rs: a_removed_key_does_not_show | covered | pass | 5 |
| The letters | crates/mu-tui/tests/arrange.rs: the_letters | covered | pass | 5 |
| Typing in arrange mode | crates/mu-tui/tests/arrange.rs: typing_in_arrange_mode | covered | pass | 5 |
| The tabs go below the output | crates/mu-tui/tests/arrange.rs: the_tabs_go_below_the_output | covered | pass | 5 |
| A refused stack | crates/mu-tui/tests/arrange.rs: a_refused_stack | covered | pass | 5 |
| Add the statusline | crates/mu-tui/tests/arrange.rs: add_the_statusline | covered | pass | 5 |
| Undo | crates/mu-tui/tests/arrange.rs: undo | covered | pass | 5 |
| A letter bound to undo still picks | crates/mu-tui/tests/arrange.rs: a_letter_bound_to_undo_still_picks | covered | pass | 5 |
| Undo on another key | crates/mu-tui/tests/arrange.rs: undo_on_another_key | covered | pass | 5 |
| Enter with no change | crates/mu-tui/tests/arrange.rs: enter_with_no_change_saves_nothing | covered | pass | 5 |
| Esc restores | crates/mu-tui/tests/arrange.rs: esc_restores | covered | pass | 5 |
| An entry of the panes does nothing | crates/mu-tui/tests/arrange.rs: an_entry_of_the_panes_does_nothing_in_arrange_mode | covered | pass | 5 |
| An arrange entry is no command | crates/mu-tui/tests/arrange.rs: an_arrange_entry_is_no_command | covered | pass | 5 |
| Ctrl+C quits in arrange mode | crates/mu-tui/tests/arrange.rs: ctrl_c_quits_in_arrange_mode | covered | pass | 5 |
| The wheel does nothing in arrange mode | crates/mu-tui/tests/arrange.rs: the_wheel_does_nothing_in_arrange_mode | covered | pass | 5 |
| A rebound pick key moves the mark | crates/mu-tui/tests/arrange.rs: a_rebound_pick_key_moves_the_mark | covered | pass | 5 |
| The last row follows a rebind | crates/mu-tui/tests/arrange.rs: the_last_row_follows_a_rebind | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=every_context_runs_quit) | test(=undo_binds_in_the_panes_and_arrange_mode) | test(=help_and_quit_bind_in_both_contexts)'`
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(/arrange|an_unknown_key_context/)'`
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_wheel_name_takes_no_modifier) | test(=key_names_read_back)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/arrange|wheel|an_unknown_key_context|an_entry_of_the_panes_in_the_modal_table|a_modal_entry_in_the_keys_table/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/wheel/)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=each_arrange_entry_has_a_default_key)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/wheel|a_click_under_the_modal|a_move_over_a_rule/)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_guide_lists_every_default_key) | test(=a_chord_names_each_key_of_the_guide)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/is_no_command/)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(/the_letters|rebound_pick_key|no_key_shows_no_mark|row_follows|add_the_statusline/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_palette_lists_no_modal_entry)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(/a_rebound_save_key|a_removed_arrange_key|the_wheel_focuses_the_next_world|a_removed_wheel_step_in_a_modal|the_palette_on_a_key_of_a_layer/)'`
- exit 0: `rg -n 'keys.arrange' docs/src/content/docs`
- exit 0: `mise run check`
- exit 0: `rg -n '^verdict' openspec/changes/arrange-keys/review.md`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_rebound_save_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_arrange_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_key_does_not_show)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_wheel_step_in_a_modal)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_keys_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_palette_on_a_key_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_wheel_focuses_the_next_world)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_modal_entry_in_the_keys_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_arrange_entry_in_the_keys_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_arrange_entry_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_arrange_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_entry_of_the_panes_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_key_context)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=ctrl_with_the_wheel)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_wheel_binding)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_an_arrange_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_move_over_a_rule)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_group_holds_an_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_completion_table_binds_the_wheel_of_the_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_the_keys_of_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_wheel_moves_the_completion_menu)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_letter_bound_to_undo_still_picks)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_rebound_pick_key_moves_the_mark)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_refused_stack)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=add_the_statusline)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_arrange_entry_is_no_command)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_entry_of_the_panes_does_nothing_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=ctrl_c_quits_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=enter_with_no_change_saves_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=esc_restores)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_last_row_follows_a_rebind)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_letters)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_tabs_go_below_the_output)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_wheel_does_nothing_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=typing_in_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=undo_on_another_key)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_guide_lists_every_default_key)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_under_the_modal)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=ctrl_shift_p_opens_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=slash_help_opens_the_help_layout)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_groups_are_in_order)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_keys_of_an_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_palette_lists_no_modal_entry)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_wheel_scrolls_the_modal)'`

## Dropped

None.

## Lens notes

- verify: each_group_holds_an_entry is unchanged by the diff and checks the registry that help_rows renders, not the rendered rows after F1. help_rows pushes a heading for every group even when it is empty, so the ten headings of the_groups_are_in_order alone would not prove an entry under each; the registry assertion closes that.
- verify: The tests of this requirement ran in the workspace run of mise run check (cargo nextest run --workspace --locked), which exited 0.
- verify: The sentence 'A wheel step with a modifier held SHALL run the binding of the step' has no scenario. on_mouse reads no modifier of a wheel report (crates/mu-tui/src/update.rs 880-884), and Not covered of design.md lists the case, so no finding.
- verify: The guide scenarios hold through I1: the_guide_lists_every_default_key compares each of the four guide tables with Keymap::default, modal, completion and arrange, and Keymap::arrange binds ctrl+z to undo, a to arrange-pick-1 and no wheel step (crates/mu-tui/src/keymap.rs 293-300).
- verify: Prior row R-10 stays closed: a_wheel_name_takes_no_modifier now refuses ctrl, alt, shift and super with both wheel names (crates/mu-config/tests/keys.rs 391-401).
- verify: The fix of R-15 and R-17 holds: the_completion_table_binds_the_wheel_of_the_menu now binds wheel-down = none in KeyContext::Completion through apply_config and asserts that row 0 stays selected. A menu that read modal_keymap or the default Keymap::completion() would select row 1, as the_wheel_moves_the_completion_menu shows.
- verify: on_mouse returns before it records hover or reaches press_left while a modal is open, so a move lights no rule and a press neither closes the modal nor moves the focus.
- verify: The tests the_keys_of_a_layer and a_removed_key_does_not_show of crates/mu-cli/tests/client.rs match no filter of the named verification runs; they passed in run 16, mise run check, whose test task runs cargo nextest run --workspace --locked.
- verify: the_help_lists_the_keys_of_arrange_mode fails while arrange entries read the modal or the panes keymap: neither binds arrange-save, and its description holds no `enter`.
- verify: All 16 tasks of apply.json are done, and the 17 verification runs exited 0. Runs 10 and 11 cover crates/mu-tui/tests/arrange.rs, run 6 and run 8 cover the keymap tests.
- verify: the_last_row_follows_a_rebind reaches `marks pick` because `s = arrange-save` takes the key of arrange-pick-19, not through its `f2` binding, which only adds a second key to slot 2. The assertion still checks the THEN of the scenario and the a-z/marks switch of D4.
- verify: keys_row in crates/mu-tui/src/arrange.rs names the first key of each entry, and leaves out undo and quit, as D4 states. The spec sentence that the last row names each key of the mode by its key name is read as the naming style, so no finding.
- verify: unlisted-edge: a stack pane whose blocks have marks of more than one character, such as `F2` and `CTRL+A`, shows them joined with no separator, because marks() collects the uppercase key names into one string. No scenario and no line of Not covered names it, and no stated scenario gives a wrong result on it.
- verify: prior rows R-1, R-5, R-6, R-7, R-8, R-11, R-16 and R-18 that touch this batch stay closed: the code at head undoes through ArrangeAct::Undo, routes the wheel through arrange_keymap, and the tests of the fallback, the null mark, the pick row and the scrolled-back wheel exist and assert their THEN.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode adds, hides and resizes"],"The key of `undo` in `[keys.arrange]` SHALL undo the last change of this mode."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D3 sends undo in arrange mode to run_entry, whose Action::Undo undoes the text of the editor, not the last change of arrange mode. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"the part \\"Default keys\\" of the client guide lists the new tables, and the test that compares the guide with the default keymaps covers them"] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.79 | The goal and a What Changes item ask that the guide part Default keys lists the new tables and that the guide test covers them, but no requirement of the delta specs states it; only D8 and I1 do. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"Each entry builds `Action::Arrange(ArrangeAct)`."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? blocker 0.70 | D2 and task 4.1 add Action::Arrange(ArrangeAct), but Action::Arrange already exists at head as the action of the entry arrange that starts the mode, and Action lives in update.rs, not registry.rs. Reusing the name breaks Alt+L and /arrange. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"The completion and the command path already refuse an entry that does not run in the panes, so they need no change."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D2 says the command path needs no change, but its refusal of an entry that does not run in the panes says it acts only on an open modal, which is false for an arrange entry. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The arrange keymap"],"The entry goes to `run_entry`. So `undo` and `quit` keep their own code, and the quit that waits for a second press works."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D3 sends undo from arrange_key to run_entry, whose Action::Undo body undoes the editor text. No decision or task makes undo reach the arrange undo stack, so I5 has no enforcement point for undo, and the undo test never checks the editor text. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The wheel in arrange mode is tested only on the null case. `the_wheel_does_nothing_in_arrange_mode` passes if on_mouse keeps ignoring the wheel in arrange mode and never reads arrange_keymap, so the rule that a wheel step goes to the arrange context has no test. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The fallback of a key with modifiers to the plain key in arrange mode has no test on either side: no task presses Ctrl+A to pick block a, and none checks that a modified key bound to none does not fall back. A lookup with get_exact passes every planned test. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The marks and the last row show the keys of the arrange keymap"],"A block whose slot has no key SHALL show no mark."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The null case of a mark has no test: no task builds a slot with no key and asserts that its block shows no mark. `a_rebound_pick_key_moves_the_mark` asserts only that `F2` shows. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: The arrange entries"],"`undo` gets `PANES \| ARRANGE`. `quit` keeps `ALL`, which now holds the arrange context."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The accept side of I4 for undo is untested in mu-config: no task asserts that check_keys(KeyContext::Arrange) takes `undo`, or that it refuses `help`, which runs in the panes and a modal. The tui test of `u = undo` builds the keymap without check_keys, so a missing ARRANGE on undo makes every layer with that binding bad and no planned test fails. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A wheel name takes no modifier"],"A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad."] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The test of a wheel name with a modifier names only Ctrl. Shift is the edge: KeyName::parse checks shift only against a Char key, so a refusal written beside that check lets `shift+wheel-up`, `alt+wheel-down` and `super+wheel-up` through, and the planned test still passes. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange.rs",214] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The last row after a pick and the `a-z`/`marks` switch of D4 have no test. Today the pick row hard-codes `a letter`, `< >`, `-` and `Esc`; `the_last_row_follows_a_rebind` checks only the row with no pick, so a pick row that keeps the fixed text passes every planned test. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/layer.rs",180] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/266; reason: A proptest that the four key tables read back through key_tables and to_keys; the plan covers each table with one example. |  |  |  | key_tables and KeyTables::to_keys form a round trip over unbounded maps of four tables, and the plan proves it with one example per table (`the_arrange_table_is_apart_from_the_bindings`). A missing arrange arm in to_keys shows only on a map that has an arrange binding. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/keymap.rs",119] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.78 | Shift with a letter, or a letter with Caps Lock, in arrange mode: Keymap::get looks up the chord as shift+a, then falls back to plain `A`, not `a`, so nothing picks. The spec says a modified key runs the plain key. No scenario and no line of Not covered names it. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/update.rs",1055] | resolved | resolved in round 3 from fixed 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.90 | A wheel step bound in [keys] to an editing entry, such as `newline` or `delete-to-line-start`, runs through wheel() and run_entry with no snapshot and no edited_since, so the ghost text and the completion undo steps go stale. Today no layer can bind the wheel, so the edge is new, and no scenario or Not covered line names it. |
| R-15 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/client-overlay/spec.md","Scenario: The completion table binds the wheel of the menu"],"**THEN** the first row of the menu is still selected"] | resolved | resolved in round 4 from fixed 53b88a09dd9889a10acf5be54f1e88316dad6a4b | 3 |  |  | The only test of the scenario binds wheel-down to none in [keys.modal], not in [keys.completion], and asserts that the menu moves to row 2. It proves that the menu does not read the modal keymap, but never asserts the THEN: with the completion table set to none, the first row stays selected. A menu that ignores the wheel bindings of [keys.completion] (for example, Keymap::completion() used in place of completion_keymap) passes it. No other test binds a wheel name in [keys.completion]. |
| R-16 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/arrange.rs",697] | resolved | resolved in round 4 from fixed 53b88a09dd9889a10acf5be54f1e88316dad6a4b | 3 |  |  | The only test of the scenario The wheel does nothing in arrange mode never scrolls the output back and never compares its rows. It passes if the wheel in arrange mode falls through to wheel() of the panes and scrolls the output, because that path returns no effect and leaves the layout alone. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A modal takes the mouse while it is open"] | resolved | resolved in round 4 from fixed 53b88a09dd9889a10acf5be54f1e88316dad6a4b | 3 |  |  | the requirement 'A modal takes the mouse while it is open' is PARTIAL: Four scenarios hold and are asserted. The scenario The completion table binds the wheel of the menu holds in the code, but its only test binds [keys.modal] and asserts row 2, so no test asserts that [keys.completion] wheel-down = none keeps the first row selected (ver-1). |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The default keys of arrange mode"] | resolved | resolved in round 4 from fixed 53b88a09dd9889a10acf5be54f1e88316dad6a4b | 3 |  |  | the requirement 'The default keys of arrange mode' is PARTIAL: The code holds both scenarios, and the guide test pins the default keys and the absence of a wheel step. But the only test of the scenario The wheel does nothing in arrange mode does not assert its THEN, that the scrolled-back output shows the same rows (ver-1). |
| R-19 | 5 | 5 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/entry-view/spec.md","Requirement: The keys of an entry come from the keymaps in use"],"The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined by `, `"] | fixed | 4c5632b55e28bd748d2e577ac0c59cc0bfa52443 | 5 |  | scope? in-change 0.84; severity? should-fix 0.65 | The help and the detail area show a bound wheel step as `wheel up` or `wheel down`, but this change makes `wheel-up` and `wheel-down` the key names of the configuration. The requirement says the keys show in the key names of the configuration, so the row of scroll-up shows a name that a layer cannot bind, and the guide table names the same binding `wheel-up`. No scenario covers a wheel step in the help, and Not covered does not list it. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/config_verb.rs | 9464a525bd4f3b314ccf9a926620c24525daa98d |
| crates/mu-cli/tests/client.rs | 13d4e54e7f49242b18483b451d3209aabf29d4f0 |
| crates/mu-cli/tests/config_store.rs | 63f816ecafed9f8552f97410414ca737f450ec4b |
| crates/mu-config/src/entries.rs | 5bade7e671a955297445f4affc5ee94a00579538 |
| crates/mu-config/src/key.rs | 954340656c7bdd48f8c23e355c1e04a2af8c5e8f |
| crates/mu-config/src/layer.rs | 8fa32043c5a8854ebc858bb571cea425fa277cc3 |
| crates/mu-config/src/lib.rs | faefa4087860a8e50a516ed66b909697c3775c2e |
| crates/mu-config/tests/keys.rs | 103132243faeb9197e32a0150678b7b73e0f82e3 |
| crates/mu-proto/proto/mu/v1/portal.proto | 0ed936cf65dacd7dc94f2d5f567337f3a4aec4f2 |
| crates/mu-server/src/service.rs | 8d040d8cbd482e8c548e19f308a6054f1398bf0d |
| crates/mu-server/src/store.rs | 93511ea49c84c1940b38fa3cf77e64a1e295e98f |
| crates/mu-tui/src/arrange.rs | 87efb3ad5b83e524b4cddd1052083d0e5db2bde5 |
| crates/mu-tui/src/config.rs | b145cf29c44b606a3d4164fcd4ce1844acf94f65 |
| crates/mu-tui/src/entry_view.rs | e5c359b97c2990ca4ef739f52a3939a940ac9ca9 |
| crates/mu-tui/src/keymap.rs | 93f34bf554aa30f0ff9598426650dac82eddf70f |
| crates/mu-tui/src/model.rs | c1ba3e0f080f6f8017f6856242e9ac0f0c9d09bf |
| crates/mu-tui/src/registry.rs | da1db3afce3848c1cb1e2351ef0abb298162cc96 |
| crates/mu-tui/src/update.rs | 5fc9eb94cda70bc054b820901c114884411d05a5 |
| crates/mu-tui/src/view.rs | 943b74d49162e4d55f72261ca6563c709b36d490 |
| crates/mu-tui/tests/app.rs | 010b990a700b753ff9ceedc8bef8cb3223e6a2fc |
| crates/mu-tui/tests/arrange.rs | 5915e333442cd310ff5b11c298d801b38b2197eb |
| crates/mu-tui/tests/keymap.rs | 3098cb2ae2be5ad76435e5ceb58ebf51a3575dd4 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | a16eb9db75e75ed728ee8be53b9c0d70f01160ab |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | 5b0e50cc3e7eaeed98eef76f790f6d9cbbfe8b0a |
| crates/mu-tui/tests/support/mod.rs | 33cdca2438b3c9c4a466f53bef86744485897c98 |
| crates/mu-tui/tests/update.rs | 230a9895f8957e89d57d54864f87d7142353dea5 |
| docs/src/content/docs/architecture/terminal-client.mdx | 309ac10229c438e3e25dfd35f4d77f3c6aabf4ae |
| docs/src/content/docs/contributing/tui-style.md | ac14a7006af3f7de8b4c19758bc93ae99959f5af |
| docs/src/content/docs/guides/client.md | 45e57541ff4e567049843917758a619165aaf9e1 |
| docs/src/content/docs/guides/layouts.md | c67995d53494bcf6f646a7ac50596a6d2bb7035a |
| openspec/changes/arrange-keys/.openspec.yaml | 0277cd06c405d35c241008d7cc20fd962fa4be1b |
| openspec/changes/arrange-keys/clarify.md | d7dc4d25a676553277d50f61f502169893139f89 |
| openspec/changes/arrange-keys/design.md | 71604f5af32c8a498d990912809823013ba9141d |
| openspec/changes/arrange-keys/proposal.md | bb39815e6765118837be753f75d2a5f6d213441b |
| openspec/changes/arrange-keys/specs/client-commands/spec.md | 87b464460d74c57b497cd28ebeeadf76339d1383 |
| openspec/changes/arrange-keys/specs/client-config/spec.md | 1d87a43314c84dffe2e85bfd58a34d0987ca1c2b |
| openspec/changes/arrange-keys/specs/client-overlay/spec.md | 07150511f3e76b29d44ec41031c51b979eae0942 |
| openspec/changes/arrange-keys/specs/entry-view/spec.md | 219d9f8509ec7153cb5500349b69243c0abbaa36 |
| openspec/changes/arrange-keys/specs/layout-editing/spec.md | 2aa5189439d8b8ae9f7f6c93db908f3df9725ed6 |
| openspec/changes/arrange-keys/tasks.md | sha256:3203d18395448c30d0e0869633f374296e4a259e0b3646a865e66725f4e420cb |
| openspec/review.json | absent |

## Plan review (2026-12-01)

Verdict approve at head 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
