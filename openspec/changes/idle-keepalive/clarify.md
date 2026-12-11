# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner gave it in an explore session on 2026-12-11, as the answer to Q1. The other questions came in the same session, and the owner answered each one. Claude read the sources of the five servers first, through a research agent. design.md cites them. The decision comments on #412 and #426 hold the same answers.

## Questions

### Q1: A keepalive can keep the connection open, or keep the game from booting an idle player, or keep the connection and still look idle. Which jobs does mu do when the user leaves a character connected?

**Answer:** Both: the connection, and the game idle. The game idle needs to be configured per user, with options that work per world type. Claude proposed two mechanisms from that answer: a NOP for the connection, on by default, and an anti-idle line for the game, off by default.

### Q2: How does a world type offer the anti-idle options that work on its server: one default command per type, or a table of named choices per type?

**Answer:** One default command per type (option A). The user turns anti-idle on and can replace the command, or use a Lua hook.

### Q3: Does `mu.on_idle` reuse the chain contract of `mu.on_input`, with `anti_idle.command` as the starting line: `nil` keeps the line, a string replaces it, and `false` sends nothing?

**Answer:** Yes.

### Q4: How does a sent anti-idle line show up? A journal event in the stream `sent` of #408, so that a reply such as `Huh?` has a visible cause, or no event and only the metric counter?

**Answer:** A journal event in the stream `sent`, with a mark. So the work of this change starts after #408 merges.

### Q5: The plan review found no rule for an empty anti-idle line. What happens when `anti_idle.command` is empty, or when an idle function returns an empty text?

**Answer:** An empty `anti_idle.command` is a configuration error. An idle function that returns an empty text skips the deadline, the same as `false`.
