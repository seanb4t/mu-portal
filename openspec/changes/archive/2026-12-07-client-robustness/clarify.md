# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: What rule does the alert bar follow, so that a warning of one world cannot hide an error of another?

**Answer:** One slot for each world. Each world keeps its own newest warning or error, and it shows while that world has the focus. Notices of other worlds never replace it.

### Q2: What does the completion menu do when it does not fit above the editor, after a resize or in a layout with an editor near the top?

**Answer:** It opens below the editor. If it fits in neither place, it closes, so keys go to the editor again.

### Q3: What does the client do when a task of the client panics? The panic hook of the client already restores the terminal, so the client cannot go on drawing.

**Answer:** It exits with the error. It stops at once with status 1 and names the call that panicked. The server keeps each session, so the owner runs `mu client` again. After the suite review, the owner widened the answer to a panic of any task. A task that is no call ends the client with `a task of the client panicked`.

### Q4: With one notice for the world in focus and one for no world, what does a dismiss remove?

**Answer:** Only the notice that shows. An older notice that it hid then shows, and a second dismiss removes it. So no error goes unseen.

### Q5: What does a key bound to `"none"` in `[keys.completion]` do while the menu is open? The client-config spec says that it closes the menu and goes to the panes. The client-overlay spec makes a wheel step bound to `"none"` do nothing.

**Answer:** It does nothing, as `"none"` does in `[keys]`, `[keys.modal]` and `[keys.arrange]`. The menu stays open, and the editor does not change. A separate verb that passes a key on, such as `"unbind"`, waits until a user asks for it.
