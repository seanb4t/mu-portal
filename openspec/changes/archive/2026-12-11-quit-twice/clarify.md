# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The issue #422 holds the first shape of the change and its open questions. The owner answered them in the comment of 2026-12-11 on the issue.

## Questions

### Q1: Is the time between the two presses fixed, or a field of the client configuration?

**Answer:** Fixed at 2 seconds. It is not a configuration field.

### Q2: Does one Ctrl+D quit when the editor is empty, as in a shell?

**Answer:** No. Ctrl+D always needs two presses, as Ctrl+C does, whatever the editor holds. Ctrl+D becomes a second default key of the entry `quit`.

### Q3: Does the screen that is too small use the same two presses?

**Answer:** Yes. Its notice shows the hint.

### Q4: Does `/quit` need two presses?

**Answer:** No. `/quit` stays immediate. Any other key between the two presses cancels the quit. If texts wait for the server, the first press also shows their count, as now.

Claude made the other choices of the proposal without a question. Examples are Ctrl+D in each of the four key contexts and the text of the hint. The plan review can question them.
