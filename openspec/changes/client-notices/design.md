# Design

## Context

See proposal.md, Why. The state of the code now:

- `Model::notice` and `Model::hint` in `crates/mu-tui/src/model.rs` put `text::marked(text)` (`-- <text>`) into the stream `notices`. `notice` keeps the line in `Model::notices` (a `Kept`), so a Reset replays it. `hint` shows it once. About 50 call sites in `update.rs`, `layouts.rs`, `config.rs` and `arrange.rs` use one of the two.
- `text::line` in `crates/mu-tui/src/text.rs` gives a system or credential event the same mark.
- The theme (`crates/mu-config/src/theme.rs`) has nine parts with one `Style` each. The client reads a style at draw time with `Model::part`. The reply of the server carries the theme as a map from `<part>.<field>` to TOML text. So a new field of a string needs no change to the protocol.
- The clock: `Model::now_ms` moves with `Msg::Clock` and `Msg::Tick`. `update` asks for a tick each second while `Model::shows_a_time` is true.
- Unicode 18.0.0 `emoji-data.txt` gives `Emoji_Presentation` to U+1F4AC, U+1F536, U+26D4 and U+1F50C, the four default leaders. So each shows as a wide emoji with no variation selector.
- `unicode-segmentation` 1.13.3: `graphemes(true)` gives the extended grapheme clusters of UAX #29, so a pair of regional indicators, one flag, is one grapheme. ratatui 0.30.2: `Style::add_modifier(Modifier::REVERSED)` adds the attribute, and a patch of a style merges the modifiers.
- The keymap (`crates/mu-tui/src/keymap.rs`) binds no key to Esc. Arrange mode takes Esc first, and the late answers of the probe take a plain Esc while they wait.

## Goals / Non-Goals

Goals: one function makes each notice line and each system line, and the level of a notice is data. The alert bar and the statusline notice are state of the model that the draw reads. No test waits for the wall clock.

Goals also: a later change can move a notice to a floating toast or to a pane in the upper right. That move changes no level and no call site (D5).

Non-Goals: a style that follows a line after a theme change (see Not covered). A queue of alert bars. A level in the protocol. The toast itself.

## Decisions

### D1: The level is data, and the kept notice holds the level and the text

A new `Level` (`Info`, `Warning`, `Error`) goes into `crates/mu-tui/src/model.rs`. `Model::notice(level, text)` and `Model::hint(level, text)` take it, and `Model::reply(text)` adds an info line that is a reply. `Model::show_notice` and `Model::keep_notice` take a level too, so the notice of a stream with no output and the notice of a refused line name one. `Kept` holds the level and the text, not the drawn line. A Reset draws each kept notice again with the theme of that time.

Alternative: keep the drawn line in `Kept`, as now. Then a Reset replays the old leader, and the level is lost. Refused.

### D2: The rule of the level at each call site

The requirement "The level follows the cause" gives the rule. The task of D2 visits each call site and gives it a level:

| Call sites | Level |
|---|---|
| A bad command, a refused layout change, a refused send | warning |
| The first Ctrl+C while lines wait, Alt+R with no line break | warning |
| A layout that is not saved | warning |
| A command whose result does not show, such as `/layout use` behind a world entry | warning |
| A stream that no output shows | warning |
| A notice of a bad layer from the server, the terminal with no character widths | warning |
| A refused connect or disconnect | warning |
| A failed list of the worlds or of the layouts, a failed connect or disconnect (kept for a Reset) | error |
| A bad field of the reply of the server, a failed fetch of the configuration | error |
| The end of the event stream | error |
| The return of the sends that wait, at the end of the stream or at a Reset | error |
| `REWRITTEN`, the end of arrange mode by a change of the configuration | info |
| The lines of `/help`, `/layout list` and `/layout plan` | info reply |

Enforced: review, and the scenarios of the specs that name a level. A unit test cannot know the intent of a new call site, but the type makes each call name a level.

### D3: One function draws a line of a kind

