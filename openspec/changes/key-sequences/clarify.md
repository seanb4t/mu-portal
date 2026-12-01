# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How does a layer name the leader, so that the leader stays configurable on its own: an entry `leader` with the word `leader` in a sequence, or chords only?

**Answer:** An entry `leader` that a key runs, and the word `leader` as the first step of a sequence. A sequence can also start with a chord.

### Q2: Which chord is the default leader?

**Answer:** Ctrl+G.

### Q3: Which default bindings go under the leader in this change?

**Answer:** The entries that have no default key and need no argument, and also second keys for some entries that already have a key, so that the leader keys form a map of the client.

### Q4: While a sequence waits, what does a key that is not a next key of the sequence do?

**Answer:** It ends the sequence and does nothing else, with no notice.
