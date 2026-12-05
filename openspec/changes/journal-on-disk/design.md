# Design

## Context

See proposal.md for the reason. The `Journal` trait in `crates/mu-core/src/journal.rs` already fits a store that can fail: `append` returns a `JournalError`, reads come in pages, and `open` takes the bounds, a live receiver and the first page under one lock. `MemoryJournal` holds its state in one `Mutex`. Its live channel is a `tokio::sync::broadcast`. The contract tests in `crates/mu-core/src/journal/contract.rs` take any implementation through `journal_contract!`.

The session calls `append` synchronously from its task, and retries a failed append for up to 30 seconds (`crates/mu-core/src/session.rs`). So the journal on disk can fail like any store, and the engine already handles it.

`mu server restart` first runs the same command line with `--check` while the old server still serves. Then the old process stops and runs the command line again with `exec` (`crates/mu-cli/src/server.rs`). So the check cannot take the journal lock.

## Goals / Non-Goals

**Goals:**

- One journal file that keeps each event with every field of `Event`.
- A hash chain that a reader in any language can compute again.
- A file layout that backup, export, import, an archive by age, search, logs and signatures can read with no change to the events table.
- The same contract tests for the file journal and the memory journal.

**Non-Goals:**

- An async journal or a writer thread. The trait stays synchronous.
- A schema migration. Before the first release, a file with another format is refused. A later format can drop the old one.

## Decisions

### D1: SQLite through rusqlite, with its bundled SQLite, in mu-core

The file journal is `FileJournal` in `crates/mu-core/src/journal/file.rs`, beside `MemoryJournal`. It uses `rusqlite` with the feature `bundled`, so Linux and macOS run the same SQLite release, with FTS5 for the later search. The memory decision of the owner names SQLite for FTS5 and a later vector index.

Alternatives: `sqlx` is async and brings a runtime and a pool that a synchronous trait does not need. `redb` and `fjall` have no full-text search. A hand-written append log reinvents SQLite. The system SQLite of macOS changes with each release of the OS.

### D2: The file layout

The file is a SQLite database with `PRAGMA application_id` set to a fixed mu value and `PRAGMA user_version` set to 1, the format. The server refuses a database with another application id or another format.

Table `meta`, one row for each key, `STRICT`:

| Key | Value |
|---|---|
| `journal_id` | The journal id, a ULID as 26 characters |
| `created_ms` | The time of the creation, in milliseconds since the Unix epoch |
| `anchor_seq` | The number before the first kept event. 0 in this change |
| `anchor_hash` | The hash at `anchor_seq`, 64 bytes. The genesis hash in this change |
| `last_seq` | The number of the last event, or `anchor_seq` with no event |
| `last_hash` | The hash of the last event, or `anchor_hash` with no event |

Each append writes `last_seq` and `last_hash` in the transaction of its event. So a deleted last row breaks the check of D7.

Table `events`, `STRICT`, one row for each event:

| Column | Type | Holds |
|---|---|---|
| `seq` | `INTEGER PRIMARY KEY` | The sequence number |
| `id` | `BLOB NOT NULL UNIQUE` | The ULID, 16 bytes |
| `origin_journal` | `BLOB NOT NULL` | The journal id of the journal that first recorded the event, 16 bytes |
| `origin_seq` | `INTEGER NOT NULL` | The sequence number of the event in that journal |
| `world` | `TEXT NOT NULL` | The world id, as `game/character` |
| `kind` | `TEXT NOT NULL` | The snake-case name of `EventKind` |
| `source` | `TEXT NOT NULL` | The snake-case name of `Source` |
| `text` | `TEXT NOT NULL` | The masked text |
| `time_ns` | `INTEGER NOT NULL` | Nanoseconds since the Unix epoch |
| `depth` | `INTEGER NOT NULL` | The depth of the script that made the event |
| `streams` | `TEXT NOT NULL` | The stream names, joined by one space. A stream name holds no space |
| `hash` | `BLOB NOT NULL` | The SHA3-512 hash of the chain, 64 bytes |

An index `events_world` on `(world, seq)` serves `read_world`.

The file stores the kind and the source by name and not by number. So a new order of an enum does not change the meaning of a file.

### D3: The hash chain

`genesis = SHA3-512("mu-journal-v1" || 0x00 || journal_id)`, where `journal_id` is the 16 bytes of the ULID.

`hash(n) = SHA3-512(hash(n-1) || encode(event n))`, with `hash(0) = genesis`.