`text::marked` and the mark branch of `text::line` go away (removed). A new function in `crates/mu-tui/src/text.rs` takes a kind and the text. The kinds are `Info`, `Warning`, `Error` and `System`. The function gives the text with its leader, and the span of the style of its part. The leader goes through `text::clean` too. Each notice, each hint, each reply and each system or credential event uses it. `Model::push_to` takes the spans as it does now.

Alternative: a tag on each line of a pane, styled at draw time. It needs a change to `crates/mu-tui/src/pane.rs`, the wrap and its cache for one gain: a theme change restyles old lines. Refused for this change.

### D4: The theme gets four parts and the field `leader`

`Part` in `crates/mu-config/src/theme.rs` gets `NoticeInfo`, `NoticeWarning`, `NoticeError` and `System`, and `Part::ALL` grows to 13. `Style` gets `leader: Option<String>`. `Style::set` takes the part, so it refuses `leader` on any other part. It refuses a leader that is not a string, and one with a control character by `filter::STORE.keeps`, the check that the store already uses. It refuses a leader of more than 4 graphemes, by `unicode-segmentation`, which enters `crates/mu-config/Cargo.toml` from `[workspace.dependencies]`. `values`, `to_table`, `to_reply` and `from_reply` carry `leader` as TOML text. The built-in values are those of the spec of `client-theme`. `Style` stops deriving `Copy`, because of the `String`. A reply with a bad leader fails `Theme::from_reply`, so the client keeps its last theme, as for each bad field.

The server checks the field through `mu-config`, as it checks the other fields. `mu config show` lists it with its source.

### D5: The alert bar and the statusline notice are state of the model

The model gets `status_notice: Option<Shown>` for the statusline and `alert: Option<Shown>`. A `Shown` holds the level, the full text, the owner and the time of its arrival. It shows while its owner, a world, has the focus. A notice of no world shows with each focus. So a refused line of a world that lost the focus shows no alert bar over the `main` of the world in focus. That time is the `now_ms` that D11 sets for the message that made the notice. A new notice sets one of them: an info notice that is not a reply sets `status_notice`, and a warning or an error sets `alert`. A replay of `Kept` at a Reset changes neither (I4). A new notice that the Reset makes, such as the error of the sends that wait, sets the alert bar as any other notice.

Room for a toast: a later change can show the notices in a floating toast or in a pane carved out of the upper right of the screen. So this change keeps three things apart:

- One function chooses the place of a notice from its level and whether it is a reply. The calls of D1 do not know the place.
- `Shown` and its times know nothing of the statusline or the alert bar. A toast reuses them as they are.
- Each place has its own draw function, which reads a `Shown` and cuts the text at draw time. A toast is a new draw function, or a new place for that function to choose. No call site and no test of a level changes.

The segment `notice` stays optional. When a toast comes, a configuration can leave it out of the statusline.

The draw reads them with `now_ms`. `status_notice` shows while `now_ms - since < 5000`. A warning in `alert` shows while `now_ms - since < 10000`, and an error shows until a dismiss. `update` asks for a tick while one of them can still end, through a new `Model::needs_tick` in place of `shows_a_time`. Tests set the time with `Msg::Clock` (D11), so no test waits.

### D6: The alert bar draws over the top row of main

`crates/mu-tui/src/view.rs` draws the alert bar after the panes. It draws over the first row of the content of the pane of `main` of the world in focus. If the pane has a title row, that row is below it. The row holds the leader, one space and the text, cut to the width with the width profile of the client. The cells take the style of the part with `Modifier::REVERSED` added. The solve of the layout does not know of the alert bar, so no pane moves (I3). With no pane of `main` on the screen, the alert bar does not draw, and the line stays in the notices output.

### D7: The segment `notice`

`Segment` in `crates/mu-config/src/label.rs` gets `Notice`, named `notice`, and `Segment::LEFT_DEFAULT` becomes `world`, `state`, `notice`. `crates/mu-tui/src/statusline.rs` gives it the leader and the text of `status_notice`. The segment holds no world, so `statusline::row` shows it after `no world` too. `statusline::row` gives the row as spans. The cells of the segment `notice` take the style of `notice-info`, and the other cells keep the style of the statusline.

