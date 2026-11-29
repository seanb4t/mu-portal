# Design

## Context

See proposal.md for the motivation. These facts shape the design:

- `BUILT_IN` and `DEFAULT_LAYOUT` in `crates/mu-config/src/layout/builtin.rs` hold the four built-in layouts and the name `classic`. `names.rs` refuses a layout file with a built-in name through `BuiltIn::named`.
- `solve` in `crates/mu-config/src/layout/solve.rs` calls `solve_with` with a row gap of 0. Only `preview` asks for a gap of 1. A divider of columns is always one column. `preview` already turns divider cells into box characters with joins.
- `Border` in `solve.rs` gives the cells of a split that a drag can move. For rows, its `line` is the first row of the lower part. If neither part has a block of free size, `border_owner` gives no border.
- `press_left` in `crates/mu-tui/src/update.rs` starts the drag of a border of columns anywhere on its line. It starts the drag of a border of rows only on a title row.
- `view` in `crates/mu-tui/src/view.rs` draws each divider as a plain `│`. It draws the tabs, the title row and the statusline each as one `String`, from `top_row`, `title_row` and `statusline::row`. No part has a style. The loop in `crates/mu-tui/src/run.rs` draws a frame after each message, and ratatui writes only the cells that changed.
- `screen.rs` asks for the mouse modes 1000, 1002 and 1006. termina 0.4 also has `DecPrivateModeCode::AnyEventMouse`, the mode 1003.
- `ClientLayer` in `crates/mu-config/src/layer.rs` has `deny_unknown_fields`. `check_fields` checks each field with its path. `FIELD_PATHS` lists the paths that `mu config show` prints. `merge_layers` in `crates/mu-core/src/world/merge.rs` merges by path. The store in `crates/mu-server/src/store.rs` builds `ClientConfig` from the merge, and `GetClientConfigResponse` in `crates/mu-proto/proto/mu/v1/portal.proto` carries each field.
- `apply_config` in `crates/mu-tui/src/config.rs` checks each field of a reply with the rules of `mu-config`. If a check fails, it keeps the old value and shows a notice.
- `mu-config` has no workspace dependency and the third-party crates `proptest`, `serde`, `toml`, `vte`, `wildmatch` and `winnow` (`crates/mu-cli/tests/workspace_boundary.rs`).
- The tests on the built binary read the screen with `vt100` in `crates/mu-cli/tests/support/process.rs`. `looks` reads the foreground color and bold of the cells of a text. `test_env` in `crates/mu-cli/tests/support/mod.rs` sets the environment of each `mu` that a test starts.
- `deny.toml` allows only the licenses Apache-2.0, BSD, ISC, MIT, Unicode-3.0 and Zlib. The usual crate that maps a 24-bit color to the 256-color table, `ansi_colours`, is LGPL-3.0, so it cannot enter.

## Goals / Non-Goals

**Goals:**

- One join algorithm for the rules of the client and the picture of `mu layout show`.
- One check of a theme, run by the server on each layer and by the client on each reply.
- The style of each part comes from the theme. No draw function holds a color.

**Non-Goals:**

- A cache of the solved layout from one frame to the next.
- A limit on the rate of mouse reports.

## Decisions

### D1: One built-in layout

`BUILT_IN` holds one entry, `default`, with the lines `output`, `tabs above main`, `editor below main` and `statusline below editor`. `DEFAULT_LAYOUT` becomes `default`. The other entries go away with no alias, as the requester asked (clarify Q2). A layer that names an old name gets the existing path of a name of no good layout. Each test and each doc that names an old built-in name moves to `default` or to a layout file that the test writes.

Alternative: keep `classic` under a new name. Rejected, because the requester asked for one default.

### D2: The solver gives a rule row between two parts of rows

`solve` asks `solve_with` for a row gap of 1, so each split of rows gets one divider row between two parts, as `preview` already does. The least size of a split already counts its gaps. A divider of rows is a rule of rows.

If a part with at least one cell follows a gap, `split` pushes a divider there, and in no other case. Today it pushes one whenever a cell is left, so at a height of 2 the default layout puts a rule on the last row. With the change, a terminal smaller than the least size of the layout still has no rule on its outer edge.