`encode` writes the fields in a fixed order. A number is a signed 64-bit integer in 8 bytes, big-endian, so a time before the Unix epoch is negative. A text or a byte string is its length as 8 bytes, big-endian, then its bytes. The order is `seq`, `id` (16 bytes), `origin_journal` (16 bytes), `origin_seq`, `world`, the `kind` name, the `source` name and `text`. Then come `time_ns`, `depth`, the count of streams and each stream name.

An event that this server records has the journal id of the file and its own `seq` as its origin. An import keeps the origin of the source. So no origin is ever empty, and the hash of an imported event still names where it came from.

The hash covers `seq`, so a deleted, added or moved row breaks the chain. The genesis covers the journal id, so the chain of one journal does not pass the check as the chain of another.

SHA3-512 comes from the `sha3` crate of RustCrypto. The owner chose SHA-3 over SHA-512: speed does not matter at the rate of play, ML-DSA and ML-KEM use the Keccak family inside, and SHA-3 resists length extension.

Alternatives: deterministic CBOR (RFC 8949, part 4.2) and JSON canonicalization (RFC 8785) are standards. But a claim of either needs a test for each clause, and each adds a crate. Protobuf is not canonical, and `mu-core` cannot depend on `mu-proto`. The fixed layout is short, and the decision page states it byte by byte.

### D4: The journal id and the content address

At the creation of the file, `FileJournal` makes the journal id, a ULID. It sorts by the time of creation and needs no content. The content address of a journal state is the pair of the journal id and the hash of its last event: that hash names each event from the anchor to the last event. An export or an archive names its range as journal id, first number, hash before the first, last number and hash of the last.

`MemoryJournal` makes a new ULID in `new` and `with_limit`. The trait gets `fn journal_id(&self) -> Ulid`.

Alternative: a journal id that is a hash of the genesis content. The genesis has no content but a random value, so that hash is only a longer random id.

### D5: Durability

The server sets `locking_mode = EXCLUSIVE` at the open, before the first read. After the checks of D7, it sets `journal_mode = WAL` and `synchronous = NORMAL`. Each append is one transaction.

In WAL mode with `synchronous = NORMAL`, a crash of the process loses no committed event. A crash of the OS or a power loss can lose the last commits since the last checkpoint, and does not damage the file. If `locking_mode = EXCLUSIVE` is set before the first access in WAL mode, SQLite keeps the WAL index in the memory of the process. So SQLite makes no `-shm` file, and no other process can write the file.

Alternative: `synchronous = FULL`. It writes each event to the disk before `append` returns. The session appends on a thread of the runtime, so a sync of the disk for each line delays every world.

### D6: Concurrency

`FileJournal` holds one `Mutex` over the connection, the live sender, the ULID generator, the last number and the last hash. `append`, `read`, `read_world`, `open` and `last` take it, as in `MemoryJournal`. So `open` has the same guarantee: no event falls between the page and the live receiver.

The last number and the last hash in memory change only after the commit of an append returns. A failed append rolls back its transaction and leaves both as they were, so the retry of the session takes the same number and links to the same hash.

A new id sorts after the last id of the file. This holds also if the clock went back across a restart. If the generator gives an id that is not greater than the last id, the journal takes the next id after the last id.

### D7: The open of the file

`FileJournal::open(path)` runs these steps, and each failure gives an `OpenError` that names the path and the cause:

1. Take the lock `<path>.lock` with `lock_file` of `crates/mu-core/src/lock.rs`. That one helper also serves the lock of the socket in `crates/mu-server/src/serve.rs`, which moves to it. A held lock gives "another server uses `<path>`". The lock file has the mode 0600, and `lock_file` refuses a symbolic link.
2. Refuse a symbolic link at `path`. Refuse a `<path>-journal` that holds data: a journal file is always in WAL mode, so a rollback journal next to it is not ours, and SQLite rolls it back into the file at the open.
3. If no file exists, or the file has zero bytes, refuse a `<path>-wal` that holds data, for the same reason. Then set up the new journal in `<path>.new` with the mode 0600: the schema, the format and the `meta` rows in one transaction, then `journal_mode = WAL` and a close. Rename `<path>.new` to `path`, and sync the directory. A crash leaves no half-made journal at `path`, only a `<path>.new` that the next open removes and makes again.
4. Set the mode of the file to 0600 before SQLite opens it, so the WAL that SQLite makes gets the mode of the file.
5. Open the file. Set `locking_mode = EXCLUSIVE`, which writes nothing, and refuse the file if SQLite keeps another mode. Set `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`, so the close of a refused file copies no WAL into it.
6. Read `application_id` and `user_version`. Refuse a file that is not a database, a database of another application and another format. Read the `meta` rows, and refuse a row that is missing or of another type, with an error that names its key.
7. Read the events in order of `seq` from the anchor, and compute each hash again. Refuse at the first number whose row does not read or whose hash does not match. Then refuse if the last event is not `last_seq` with the hash `last_hash`. Each refusal names the event as `event <n>`, and makes no write.
8. Set `journal_mode = WAL` and refuse the file if SQLite keeps another mode. Set `synchronous = NORMAL`, and clear `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`. Refuse a symbolic link at `<path>-wal`, and set the mode of the WAL to 0600.

