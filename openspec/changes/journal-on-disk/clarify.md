# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Where does the disk journal live, and is it the default for `mu server`?

**Answer:** Disk by default. `mu server` opens `$XDG_STATE_HOME/mu/journal.db`, or `~/.local/state/mu/journal.db`. `--journal-file <path>` or `MU_JOURNAL_FILE` names another file. `--journal-kind memory` keeps the ring of 100,000 events in memory and writes no file. Tests set their own journal.

### Q2: After a restart the sequence goes on from the file. How does a client tell a new journal from a restart?

**Answer:** Add a journal id. `Hello` gets the field `journal_id`, which the server makes at the creation of the file and stores in it. If `journal_id` changes, the client resets. `instance_id` stays one id for each process, so `mu server restart` and `status` work as now. A memory journal gets a new journal id at each start.

### Q3: How many events does the disk journal keep?

**Answer:** Every event, with no limit in this change. But the event must hold enough data for backup, import, export and an archive by retention. The change must also account for other projections. The journal id is probably a ULID, a content-addressable hash, or both.

### Q4: What does `mu server` do when it cannot open the journal file at start?

**Answer:** It refuses to start. It writes an error that names the file and the cause, and exits with status 1. This covers a bad path, a damaged file and a file that another server holds.

### Q5: Which hash does the chain use, and how much post-quantum cryptography goes in this change?

**Answer:** The requester leans into post-quantum hashing and cryptography. The hash is SHA3-512. This change holds the hash chain only. Signatures with ML-DSA and encryption at rest with ML-KEM come in a later change.

### Q6: Must a client of this release work with a server of an earlier release, which sends a `Hello` with no `journal_id`?

**Answer:** No. The client and the server come from the same release. Before the first published release, the project keeps no backward compatibility.

### Q7: Does an origin column of an event ever hold no value?

**Answer:** No. Every event has an origin. An event that this journal records has its own journal id and number as its origin. An imported event keeps the origin of its source. So the origin columns are not nullable.
