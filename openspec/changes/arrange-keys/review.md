---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-01T16:16:34+00:00
head: 0a6397225c2dacb2e92b9101e4d615d7e6c8c739
round: 1
next_id: 15
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Every key binding of the client must be configurable: a key context for arrange mode, from the table [keys.arrange], with the same rules as [keys.modal] | goal | The table keys.arrange binds the keys of arrange mode; A bad binding of an arrange key makes its layer bad; Arrange mode has its own key context; The keys table holds the panes context; A bad binding of a modal key makes its layer bad; Arrange mode moves a block with three keys; Arrange mode adds, hides and resizes; Enter saves and Esc restores |
| Wheel bindings in the configuration, for the panes and for each key context | goal | A wheel name binds a step of the mouse wheel; A wheel name takes no modifier; A modal takes the mouse while it is open |
| the part "Default keys" of the client guide lists the new tables, and the test that compares the guide with the default keymaps covers them | goal | none |
| The letters that pick a block stay plain letters by default | goal | The default keys of arrange mode; Arrange mode marks each block |
| 26 slot entries arrange-pick-1 to arrange-pick-26 | goal | The default keys of arrange mode; The marks and the last row show the keys of the arrange keymap; Arrange mode moves a block with three keys |
| ctrl+c = quit by default in arrange mode | goal | The default keys of arrange mode |
| A new key context, `arrange`, with the table `[keys.arrange]`. It follows the rules of `[keys.modal]`. | what-changes | The table keys.arrange binds the keys of arrange mode; A bad binding of an arrange key makes its layer bad; Arrange mode has its own key context; The keys table holds the panes context; A bad binding of a modal key makes its layer bad |
| New entries that run only in arrange mode, in a new help group `Arrange` | what-changes | Arrange mode has its own key context; The default keys of arrange mode; Arrange mode moves a block with three keys; Arrange mode adds, hides and resizes; Enter saves and Esc restores |
| `[keys.arrange]` also binds `undo` (Ctrl+Z) and `quit` (Ctrl+C). Today Ctrl+C does nothing in arrange mode. | what-changes | The default keys of arrange mode; Arrange mode adds, hides and resizes |
| The mark of a block and the last row of arrange mode show the keys of the arrange keymap. So a rebind changes what the screen shows. | what-changes | The marks and the last row show the keys of the arrange keymap; Arrange mode marks each block |
| Two new key names, `wheel-up` and `wheel-down`, bind a step of the mouse wheel in `[keys]` and in each key context table. The defaults do not change. | what-changes | A wheel name binds a step of the mouse wheel; A wheel name takes no modifier; The default keys of arrange mode |
| The completion menu takes its wheel steps from `[keys.completion]`. Today it takes them from the modal context. | what-changes | A modal takes the mouse while it is open |
| The part "Default keys" of the client guide lists the arrange table and the wheel step of each context. The test that compares the guide with the default keymaps covers both. | what-changes | none |
| The proto reply of the client configuration gets a field for the arrange bindings, and `mu config show` prints `[keys.arrange]` with the source of each binding. | what-changes | The table keys.arrange binds the keys of arrange mode |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | D3 sends undo in arrange mode to run_entry, whose Action::Undo undoes the text of the editor, not the last change of arrange mode. | specs/layout-editing/spec.md > Requirement: Arrange mode adds, hides and resizes — "The key of `undo` in `[keys.arrange]` SHALL undo the last change of this mode." | State in D3 that undo in arrange mode pops the undo list of the mode, as the last arm of arrange_key does today, and does not reach act_completion. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The goal and a What Changes item ask that the guide part Default keys lists the new tables and that the guide test covers them, but no requirement of the delta specs states it; only D8 and I1 do. | .openspec.yaml > goal — "the part "Default keys" of the client guide lists the new tables, and the test that compares the guide with the default " | Add a requirement, such as to client-config, that the part Default keys of the client guide lists each default key and wheel step of the four contexts, with a scenario on what the file holds. |  | severity? should-fix 0.79 | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | D2 and task 4.1 add Action::Arrange(ArrangeAct), but Action::Arrange already exists at head as the action of the entry arrange that starts the mode, and Action lives in update.rs, not registry.rs. Reusing the name breaks Alt+L and /arrange. | design.md > D2: The arrange entries — "Each entry builds `Action::Arrange(ArrangeAct)`." | Name the new variant apart, such as Action::ArrangeAct(ArrangeAct), and say in D2 and task 4.1 that it goes into the Action enum of crates/mu-tui/src/update.rs. |  | severity? blocker 0.70 | wrong-behaviour |
| R-4 | plan-approach | should-fix | in-change | D2 says the command path needs no change, but its refusal of an entry that does not run in the panes says it acts only on an open modal, which is false for an arrange entry. | design.md > D2: The arrange entries — "The completion and the command path already refuse an entry that does not run in the panes, so they need no change." | Have check_command give an arrange entry its own reason, such as that it runs only in arrange mode, and drop the claim of no change from D2. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | D3 sends undo from arrange_key to run_entry, whose Action::Undo body undoes the editor text. No decision or task makes undo reach the arrange undo stack, so I5 has no enforcement point for undo, and the undo test never checks the editor text. | design.md > D3: The arrange keymap — "The entry goes to `run_entry`. So `undo` and `quit` keep their own code, and the quit that waits for a second press work" | In D3, map undo in arrange mode to the arrange undo (an ArrangeAct::Undo or an arrange branch of Action::Undo in act). In task 4.2 add the test `undo_keeps_the_editor_text` to crates/mu-tui/tests/arrange.rs: type `draft`, Alt+L, `a`, `-`, Ctrl+Z, Esc, then assert the editor holds `draft` and the layout is DEFAULT. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The wheel in arrange mode is tested only on the null case. `the_wheel_does_nothing_in_arrange_mode` passes if on_mouse keeps ignoring the wheel in arrange mode and never reads arrange_keymap, so the rule that a wheel step goes to the arrange context has no test. | specs/layout-editing/spec.md > Requirement: Arrange mode has its own key context — "While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the pan" | In task 4.2 add the test `a_wheel_binding_in_arrange_mode` to crates/mu-tui/tests/arrange.rs: bind `wheel-up` to `undo` in the arrange keymap, hide the tabs with `a` and `-`, turn the wheel up one step, and assert the layout is DEFAULT. Add it to the Verify filter. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The fallback of a key with modifiers to the plain key in arrange mode has no test on either side: no task presses Ctrl+A to pick block a, and none checks that a modified key bound to none does not fall back. A lookup with get_exact passes every planned test. | specs/layout-editing/spec.md > Requirement: Arrange mode has its own key context — "A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier." | In task 4.2 add the tests `ctrl_with_a_letter_picks` (Ctrl+A, `b`, Down moves the tabs below the output) and `none_on_a_modified_key_does_not_fall_back` (arrange keymap with `ctrl+a` = none; Ctrl+A, `b`, Down leaves the layout DEFAULT) to crates/mu-tui/tests/arrange.rs. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | The null case of a mark has no test: no task builds a slot with no key and asserts that its block shows no mark. `a_rebound_pick_key_moves_the_mark` asserts only that `F2` shows. | specs/layout-editing/spec.md > Requirement: The marks and the last row show the keys of the arrange keymap — "A block whose slot has no key SHALL show no mark." | In task 4.3 add the test `a_slot_with_no_key_shows_no_mark` to crates/mu-tui/tests/arrange.rs: arrange keymap with `a` = none, press Alt+L, and assert the first cell of the tabs pane is not a reversed mark while the output still shows `B`. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | The accept side of I4 for undo is untested in mu-config: no task asserts that check_keys(KeyContext::Arrange) takes `undo`, or that it refuses `help`, which runs in the panes and a modal. The tui test of `u = undo` builds the keymap without check_keys, so a missing ARRANGE on undo makes every layer with that binding bad and no planned test fails. | design.md > D2: The arrange entries — "`undo` gets `PANES \| ARRANGE`. `quit` keeps `ALL`, which now holds the arrange context." | In task 1.1 add the test `undo_binds_in_the_panes_and_arrange_mode` to crates/mu-config/tests/keys.rs: check_keys of `u = undo` is Ok for Panes and Arrange and Err for Modal and Completion, and check_keys(Arrange) of `f1 = help` is Err. Add it to the Verify filter. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | The test of a wheel name with a modifier names only Ctrl. Shift is the edge: KeyName::parse checks shift only against a Char key, so a refusal written beside that check lets `shift+wheel-up`, `alt+wheel-down` and `super+wheel-up` through, and the planned test still passes. | specs/client-config/spec.md > Requirement: A wheel name takes no modifier — "A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad." | In task 1.3 make `a_wheel_name_takes_no_modifier` assert an error for each of `ctrl`, `alt`, `shift` and `super` with both `wheel-up` and `wheel-down`, and Ok for the two bare names. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | The last row after a pick and the `a-z`/`marks` switch of D4 have no test. Today the pick row hard-codes `a letter`, `< >`, `-` and `Esc`; `the_last_row_follows_a_rebind` checks only the row with no pick, so a pick row that keeps the fixed text passes every planned test. | crates/mu-tui/src/arrange.rs:214 — ""{}: a letter and an arrow place it, < > size it, - hides it, Esc drops it"," | In task 4.3 add the test `the_pick_row_follows_a_rebind` to crates/mu-tui/tests/arrange.rs: arrange keymap with `q` = arrange-cancel and `esc` = none, press `a`, and assert the last row contains `q` and not `Esc`. Extend `the_last_row_follows_a_rebind` to assert `marks` after `f2` = arrange-pick-2 and `a-z` with the defaults. |  |  | unmet-requirement |
| R-12 | plan-edges | suggestion | in-change | key_tables and KeyTables::to_keys form a round trip over unbounded maps of four tables, and the plan proves it with one example per table (`the_arrange_table_is_apart_from_the_bindings`). A missing arrange arm in to_keys shows only on a map that has an arrange binding. | crates/mu-config/src/layer.rs:180 — "pub fn to_keys(&self) -> BTreeMap<String, KeyValue> {" | Add a proptest `key_tables_read_back` to crates/mu-config/tests/keys.rs, after the pattern of `key_names_read_back`: generate KeyTables with arbitrary bindings in each of the four tables and assert key_tables(&tables.to_keys()) == Ok(tables). |  |  |  |
| R-13 | plan-edges | suggestion | in-change | Shift with a letter, or a letter with Caps Lock, in arrange mode: Keymap::get looks up the chord as shift+a, then falls back to plain `A`, not `a`, so nothing picks. The spec says a modified key runs the plain key. No scenario and no line of Not covered names it. | crates/mu-tui/src/keymap.rs:119 — "KeyCode::Char(c) if c.is_uppercase() => {" | Either list Shift with a letter in `## Not covered` of design.md, or make the fallback of Keymap::get use the code of Chord::of_key with no modifier and add `shift_with_a_letter_picks` to crates/mu-tui/tests/arrange.rs. |  | severity? should-fix 0.78 |  |
| R-14 | plan-edges | suggestion | in-change | A wheel step bound in [keys] to an editing entry, such as `newline` or `delete-to-line-start`, runs through wheel() and run_entry with no snapshot and no edited_since, so the ghost text and the completion undo steps go stale. Today no layer can bind the wheel, so the edge is new, and no scenario or Not covered line names it. | crates/mu-tui/src/update.rs:1055 — "Some(entry) => run_entry(model, entry, None)," | In task 3.3 wrap the wheel run of the panes in snapshot and edited_since as on_input_key does, and add `a_wheel_bound_to_newline` to crates/mu-tui/tests/app.rs, or list the edge in `## Not covered`. |  | severity? should-fix 0.90 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0a6397225c2dacb2e92b9101e4d615d7e6c8c739 | 3cd5f688cb6026822e0a671f75646d0cbf806e5133c4f8037e99c35c2738bd77 | d6c64c5487a6 | changes-requested | 14 | 0 | 0 | 0 |  |

