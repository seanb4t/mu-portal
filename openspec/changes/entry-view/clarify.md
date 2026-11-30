# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

Two answers from earlier changes hold here and are not asked again. The help and the palette are one modal view. In the palette, Enter on an entry that takes an argument asks for the argument in its own input row (`client-notices`, Q4).

## Questions

### Q1: The matcher of Helix, `nucleo-matcher`, has the license MPL-2.0, and `deny.toml` does not allow it. Which matcher does the filter use?

**Answer:** Allow MPL-2.0 in `deny.toml` and use `nucleo-matcher`.

### Q2: Which keys open the view, and does the palette have a key of its own?

**Answer:** The help is a filtered, specialized refinement of the contents of the palette. `/help` and F1 both open the help. Ctrl+Shift+P opens the full palette.

### Q3: How does the help differ from the palette?

**Answer:** It is the same list in two layouts. The help puts the entries under group headings, each with its keys and its description. The palette is one flat list with the filter row first, ranked by the match. Both filter. Text in the filter of the help turns it into the ranked list. The owner first said that both layouts run an entry. After the owner wrote the goal, the owner chose that the help never runs: it is for reference, reading and navigation. Only the palette runs an entry.

### Q4: Which entries does the view list, and which ones can Enter run?

**Answer:** The help lists every entry, the modal entries included, for reference. The palette lists and runs every entry except the modal entries. The requester asked what is wrong with replacing one modal with another. Nothing is: an entry that opens a modal replaces the view. The owner first chose that the palette lists the modal entries too. The plan review found that `modal-run` in the palette runs itself without end. The owner then asked why it is in the palette at all. The owner chose to leave the modal entries out of it, because they are the keys of the view and not things to run.

### Q5: Issue #236 found that the `[keys]` requirement of `client-config` does not name the table `[keys.modal]`. Does this change fix that requirement?

**Answer:** Yes. The change modifies the requirement, and #236 keeps only its small findings.

### Q6: In the argument step, what do F1 and Ctrl+Shift+P do? (asked by the plan review)

**Answer:** The step belongs to the palette. F1 drops the step and switches to the help, with the filter of the list. Ctrl+Shift+P closes the view, as it does in the palette.

### Q7: In the argument step with an empty input and no value selected, what does Up do? (asked by the plan review)

**Answer:** Up selects the last value, as in fzf. Down and Home select the first value, and End selects the last.