The steps 6 and 7 make no write, and the close of a refused file makes no checkpoint. So a refused file and its WAL keep their bytes, also after a crash that left a WAL. `journal_mode` comes after the checks, because a change of `journal_mode` writes the header of the file.

`FileJournal::check_header(path)` is the check of a restart. It takes no lock and opens no connection. It reads the first 100 bytes of the file: the mark `SQLite format 3`, the `application_id` at byte 68 and the `user_version` at byte 60. A missing file and a zero-byte file pass, because the open sets them up.

### D8: Where the parts live

`mu-core` owns the journal rules: the layout, the chain, the lock, the mode and the open. `mu-cli` only composes, as the Contributing page for the workspace asks:

- It reads `--journal-kind` with `MU_JOURNAL_KIND`, a value enum of `db` and `memory` with the default `db`, and `--journal-file` with `MU_JOURNAL_FILE`, through the `env` of clap. A flag wins over its variable. After the parse, a journal file with the kind `memory` gives the usage error with status 2. Clap counts a value from a variable as given, so the variable `MU_JOURNAL_FILE` gives the same error. One kind flag replaces a pair of flags, a file and a memory flag, because a pair needs a rule for both at once. A magic file name such as `memory` would take a name away from the files.
- It finds the default path with `xdg_base` in `crates/mu-cli/src/env_path.rs`, as `crates/mu-cli/src/config.rs` finds the configuration directory.
- It makes the parent directory with `private_dir` in `crates/mu-cli/src/socket.rs`, as for the socket. Before that, `safe_parents` in `crates/mu-cli/src/journal.rs` refuses a directory above it that another user than root owns, or that the group or others can write with no sticky bit.
- It opens the journal and gives it to the host with `HostBuilder::journal`.
- It makes the path absolute, as `shown_dir` in `crates/mu-cli/src/config.rs` does for the configuration directory, so a relative `--journal-file` shows as an absolute path.
- `--check` resolves the path, checks the directories and calls `FileJournal::check_header`. A missing directory passes. It takes no lock, because the old server holds it.
- At a restart, it ends the runtime first, so the journal closes before the `exec`, and then stops the telemetry. A flag of `signal-hook` sees a SIGTERM or SIGINT at any time until the `exec`, also after the runtime ended. So a signal still wins over the restart.

The host asks the journal for its file with `Journal::file`, which a memory journal answers with none, and `GetServerStatus` returns the file or `memory`.

### D9: The API and the client

`Hello` gets `string journal_id = 4`. `GetServerStatusResponse` gets `string journal = 6`, the path or `memory`. `PortalClient` in `crates/mu-client/src/lib.rs` keys its reset on the journal id, which it parses as a ULID. An id that is not a ULID, such as the empty id of an older server, matches no journal, so it always resets. It also resets when the journal id is the same but `last_seq` of `Hello` is below the last number that it read, as after the restore of an older copy of the file. `ClientEvent::Reset` carries the journal id. The terminal client already clears its panes on a reset and keeps them on a resume.

A stream can resume on a new server instance with the same journal file, and the new instance can serve another list of the worlds. The count of the changes of the list starts at 0 at each start, so a count alone does not name a list. `WatchConfigResponse` gets `string instance_id = 3`, the id of `Hello`, and `ClientEvent::ListChanges` carries the pair. The terminal client keeps the last pair, and asks for the list again when the instance or the count differs. A failed list forgets the pair, so the next message asks again.