### D8: The entry `alert-dismiss`

`crates/mu-tui/src/registry.rs` gets the plain entry `alert-dismiss`, with the action `Action::AlertDismiss`, which sets `alert` to none. `Keymap::default` binds plain Esc to it. Arrange mode and the late answers keep Esc first, as now. A user binding of Esc in a client layer replaces the default, as for each key.

### D9: The specs and tests name the level, not the mark

The scenarios of four specs change from `-- ` to "a warning line", "an info line", "an error line" or "a system line". The spec of `client-notices` defines the words. `crates/mu-cli/tests/support/mod.rs` gets one helper for each kind that gives the leader of the built-in theme. The tests in `crates/mu-cli/tests/client.rs`, `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs` that look for `-- ` use the helpers.

### D10: The cell tests are the proof of the look, and a decision page records it

The proof of the look is the tests that read the cells: the text, the color and the attributes of each cell of the alert bar, the statusline notice and each kind of line. ratatui proves its own widgets the same way, with `TestBackend` and an expected `Buffer`. Its images come from VHS tapes and serve only its documentation. A screenshot depends on the font, the theme, the size of the window and the terminal, and no check reads it, so the change has none. A decision page, `docs/src/content/docs/decisions/client-notices.md`, records the levels, the places and the glyph leaders.

### D12: A style guide holds the rules of the look

A new Contributing page, `docs/src/content/docs/contributing/tui-style.md`, is the one place that states the rules of the look of the client. The decision pages give the reasons, as the page of diagrams does. The first version holds these rules:

- Each element of the chrome has a part of the theme. No draw function sets a color or an attribute of its own.
- A kind of line shows by a leader glyph and a style, never by an ASCII mark such as `-- `.
- Only the cursor blinks by default. No other element blinks, flashes or moves by a timer. A notice shows steadily, and goes away once.
- A glyph is Unicode with a wide default presentation, which the probe measures. No glyph needs a Nerd Font. The theme sets each glyph, and an empty glyph is allowed.
- The built-in theme sets no background color on a pane.
- Floating windows and toasts come after Phase 1. Until then, an overlay is a row of the layout or a row drawn over a pane, as the alert bar is.
- Each new element of the chrome has a test of the style of its cells. A screenshot is not proof.
- Each new state of the chrome has an `insta` snapshot test of the screen as text, which a person accepts with `cargo insta review`.
- The bar is set by lazygit, Helix, Zellij and starship, and by the statusline of Claude Code.

The page stands on its own: it links no issue and no change. Work that the rules still need goes in the issue tracker.

Enforced: review, and the tests that each rule names in its change. The page names no rule that no test or review checks.

### D11: The clock is injected, and tests use virtual time

Today `crates/mu-tui/src/run.rs` reads `SystemTime` in `now_ms`, and the model sees the time only at `Msg::Clock` and `Msg::Tick`. So a notice after a quiet minute gets an old time, and a warning can leave the alert bar within one second. `run` takes a clock, as `run::ended` already does: a function that gives the milliseconds. The loop sets `Model::now_ms` from it before each `update`, so each notice takes the time of its own message. The program passes the system clock.

Tests use virtual time and never the wall clock. A test of the model sets the time with `Msg::Clock`. A test of the loop passes a fake clock, and its tokio timers run under `#[tokio::test(start_paused = true)]` with `tokio::time::advance`. The `test-util` feature of tokio is already a dev dependency of `mu-tui`. No test sleeps. Enforced: the sleep check of `/sb:review-lint`, and the test `a_notice_takes_the_time_of_its_message` in `crates/mu-tui/tests/send.rs`.

Alternative: a tick each second while a notice shows, to refresh the time. It still gives an old arrival time, and it wakes the client for nothing. Refused.

## Risks / Trade-offs

