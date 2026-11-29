# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Which built-in layouts stay besides the new `default` layout?

**Answer:** Only `default`. The built-in layouts `classic`, `status`, `focus` and `sidebar` go away.

### Q2: What happens to a configuration that names a removed built-in layout?

**Answer:** "no one has this code yet, just drop it". So the change has no migration and no alias. A removed name gets the existing rule for a name of no good layout.

### Q3: Does the chrome use the 16 colors of the terminal, a fixed 24-bit theme, or a theme that the user can configure?

**Answer:** The requester asked for the full color capability of the terminal, because the project uses ratatui for a first-class user interface. The requester also asked for a configurable theme in this change, and not one fixed theme. So the change has one built-in 24-bit theme and the table `[theme]` in the client layers.

### Q4: How does the client show the boundary between two panes stacked in rows?

**Answer:** The requester asked for no thick or tinted areas, and pointed to the thin lines of Claude Code: "Why does this have to be a whole row/tint/thick area? just look at how claude does it?" So a boundary is one row of thin `─` box characters, as in Claude Code, tmux and Helix. A terminal has no unit smaller than one cell.

### Q5: Does a rule show the active style when the mouse is over it, before any press?

**Answer:** Yes, under the mouse and during a drag.
