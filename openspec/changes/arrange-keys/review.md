---
verdict: approve
phase: plan
reviewed_at: 2026-12-01T16:18:55+00:00
head: 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259
round: 2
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

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode adds, hides and resizes"],"The key of `undo` in `[keys.arrange]` SHALL undo the last change of this mode."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D3 sends undo in arrange mode to run_entry, whose Action::Undo undoes the text of the editor, not the last change of arrange mode. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"the part \\"Default keys\\" of the client guide lists the new tables, and the test that compares the guide with the default keymaps covers them"] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.79 | The goal and a What Changes item ask that the guide part Default keys lists the new tables and that the guide test covers them, but no requirement of the delta specs states it; only D8 and I1 do. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"Each entry builds `Action::Arrange(ArrangeAct)`."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? blocker 0.70 | D2 and task 4.1 add Action::Arrange(ArrangeAct), but Action::Arrange already exists at head as the action of the entry arrange that starts the mode, and Action lives in update.rs, not registry.rs. Reusing the name breaks Alt+L and /arrange. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The arrange entries"],"The completion and the command path already refuse an entry that does not run in the panes, so they need no change."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D2 says the command path needs no change, but its refusal of an entry that does not run in the panes says it acts only on an open modal, which is false for an arrange entry. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The arrange keymap"],"The entry goes to `run_entry`. So `undo` and `quit` keep their own code, and the quit that waits for a second press works."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | D3 sends undo from arrange_key to run_entry, whose Action::Undo body undoes the editor text. No decision or task makes undo reach the arrange undo stack, so I5 has no enforcement point for undo, and the undo test never checks the editor text. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The wheel in arrange mode is tested only on the null case. `the_wheel_does_nothing_in_arrange_mode` passes if on_mouse keeps ignoring the wheel in arrange mode and never reads arrange_keymap, so the rule that a wheel step goes to the arrange context has no test. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode has its own key context"],"A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The fallback of a key with modifiers to the plain key in arrange mode has no test on either side: no task presses Ctrl+A to pick block a, and none checks that a modified key bound to none does not fall back. A lookup with get_exact passes every planned test. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The marks and the last row show the keys of the arrange keymap"],"A block whose slot has no key SHALL show no mark."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The null case of a mark has no test: no task builds a slot with no key and asserts that its block shows no mark. `a_rebound_pick_key_moves_the_mark` asserts only that `F2` shows. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: The arrange entries"],"`undo` gets `PANES \| ARRANGE`. `quit` keeps `ALL`, which now holds the arrange context."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The accept side of I4 for undo is untested in mu-config: no task asserts that check_keys(KeyContext::Arrange) takes `undo`, or that it refuses `help`, which runs in the panes and a modal. The tui test of `u = undo` builds the keymap without check_keys, so a missing ARRANGE on undo makes every layer with that binding bad and no planned test fails. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A wheel name takes no modifier"],"A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad."] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The test of a wheel name with a modifier names only Ctrl. Shift is the edge: KeyName::parse checks shift only against a Char key, so a refusal written beside that check lets `shift+wheel-up`, `alt+wheel-down` and `super+wheel-up` through, and the planned test still passes. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-tui/src/arrange.rs",214] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  |  | The last row after a pick and the `a-z`/`marks` switch of D4 have no test. Today the pick row hard-codes `a letter`, `< >`, `-` and `Esc`; `the_last_row_follows_a_rebind` checks only the row with no pick, so a pick row that keeps the fixed text passes every planned test. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/layer.rs",180] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/266; reason: A proptest that the four key tables read back through key_tables and to_keys; the plan covers each table with one example. |  |  |  | key_tables and KeyTables::to_keys form a round trip over unbounded maps of four tables, and the plan proves it with one example per table (`the_arrange_table_is_apart_from_the_bindings`). A missing arrange arm in to_keys shows only on a map that has an arrange binding. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/keymap.rs",119] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.78 | Shift with a letter, or a letter with Caps Lock, in arrange mode: Keymap::get looks up the chord as shift+a, then falls back to plain `A`, not `a`, so nothing picks. The spec says a modified key runs the plain key. No scenario and no line of Not covered names it. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/update.rs",1055] | fixed | 0e46661ec4c3bd0b0ca84d18dcfe93dcda12c259 | 1 |  | severity? should-fix 0.90 | A wheel step bound in [keys] to an editing entry, such as `newline` or `delete-to-line-start`, runs through wheel() and run_entry with no snapshot and no edited_since, so the ghost text and the completion undo steps go stale. Today no layer can bind the wheel, so the edge is new, and no scenario or Not covered line names it. |