- [A terminal draws an emoji in one column, or not at all] → The probe measures the width of the wide class. The width profile cuts the alert bar and the statusline by it. A user sets `leader` to an ASCII text or to `""`.
- [The alert bar covers a game line] → It covers one row, a warning goes after 10 seconds, and Esc removes it. The line stays in the output under the alert bar.
- [A burst of warnings shows only the newest] → Each one is in the notices output.
- [A new call site picks the wrong level] → The type makes each call name a level. Review checks it against the rule of D2.

## Migration Plan

None. No release exists yet, so the change has no migration and no fallback for older builds.

## Open Questions

None.

## Requirement map

| Requirement | Decision |
|---|---|
| A notice has a level | D1, D2 |
| The level follows the cause | D2 |
| Each kind of line has a leader and a style | D3, D4 |
| An empty leader shows the text alone | D3 |
| No line has the mark of a notice | D3, D9 |
| A reply shows only in the notices output | D1, D5 |
| An info notice shows in the statusline | D5, D7, D11 |
| A warning or an error shows in the alert bar | D5, D6 |
| The alert bar and the statusline notice belong to a world | D5 |
| The alert bar goes after its time or a dismiss | D5, D8, D11 |
| The alert bar and the statusline notice do not come back | D1, D5, D11 |
| Each part of the chrome has a style | D4 |
| The built-in styles of the notice parts | D4 |
| The theme table sets each field of a style | D4 |
| The leader of a part | D4 |
| The segments of the statusline | D7 |
| No world in focus | D7 |
| The segment notice | D7 |
| One registry names each entry | D9 |
| Each front end runs an entry the same way | D9 |
| A bad command keeps its text | D2, D9 |
| Connect and disconnect a world | D2, D9 |
| Quit by command | D2, D9 |
| Lines show their source | D3, D9 |
| Enter sends the input to the world in focus | D2, D9 |
| Ctrl+C quits the client only | D2, D9 |
| A refused text stops the sends after it | D2, D9 |
| Alt+R joins the lines in place | D2, D9 |
| The top row shows the first list | D2, D9 |
| An output shows the lines of its id | D9 |
| An output can show the streams of all worlds | D3, D9 |
| A line in an output of all worlds names its owner | D3, D9 |
| One output is the main output | D9 |
| A line stays in the output where it arrived | D2, D9 |
| The built-in layouts | D9 |
| The client checks the layout that it gets | D2, D9 |
| A stream with no output gets one notice | D1, D2, D9 |
| A layout always keeps main and the notices | D2, D9 |
| The place command puts a block on the screen | D2, D9 |
| The pane commands hide and resize a block | D2, D9 |
| The plan commands list and edit the lines | D2, D9 |
| A change keeps the other lines of the plan | D2, D9 |
| A failed save puts the layout of the server back | D2, D9 |
| The layout commands choose and name a layout | D2, D9 |
| The name of a layout saved from a built-in layout | D2, D9 |
| The layout here command sets the layout of one world | D2, D9 |

## Reuse

- The level and the kept notice follow `Kept` and `Owner` in `crates/mu-tui/src/model.rs`.
- The check of a control character in a leader reuses `filter::STORE` in `crates/mu-config/src/filter.rs`.
- The injected clock follows `run::ended` in `crates/mu-tui/src/run.rs`, and its test follows `crates/mu-tui/tests/send.rs`.
- The line of a kind follows `text::clean_styled` in `crates/mu-tui/src/text.rs`, and replaces `text::marked` (removed in the same file).
- The four parts and `leader` follow `Part` and `Style::set` in `crates/mu-config/src/theme.rs`. The grapheme count uses `unicode-segmentation`, as `crates/mu-tui/src/width.rs` does.
- The display state and its time follow `TickWait` and `Model::shows_a_time` in `crates/mu-tui/src/model.rs`, and the tick of `update` in `crates/mu-tui/src/update.rs`.
- The alert bar follows the draw of the hint with no world in `draw_output` of `crates/mu-tui/src/view.rs`. Its cut follows the width profile in `crates/mu-tui/src/statusline.rs`.
- The segment `notice` follows `Segment` in `crates/mu-config/src/label.rs`.
- The entry `alert-dismiss` follows `plain` entries in `crates/mu-tui/src/registry.rs`, and its key follows `Keymap::default` in `crates/mu-tui/src/keymap.rs`.
- The test helpers follow `crates/mu-cli/tests/support/mod.rs`.
- The decision page follows `docs/src/content/docs/decisions/client-chrome.md`, and adds `docs/src/content/docs/decisions/client-notices.md` (new).
- The guide text goes into `docs/src/content/docs/guides/client.md`.
- The style guide follows `docs/src/content/docs/contributing/diagrams.md`, and adds `docs/src/content/docs/contributing/tui-style.md` (new).