If the room runs out in a short terminal, `sizes` gives a part no cells. That part then has no divider, so `sizes` runs again with one gap less for each such part, and no row stays empty. If no row is left for the divider before a part with cells, the part keeps its cells and has no divider. So at a height of 2, `default` shows the tabs and the editor, as before the rules.

The `line` of a `Border` of rows becomes the divider row. `cells_at` of rows then uses the same rule as columns, because the lower part starts after the divider. A press on a title row still starts the drag of the border above it. The drag maps the row of the mouse to the divider row by the offset of the press.

Alternative: rules only between output and editor panes. Rejected, because the requester asked for a line at each boundary (clarify Q4), and every boundary of rows is then a handle.

### D3: One function draws the joins

The join code of `preview` moves into a public function of `solve.rs`, `rule_cells(&Solved, Area)`. It returns each divider cell with its box character, from the dividers that touch it. `preview` adds the outer frame of its picture before it calls the function. The client calls it without the frame, so no rule lies on the outer edge. The client draws each cell with the style `rule`. If the cell is on the line of the active border (D7), it uses `rule-active`.

### D4: The theme lives in mu-config as checked text

A new module `crates/mu-config/src/theme.rs` holds:

- `Part`: the nine parts, with their names.
- `ThemeValue`: `Bool(bool)`, `Int(i64)`, `Text(String)` and `Other(&'static str)`. It derives `Eq`, because `ClientLayer`, `State` and `ClientPart` of the store derive `Eq` and `toml::Value` does not. It deserializes through `toml::Value`. A float, an array, a table or a date becomes `Other` with the name of its kind, so `check_fields` refuses it with its path.
- `Color`: `Default`, `Named(u8)` for the 16 names, `Indexed(u8)` and `Rgb(u8, u8, u8)`. `Color::parse` takes a `ThemeValue`: a string of a name or of `#` and six hexadecimal digits, or an integer from 0 to 255. It checks each of the six characters with `is_ascii_hexdigit` before `u8::from_str_radix`. So a sign or a character that is not ASCII is bad, and the parse never slices inside a character. It converts an integer with `u8::try_from`, so -1 and 256 are bad.
- `Style`: an optional `Color` for `fg` and `bg`, and an optional `bool` for each of the five attributes.
- `Theme`: a `Style` for each `Part`. `Theme::builtin()` holds the values of the spec.

`ClientLayer` gets `theme: Option<BTreeMap<String, BTreeMap<String, ThemeValue>>>`. So serde reads any part and any field, and `check_fields` refuses a bad one with its full path, such as `theme.tab.blink`. Serde with `deny_unknown_fields` on a typed table names the table and the field apart. Its notice then does not hold the path.

The paths of the theme are `theme.<part>.<field>`. `ClientLayer::defaults()` sets the fields of the built-in theme. The store adds the path of each theme field that a good layer sets, as it does for `[keys]`. So `merge_layers` merges each field apart. `render` in `crates/mu-cli/src/config_verb.rs` prints only `FIELD_PATHS`, `world-layouts` and `[keys]` today. It also prints each entry whose path starts with `theme.`, with its source, before the `[keys]` header. The order is the order of `Part`, then of the fields.

Alternative: parse colors with `Color::from_str` of ratatui. Rejected, because `mu-config` serves the server and cannot depend on ratatui, and because its grammar is not the grammar of the spec. The grammar is a closed list of names, an integer, and `#` with six hexadecimal digits. `u8::from_str_radix` reads the digits, so no parser library is needed.

### D5: The reply carries the theme as text

`GetClientConfigResponse` gets `map<string, string> theme = 13`. The key is `<part>.<field>`, and the value is the TOML text of the value, such as `"#61afef"`, `244` or `true`. `Theme::to_reply` writes this map, and `Theme::from_reply` reads each value with `toml` and checks it with `Color::parse` and the checks of D4. Both are in `crates/mu-config/src/theme.rs`. The server calls the first and the client calls the second, so `mu-tui` needs no `toml`. A layout travels as its lines of text for the same reason: one check in `mu-config` serves both ends. If a value fails the check, the client keeps its last theme. It shows a notice that names `theme`, as it does for a bad layout.

