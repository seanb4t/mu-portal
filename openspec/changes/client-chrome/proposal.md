# Proposal

## Why

The terminal client has no chrome. Issue #213 tracks the gap. The tab row, the statusline, the editor and the pane boundaries are plain text with no style. The default layout `classic` has no statusline. Panes on top of each other have no line between them, so the user cannot see where a pane ends or what to drag. With no worlds, the screen shows `no worlds` and nothing else.

Every scenario passed while the screen looked barren, because the tests read the text and the coordinates of the screen. No one looked at the client by hand (#204).

## What Changes

- **BREAKING** One built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main` and `statusline below editor`. The built-in layouts `classic`, `status`, `focus` and `sidebar` go away. A configuration that names one of them gets the rule for a name of no good layout. No code reads the old names, because no one runs this code yet.
- A rule of thin box characters between each two panes. A row of `─` lies between two parts of a split of rows. A column of `│` lies between two parts of a split of columns. Where rules meet, the client draws the joined box character, such as `┬` or `┼`. Each rule takes one row or one column.
- Each rule is a drag handle. The rule under the mouse and the rule of a drag show in the accent style. A press on a rule of rows and a move up or down resizes the two parts. The title row stays a drag handle too.
- The client asks the terminal for any-motion mouse reports, so that it knows the rule under the mouse with no button down.
- A theme: a style for each part of the chrome. The parts are the tab row, the tab in focus and the mark of unseen lines. The other parts are the rules, the active rule, the title rows, the statusline and the hints. A style has a foreground color, a background color and the attributes bold, dim, italic, underline and reverse.
- One built-in theme with 24-bit colors. It sets no background on the panes, so it keeps the background of the terminal.
- The table `[theme]` of a client layer sets each style, field by field, as any other client field. A bad color or an unknown part makes the layer bad. `mu config show` names the source of each theme field. `GetClientConfig` carries the theme.
- If the terminal does not say that it has 24-bit color, the client draws each 24-bit color as the closest color of the 256-color table.
- With no world, the main output shows a hint in the hint style. The hint says how to add a world and names `/help`.

## Choices the owner will notice

- The default layout costs four more rows than `classic`: the statusline and three rules. In a terminal of 24 rows, the output of `default` gets 18 rows.
- The built-in theme has muted grey rules and titles. The tab in focus and the active rule are blue. The mark of unseen lines is yellow, and the hint is italic grey. The design states each value.
- No new key. The existing drags, clicks and arrange mode stay.
- Limits: a rule is one cell wide. The client does not draw a rule on the outer edge of the screen. A color is a name of the 16 colors, an index from 0 to 255, `#rrggbb`, or `default`.
- Refusals: an unknown theme part, an unknown field of a style, and a bad color each make the layer bad. The existing notice of a bad layer names it.
- Not tested by a test: how the colors look on a real terminal, and on a light background. The by-hand step covers Rex and Ghostty on macOS. A by-hand run on Linux is not part of this change.

## Where this differs from the convention

- tmux, Zellij, Helix and lazygit draw a line between panes with box characters, as this change does. tmux and Zellij also draw a frame on the outer edge. This change draws no outer frame, so the panes keep the edge rows and columns.
- Most terminal programs read `COLORTERM` to find 24-bit color, and this change does too. Some programs ask the terminal with a query. This change does not.
- Helix and Zellij name a theme and keep themes in files. This change has one built-in theme and changes it through `[theme]` in the client layers. Named theme files are out of the change.

## Not in the change

- Named themes, theme files, and a choice of theme by name.
- A light variant of the built-in theme.
- A frame on the outer edge of the screen.
- Server start, stop and restart (#212).
- Styles for game lines. The output pane keeps the SGR styles of each line.

## Capabilities

### New Capabilities

- `client-theme`: the parts of the chrome and the style of each part. It also covers the `[theme]` table, the built-in theme, and 24-bit colors on a terminal without them.

### Modified Capabilities

- `client-layout`: the built-in layout `default` in place of four built-in layouts. The client draws a rule between each two panes. The scenarios that name an old built-in layout use `default` or a layout file.
- `layout-editing`: a drag of a rule of rows resizes two panes, and a rule shows the active style under the mouse and during a drag. The scenarios that name an old built-in layout use `default` or a layout file.
- `terminal-client`: the screen of the default layout, and the hint with no world.
- `client-statusline`: the scenarios that name `status` or `classic` use `default`.
- `config-store`: the default of the field `layout` is `default`, and `ListLayouts` gives `default` and the layout files. The scenarios that name an old built-in layout use `default` or a layout file.
- `client-config`: the scenarios of the fields of a client layer that name `focus` use a layout file.
- `input-editor`: the scenarios of the size of the editor and of the cursor name the rows of `default`, with the rules and the statusline below the editor. The editor leaves each other pane of its split its smallest size.

## Impact

- `crates/mu-config`: the catalog of built-in layouts, and the theme table with its checks. The solver gives a rule row between two parts of a split of rows.
- `crates/mu-proto`: a theme field in `GetClientConfigResponse`.
- `crates/mu-server`: the configuration store merges and serves the theme.
- `crates/mu-tui`: the draw of the rules, joins, tabs, title rows, statusline and hint with the theme. Also the hover state, the any-motion mouse mode and the color step-down.
- `crates/mu-cli`: the tests on the built binary read the styles of the cells through `vt100`.
- Docs: the guides for layouts, the client and the first run. A new decision page records the chrome: one built-in layout, rules of one cell, a configurable theme, and no style that the user cannot see in a test or a screenshot (design D10).
- Process: a run of the client by hand on a real terminal is an acceptance step of this change, with screenshots in the pull request (design D9).
