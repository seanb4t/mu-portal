---
verdict: approve
phase: plan
reviewed_at: 2026-11-27T21:44:34+00:00
head: 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777
round: 2
next_id: 21
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  approach: not-applicable
  fit: not-applicable
  test-coverage: not-applicable
  test-honesty: not-applicable
  invariants: not-applicable
  verify: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| There is no chrome at all, no status: the client is barren. | goal | Each part of the chrome has a style; The built-in theme; A hint with no world; The built-in layouts; The screen has three parts |
| Just a default layout with a reasonable setup: tab bar, main window, editor, status line. No classic. | goal | The built-in layouts; The screen has three parts; The top row is the tabs block; The layout field names the layout in use; ListLayouts gives every layout |
| Lines and colors that distinguish the panes, so that the user can move and drag them. | goal | A rule lies between each two panes; The client draws dividers and title rows; A drag of a rule of rows resizes two panes; The active rule shows the accent; Each part of the chrome has a style |
| **BREAKING** One built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main` and `statusline below editor`. The built-in layouts `classic`, `status`, `focus` and `sidebar` go away. | what-changes | The built-in layouts; The fields of a client layer; An output shows the lines of its id; A line stays in the output where it arrived; One editor has the input focus; A layout is a plan of numbered lines; The editor grows with its text; The client applies a new layout live; The client checks the layout that it gets; The client draws the layout of the world in focus; A line shows in each output that matches it; A stream with no output gets one notice; The client remembers a limited number of streams with no output; A layout always keeps main and the notices; An output can show the streams of all worlds; A world sends a line by its own layout; The statusline shows two lists of segments; The segments of the statusline; No world in focus; The times count each second; The layout files; The layout field names the layout in use; ListLayouts gives every layout; SaveLayout writes a layout file; A write checks first, and keeps links and permissions; UseLayout sets the layout of a device; UseLayout refuses what it cannot apply; An attached client gets a saved layout; mu layout prints layouts; EditLayout refuses what it cannot save; DescribeLayout gives the panes of a layout; The world layouts table names a layout for a world; A bad world layouts entry; UseLayout can set the layout of one world; EditLayout of a built-in layout can name a world; The place command puts a block on the screen; The pane commands hide and resize a block; The plan commands list and edit the lines; A change keeps the other lines of the plan; A drag inside a pane still selects text; Arrange mode marks each block; Arrange mode moves a block with three keys; Arrange mode adds, hides and resizes; Enter saves and Esc restores; Each finished change saves the layout; A new configuration ends an edit of the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; The layout here command sets the layout of one world; The screen has three parts; The top row is the tabs block |
| A rule of thin box characters between each two panes, with joined box characters where rules meet. Each rule takes one row or one column. | what-changes | A rule lies between each two panes; The client draws dividers and title rows; The editor grows with its text; The place command puts a block on the screen |
| Each rule is a drag handle. The rule under the mouse and the rule of a drag show in the accent style. The title row stays a drag handle too. | what-changes | A drag of a rule of rows resizes two panes; A drag of a divider resizes two panes; The active rule shows the accent |
| The client asks the terminal for any-motion mouse reports, so that it knows the rule under the mouse with no button down. | what-changes | The active rule shows the accent |
| A theme: a style for each part of the chrome, with a foreground, a background and five attributes. | what-changes | Each part of the chrome has a style; The theme table sets each field of a style |
| One built-in theme with 24-bit colors. It sets no background on the panes. | what-changes | The built-in theme |
| The table `[theme]` of a client layer sets each style, field by field. A bad color or an unknown part makes the layer bad. `mu config show` names the source of each theme field. `GetClientConfig` carries the theme. | what-changes | The theme table sets each field of a style; The values of a color; A bad theme makes its layer bad; The fields of a client layer; The client applies a new theme live |
| If the terminal does not say that it has 24-bit color, the client draws each 24-bit color as the closest color of the 256-color table. | what-changes | A terminal without 24-bit color gets the closest indexed color |
| With no world, the main output shows a hint in the hint style. The hint says how to add a world and names `/help`. | what-changes | A hint with no world; The screen has three parts |
| A run of the client by hand on a real terminal becomes an acceptance step of this change, with screenshots in the pull request. | what-changes | none |
| A new decision page records the chrome: one built-in layout, rules of one cell, a configurable theme, and no style that the user cannot see in a test or a screenshot. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Out of bound

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | verdict | new | repeats | regressions | resolved | out-of-bound | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | full | d17a22651839a9e20f0a3dbe8248110c13480248 | ac1f10f2d6fa003135d701c8d6ae3ff3cf73b618616d49b364c229b82b97a9af | changes-requested | 20 | 0 | 0 | 0 | 0 |  |
| 2 | plan | follow-up | 94bdcf0f1dd0a5c3fffb2eb0774336e255a4c777 | bc6894d451c71dee5d7195235b3fdc7a8704ff413ad91e936ae2fcca89cc03ea | approve | 0 | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | false-test | ["artifact",["specs/config-store/spec.md","Scenario: A use from the command line"],"**WHEN** the user runs `mu layout use status --device laptop` in another terminal"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The scenario A use from the command line still runs mu layout use status, a name that D1 removes. The use fails, and the THEN still holds because default already ends with the statusline. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A new decision page records the chrome: one built-in layout, rules of one cell, a configurable theme, and no style that the user cannot see in a test or a screenshot."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | The What Changes item of the decision page has no requirement in the delta specs. Only D10 and task 8.1 carry it. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Scenario: No tick without a time segment"],"**GIVEN** a model with the layout `default`"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.66 | The scenario No tick without a time segment now uses default. Under D1 that layout holds the statusline, and the default right segments hold idle, so the requirement asks for a tick and the THEN cannot hold. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D7: Hover and drag state in the model"],"While `Model::drag` holds a border, that border is active, and the hover does not count. `view` draws the cells of the active border's line with `rule-active`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.63 | D7 draws the line of the border that Model::drag holds. That Border is the copy taken at the press and is never solved again, so after a move the accent stays on the old row and the rule at its new row is drawn in rule. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: The defaults with their source"],"**THEN** stdout holds `theme.tab-focus.fg = \\"#61afef\\"` and `theme.tab-focus.bold = true`, each with the source `default`"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | No decision or task changes render of mu config show, which prints only FIELD_PATHS, world-layouts and keys. D4 adds the theme paths to the store only, so no theme line reaches stdout. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A run of the client by hand on a real terminal becomes an acceptance step of this change, with screenshots in the pull request."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.70 | The What Changes item of the by-hand run has no requirement in the delta specs. Only D9 and task 9.2 carry it. |
| R-7 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D5: The reply carries the theme as text"],"The client reads each value with `toml` and checks it with `Color::parse` and the checks of D4."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D5 has the client read each theme value with toml, but mu-tui has no toml dependency and the boundary test allows none. Task 1.6 adds only the anstyle crates to the row of mu-tui, so task 6.2 breaks the boundary test. |
| R-8 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`ClientLayer` gets `theme: Option<BTreeMap<String, BTreeMap<String, toml::Value>>>`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? blocker 0.83 | D4 puts toml::Value into ClientLayer, which derives Eq, as do State and ClientPart of the store. toml 1.2.3 derives only PartialEq for Value, so task 4.2 does not compile as designed. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","crates/mu-config/src/layout/solve.rs",360] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I1 names solve.rs as its enforcement point, but split pushes a divider whenever any cell is left, even when the next part then gets 0 cells. At a height of 2 the default layout puts the rule on the last row. No task changes split, and Not covered wrongly says the rules go with the panes. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: The style of a game line is never changed by the theme."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I6 is tested only with a game line that is red by SGR. The null case, a line with no SGR, is untested. A pane or title style that spreads over the pane area would change only unstyled cells, and the red line would still pass. No background excludes game lines. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"`u8::from_str_radix` reads the digits, so no parser library is needed."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D4 reads the hex digits with u8::from_str_radix, which accepts a leading plus sign, so #+f+f+f parses as a color (probed: from_str_radix of +f gives Ok(15)). No planned test of Color::parse passes a sign. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The theme lives in mu-config as checked text"],"a string of a name or of `#` and six hexadecimal digits, or an integer from 0 to 255"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | A string of # and six bytes that holds a non-ASCII character, such as #aéaaa, has the byte length of a good color. If Color::parse slices it in byte pairs, the server panics while it checks a layer (probed: slicing [1..3] panics). No planned test passes non-ASCII text. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-theme/spec.md","Requirement: The values of a color"],"an integer from 0 to 255: that index of the 256-color table"] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The index range 0 to 255 is tested only at 244 and at 256. A TOML integer of -1, and the top value 255, have no test. A check of i <= 255 followed by a cast to u8 passes every planned test and takes -1 as 255. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: Hover and drag state in the model"],"It finds the `Border` whose `line` holds the cell of the mouse and stores its index in `Model::hover`, or none."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | D7 keeps the hovered border as an index into the solved borders, but no task clears or re-finds it when the layout changes by a reload, a focus move, an arrange edit or a resize. The old index then lights another rule, or points past the end of the list, until the mouse moves again. The drag has this reset (config.rs:91); the hover has none and no test. |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/config_store.rs",901] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 5.1 proves the scenario An unknown field of client-theme with the test an_unknown_field in config_store.rs. That file already has an_unknown_field, which checks a layer with colour and never touches theme.tab.blink. So the task passes by name with the theme check missing. |
| R-16 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The client draws the theme"],"`the_hint_goes` in `crates/mu-tui/tests/app.rs` pass. Verify with `cargo nextest run -p mu-tui -p mu-cli --test client --locked`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | Task 6.4 names the_hint_goes in crates/mu-tui/tests/app.rs, but its Verify command selects only the test target client. Cargo then builds no target of mu-tui, so the command passes without running the test of the scenario The hint goes. |
| R-17 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The reply carries the theme as text"],"If a value fails the check, the client keeps its last theme."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | The bad-reply edge of D5, a theme value that fails the check, has its test a_bad_theme_from_the_server_keeps_the_last in crates/mu-tui/tests/update.rs. The Verify of task 6.2 selects only the test target client, so it never runs that test. |
| R-18 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"Enforced: review alone. Test: none: a test cannot list the colors that the code does not use."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  |  | I5 has review as its only enforcement and no test, but one test can enforce it: a theme of defaults. With each part set to fg and bg default and every attribute false, a draw function that sets a fixed color leaves a cell that is not plain. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The client maps a theme color to a ratatui color"],"If `anstyle_query::truecolor` reads only `COLORTERM`, the client uses it. Otherwise the client compares the value with `truecolor` and `24bit` itself."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.65 | D6 and task 1.3 leave open whether anstyle_query::truecolor reads only COLORTERM. The locked anstyle-query 1.1.5 already answers it: it compares COLORTERM with truecolor and 24bit, as the spec asks. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The step-down to the 256-color table keeps the colors close. The user can set `COLORTERM`."] | fixed | fec65ce71ad8459736537b166c57065d934daf93 | 1 |  | severity? should-fix 0.67 | The risk of a missing COLORTERM is mitigated by the user setting COLORTERM, but no task documents that. Task 5.2 documents only the theme table. |
