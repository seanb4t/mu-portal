# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The issue #380 holds the shape of the change. The server watches the Lua files, and a save runs the check and the swap of a reload. The watcher waits after the last write, and a TOML file still needs `mu config reload`. The questions below are the ones that the issue left open.

## Questions

### Q1: At a pass, where does the script set of each world come from? The set also depends on the TOML files: the type chain, the `disable` lists and the login name.

**Answer:** From the files as they are at the pass. The pass resolves the whole directory as `mu config reload` does, and applies only the scripts of each world. The owner chose this over the TOML of the last reload.

### Q2: What does the player see when a pass applies good scripts?

**Answer:** A system line in the journal of the world, which each client shows. The owner chose this over a line in the server log only. The change gives a swap from `mu config reload` the same line, so that the two paths agree. That second part is Claude's reading of the answer, and the plan review can question it.

### Q3: How does the owner configure the watcher?

**Answer:** No configuration. The watcher is on whenever the server has a configuration directory, with a fixed wait of 300 ms. If the watcher cannot start, the server logs a warning, and `mu config reload` still works.
