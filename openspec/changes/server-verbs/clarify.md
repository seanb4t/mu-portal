# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Who does a restart, so that it keeps the flags: the server, which runs its binary again, or the CLI, which stops it and starts a new one?

**Answer:** The server runs its binary again.

### Q2: `restart` drops every live session. Does it connect again the worlds that were connected before, and do `stop` and `restart` need `--force`?

**Answer:** Yes, it reconnects them. Both need `--force`. Keeping the connections open is parked (#255).

### Q3: What does `start` do when a server already serves the socket?

**Answer:** It exits 0 with a message that a server is already running.

### Q4: Is there a `status` verb in this change, with the process id, the versions, the configuration directory and the world count, and exit status 0 for running and 3 for not running?

**Answer:** Yes, add `status`.

### Q5: What does `restart` do when no server runs?

**Answer:** It exits 1 with a message.
