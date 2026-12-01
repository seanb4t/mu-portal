# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How do the keys that pick a block become configurable: 26 slot entries, one entry that reads the character of its key, or fixed letters?

**Answer:** 26 slot entries, `arrange-pick-1` to `arrange-pick-26`, with the defaults `a` to `z`. The owner asked whether a leader key or a chord is needed. It is not: arrange mode is its own key context, so a plain letter does not clash with `[keys]`. Key sequences stay in #230.

### Q2: Today Ctrl+C does nothing in arrange mode. Does `[keys.arrange]` bind `quit` by default?

**Answer:** Yes, Ctrl+C runs `quit`, as in the modal and the completion contexts.

### Q3: The new context needs a field in the proto reply and lines in `mu-server` and `mu-cli`, which the change `server-verbs` (#212) also edits. Do those edits wait for #212, or go in now?

**Answer:** They go in now, in this branch. The hunks only add lines.