## Judge

judge: 28 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: proposal.md says the scenario of a plain letter bound in [keys] is replaced, but the delta of layout-editing keeps the scenario A letter bound to undo still picks. It still holds under the new design, so this is no defect of behaviour.
- plan-approach: Checked at head and found to hold: Contexts is an enum of five variants; field 16 of GetClientConfigResponse is free; the store loops over KeyContext::ALL; config_verb.rs lists the contexts; Chord::of_name is called only in mu-tui; plus is the name of the key +; the guide sentence that D8 removes is at line 407 of client.md.
- plan-edges: I1: The guide lists each default key and wheel step of each of the four contexts, and no other \| enforced at crates/mu-tui/tests/keymap.rs guide_tables \| boundary test the_guide_lists_every_default_key, made to fail on a removed completion wheel-down row and a removed arrange ctrl+z row (task 3.4)
- plan-edges: I2: Each arrange entry has a default key \| enforced at Keymap::arrange in crates/mu-tui/src/keymap.rs \| boundary test each_arrange_entry_has_a_default_key, made to fail with arrange-pick-26 removed (task 3.2): the last slot is the right edge
- plan-edges: I3: A wheel name with a modifier is no key name, and each good key name reads back \| enforced at KeyName::parse in crates/mu-config/src/key.rs \| boundary test a_wheel_name_takes_no_modifier (Ctrl only, see ped-6) and key_names_read_back
- plan-edges: I4: An arrange entry binds only in [keys.arrange], and [keys.arrange] binds only arrange entries, undo and quit \| enforced at check_keys in crates/mu-config/src/layer.rs \| boundary test an_arrange_entry_in_the_other_tables, an_entry_of_the_panes_in_the_arrange_table, every_context_runs_quit; the accept side for undo is untested (ped-5)
- plan-edges: I5: In arrange mode, no key reaches the editor or a world \| enforced at arrange_key in crates/mu-tui/src/arrange.rs, but D3 routes undo to run_entry whose body is the editor undo \| boundary test typing_in_arrange_mode (plain z only, see ped-1)
- plan-edges: I6: The tables of KeyContext::ALL are the only tables that [keys] takes \| enforced at key_tables in crates/mu-config/src/layer.rs \| boundary test an_unknown_key_context on `editor` (tasks 1.2 and 2.1) and the_arrange_table_is_apart_from_the_bindings
- plan-edges: I7 (unlisted): A wheel step with `none` does nothing in every context \| enforced at with_bindings and unbind_wheel in crates/mu-tui/src/keymap.rs (planned) \| boundary test none_removes_a_wheel_step, a_removed_wheel_step_in_a_modal, the_completion_table_binds_the_wheel_of_the_menu
- plan-edges: I8 (unlisted): A slot with no key shows no mark \| enforced at arrange::marks (planned, D4) \| boundary test none (ped-4)
- plan-edges: I9 (unlisted): Proto field 16 of GetClientConfigResponse is free \| enforced at portal.proto \| checked: fields 1 to 15 are taken and the branch change/server-verbs adds no field to that message
- plan-edges: No enforcement point of this change exists as a script: each one is Rust code, so no probe ran. Running it needs cargo, which the controller alone runs.
- plan-edges: Task 1.3 adds the wheel names to the strategy of key_names_read_back, which joins every key with any subset of the four modifiers. The (key, shift_ok) tuple has no flag for a key that takes no modifier, so the strategy needs one, or the proptest fails on correct code.
- plan-edges: Every scenario that a Covers line reaches has a task test whose step can prove its THEN. No uncovered-scenario or weak-assertion finding.
- plan-fit: The Reuse rows name the closest patterns: the completion context in entries.rs, and the focus_place! macro in registry.rs.
- plan-fit: Contexts as a hand-written const set fits: the workspace has no bitflags or enumset dependency, and D1 refuses the enum variants with a reason.
- plan-fit: The library rows of openspec/config.yaml cover crate versions and test helpers only, and no row applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode adds, hides and resizes"],"The key of `undo` in `[keys.arrange]` SHALL undo the last change of this mode."] |  |  |  |  |  | D3 sends undo in arrange mode to run_entry, whose Action::Undo undoes the text of the editor, not the last change of arrange mode. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"the part \\"Default keys\\" of the client guide lists the new tables, and the test that compares the guide with the default keymaps covers them"] |  |  |  |  | severity? should-fix 0.79 | The goal and a What Changes item ask that the guide part Default keys lists the new tables and that the guide test covers them, but no requirement of the delta specs states it; only D8 and I1 do. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"Each entry builds `Action::Arrange(ArrangeAct)`."] |  |  |  |  | severity? blocker 0.70 | D2 and task 4.1 add Action::Arrange(ArrangeAct), but Action::Arrange already exists at head as the action of the entry arrange that starts the mode, and Action lives in update.rs, not registry.rs. Reusing the name breaks Alt+L and /arrange. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"The completion and the command path already refuse an entry that does not run in the panes, so they need no change."] |  |  |  |  |  | D2 says the command path needs no change, but its refusal of an entry that does not run in the panes says it acts only on an open modal, which is false for an arrange entry. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The arrange keymap"],"The entry goes to `run_entry`. So `undo` and `quit` keep their own code, and the quit that waits for a second press works."] |  |  |  |  |  | D3 sends undo from arrange_key to run_entry, whose Action::Undo body undoes the editor text. No decision or task makes undo reach the arrange undo stack, so I5 has no enforcement point for undo, and the undo test never checks the editor text. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes."] |  |  |  |  |  | The wheel in arrange mode is tested only on the null case. `the_wheel_does_nothing_in_arrange_mode` passes if on_mouse keeps ignoring the wheel in arrange mode and never reads arrange_keymap, so the rule that a wheel step goes to the arrange context has no test. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier."] |  |  |  |  |  | The fallback of a key with modifiers to the plain key in arrange mode has no test on either side: no task presses Ctrl+A to pick block a, and none checks that a modified key bound to none does not fall back. A lookup with get_exact passes every planned test. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The marks and the last row show the keys of the arrange keymap"],"A block whose slot has no key SHALL show no mark."] |  |  |  |  |  | The null case of a mark has no test: no task builds a slot with no key and asserts that its block shows no mark. `a_rebound_pick_key_moves_the_mark` asserts only that `F2` shows. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: The arrange entries"],"`undo` gets `PANES \| ARRANGE`. `quit` keeps `ALL`, which now holds the arrange context."] |  |  |  |  |  | The accept side of I4 for undo is untested in mu-config: no task asserts that check_keys(KeyContext::Arrange) takes `undo`, or that it refuses `help`, which runs in the panes and a modal. The tui test of `u = undo` builds the keymap without check_keys, so a missing ARRANGE on undo makes every layer with that binding bad and no planned test fails. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A wheel name takes no modifier"],"A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad."] |  |  |  |  |  | The test of a wheel name with a modifier names only Ctrl. Shift is the edge: KeyName::parse checks shift only against a Char key, so a refusal written beside that check lets `shift+wheel-up`, `alt+wheel-down` and `super+wheel-up` through, and the planned test still passes. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange.rs",214] |  |  |  |  |  | The last row after a pick and the `a-z`/`marks` switch of D4 have no test. Today the pick row hard-codes `a letter`, `< >`, `-` and `Esc`; `the_last_row_follows_a_rebind` checks only the row with no pick, so a pick row that keeps the fixed text passes every planned test. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/layer.rs",180] |  |  |  |  |  | key_tables and KeyTables::to_keys form a round trip over unbounded maps of four tables, and the plan proves it with one example per table (`the_arrange_table_is_apart_from_the_bindings`). A missing arrange arm in to_keys shows only on a map that has an arrange binding. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/keymap.rs",119] |  |  |  |  | severity? should-fix 0.78 | Shift with a letter, or a letter with Caps Lock, in arrange mode: Keymap::get looks up the chord as shift+a, then falls back to plain `A`, not `a`, so nothing picks. The spec says a modified key runs the plain key. No scenario and no line of Not covered names it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/update.rs",1055] |  |  |  |  | severity? should-fix 0.90 | A wheel step bound in [keys] to an editing entry, such as `newline` or `delete-to-line-start`, runs through wheel() and run_entry with no snapshot and no edited_since, so the ghost text and the completion undo steps go stale. Today no layer can bind the wheel, so the edge is new, and no scenario or Not covered line names it. |
