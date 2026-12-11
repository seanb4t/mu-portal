# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The issue #408 holds the first shape of the change and its open question. The owner answered it, and set the rest of the shape, in the comment of 2026-12-11 on the issue.

## Questions

### Q1: Does a key show and hide the pane of `sent` during a session?

**Answer:** No. `/place`, `/pane hide` and the layout lines do it. A later change that lets a key run a `/` command (#427) gives a toggle.

### Q2: How does the stream `sent` give no notice of a stream with no output in the default layout?

**Answer:** Each layout names its quiet streams, the streams that never give that notice. An entry can be a glob, such as `chan-*`. The layout `default` names `sent`, so the code has no special case for `sent`.

### Q3: Where does a layout name its quiet streams?

**Answer:** In a line of the plan, such as `quiet sent chan-*`, which fits the model of numbered lines. The design chooses the exact syntax, in line with the other plan lines and the layout commands. The glob match uses an existing crate.

Claude made the other choices of the proposal without a question. Examples are the commas between the patterns and the rule that the `quiet` line is the last line. Another is the reuse of the matcher of `showing` in place of a new crate. The plan review can question them.
