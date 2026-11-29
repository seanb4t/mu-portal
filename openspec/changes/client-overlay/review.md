---
verdict: approve
phase: plan
reviewed_at: 2026-11-29T18:44:54+00:00
head: 273e0e7dee34f00fd58878b439d47da2cd89d716
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5615b6b9bd7f8a3edbefd47467f77afb1b7c2aca | aab810d062a9647790e8b4f1773807374416fa81c4b07ba9cdb8544585b05b4d | 9b60861b078f | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 273e0e7dee34f00fd58878b439d47da2cd89d716 | f364297fecbb15828f454f278f1a66d6f4d28942e1f86859725e03bed21900b9 | eb882b3da4fe | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"While a modal is open, `scroll-up` and `scroll-down` SHALL move it by one line."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | pap-1: D3 lets the scroll-up and scroll-down actions move the modal offset, but at head those entries build ScrollRows of 3 rows, so the built modal moves 3 lines where the requirement asks for one.; ped-4: The requirement moves the modal by one line on scroll-up and scroll-down, but those entries build ScrollRows(-3) and ScrollRows(3). D3 does not say how the step maps onto a modal. The wheel test only asserts a later line, so it passes when the step is 3. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal takes the mouse while it is open"],"Every other mouse event SHALL do nothing."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | D2 puts the modal check of on_mouse after arrange mode, but on_mouse writes model.hover before that check, and the view lights the rule under the hover. A mouse move over a rule outside the modal still changes cells. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The style page and the client guide describe the modal, the new parts, the key F1 and the entry `dismiss`."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The What Changes item on the docs has no requirement in any delta spec. Only tasks 2.2, 2.3 and 5.2 carry it. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices the owner will notice"],"PageUp, PageDown, the arrow keys bound to `scroll-up` and `scroll-down`, Alt+Home and Alt+End scroll it."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The proposal says the arrow keys bound to scroll-up and scroll-down scroll the modal. At head plain Up and Down run history-prev and history-next, and scroll-up and scroll-down have no default key, only the wheel. With the D2 gate the arrows do nothing in the modal. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A scroll never shows a row past the last line of a modal. Enforced: `crates/mu-tui/src/update.rs`."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | I4 is enforced only in update.rs, but the rows in view come from model.screen of the last frame. After Alt+End at 80x24 and a resize to 200x80, the offset stays past the new maximum: the modal hides its first lines, shows blank rows after the last line and shows no range. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: A modal scrolls its lines"],"A scroll SHALL NOT go past the first or the last line."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | No planned test scrolls up at the first line. scroll_stops_at_the_end tests the last line only. A modal offset that is unsigned and moved by `offset - n` panics in a debug build on PageUp, scroll-up or the wheel at line 1, and no test would catch it. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Scenario: A modal that fits shows no range"],"**THEN** the bottom row of the frame holds no `/`"] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | No planned test scrolls a modal that fits. When the line count is less than the rows in view, the clamp `count - rows` underflows unless it saturates. a_modal_that_fits_shows_no_range presses F1 only, so it never reaches the clamp. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",574] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | on_mouse writes model.hover before the arrange gate, and D2 puts the modal gate after arrange mode. While a modal is open, a mouse move still sets hover, and that lights the active rule. A rule cell in the margin outside the modal then changes style, against "every other mouse event SHALL do nothing". No planned test sends a move event. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"a property test in `crates/mu-tui/tests/update.rs` that opens the help modal, feeds random keys and pastes, and checks the editor text and the effects."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The I1 property test feeds random keys. Esc and F1 close the modal, and once it is closed the keys reach the editor, so the property fails. The likely fix is to generate only unbound keys, and that skips the edge that matters: bound entries outside the gate, such as Up (history-prev, which edits the editor) and Enter (send). |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A `[keys]` binding to `alert-dismiss` makes its layer bad, as any unknown entry does."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | The BREAKING rename has no scenario for the removal. No scenario or test shows that a layer that binds `alert-dismiss` is now bad. Task 2.3 proves only that the string is gone from the source. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The model holds `Option<Modal>`"],"the decision of 2026-11-29 keeps the modal out of the layout"] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  | severity? should-fix 0.77 | D1 rejects a modal as a layout block by citing the decision of 2026-11-29. No decision page, clarify.md answer or other artifact records that decision. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"A screen narrower than 5 columns or lower than 3 rows. The margin leaves no room for a frame"] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  |  | Screens of 3 to 5 rows, and a scroll before the first frame (model.screen starts at (0, 0)), give 0 or 1 rows in view. The planned page step of rows less one is then 0 or underflows, while a pane keeps at least one row. The Not covered limit is also off by one: a frame needs a 2x2 box, so a 5-column or 3-row screen gives a box that is too small, and that size is not listed. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: Scroll entries act on the modal first"],"A page is the rows in view less one, the same as for a pane."] | fixed | 273e0e7dee34f00fd58878b439d47da2cd89d716 | 1 |  | severity? should-fix 0.84 | D3 repeats the page-step rule of PaneState::scroll_pages for the modal; two copies of one formula can drift. |