The journal id names a journal, not its history: a copy of a journal file keeps the id, and the two copies can then record different events. The check of `last_seq` finds a copy that is behind the client, but not a copy that went another way after the point of the resume. #325 sends the chain hashes on the wire for that case. Its design leaves room for a server identity that a client can verify and for ML-DSA signatures over the head of the chain.

### D10: Tests and the environment of tests

`test_env` in `crates/mu-cli/tests/support/mod.rs` sets `MU_JOURNAL_KIND=memory` and removes `MU_JOURNAL_FILE`. So no test writes to the journal of the developer, and the tests of other features keep their speed. The tests of this change set the kind `db` and name a file in a temporary directory.

### D11: Docs

A new decision page, `docs/src/content/docs/decisions/journal-storage.md`, states the engine, the layout, the byte layout of the chain, the journal id and the plan of D12. The server guide states the default file, the flags and what a damaged file does. The architecture page "Server and clients" names the file journal.

### D12: The projections that read the journal

This change builds none of them. Each one reads data that the file already holds.

| Projection | What it reads | Why the file is enough |
|---|---|---|
| Backup | The whole file, with the online backup of SQLite | The copy holds `meta` and the chain. A restore is an open, which checks the chain |
| Export | The events in order, the journal id and the anchor | Each row holds every field of `Event` and its hash. A reader recomputes the chain |
| Import | An export | The ULID of each event finds a duplicate. An import gives each event a new number in the chain of the target, and keeps its `origin_journal` and `origin_seq` |
| Archive by age | The events from the anchor to a number k | The archive is an export of that range. The file then sets `anchor_seq = k` and `anchor_hash = hash(k)`, and deletes the rows. The check of D7 already starts at the anchor |
| Search | `text`, by `seq` | An FTS5 table that a later change builds from `events` and can build again |
| Text and HTML logs | The events of one world | The index `events_world` |
| Signatures | The hash of the last event | An ML-DSA signature over the journal id, a number and its hash signs each event up to that number |

### D13: What the journal masks

The journal masks one secret: the configured login password of each world, in the login line, before the append. Each other line stays as it was typed, by the decision of the owner. In a game any line can hold a secret, such as a page to another player, and no rule can find each one, so the journal does not try. The decision page states this.

## Risks / Trade-offs

- [The check of the chain at each start reads the whole file] → SHA3-512 hashes hundreds of megabytes each second on a laptop. A year of heavy play is a few gigabytes, so the start takes some seconds. A later change can store checked points.
- [An append writes to SQLite on a thread of the runtime] → A commit in WAL mode with `synchronous = NORMAL` makes no sync of the disk. Play gives a few lines each second.
- [The bundled SQLite adds a C build to each crate that depends on `mu-core`] → The build compiles it once and caches it. CI already builds C through `ring`.
- [The file goes bad after `--check` passes and before the new run opens it] → The new run refuses to start and names the file. The user moves the file.

## Requirement map

| Requirement | Decision |
|---|---|
| The server keeps its journal in a file | D1, D2, D8 |
| The server keeps its journal in memory on request | D8, D10 |
| The journal file keeps each event across a restart | D2, D5, D6, D8 |
| Each journal has a journal id | D4 |
| The first message carries the journal id | D9 |
| Each event of the file is chained by a hash | D3 |
| Each event of the file records its origin | D2, D3 |
| A journal file that does not match its chain stops the start | D2, D7 |
| A journal behind the client resets the client | D9 |
| A journal file that cannot open stops the start | D7, D8 |
| One server for each journal file | D7 |
| The journal file is private | D7, D8 |
| A client resumes without a gap | D4, D9 |
| Each event has a unique id | D6 |
| mu server status reports the journal | D8, D9 |
| A journal id that is not a ULID resets the client | D9 |
| The check of a restart reads the journal file | D7, D8 |
| A stream past the end ends | D9 |
| The client follows the list of the worlds after a reload | D9 |

## Reuse

