# Proposal

## Why

GitHub issue #57 tracks this change. Today `mu server` keeps its journal only in memory. A restart loses each event of the evening. A client that resumes after a restart must drop its history. The Phase 1 goal is an evening of play on several worlds. That play must outlive a restart of the server, and later features need it as a record: backup, export, import, an archive by age, search and logs.

## What Changes

- A second implementation of the `Journal` trait keeps the events in one SQLite file. It runs the contract tests of the trait.
- `mu server` keeps its journal on disk by default, at `mu/journal.db` under the XDG data directory. `--journal-kind` and `MU_JOURNAL_KIND` choose the kind: `db`, the default, or `memory`. `--journal-file <path>` and `MU_JOURNAL_FILE` name another file for the kind `db`. The kind `memory` keeps the memory ring buffer of 100,000 events and writes no file.
- A restart of the server keeps the sequence. The next event after a restart takes the number after the last event in the file.
- Each journal has a journal id. The id is a ULID. At the creation of the file, the server makes the id and stores it in the file. A memory journal gets a new journal id at each start.
- **BREAKING** (API): `Hello` gets the field `journal_id`. If the journal id changes, a client resets its events. A new server instance id alone no longer resets them. `instance_id` stays one id for each start of the process, so the `mu server` verbs still find a restart by it.
- Each event in the file records its origin: the journal id and the number under which a journal first recorded it. Each event also carries a SHA3-512 hash of its fields and of the hash of the event before it. The first link of the chain is a hash of the journal id. So an export, an archive or an import can prove that a range of events is whole and unchanged. The chain is the first step toward post-quantum signatures of the journal.
- At the open of the file, the server checks the chain. If the file cannot open, the chain does not match, or another server uses the file, the server refuses to start. It writes an error that names the file and exits with status 1.
- The journal file has mode 0600, and the server makes its directory with mode 0700, because the file holds the text of play.
- `mu server status` writes a line with the journal file, or `memory` for a memory journal.
- A new decision page records the engine, the hash and the plan for the projections that read the journal.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-journal`: the server keeps its journal on disk by default, and in memory on request. The disk journal keeps each event across a restart. Each event of the file carries a chained SHA3-512 hash. A journal file that cannot open, that does not match its chain, or that another server uses stops the start. The file is private to the user. The first message of a stream carries the journal id. If the journal id changes, a client resets.
- `server-process`: `mu server status` reports the journal.

## Impact

- `crates/mu-core`: a new module for the SQLite journal, beside `MemoryJournal`. It runs `journal_contract!`. The memory journal gets a journal id.
- `crates/mu-server`: the lock of the socket uses a lock helper of `mu-core`. The host takes the journal that its caller opens, and `service.rs` sends `journal_id` in `Hello`, and the journal file or `memory` in `GetServerStatus`.
- `crates/mu-cli`: the flags and variables of the journal, the default path under the data directory, the private directory, and the status line. The test support sets `MU_JOURNAL_KIND=memory` for each `mu` that a test starts, so that no test writes a journal of the developer.
- `crates/mu-proto`: the field `journal_id` of `Hello`, and the field `journal` of `GetServerStatusResponse`.
- `crates/mu-client`: the reset follows the journal id, and a journal behind the client resets it.
- Dependencies: `rusqlite` with its bundled SQLite, and `sha3`, both new in `[workspace.dependencies]` and allowed for `mu-core`.
- `docs`: a new decision page for the journal storage, the server guide, and the architecture page "Server and clients".

## Choices the owner will notice

- The default file is `$XDG_DATA_HOME/mu/journal.db`. With no `XDG_DATA_HOME`, it is `~/.local/share/mu/journal.db`, on macOS too, as the configuration directory follows XDG on macOS. The journal is the source of truth of the play, with backup and export, so it is user data and not the state of the program, which XDG keeps for logs and history.
- The disk journal keeps every event. The file grows with play, and no setting limits it in this change.
- With a disk journal, an attached client keeps its events across `mu server restart`. It reads only the events after the last one it read.
- A crash of `mu` loses no recorded event. A crash or a power loss of the machine can lose the last events before a checkpoint. It does not damage the file. The design names the SQLite pragmas behind this.
- The server checks the whole chain at each start. For a large file, the start takes longer. The design gives an estimate.
- A damaged file stops the start. The server does not repair it, and it does not move it aside. The user moves the file or chooses another one.
- A journal file with the kind `memory` is a usage error, also when the file comes from `MU_JOURNAL_FILE`. A user who sets `MU_JOURNAL_FILE` in the shell profile also sets the kind `db` to start a memory journal for one run.
- Two servers cannot share one journal file. The second one refuses to start, as a second server on one socket does.
- The hash is SHA3-512. CNSA 2.0 lists SHA-384 and SHA-512, not SHA-3. This change makes no CNSA claim.
- Untested: a power loss of the machine. The tests stop the process, not the machine.

## Where this differs from the convention of the field

- Most chat and MUSH clients write plain text logs. Here the record is a structured journal in SQLite. A text log is a later rendering of it, as the decision page "Structured journal" says.
- Most applications that keep a SQLite file do not chain their rows with a hash. Here each event carries a chained SHA3-512 hash, so that backups, exports and archives can be checked.

## Not in this change

- Signatures of the chain with ML-DSA, and encryption of the file at rest with ML-KEM. A later change adds them on top of the chain.
- Backup, export, import, archive by age and retention. The design shows how each one reads the stored data, so that this change blocks none of them.
- Search with FTS5, vectors, text logs and HTML logs.
- A verb to check the chain or to repair a file.
- The hash of an event in the API.
- The TLS change (#58).
