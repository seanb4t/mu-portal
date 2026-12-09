# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

The exploration of 2026-12-08 settled the shape of the change before this file. The issue #375 holds its decisions. The questions below are the ones that the exploration left open.

## Questions

### Q1: Where does the Lua file of a script live, and what names it?

**Answer:** In one `scripts/` tree of the configuration directory, with one directory for each layer. No name is fixed. The server takes each Lua file of a directory in the sort order of the file names, as the usual drop-in directories do. So a layer file holds no entry for a script: the file name is the id.

### Q2: A hook fails on a line, with a Lua error or over a limit. What happens to that line and to the script?

**Answer:** The server holds the line and relays the error. The client then offers to send the line anyway, raw, or puts it back in the editor. This change holds the line and records the error. The offer of the client and the raw send need the API and the terminal client, and #379 tracks them.

### Q3: Are the limits fixed numbers or fields of a world? The values are 1,000,000 Lua instructions for one call, 16 MiB for the Lua state of one world, and 250 ms for one call.

**Answer:** Fixed, with these values.

### Q4: A session starts and one script of the world does not load. What does the world do?

**Answer:** It leaves that script out. The other scripts load and run, and one script error names the script.

### Q5: The count hook of Lua 5.4 cannot stop a loop in a `__close` method, and it cannot stop a slow pattern match. Does the change keep Lua 5.4 with these two gaps, or does it move to Luau?

**Answer:** Luau, in this change. The owner gave this answer on 2026-12-09, during the implementation. The first limit of Q3 is then 1,000,000 steps of Luau for one call.
