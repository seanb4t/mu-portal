# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions in an explore session on 2026-12-11. The decision comment on #409 holds the answers and the defaults that Claude proposed from them.

## Questions

### Q1: Where do the names come from: 1, the names that the user typed, 2, the senders of pages and whispers, 3, the names in other room output, or 4, a `WHO` list?

**Answer:** "1, 2, 4". So no names come from other room output.

### Q2: How does mu read a `WHO` list without a list that the user did not ask for on the screen?

**Answer:** With a hidden command, once at the login and then only on request, and with a trigger when the user types `WHO`. The output can be in a quiet stream of its own. This is a change of its own, #447, so this change holds only the sources 1 and 2.

### Q3: What is the name of the stream of the hidden `WHO` list?

**Answer:** `__player_names`, with `__` as the prefix of internal streams. The answer belongs to #447. This change adds no stream.
