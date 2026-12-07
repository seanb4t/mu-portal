---
verdict: approve
phase: plan
reviewed_at: 2026-12-07T01:39:58+00:00
head: 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| #161: a call whose task panics leaves the client drawing on a returned terminal | goal | A call that panics ends the client |
| #227 and #254: a warning of one world hides an error of another, and a completion menu that a resize hides still takes keys | goal | The alert bar keeps one notice for each world; A warning or an error shows in the alert bar; The alert bar goes after its time or a dismiss; The completion menu goes below the editor; A resize closes a completion menu with no room; The completion menu sits on the editor; The completion menu needs room above the editor |
| If the task of a call of the client panics, the client stops at once. It exits with status 1, and stderr names the call. | what-changes | A call that panics ends the client |
| The alert bar keeps one notice for each world and one for no world. A newer warning or error replaces only the notice of its own world. A dismiss removes the notice that shows. | what-changes | The alert bar keeps one notice for each world; A warning or an error shows in the alert bar; The alert bar goes after its time or a dismiss |
| If the frame and one row of the completion menu do not fit above the editor, the menu opens below the editor. If they fit in neither place, `complete-menu` does nothing. | what-changes | The completion menu goes below the editor; The completion menu sits on the editor; The completion menu needs room above the editor |
| A completion menu that a resize leaves with no room above or below the editor closes. Its keys go to the editor and the panes again. | what-changes | A resize closes a completion menu with no room |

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
| 1 | plan | pass | a5fa107b5e09ea4260f8c9c9a90edfcb78014ff7 | 649fd4cece0597430ef7eeb8a414aa971320ebdbeee8863bcd4adb01d7f15264 | 2062ae8799f3 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | f0a122a9b0e902f83a0e20257a13d09ff4186f9b48e3218f24133e10dd139079 | 938673d5f388 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: A call that panics ends the client"],"THEN the client SHALL stop at once and draw no more frames"] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D1 does not produce 'draw no more frames': the loop draws before each select, an unbiased select can take another ready branch first, and the hook returns the terminal before the watcher task sends. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A send whose task panics"],"**THEN** the loop ends with the error `the send call panicked`"] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? should-fix 0.67 | The THEN of both panic scenarios needs the event loop to end with the error, but `event_loop` is private, needs a real terminal and a client, and D1 creates no public seam that `tests/send.rs` can drive. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"A dismiss removes the notice that shows."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The proposal says a dismiss removes the notice that shows, but D2 and the spec remove both keys, so Esc also drops a hidden error that the user did not see then. D2 records no reason. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Context"],"`open_menu` in `crates/mu-tui/src/update.rs` refuses a box under 3 rows."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? blocker 0.69 | The check in `open_menu` refuses a box under 3 columns as well as under 3 rows. D3 and task 3.2 replace it with a check of rows alone, so a screen under 3 columns opens a menu that draws nothing but takes keys, and D4 never closes it. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: A send whose task panics"],"the loop ends with the error `the send call panicked`"] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The panic tests of task 1.3 sit in tests/send.rs, which can reach only public items, and event_loop is private and needs a Screen and a PortalClient. The plan names no seam, and its mutation removes only the watch, so a test of the watch alone passes with the select arm of the loop missing. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: After a task of the client panics, the event loop draws no frame and ends with an error."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I1 says the loop draws no frame after a panic. The loop draws before each select, and an unbiased tokio::select! can take a ready reply before the panic and draw again on the returned terminal. D1 names no bias and no check before the draw. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. One alert notice for each world"],"Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/alert/)'`. Covers: A warning or an error shows in the alert bar"] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 rewrites alert(), dismiss_alert and needs_tick, and the Verify filters of the covering tasks skip the tests of the scenarios they cover. The filter /alert/ of task 2.1 misses a_refused_hide and a_bad_layer_is_a_warning. Task 2.3 runs one new test, and misses the 9999/10000 edge of a_warning_goes_after_10_seconds and an_error_stays. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One alert notice for each owner"],"It keeps each one that still shows by its time, and gives the newer by `since`."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 filters each notice by its time before it picks the newer one. No task tests the edge where the newer notice expires: an older error of the world must show again at the ms its newer warning of no world goes. An alert() that picks the newer first hides the error and passes every planned test. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: One alert notice for each owner"],"When the two have the same `since`, the notice of the world wins."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | D2 settles a tie of `since` for the notice of the world, but the planned tests only use times 0 and 1000. A notice of the world and a notice of no world at the same clock time (one update, or one fixed test clock) are untested, so a flipped comparison passes. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-overlay/spec.md","Requirement: A resize closes a completion menu with no room"],"WHEN a resize leaves an open completion menu no room for its frame and one row, above or below the editor, the client SHALL close the menu."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I3 promises an open menu always has a box of its frame. D3 decides the box by rows only, and task 3.2 removes the old check, which also refused a box under 3 columns. On a screen of 1 or 2 columns, menu_area gives a box, draw_menu draws nothing, and the open menu takes the keys. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The menu box above or below the editor"],"Else, if the rows below hold the frame and one row, the box goes below the editor."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? suggestion 0.66 | The switch from above to below sits at exactly frame plus one row (3 rows) above the editor. The only planned below-test has 0 rows above, and the existing tests use the default layout, so neither side of the equality is tested. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-overlay/spec.md","Requirement: The completion menu goes below the editor"],"IF the frame and all its rows do not fit below the editor, THEN it SHALL show the rows that fit, down to the last row of the screen."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The new requirement cuts a menu below the editor at the last row of the screen. No task tests a menu below that does not fit whole, so the cut box and its row count are untested. A box that runs past the bottom, or a wrong rows_in_view, passes task 3.3. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-overlay/spec.md","Scenario: An editor at the top of the screen"],"the top row of the frame of the modal is the first row below the editor and the rule under it"] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | The scenario puts the frame below both the editor and the rule under it, but task 3.3 names no assertion on the rule. A box that starts on the rule row passes a test that checks only that the menu is below the editor. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: A frame with no box closes the menu"],"Rejected, because `update` does not know the new size or the layout of the editor until `view` solves the layout."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  | severity? should-fix 0.70 | D4 rejects a close in `update` because it does not know the new size or layout, but the resize event of termina carries the size, and `update` already solves the layout through `menu_anchor`. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: An open completion menu always has a box of its frame and one row on the screen."] | fixed | 68aeddbe797da95576b1ea0e771ef3d07fc6fc0a | 1 |  |  | I3 holds over every screen size, layout and sequence of resizes, which is an unbounded domain. The existing proptest covers only widths 10..120, heights 6..40 and no resize. |