- `crates/mu-core/src/journal/file.rs` (new) follows `MemoryJournal` in `crates/mu-core/src/journal.rs`: one `Mutex` over the state, a `broadcast` live channel and the same reads.
- The contract tests of the file journal use `journal_contract!` from `crates/mu-core/src/journal/contract.rs`.
- The lock helper `crates/mu-core/src/lock.rs` (new) takes the code of `lock` in `crates/mu-server/src/serve.rs`, which then calls it.
- The default path follows the configuration directory in `crates/mu-cli/src/config.rs`, with `xdg_base` from `crates/mu-cli/src/env_path.rs`.
- The private directory reuses `private_dir` from `crates/mu-cli/src/socket.rs`.
- The shown journal of the status follows `shown_dir` in `crates/mu-server/src/host.rs` and `config_dir` in `crates/mu-server/src/service.rs`.
- The status line follows the configuration line in `crates/mu-cli/src/server_control.rs`.
- The fields of the API go in `crates/mu-proto/proto/mu/v1/portal.proto`.
- The reset of the client changes in `crates/mu-client/src/lib.rs`.
- The test environment changes in `crates/mu-cli/tests/support/mod.rs`.
- The end-to-end tests go in `crates/mu-cli/tests/journal.rs`, `crates/mu-cli/tests/resume.rs` and `crates/mu-cli/tests/server_control.rs`.
- The new dependencies enter through `Cargo.toml` and `crates/mu-cli/tests/workspace_boundary.rs`. `signal-hook` was already in the lock file through Tokio. `strum` is a dev-dependency of `mu-core`, and a test proves that `EventKind::ALL` and `Source::ALL` hold each variant.
- The decision page `docs/src/content/docs/decisions/journal-storage.md` (new) follows `docs/src/content/docs/decisions/structured-journal.md`.

## Invariants

- I1: The numbers in the file start after the anchor and grow by 1 with no gap, also after a failed append. Enforced: `crates/mu-core/src/journal/file.rs`. Test: the contract test `sequence_has_no_gap` on the file journal, `a_failed_append_keeps_the_chain` and `an_empty_file_reopens` in `file.rs`.
- I2: The stored hash of each event equals the hash that D3 computes from the hash before it and its fields, and the chain ends at `last_seq` and `last_hash`. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `chain_holds_for_any_events`, a property test in `file.rs` that also reopens the file and compares each field. Also `a_test_recomputes_the_chain` in `crates/mu-cli/tests/journal.rs`, and the refusal tests of task 2.2.
- I9: The origin of an event that the server records is the journal id of its file and its own number. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `the_origin_of_a_recorded_event` in `crates/mu-cli/tests/journal.rs`.
- I3: An open that refuses a file does not change its bytes or the bytes of its WAL. Enforced: the order of D7 and `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` in `crates/mu-core/src/journal/file.rs`. Test: `a_changed_event_stops_the_start`, `a_file_that_is_not_a_journal` and `a_wal_with_no_journal` in `crates/mu-cli/tests/journal.rs`, and `a_refused_file_keeps_its_wal` in `file.rs`.
- I4: The file never holds the configured login password of a world. Each other line stays as typed, by D13. Enforced: the mask in `crates/mu-core/src/session.rs` runs before `append`. Test: `the_file_never_holds_the_password` in `crates/mu-cli/tests/journal.rs`, which reads the bytes of the file and the WAL.
- I5: The ids in the file sort in the order of `seq`, also after a restart. Enforced: D6 in `crates/mu-core/src/journal/file.rs`. Test: the contract test `ids_sort_in_the_order_of_seq` and `ids_after_a_reopen_sort_after_the_file` in `file.rs`.
- I6: One process at a time opens a journal file. Enforced: the lock of D7. Test: `two_servers_on_one_file` in `crates/mu-cli/tests/journal.rs`.
- I7: The journal file and its WAL have the mode 0600, also for a file that the open refuses. Enforced: D7. Test: `a_new_file_and_its_directory` in `crates/mu-cli/tests/journal.rs`, which also reads the mode of `j.db-wal` while the server serves, and `a_refused_file_is_private` in `file.rs`.
- I8: The journal id of a file does not change. Enforced: the `meta` row, written once. Test: the contract test `journal_id_is_stable` and `the_journal_id_of_a_file_outlives_a_restart` in `crates/mu-cli/tests/journal.rs`.

## Not covered

- A power loss of the machine. The tests stop the process. D5 states what SQLite promises.
- A crash during the rename of `<path>.new`. A rename on a local disk is atomic, and the next open makes `<path>.new` again.
- A clock that moves back by more than the time between two events within one run. The ULID generator of the `ulid` crate keeps the order within a run.
- A file that grows past the free space of the disk. An append then fails, and the session retries and halts the world as the existing requirement says.
- A journal on a network file system. The lock and SQLite assume a local disk.
- A copy of a journal file that keeps the journal id but records other events after the resume point of a client. The client resumes on the other history. D9 states the case, and #325 covers a server id that a client can verify.
