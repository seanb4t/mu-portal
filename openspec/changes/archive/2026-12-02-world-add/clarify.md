# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Where does the write of a new world happen: in a new API call that the server checks and writes, or in the CLI, which then calls a reload?

**Answer:** New API call.

### Q2: Which parts of #247 go into this change: `mu world add` only, add and remove, or add, edit and remove? The client form comes later in each case.

**Answer:** Add and remove.

### Q3: When `mu world add` runs and no server listens, does it start the server or refuse?

**Answer:** Start the server.

### Q4: The game exists, and the user gives a game flag such as `--host`. Does the add refuse a different value, refuse any game flag, or write the value to the character file?

**Answer:** Refuse on a different value.

### Q5: A game file must name its type with `extends`. When `mu world add` makes a new game and `--type` is not given, does the add refuse and ask for `--type`, or write a default type such as `tinymux`?

**Answer:** Require `--type`. Asked by the plan review (osr-plan-edges).