### D6: The client maps a theme color to a ratatui color

`crates/mu-tui/src/theme.rs` (new) turns a `mu_config::theme::Style` into a `ratatui::style::Style`. `Rgb` becomes `Color::Rgb` on a terminal with 24-bit color, and `Color::Indexed` of `anstyle_lossy::rgb_to_xterm` on another. A name becomes the ratatui color of that name, an index becomes `Color::Indexed`, and `default` becomes `Color::Reset`. The client calls `anstyle_query::truecolor` once at the start and keeps the answer in `Caps`. The locked release of `anstyle-query` compares `COLORTERM` with `truecolor` and `24bit`, as the spec asks.

`anstyle-lossy` is MIT or Apache-2.0, and the build already holds `anstyle` through `clap`. Its `rgb_to_xterm` takes an `anstyle::RgbColor`, so `mu-tui` also names `anstyle` as a direct dependency. It gives index 75 for `#61afef`, as the scenario "No COLORTERM" expects.

### D7: Hover and drag state in the model

`screen.rs` adds `AnyEventMouse`. `on_mouse` handles `MouseEventKind::Moved` and stores the cell of the mouse in `Model::hover`. `view` finds the active border in the solve of the frame that it draws:

- During a drag, the active border is the border of that solve with the `dir` and the `owner` of the border in `Model::drag`. The copy in `Model::drag` was taken at the press, so its `line` is the old row after a move.
- With no drag, the active border is the border whose `line` holds the cell of `Model::hover`, or none.

`view` draws the cells of the line of the active border with `rule-active`. A rule that no border covers is never active. The model keeps a cell and not an index of a border. So the hover cannot stay on a border that is gone. A reload, a move of the focus, an edit of the layout and a resize all remove such a border.

A move report that leaves the active border as it was gives the same buffer. The loop still draws, and ratatui writes no cell for it. So the change needs no new draw rule.

### D8: Each draw function takes its style from the theme

- `top_row` returns a `Line` of spans: each tab in `tab`, the tab in focus in `tab-focus`, and the mark `*` in `tab-unseen`. The text of the row stays as it is.
- `title_row` returns a `Line`: the id of the block in front in `title-front`, and each other id in `title`.
- The statusline row takes the style `statusline`.
- With no world, `draw_output` of `main` draws the hint lines at the top of the pane, in the style `hint`. It does not draw them while the first list of worlds is in flight, or after a list failed. Then the client does not know the worlds. The hint takes its own rows, and the lines of the pane show below it. The hint is text of the client, not a line of a store, so it never enters a journal or a selection. The lines are `No worlds yet.`, `Add a world to the configuration directory of the server. The guide First run shows how.` and `Type /help for the commands and the keys.`

### D9: The look is checked by hand

A task runs the client by hand in Rex and in Ghostty on macOS. It covers the fake worlds, no world, a narrow terminal, a hover and a drag. The pull request holds a screenshot of each. The cell tests check the styles. Only a person can check that the screen looks good.

### D10: A decision page

`docs/src/content/docs/decisions/client-chrome.md` (new) records four points. There is one built-in layout. A rule of one cell lies at each boundary, with no outer frame. The theme is configurable, with one built-in theme and no background. Each visual change gets a check by hand. `layout-model.md` names the default layout and links the page.

## Risks / Trade-offs

- [Mode 1003 reports each move of the mouse. The client solves the layout and draws a frame for each report.] → The layout has few panes, and ratatui writes no unchanged cell. If a profile shows a cost, a later change can skip the draw for such a move.
- [The default layout loses 4 rows to chrome: the statusline and three rules.] → A player can hide a block or write a layout file. The rules make each boundary visible and movable, which the requester asked for.
- [The built-in colors suit a dark background.] → Each part sets no background. The grey and blue values keep contrast on a light background too. `[theme]` changes any value, and a light variant is out of the change.
- [`COLORTERM` is missing on some terminals with 24-bit color, for example over SSH.] → The step-down to the 256-color table keeps the colors close. The user can set `COLORTERM`.
- [Over 60 scenarios change their names of layouts.] → The renames are mechanical. The scenarios whose rows or names changed in meaning are listed in tasks.md, and each has its test.

