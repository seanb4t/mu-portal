# Proposal

## Why

The client shows each of its notices as a plain line with the mark `-- ` in front. Issue #218 tracks the gap. A notice from the client, an event of the system and a help line look the same. A notice has no level and no style of its own, so a warning looks the same as a list that the user asked for. An error looks the same too. The mark is ASCII decoration, and it does not meet the goal of a modern TUI.

This change is the first of two for #218. It gives each notice a level, a leader glyph and a style of the theme. It shows each level in a place that fits it. The second change, the help view and command palette, comes after it.

## What Changes

- **BREAKING** The mark `-- ` goes away. Each notice of the client has a level: info, warning or error. An event of the system or a credential from the server is a system line. Each of the four kinds shows with a leader glyph and the style of its own part of the theme. The text follows the leader after one space.
- Four new parts of the theme: `notice-info`, `notice-warning`, `notice-error` and `system`. Each has a style, as the other parts do, and a new field `leader`, the text in front of each line of that kind. Only these four parts take `leader`.
- The stream `notices` stays the log of each notice. The journal keeps it, a Reset replays it, and a layout can route it, as now.
- A display layer on top of the stream, chosen by the level:
  - An info notice shows in a new statusline segment, `notice`, for 5 seconds. An info notice that answers a command of the user, such as the lines of `/layout list`, is a reply. A reply shows only in the notices output.
  - A warning or an error shows in an alert bar of one row over the top row of `main`. The alert bar does not push the panes down. A warning goes after 10 seconds. An error stays until the user dismisses it.
  - The alert bar and the statusline notice show only while the world of the notice has the focus. A notice of no world shows with each focus.
  - Each level shows in the notices output, with its leader and its style.
- A new entry, `alert-dismiss`, bound to Esc by default. It removes the alert bar.
- The segment `notice` is in the default left side of the statusline, after `state`.
- A notice of a bad layer from the server is a warning.

## Choices the owner will notice

- The default leaders are emoji with a wide default presentation, so each takes two columns on each terminal that the probe measured: `💬` for info, `🔶` for a warning, `⛔` for an error and `🔌` for a system line. A user who wants no glyph sets `leader = ""` for that part.
- The default styles follow the colors of the built-in theme: info blue `#61afef`, warning yellow `#e5c07b`, error red `#e06c75` and bold, and system grey `#7f848e`. No part has a background color.
- The alert bar draws its row in the style of its level with `reverse` added, so it shows as a bar of the level color. It covers the top line of `main` while it shows.
- Times: an info notice stays in the statusline for 5 seconds. A warning stays in the alert bar for 10 seconds. An error stays until Esc. A newer notice of the same place replaces the one that shows.
- New key: Esc runs `alert-dismiss`. With no alert bar, Esc does nothing, as now.
- Limits: a leader holds at most 4 graphemes and no control character.
- Refusals: `leader` on any other part, a leader that is too long, and a leader with a control character each make the layer bad. The existing notice of a bad layer names the field.
- Not tested by a test: how the font of a real terminal draws the emoji. The tests read the text, the style, the width and the place of each cell (design.md D10).

## Where this differs from the convention

- Helix, lazygit and Zellij show a short status message in the statusline and keep no alert bar. VS Code and many web interfaces show a toast. This change uses the statusline for info and an alert bar for a warning or an error. The alert bar is a row, not a floating window, because floating windows come after Phase 1.
- Many TUI clients use Nerd Font glyphs for their icons. This change uses Unicode emoji, because a Nerd Font is not on every machine. The probe already measures the width of an emoji on the terminal.
- MUSH clients such as TinTin++ and Mudlet show a client message with a text mark or a color. This change uses a glyph and a color, and the theme sets both.

## Not in the change

- The help view and the command palette. They are a second change, with #167, tracked by #221. So this change alone closes #218. `/help` keeps its lines in this change, as info replies with no `-- `. The second change takes these choices from the owner: the view shows in the place of `main`, F1 and `/help` open it, and Esc closes it. Enter on an entry with an argument asks for the argument in the view.
- A warning for a world that drops its connection by itself. The issue names it as an example. It needs the client to know why a world disconnected.
- A hanging indent for a wrapped notice line.
- Floating windows and toasts. A later change can move the statusline notice and the alert bar to a floating toast. It can also move them to a pane in the upper right of the screen. The design keeps the place of a notice apart from its level and its times, so that move changes no call site (design.md D5).
- Notice levels in the protocol. The server sends no level, and each notice of the server is a warning.
- A count of the notices that the alert bar replaced. The notices output keeps each of them.

## Capabilities

### New Capabilities

- `client-notices`: the levels of a notice, the system line, the leader and the style of each kind. It also covers where each level shows (the statusline, the alert bar and the notices output), the times, and `alert-dismiss`.

### Modified Capabilities

- `client-theme`: the four new parts, their built-in styles and leaders, and the field `leader` with its checks.
- `client-statusline`: the segment `notice` and its place in the default left side.
- `client-commands`: the scenarios that look for `-- ` look for the leader of the level. The entry `alert-dismiss` is in `client-notices`.
- `terminal-client`: a system line and a credential show with the leader of `system` and not with `-- `. The scenarios that look for `-- ` look for the leader of the level.
- `client-layout`: the scenarios that look for `-- `, such as "A layout always keeps main and the notices", look for the leader of the level.
- `layout-editing`: the scenarios that look for `-- ` look for the leader of the level.

## Impact

- `crates/mu-config`: the four theme parts, the field `leader` and its checks, and the segment `notice`.
- `crates/mu-tui`: the level of each notice call, the system line, the statusline segment and the alert bar. The entry `alert-dismiss` and its key are new, and `text::marked` goes away.
- `crates/mu-server`: no change of code. The store checks the theme through `mu-config`.
- `crates/mu-proto`: no change. The theme map of `GetClientConfigResponse` carries a leader as TOML text.
- `crates/mu-cli`: the tests on the built binary that look for `-- `.
- Docs: the client guide and the theme reference name the levels, the leaders and the alert bar.
