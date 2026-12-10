# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

The exploration of 2026-12-09 answered the open questions of #370 before this file. The survey in #370 holds the forms of each game family.

## Questions

### Q1: The scripts of the types need the same parser of a page or a whisper, and a script has no `require`. Does this change add a way to share code?

**Answer:** Yes. This change adds `require` for built-in modules only. Modules from the configuration directory go to a follow-up issue.

### Q2: Is the translation one script for each type, or one script for each command? What are the ids?

**Answer:** One script for each command. The module is `@mu/mux`, and the ids start with `mux-`: `mux-emit`, `mux-pose`, `mux-page` and `mux-whisper`. The word "social" is not used, because the scripts read a line in its TinyMUX form.

### Q3: Does a bare `emit` stay in the list? It is not stock TinyMUX.

**Answer:** Yes. `emit` and `@emit` both work on each type. On some types, `@emit` only passes as typed.

### Q4: Which forms does the `\` command of the owner's Evennia game take?

**Answer:** Only `\\` and a space. The owner typed four lines on the game: `\\ Harvey tests` emitted the text, and `\ Harvey tests`, `\Harvey tests` and `\\Harvey tests` gave the error of an unknown command.

### Q5: Does the script for the owner's game ship in this change?

**Answer:** No. The guide shows it as an example, and the owner copies it into the configuration directory.
