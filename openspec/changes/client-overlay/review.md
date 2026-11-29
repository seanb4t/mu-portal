---
verdict: changes-requested
phase: plan
reviewed_at: 2026-11-29T18:32:39+00:00
head: 5615b6b9bd7f8a3edbefd47467f77afb1b7c2aca
round: 1
next_id: 14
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
| get overlays/'pop up'/'modal' views in place before we invest too much here | goal | A modal draws over the panes and moves none; The content of a modal gives its size; A modal has a frame and a title; A modal scrolls its lines; A modal takes the keys while it is open; A modal takes the mouse while it is open; Dismiss closes the modal first; Each part of the chrome has a style; The built-in styles of the modal parts |
| This really should be a popup/modal (the help) | goal | Help opens the help modal; A reply shows only in the notices output; One registry names each entry; Quit by command |
| A modal: one box that the client draws over the solved layout. It is client chrome, not a pane. The layout does not change, and each pane keeps its cells under the modal. | what-changes | A modal draws over the panes and moves none |
| One modal at a time. It has a title, a frame and lines of content. The client places it in the center of the screen, and its content gives its size within limits of the screen. If its lines do not fit, it scrolls. | what-changes | A modal draws over the panes and moves none; The content of a modal gives its size; A modal has a frame and a title; A modal scrolls its lines |
| While a modal is open, each key and each paste goes to the modal first. The modal runs only the entries that act on it: `dismiss`, the six `scroll-*` entries, `help` and `quit`. Every other key and every paste does nothing, so no text reaches the editor and no entry acts on a pane. The mouse wheel scrolls the modal. Every other mouse event does nothing. | what-changes | A modal takes the keys while it is open; A modal takes the mouse while it is open; A modal scrolls its lines |
| **BREAKING** The entry `alert-dismiss` becomes `dismiss`. If a modal is open, it closes the modal. With no modal, it removes the alert bar, as `alert-dismiss` does now. Esc still runs it by default. A `[keys]` binding to `alert-dismiss` makes its layer bad, as any unknown entry does. | what-changes | Dismiss closes the modal first; The alert bar goes after its time or a dismiss |
| `/help` and the entry `help` open the help modal. It lists the same line for each entry as now. The lines no longer go to the notices output. When the help modal is open, `help` closes it. | what-changes | Help opens the help modal; A reply shows only in the notices output; One registry names each entry; Quit by command |
| A new default key: F1 runs `help`. | what-changes | Help opens the help modal |
| Four new parts of the theme: `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. | what-changes | Each part of the chrome has a style; The built-in styles of the modal parts |
| The style page and the client guide describe the modal, the new parts, the key F1 and the entry `dismiss`. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: D3 lets the scroll-up and scroll-down actions move the modal offset, but at head those entries build ScrollRows of 3 rows, so the built modal moves 3 lines where the requirement asks for one.; ped-4: The requirement moves the modal by one line on scroll-up and scroll-down, but those entries build ScrollRows(-3) and ScrollRows(3). D3 does not say how the step maps onto a modal. The wheel test only asserts a later line, so it passes when the step is 3. | specs/client-overlay/spec.md > Requirement: A modal scrolls its lines — "While a modal is open, `scroll-up` and `scroll-down` SHALL move it by one line." | pap-1: State in D3 that with a modal open `Action::ScrollRows` moves the modal by one line per entry run, whatever its count, or change the requirement to move the modal by the rows of the entry (three).; ped-4: State in D3 that ScrollRows(n) moves a modal by n.signum() lines, or that it moves by n lines, and change the requirement to match. In task 3.2, make `the_wheel_scrolls_the_modal` assert that the first row shows line 2 exactly after one step down and line 1 again after one step up. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D2 puts the modal check of on_mouse after arrange mode, but on_mouse writes model.hover before that check, and the view lights the rule under the hover. A mouse move over a rule outside the modal still changes cells. | specs/client-overlay/spec.md > Requirement: A modal takes the mouse while it is open — "Every other mouse event SHALL do nothing." | In D2, check `model.modal` in on_mouse before the write of `hover`, or make `active_line` return none while a modal is open. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The What Changes item on the docs has no requirement in any delta spec. Only tasks 2.2, 2.3 and 5.2 carry it. | proposal.md > What Changes — "The style page and the client guide describe the modal, the new parts, the key F1 and the entry `dismiss`." | Move the item from What Changes to Impact, where the two doc pages are already listed, or add a requirement that states it. |  |  | unmet-requirement |
| R-4 | plan-approach | should-fix | in-change | The proposal says the arrow keys bound to scroll-up and scroll-down scroll the modal. At head plain Up and Down run history-prev and history-next, and scroll-up and scroll-down have no default key, only the wheel. With the D2 gate the arrows do nothing in the modal. | proposal.md > Choices the owner will notice — "PageUp, PageDown, the arrow keys bound to `scroll-up` and `scroll-down`, Alt+Home and Alt+End scroll it." | Correct the sentence: by default no key runs scroll-up or scroll-down, so the arrows do nothing in the modal and only the wheel scrolls one step. Or, if the owner wants arrows to scroll, record a decision for it, since D2 keeps one keymap. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | I4 is enforced only in update.rs, but the rows in view come from model.screen of the last frame. After Alt+End at 80x24 and a resize to 200x80, the offset stays past the new maximum: the modal hides its first lines, shows blank rows after the last line and shows no range. | design.md > Invariants — "I4: A scroll never shows a row past the last line of a modal. Enforced: `crates/mu-tui/src/update.rs`." | Clamp the offset again in draw_modal, or compute the box and the rows in view in one function that both update.rs and view.rs call, and name view.rs as a second enforcement point of I4. Add `a_scroll_follows_a_grow` to task 4.2 in crates/mu-tui/tests/app.rs: open help at 80x24, press Alt+End, draw at 200x80, and assert that the first row of the modal starts with `connect [world]: ` and that the bottom row of the frame holds no `/`. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | No planned test scrolls up at the first line. scroll_stops_at_the_end tests the last line only. A modal offset that is unsigned and moved by `offset - n` panics in a debug build on PageUp, scroll-up or the wheel at line 1, and no test would catch it. | specs/client-overlay/spec.md > Requirement: A modal scrolls its lines — "A scroll SHALL NOT go past the first or the last line." | Add `the_scroll_stops_at_the_top` to task 3.3 in crates/mu-tui/tests/update.rs: open the help modal at 80x24, press PageUp, then turn the wheel up one step, and assert that the first row of the modal still shows the first entry and that the range of the bottom frame row starts with `1-`. Run it with `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_scroll_stops_at_the_top)'`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | No planned test scrolls a modal that fits. When the line count is less than the rows in view, the clamp `count - rows` underflows unless it saturates. a_modal_that_fits_shows_no_range presses F1 only, so it never reaches the clamp. | specs/client-overlay/spec.md > Scenario: A modal that fits shows no range — "**THEN** the bottom row of the frame holds no `/`" | Add `a_modal_that_fits_does_not_scroll` to task 4.2 in crates/mu-tui/tests/app.rs: at 200x80 press F1, PageDown, Alt+End and one wheel step down, then draw, and assert that the first row of the modal still starts with `connect [world]: ` and that the frame shows no range. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | on_mouse writes model.hover before the arrange gate, and D2 puts the modal gate after arrange mode. While a modal is open, a mouse move still sets hover, and that lights the active rule. A rule cell in the margin outside the modal then changes style, against "every other mouse event SHALL do nothing". No planned test sends a move event. | crates/mu-tui/src/update.rs:574 — "model.hover = Some((mouse.column, mouse.row));" | In D2, put the modal check before the hover write, or ignore hover in active_line while a modal is open. Add `a_move_under_the_modal_lights_no_rule` to task 4.2 in crates/mu-tui/tests/app.rs: open help, send a Moved event on a movable rule cell in the 2-column margin, draw, and assert that the rule cells keep the style `rule`. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | The I1 property test feeds random keys. Esc and F1 close the modal, and once it is closed the keys reach the editor, so the property fails. The likely fix is to generate only unbound keys, and that skips the edge that matters: bound entries outside the gate, such as Up (history-prev, which edits the editor) and Enter (send). | design.md > Invariants — "a property test in `crates/mu-tui/tests/update.rs` that opens the help modal, feeds random keys and pastes, and checks t" | In task 3.2, state the generator of `no_input_reaches_a_pane_while_a_modal_is_open`: every chord of Keymap::default() except those bound to dismiss, help and quit, plus random characters and pastes. After each event, assert that a modal is open, that the editor holds its draft and that no effect is a send. Follow the proptest! blocks of crates/mu-tui/tests/update.rs. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | The BREAKING rename has no scenario for the removal. No scenario or test shows that a layer that binds `alert-dismiss` is now bad. Task 2.3 proves only that the string is gone from the source. | proposal.md > What Changes — "A `[keys]` binding to `alert-dismiss` makes its layer bad, as any unknown entry does." | Add the scenario "A layer binds the old name" to that requirement of specs/client-notices/spec.md. Add `a_layer_binds_the_old_name` to task 2.3 in crates/mu-config/tests/keys.rs, asserting reason("esc", "alert-dismiss") == "no entry is named alert-dismiss". Verify with `cargo nextest run -p mu-config --test keys --locked`. |  |  | unmet-requirement |
| R-11 | plan-approach | suggestion | in-change | D1 rejects a modal as a layout block by citing the decision of 2026-11-29. No decision page, clarify.md answer or other artifact records that decision. | design.md > D1: The model holds `Option<Modal>` — "the decision of 2026-11-29 keeps the modal out of the layout" | Cite the proposal's Not in the change item on floating windows, or the Non-Goals, in place of the date. |  | severity? should-fix 0.77 |  |
| R-12 | plan-edges | suggestion | in-change | Screens of 3 to 5 rows, and a scroll before the first frame (model.screen starts at (0, 0)), give 0 or 1 rows in view. The planned page step of rows less one is then 0 or underflows, while a pane keeps at least one row. The Not covered limit is also off by one: a frame needs a 2x2 box, so a 5-column or 3-row screen gives a box that is too small, and that size is not listed. | design.md > Not covered — "A screen narrower than 5 columns or lower than 3 rows. The margin leaves no room for a frame" | Make the page step at least one row, as for a pane, and use saturating arithmetic. Move the Not covered limit to screens narrower than 6 columns or lower than 4 rows. Have `the_frame_stays_inside_the_margin` also press PageDown, PageUp and Alt+End at each size and draw again, so a panic fails it. |  |  |  |
| R-13 | plan-fit | suggestion | in-change | D3 repeats the page-step rule of PaneState::scroll_pages for the modal; two copies of one formula can drift. | design.md > D3: Scroll entries act on the modal first — "A page is the rows in view less one, the same as for a pane." | Name one small page_step(height) helper in mu-tui and call it from PaneState::scroll_pages and the modal scroll. |  | severity? should-fix 0.84 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5615b6b9bd7f8a3edbefd47467f77afb1b7c2aca | aab810d062a9647790e8b4f1773807374416fa81c4b07ba9cdb8544585b05b4d | 9b60861b078f | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: design.md I2 names its test `modal_moves_no_pane`, but task 4.2 adds `the_panes_keep_their_place` (I2). One of the two names should change.
- plan-approach: docs/src/content/docs/guides/client.md line 153 calls the text of `/help` a reply. After D6 that line is stale, and task 5.2 does not name it.
- plan-approach: For plan-edges: `view` puts the terminal cursor at the insertion point of the editor in focus. With a modal open, that cursor can show inside the modal. No decision hides it, and Not covered does not list it.
- plan-approach: Checked and holding at head: the facts in Context, the arrange-mode key path (F1 cannot reach help), the page step of the rows in view less one, run_command clearing the editor before run_entry, F-key names, the theme field `dim`, ALL of 13 parts, the pinned ratatui fork, and the tests that tasks 2.1, 2.3 and 4.1 name.
- plan-edges: I1: While a modal is open, no key, paste or mouse event changes the editor text or sends a text \| enforced at crates/mu-tui/src/update.rs on_input_key, the Paste arm of step and on_mouse (planned) \| boundary test no_input_reaches_a_pane_while_a_modal_is_open (planned, its generator is unstated, see ped-6)
- plan-edges: I2: A modal never changes the rectangle of a pane \| enforced at view.rs solved_now, which does not read model.modal \| boundary test: design names modal_moves_no_pane, but no task creates it. Task 4.2 tags the_panes_keep_their_place (I2), which compares row text, not rectangles
- plan-edges: I3: The frame stays inside the screen less its margin \| enforced at view.rs draw_modal (planned) \| boundary test the_frame_stays_inside_the_margin over 1x1 to 300x100. The line count is fixed at the help (about 45 lines, longest about 94 columns), so the 'every count of lines' part, including 0 lines, is not generated. Centering with an odd remainder is not asserted: every named size has an even remainder
- plan-edges: I4: A scroll never shows a row past the last line \| enforced at update.rs only (planned) \| boundary test scroll_stops_at_the_end. The resize, top and fits edges are missing, see ped-1, ped-2 and ped-3
- plan-edges: I5: The built-in theme sets no background on the modal \| enforced at mu-config theme.rs built-in values \| boundary test the_frame_of_the_help and the_built_in_values
- plan-edges: I6 (unlisted): At most one modal, and a modal opens at its first line \| enforced at the Option<Modal> field (D1), replaced on each open \| covered structurally, no test needed
- plan-edges: I7 (unlisted): A scroll never goes above the first line \| enforced at update.rs (planned) \| boundary test none, see ped-2
- plan-edges: I8 (unlisted): Every mouse event other than the wheel does nothing while a modal is open \| enforced at on_mouse (planned) \| boundary test a_click_under_the_modal covers a press only, see ped-5
- plan-edges: I9 (unlisted): The entry names in ENTRY_NAMES match the registry after the rename \| enforced at the existing keymap.rs test table over ENTRY_NAMES \| boundary test task 2.3 rg check
- plan-edges: No enforcement point exists yet as a runnable script: every guard is Rust that the change has not written. So no probe was run, and the edge inputs were checked by reading the code.
- plan-edges: Default keymap facts: no key is bound to scroll-up or scroll-down (plain Up and Down are history-prev and history-next), and the wheel cannot be rebound in [keys]. Only Keymap::default binds it, so the wheel path of D2 reaches scroll-up and scroll-down only.
- plan-edges: Scenario arithmetic checked against the registry (about 45 help lines): the 40x12 frame at columns 3-38 and rows 2-11, PageDown at 80x24 showing line 20 first, and the 200x80 modal fitting are all consistent with D5.
- plan-fit: Other Reuse rows (arrange.rs, draw_alert_bar, help, theme parts, entries.rs, ratatui Block/Clear) name the closest patterns and libraries; no deviation found.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"While a modal is open, `scroll-up` and `scroll-down` SHALL move it by one line."] |  |  |  |  |  | pap-1: D3 lets the scroll-up and scroll-down actions move the modal offset, but at head those entries build ScrollRows of 3 rows, so the built modal moves 3 lines where the requirement asks for one.; ped-4: The requirement moves the modal by one line on scroll-up and scroll-down, but those entries build ScrollRows(-3) and ScrollRows(3). D3 does not say how the step maps onto a modal. The wheel test only asserts a later line, so it passes when the step is 3. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal takes the mouse while it is open"],"Every other mouse event SHALL do nothing."] |  |  |  |  |  | D2 puts the modal check of on_mouse after arrange mode, but on_mouse writes model.hover before that check, and the view lights the rule under the hover. A mouse move over a rule outside the modal still changes cells. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The style page and the client guide describe the modal, the new parts, the key F1 and the entry `dismiss`."] |  |  |  |  |  | The What Changes item on the docs has no requirement in any delta spec. Only tasks 2.2, 2.3 and 5.2 carry it. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"PageUp, PageDown, the arrow keys bound to `scroll-up` and `scroll-down`, Alt+Home and Alt+End scroll it."] |  |  |  |  |  | The proposal says the arrow keys bound to scroll-up and scroll-down scroll the modal. At head plain Up and Down run history-prev and history-next, and scroll-up and scroll-down have no default key, only the wheel. With the D2 gate the arrows do nothing in the modal. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A scroll never shows a row past the last line of a modal. Enforced: `crates/mu-tui/src/update.rs`."] |  |  |  |  |  | I4 is enforced only in update.rs, but the rows in view come from model.screen of the last frame. After Alt+End at 80x24 and a resize to 200x80, the offset stays past the new maximum: the modal hides its first lines, shows blank rows after the last line and shows no range. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"A scroll SHALL NOT go past the first or the last line."] |  |  |  |  |  | No planned test scrolls up at the first line. scroll_stops_at_the_end tests the last line only. A modal offset that is unsigned and moved by `offset - n` panics in a debug build on PageUp, scroll-up or the wheel at line 1, and no test would catch it. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Scenario: A modal that fits shows no range"],"**THEN** the bottom row of the frame holds no `/`"] |  |  |  |  |  | No planned test scrolls a modal that fits. When the line count is less than the rows in view, the clamp `count - rows` underflows unless it saturates. a_modal_that_fits_shows_no_range presses F1 only, so it never reaches the clamp. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",574] |  |  |  |  |  | on_mouse writes model.hover before the arrange gate, and D2 puts the modal gate after arrange mode. While a modal is open, a mouse move still sets hover, and that lights the active rule. A rule cell in the margin outside the modal then changes style, against "every other mouse event SHALL do nothing". No planned test sends a move event. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"a property test in `crates/mu-tui/tests/update.rs` that opens the help modal, feeds random keys and pastes, and checks the editor text and the effects."] |  |  |  |  |  | The I1 property test feeds random keys. Esc and F1 close the modal, and once it is closed the keys reach the editor, so the property fails. The likely fix is to generate only unbound keys, and that skips the edge that matters: bound entries outside the gate, such as Up (history-prev, which edits the editor) and Enter (send). |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A `[keys]` binding to `alert-dismiss` makes its layer bad, as any unknown entry does."] |  |  |  |  |  | The BREAKING rename has no scenario for the removal. No scenario or test shows that a layer that binds `alert-dismiss` is now bad. Task 2.3 proves only that the string is gone from the source. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The model holds `Option<Modal>`"],"the decision of 2026-11-29 keeps the modal out of the layout"] |  |  |  |  | severity? should-fix 0.77 | D1 rejects a modal as a layout block by citing the decision of 2026-11-29. No decision page, clarify.md answer or other artifact records that decision. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"A screen narrower than 5 columns or lower than 3 rows. The margin leaves no room for a frame"] |  |  |  |  |  | Screens of 3 to 5 rows, and a scroll before the first frame (model.screen starts at (0, 0)), give 0 or 1 rows in view. The planned page step of rows less one is then 0 or underflows, while a pane keeps at least one row. The Not covered limit is also off by one: a frame needs a 2x2 box, so a 5-column or 3-row screen gives a box that is too small, and that size is not listed. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: Scroll entries act on the modal first"],"A page is the rows in view less one, the same as for a pane."] |  |  |  |  | severity? should-fix 0.84 | D3 repeats the page-step rule of PaneState::scroll_pages for the modal; two copies of one formula can drift. |
