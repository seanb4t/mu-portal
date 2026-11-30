# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Esc runs `alert-dismiss` today. With a modal open, what does Esc do?

**Answer:** The modal has its own key context, as a picker has in Helix and a mode has in Zellij. In that context Esc runs `modal-close`. Outside a modal, Esc still runs `alert-dismiss`, and that entry keeps its name. The owner first chose one entry, `dismiss`, for both. After the plan review found that the arrow keys did nothing in a modal, the owner chose the key context instead.

### Q2: While a modal is open, what happens to typed text and a paste?

**Answer:** They are dropped. A key that the modal context does not bind does nothing. The next change (#221) uses typed text as the filter of the same modal.

### Q3: Do the panes behind a modal dim by default?

**Answer:** No. The built-in theme does not dim, as in lazygit, Helix and Zellij. The part `modal-backdrop` exists, so a player can set `dim = true`.

### Q4: What do the arrow keys do while a modal is open?

**Answer:** They move inside the modal, as in every popup of lazygit, Helix, VS Code, Zellij and `less`. Up and Down scroll one line. #221 makes them move the selection.

### Q5: Which keys of the modal can a player change?

**Answer:** Every one. Each key of the modal context comes from the table `[keys.modal]` of a client layer, with the same key names as `[keys]`. The guide lists every default key of each context, and the docs, the keymap and the configuration stay in step.