## Invariants

- I1: No line that the client adds holds `-- ` in front of its text, also after an owner prefix. Enforced: `crates/mu-tui/src/text.rs`. Test: `no_line_has_the_mark` in `crates/mu-tui/tests/app.rs`, with an output of all worlds for the notices.
- I2: A leader with a control character never reaches the terminal. The server refuses it, and the client refuses a reply that holds one and keeps its last theme. Enforced: `crates/mu-config/src/theme.rs`. Test: `a_leader_with_a_control_character` in `crates/mu-cli/tests/config_store.rs`, and `a_reply_leader_with_a_control_character` in `crates/mu-tui/tests/update.rs`.
- I3: The alert bar changes the rows of no pane. Enforced: `crates/mu-tui/src/view.rs`. Test: `the_alert_bar_moves_no_pane` in `crates/mu-tui/tests/app.rs`.
- I4: A Reset shows no replayed notice in the alert bar or the statusline. A new notice of the Reset shows as any other. Enforced: `crates/mu-tui/src/model.rs`. Test: `a_reset_shows_no_alert` and `a_reset_while_lines_wait` in `crates/mu-tui/tests/update.rs`.
- I6: The time of a notice is the clock at its own message. Enforced: `start` and `step` in `crates/mu-tui/src/run.rs`. `start` sets the clock before the first configuration, and the loop calls `step` for each message. Test: `a_notice_takes_the_time_of_its_message` in `crates/mu-tui/tests/send.rs`, and `a_warning_of_the_first_configuration_shows` in `crates/mu-tui/tests/update.rs`.
- I7: No chrome blinks or flashes. The alert bar and the statusline notice show steadily, and go away once. No part of the theme takes `blink`, and the chrome uses no blink modifier. Enforced: `crates/mu-config/src/theme.rs` and `crates/mu-tui/src/view.rs`. Test: `no_chrome_cell_blinks` in `crates/mu-tui/tests/app.rs`.
- I5: Each default leader is two columns by the width rules of the client. Enforced: `crates/mu-config/src/theme.rs`. Test: `each_default_leader_is_two_columns` in `crates/mu-tui/tests/width.rs`.

## Not covered

- A theme change does not restyle the notice lines that an output holds. New lines and the lines of a Reset take the new theme (D3).
- A warning that comes during arrange mode shows in the alert bar after arrange mode draws. Arrange mode keeps its own last row.
- With no pane of `main` on the screen, for example in a layout that the change refuses, the alert bar does not draw (D6).
- The look of an emoji on a terminal that the probe did not measure. The by-hand step covers Rex and Ghostty on macOS only.
- A user binding that takes Esc from `alert-dismiss` leaves an error in the alert bar until a binding of `alert-dismiss` runs.
- A save of a layout with no answer shows as a warning, as a refusal does. The reply of the save does not tell a refusal from a failed call.
- A wall clock that steps back keeps a warning in the alert bar until the clock passes its arrival time again. Esc still removes it.
- The alert bar holds only the newest warning or error. If a newer one comes for a world without the focus, it replaces the alert bar, and the alert bar shows nothing until that world has the focus again (D5). The older warning stays in the notices output of its own world.
- A game line keeps its own SGR blink, as the client keeps each SGR style of a game today. The rule of D12 says that only the cursor blinks by default, so a later change drops it (#223).