## Requirement map

| Requirement | Decision |
|---|---|
| The fields of a client layer | D4 |
| An output shows the lines of its id | D1 |
| A line stays in the output where it arrived | D1 |
| One editor has the input focus | D1 |
| A layout is a plan of numbered lines | D1 |
| The editor grows with its text | D1, D2 |
| The terminal cursor is at the insertion point | D2 |
| The built-in layouts | D1 |
| The client draws dividers and title rows | D2, D3, D8 |
| The client applies a new layout live | D1 |
| The client checks the layout that it gets | D1 |
| The client draws the layout of the world in focus | D1, D2 |
| A line shows in each output that matches it | D1 |
| A stream with no output gets one notice | D1 |
| The client remembers a limited number of streams with no output | D1 |
| A layout always keeps main and the notices | D1 |
| An output can show the streams of all worlds | D1 |
| A world sends a line by its own layout | D1 |
| A rule lies between each two panes | D2, D3 |
| The statusline shows two lists of segments | D1 |
| The segments of the statusline | D1 |
| No world in focus | D1 |
| The times count each second | D1 |
| Each part of the chrome has a style | D4, D6, D8 |
| The built-in theme | D4 |
| The theme table sets each field of a style | D4, D5 |
| The values of a color | D4, D6 |
| A bad theme makes its layer bad | D4 |
| A terminal without 24-bit color gets the closest indexed color | D6 |
| The client applies a new theme live | D5 |
| The layout files | D1 |
| The layout field names the layout in use | D1 |
| ListLayouts gives every layout | D1 |
| SaveLayout writes a layout file | D1 |
| A write checks first, and keeps links and permissions | D1 |
| UseLayout sets the layout of a device | D1 |
| UseLayout refuses what it cannot apply | D1 |
| An attached client gets a saved layout | D1 |
| mu layout prints layouts | D1, D3 |
| EditLayout refuses what it cannot save | D1 |
| DescribeLayout gives the panes of a layout | D1, D2 |
| The world layouts table names a layout for a world | D1 |
| A bad world layouts entry | D1 |
| UseLayout can set the layout of one world | D1 |
| EditLayout of a built-in layout can name a world | D1 |
| The place command puts a block on the screen | D1, D2 |
| The pane commands hide and resize a block | D1 |
| The plan commands list and edit the lines | D1 |
| A change keeps the other lines of the plan | D1 |
| A drag of a divider resizes two panes | D1, D7 |
| A drag inside a pane still selects text | D1 |
| Arrange mode marks each block | D1 |
| Arrange mode moves a block with three keys | D1, D2 |
| Arrange mode adds, hides and resizes | D1 |
| Enter saves and Esc restores | D1 |
| Each finished change saves the layout | D1 |
| A new configuration ends an edit of the layout | D1 |
| A failed save puts the layout of the server back | D1 |
| The layout commands choose and name a layout | D1 |
| The name of a layout saved from a built-in layout | D1 |
| The layout here command sets the layout of one world | D1 |
| A drag of a rule of rows resizes two panes | D2, D7 |
| The active rule shows the accent | D6, D7 |
| The screen has three parts | D1, D2 |
| The top row is the tabs block | D1 |
| A hint with no world | D8 |

## Reuse

