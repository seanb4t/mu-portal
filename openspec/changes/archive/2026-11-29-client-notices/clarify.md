# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Is #218 one OpenSpec change, or two?

**Answer:** Two. This change does the notices. A second change does the help view and the command palette, with #167.

### Q2: Do the events of the system and the credentials from the server lose the mark `-- ` too?

**Answer:** "Each notice should have a theme, possibly an emoji leader, that is readily identifiable. We're in the 2020's now, let's leave ascii art/primary 'chrome' behind please." So no line of the client keeps `-- `. Each kind of line, the system line too, gets a style of the theme and a leader glyph.

### Q3: Where does the help view show, and what opens it?

**Answer:** In the place of `main`. F1 and `/help` open it, and Esc closes it. This answer is for the second change. This change keeps the `/help` lines, with no `-- `.

### Q4: In the palette, what does Enter do on an entry that takes an argument?

**Answer:** The view asks for the argument in its own input row. This answer is for the second change.

### Q5: Where does each level of a notice show?

**Answer:** The requester's comment on #218 gives the table. Info shows in a statusline segment for a few seconds. A warning or an error shows in an alert bar below the tab bar, until the user dismisses it or a timeout ends it. The alert bar covers the top row of `main` and does not push the panes down. Each level stays in the `notices` output.
