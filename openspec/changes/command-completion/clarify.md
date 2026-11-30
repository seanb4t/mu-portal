# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How do the choices show while the player types a command: a menu above the editor, a shell-style cycle in place, or an inline ghost text?

**Answer:** An inline ghost text, dim. Also the menu above the editor, opened by Ctrl+Space, only after a `/` and at least 1 character.

### Q2: When does the ghost text show: only on Tab, or as the player types after `/`?

**Answer:** As the player types after `/`, after an idle delay and at least two characters.

### Q3: How does a typed word match names and values: the ranking of the palette, or a prefix only?

**Answer:** The ranking of the palette, with prefixes first and then fuzzy matches. Issue #229 also asks for one matcher.