- The catalog of built-in layouts: `crates/mu-config/src/layout/builtin.rs`, one entry in place of four.
- The rule rows: the row gap of `solve_with` in `crates/mu-config/src/layout/solve.rs`, which `preview` uses.
- The joins: the join code of `preview` in `crates/mu-config/src/layout/solve.rs`, moved into `rule_cells`.
- The theme module: `crates/mu-config/src/theme.rs` (new) follows the checked fields of `crates/mu-config/src/layer.rs` and the label check of `crates/mu-config/src/label.rs`.
- The theme paths in the merge: the keyed paths of `[keys]` in `crates/mu-server/src/store.rs`, merged by `crates/mu-core/src/world/merge.rs`.
- The theme in the reply: the text lines of `NamedLayout` in `crates/mu-proto/proto/mu/v1/portal.proto`.
- The check of a reply: the checks of the label and the segments in `crates/mu-tui/src/config.rs`.
- The color step-down: `anstyle_lossy::rgb_to_xterm` from the crate `anstyle-lossy`. The check of `COLORTERM`: `anstyle_query::truecolor` from the crate `anstyle-query`, after its documentation matches D6.
- The style map of the client: `crates/mu-tui/src/theme.rs` (new) follows the SGR color map of `crates/mu-tui/src/convert.rs`.
- The hover: the drag state of `crates/mu-tui/src/update.rs` and the mouse modes of `crates/mu-tui/src/screen.rs`.
- The cell checks of the tests: `looks` and `cells_of` in `crates/mu-cli/tests/support/process.rs`.
- The decision page: `docs/src/content/docs/decisions/client-chrome.md` (new) follows `docs/src/content/docs/decisions/layout-model.md`.

## Invariants

- I1: No rule lies on the outer edge of the screen. Enforced: `split` in `crates/mu-config/src/layout/solve.rs` (D2). Test: the scenario "No rule on the outer edge" in `crates/mu-cli/tests/client.rs`. Also a property test in `crates/mu-config/tests/layout.rs` that solves random layouts at sizes from 0, and unit tests of `default` at 80×2 and 80×5.
- I2: Each rule cell lies outside every pane, so no rule hides text of a pane. Enforced: `crates/mu-config/src/layout/solve.rs`. Test: a property test in `crates/mu-config/tests/layout.rs` that no cell of `rule_cells` is in the area of a pane.
- I3: Each cell of a rule has the join that its neighbor cells give. Enforced: `rule_cells` in `crates/mu-config/src/layout/solve.rs`. Test: the scenario "The joins of a rule" in `crates/mu-cli/tests/client.rs`, and the snapshot tests of `mu layout show`.
- I4: The server and the client accept the same themes. Enforced: the one check in `crates/mu-config/src/theme.rs`, which `Theme::from_reply` also calls. Test: a property test in `crates/mu-config/tests/theme.rs` (new) that each theme that the check accepts goes through `Theme::to_reply` and `Theme::from_reply` to the same theme.
- I5: No draw function of the chrome sets a color that is not from the theme. Enforced: review, and the test below. Test: `a_plain_theme_draws_plain_chrome` and `a_plain_theme_draws_a_plain_hover_and_hint` in `crates/mu-tui/tests/app.rs`. They set each part to `default` colors with no attribute. The first draws the tabs, the titles and the statusline, and the second draws a hover over a divider and the hint of no world. Each cell outside the game text and the selection is then plain.
- I6: The style of a game line is never changed by the theme. Enforced: `crates/mu-tui/src/pane.rs`, which draws game lines with their own styles. Test: the scenario "A game line keeps its colors" in `crates/mu-cli/tests/client.rs`. Its theme sets a background and italic, and it draws a red line and a line with no SGR sequence.
- I7: The active border is a border of the solve of the frame. Enforced: `view` (D7). Test: `a_reload_moves_the_hovered_rule` in `crates/mu-tui/tests/app.rs`, and the scenario "The rule of a drag".

## Not covered

- A terminal whose `COLORTERM` says 24-bit color but that draws only 256 colors. The client trusts the variable, as other programs do.
- A terminal with only 8 or 16 colors. A 24-bit color steps down to the 256-color table, and such a terminal maps it in its own way.
- How the built-in theme looks on a light background. Only the check by hand can judge it, and that check covers the dark themes of Rex and Ghostty.
- The look of a terminal smaller than the least size of the layout. The solver gives no room to some panes. It puts no rule after the last part with cells (D2), and the client does not stop.
- Mouse reports from a terminal that ignores mode 1003. The hover then does nothing, and the drag still works.
