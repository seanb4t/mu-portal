# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How do the choices show while the player types a command: a menu above the editor, a shell-style cycle in place, or an inline ghost text?

**Answer:** An inline ghost text, dim. Also the menu above the editor, opened by Ctrl+Space, only after a `/` and at least 1 character.

### Q2: When does the ghost text show: only on Tab, or as the player types after `/`?

**Answer:** As the player types after `/`, after an idle delay and at least two characters. Later the owner added an argument hint: after a whole name, the argument and the description show dimmed at once, and an entry with no argument shows its description.

### Q3: How does a typed word match names and values: the ranking of the palette, or a prefix only?

**Answer:** The ranking of the palette, with prefixes first and then fuzzy matches. Issue #229 also asks for one matcher.

### Q4: In the completion menu, Backspace can delete the `/`, so the text is no longer a command. What does the menu do?

**Answer:** It closes, and the editor keeps the text. The plan review (a question of the edges reviewer) asked it, and the owner answered.

### Q5: Which keys act on the completion menu: only Tab, Shift+Tab, Enter, Esc and Ctrl+Space, or the whole modal keymap with Up, Down, PageUp, PageDown, Home and End?

**Answer:** Only the keys of the goal: Tab, Shift+Tab, Enter, Esc and Ctrl+Space. Up, Down, Home, End and the other keys close the menu and act on the editor. The owner also chose that the argument step of the palette ranks values with prefixes first, as completion does, so one value list has one order.
