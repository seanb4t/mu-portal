---
verdict: approve
phase: plan
reviewed_at: 2026-11-30T04:17:18+00:00
head: e2fe14a113e6898c2795a49655857016f3f7879a
round: 2
next_id: 16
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

- osr-plan-edges: In the argument step, what do F1 and Ctrl+Shift+P do: close or switch the view with the step dropped, or keep the step open in the other layout?
- osr-plan-edges: In the argument step with an empty input and no value selected, does Up select the first value, the last value, or nothing?

## Intent

| item | source | requirements |
|---|---|---|
| a modal that displays help | goal | Help opens the entry view in the help layout; A row shows the entry, its keys and its description; The keys of an entry come from the keymaps in use; Each entry has one group; The view keeps its size while the filter changes |
| or the entire command set | goal | Palette opens the entry view in the palette layout; Help and palette close or switch the view |
| filterable | goal | The filter takes the typed text; Backspace and a paste edit the filter; The filter ranks the entries that match; The view marks the match |
| and in 'command mode' executable | goal | Enter runs the selected entry; The argument step asks for the argument; Enter in the argument step runs the entry; Each front end runs an entry the same way |
| where help is for reference, reading, understanding and easy navigation | goal | Enter runs the selected entry; The view has a selection; The move entries move the selection; A modal scrolls its lines; A modal takes the mouse while it is open |
| The entry view, a modal that lists the entries of the registry. It has two layouts of the same list: | what-changes | Help opens the entry view in the help layout; Palette opens the entry view in the palette layout; Help and palette close or switch the view; The view keeps its size while the filter changes |
| The help layout: the entries under the heading of their group, each with its argument, its keys and its description. F1, `/help` and the entry `help` open it. | what-changes | Help opens the entry view in the help layout; A row shows the entry, its keys and its description; Help and palette close or switch the view |
| The palette layout: one flat list, in the order of the registry. A new entry, `palette`, opens it, and Ctrl+Shift+P runs `palette` by default. | what-changes | Palette opens the entry view in the palette layout; Help and palette close or switch the view; The default keys of the modal context |
| A filter row at the top of the view. A typed character goes to the filter. With text in the filter, each layout shows a flat list of the entries that match, ranked by the match. The matched characters have their own style. | what-changes | The filter takes the typed text; Backspace and a paste edit the filter; The filter ranks the entries that match; The view marks the match; A modal has its own key context |
| A selection. Up and Down move it by one row, PageUp and PageDown by a page, and Home and End to the first and the last row. The mouse wheel moves it by one row. | what-changes | The view has a selection; The move entries move the selection; A modal scrolls its lines; A modal takes the mouse while it is open |
| In the palette layout, Enter runs the selected entry. The help layout is for reference and navigation, so Enter there does nothing. An entry that takes an argument first shows an argument step in the same view: an input row, and the values that the argument can take now, filtered by the same matcher. Enter in that step runs the entry with the selected value, or with the typed text. | what-changes | Enter runs the selected entry; The argument step asks for the argument; Enter in the argument step runs the entry; The modal closes before the alert bar; Each front end runs an entry the same way |
| A group for each entry, held in the registry: Editor, History, Scroll, Focus, Worlds, Panes, Layouts, Modal and Client. | what-changes | Each entry has one group; Help opens the entry view in the help layout |
| The keys of each entry come from the keymaps that the client uses now, the layers of the player included. An entry can have more than one key. | what-changes | The keys of an entry come from the keymaps in use |
| New modal entries: `modal-run` (Enter) and `modal-erase` (Backspace). `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom` move the selection of the view. | what-changes | The default keys of the modal context; A modal has its own key context; Backspace and a paste edit the filter; Enter runs the selected entry; The move entries move the selection; A modal scrolls its lines; The table keys.modal binds the keys of a modal; A bad binding of a modal key makes its layer bad |
| **BREAKING** The help modal of `client-overlay` goes away: the entry view replaces it, and its requirement moves to `entry-view`. No release holds the help modal, so nothing migrates. | what-changes | Help opens the entry view in the help layout |
| The requirement of `[keys]` in `client-config` names the panes context and the table `[keys.modal]`. This closes the spec gap of #236. | what-changes | The keys table binds a key to an entry; The keys table holds the panes context; The table keys.modal binds the keys of a modal; A bad binding of a modal key makes its layer bad |
| New parts of the theme for the view: `modal-heading`, `modal-key`, `modal-match`, `modal-selected` and `modal-filter`. | what-changes | The entry view parts have a style; The built-in styles of the entry view parts |
| A new dependency: `nucleo-matcher`, the matcher of Helix. Its license, MPL-2.0, goes into the license list of `deny.toml`. | what-changes | The filter ranks the entries that match |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-6 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-7 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-8 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-9 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-10 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-13 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-14 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |
| R-15 | suggestion | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/237 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e918697cac5d19778ccdf24c1ff5f7c2a9563f6d | 24a4bc2e0126b914671ddac8ffb080aeb5ef87b558815d4b1beba7b003e76bf0 | 7bb85ea767ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e2fe14a113e6898c2795a49655857016f3f7879a | af838c8d91c2961e4b64354adea2051be36f3d24ca764d21c533409723f7ef2c | b25071b80f06 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: A modal entry acts on the view"],"the user types `modal-down`, presses Enter, and then presses Backspace ten times"] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  | severity? should-fix 0.72 | pap-1: The scenario 'A modal entry acts on the view' expects send-lines selected after ten Backspaces, but each change of the filter puts the selection on the first entry, send.; ped-1: The THEN of 'A modal entry acts on the view' cannot hold: the ten Backspaces empty the filter, and a filter change puts the selection back on `send`, not `send-lines`. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: End selects the last entry"],"the last entry of the list is selected and shows in the view"] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  | severity? should-fix 0.72 | D9 puts the filter row inside the frame, but D1 and D6 keep rows_in_view, the clamp and the range of modal.rs, which count every inner row as a list row. The list then has one row less than the scroll thinks, so End leaves the last entry under the frame. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Scenario: Each group holds an entry"],"`modal-run` under `Modal` and `quit` under `Client`"] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No decision adds modal-run and modal-erase to the registry. D8 and task 3.1 add only palette there, yet the scenario needs modal-run under Modal, Keymap::modal calls EntryId::of on it, and a test pins the registry to the entry table in order. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/entry-view/spec.md","Requirement: Enter runs the selected entry"],"A modal entry SHALL act on the view, and the view SHALL stay open."] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | pap-4: In the palette with modal-run selected, Enter runs modal-run on the view, and that runs the selected row, modal-run, again. Nothing in D7 stops the loop, and no scenario or Not covered item names it.; ped-2: Enter on the row of `modal-run` in the palette has no rule: acting on the view means running the selected row, which is `modal-run` again, so D7 recurses without end. No scenario or Not covered line names it. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: Enter in the argument step runs the entry"],"Text in the input SHALL select the first value that matches it."] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No test types text in the step of a listed argument that matches no value. Then no value is selected and Enter must run with the text. Every planned step test either matches a value, has no list, or leaves the input empty. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I2: The selection is always on a row of an entry or of a value, and that row is in view. In the argument step with an empty input, it can also be on no row."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | I2 is false at its edges: with `no match`, with step text that matches no value, with a text argument, and on a frame with room for the filter row and no list row, nothing selectable is in view. Its property test fails a correct build there, or skips those inputs. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: The frame of the view keeps its size while the filter, the layout or the step changes."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | I3 names the layout and the step, but its tests change only the filter. A switch to the help and an open argument step, whose value list is short, are the edges that would shrink a frame sized from its rows. `the_frame_stays_inside_the_margin` builds a Modal from lines and cannot type a filter. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. Registry, groups and keys"],"Make sure that it passes and fails with the group of `quit` moved to Modal."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | The mutation in task 3.1 moves `quit` out of Client, which still holds three entries, so the test fails on the named-entry check and never proves that an empty group fails. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: Help from the palette"],"a modal with the title `Help` shows"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | 'Help from the palette' passes without the close that the requirement asks for: `help` with the palette open switches the layout and gives the title `Help` too. The test cannot tell 'close, then run' from 'switch'. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/entry-view/spec.md","Scenario: Esc returns to the list"],"the row of `connect` is selected"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | 'Esc returns to the list' selects `connect`, the first match of `conn`, so a step close that rebuilds the rows and resets the selection still passes. D1 rebuilds the rows on each change of the step. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/entry-view/spec.md","Requirement: Backspace and a paste edit the filter"],"A paste SHALL add its first line to the end of the filter."] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | The paste test uses one form of line break. A terminal pastes `\\r` or `\\r\\n`, a paste can start with a line break, and it can hold a tab or a control character. Only `clean_paste` handles these, and no task names it for the filter. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Requirement: Backspace and a paste edit the filter"],"With an empty filter, `modal-erase` SHALL do nothing."] | fixed | e2fe14a113e6898c2795a49655857016f3f7879a | 1 |  |  | No test presses Backspace on an empty filter. That is the edge of the rule, and a no-op erase that counts as a filter change would also move the selection back to the first row. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The view state and its input"],"`ctrl_c_still_quits` and `ctrl_c_with_a_text_that_waits_closes_the_modal` still pass. Verify with `cargo nextest run -p mu-tui --test update --locked`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.74 | Task 4.4 checks ctrl_c_still_quits and ctrl_c_with_a_text_that_waits_closes_the_modal with --test update, but they are in mu-cli/tests/client.rs and mu-tui/tests/app.rs, so its verify step runs neither. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","6. The built binary and the docs"],"Change `a_removed_modal_key` and `typed_text_does_not_reach_the_editor` in the same file to the new scenarios."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.67 | Task 6.1 says to change a_removed_modal_key and typed_text_does_not_reach_the_editor in the same file as config_store.rs, but both are in mu-cli/tests/client.rs. Its verify runs only --test client, so the_parts_show_with_their_source in config_store.rs does not run. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"A layer that binds a plain letter in `[keys.modal]` loses that letter in the filter. The guide says so."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/237; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  | severity? should-fix 0.72 | The mitigation of the shared-keys risk is that the guide says so, but no task tells the guide to say that a letter bound in [keys.modal] cannot be typed in the filter. |
