# Proposal

## Why

GitHub issue #289 tracks this change. The `Journal` trait in `crates/mu-core/src/journal.rs` fits only a journal in memory, and the next change, journal-on-disk (#57), cannot implement it. The append cannot fail. The subscribe returns a concrete type that holds a copy of the whole backlog. The trait has no read of one world. `MemoryJournal` keeps every event in one `Vec` with no bound, so the memory of the server grows for as long as it runs. The Contributing page for the workspace lists `Journal` as a trait at a seam with no contract tests.

## What Changes

- **BREAKING** (internal): `Journal::append` can fail. It returns the recorded event or a journal error. It stays synchronous.
- **BREAKING** (internal): new reads replace `subscribe`. One read gives a page of events from a sequence number. One read gives a page of the events of one world. One open gives the bounds, the live channel and the first page under one lock. `Subscription` becomes one type in `mu-core` that any journal uses. It reads the backlog in pages, then the live events, and it is a `Stream`.
- A failed append no longer goes unnoticed. The session of the world retries the append with an exponential backoff, for 30 seconds at most. While it retries, the world reads nothing from the game. If the append still fails, the world disconnects and the server logs an error.
- A `Send` or a `Login` whose record fails for good fails with an error that says that the line went to the game. The API gives it the code `internal`, so a client does not send the line again.
- A journal error names its cause once. A journal failure in the middle of a stream ends it with `unavailable`, and the server logs the cause. A gap tells the client the oldest number that the journal holds.
- The server handlers log a failed open or read of the journal, a gap and the end of their task.
- Telemetry: the span `world.connection` can end with `journal`, and two new sums count the failed tries and the halts.
- `MemoryJournal` becomes a ring buffer with a hard limit. When it is full, it drops the oldest event. It stays the journal of `mu server` until journal-on-disk replaces it. After that, only tests and a server that keeps nothing use it.
- A `Subscribe` from a number that the journal dropped starts at the oldest event that the journal holds. The `Hello` message gets the field `first_seq`, the oldest number that the journal holds.
- A stream never skips a number. If the journal drops the next number while a stream reads its backlog, the stream ends with `resource_exhausted`, as a lag does today.
- A resume from a dropped number holds each number from the oldest kept event once, and no earlier number.
- Contract tests for `Journal`, in `mu-core` behind a cargo feature, take any implementation. `MemoryJournal` runs them, and journal-on-disk runs them too.
- The exponential wait of the reconnect policy moves into a type of its own that counts in `Duration`. The reconnect policy uses it with no change of behavior, and the retry of a failed append uses it too.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `event-journal`: the `Hello` message carries `first_seq`. A stream from a dropped number starts at the oldest kept event. A stream never skips a number. A resume from a dropped number starts at the oldest kept event. The memory journal keeps a bounded number of events. The journal reads the events of one world. A failed record waits and tries again. A record that fails for 30 seconds disconnects the world. A line that went to the game is reported when its record fails. A journal failure names its cause once and ends a stream with `unavailable`.
- `telemetry`: the end value `journal` of `world.connection`, with the status `error`, and the sums `mu.journal.failures` and `mu.journal.halts`.
- `world-connection`: a world that the journal halted does not reconnect by itself.

## Impact

- `crates/mu-core`: the `Journal` trait, `MemoryJournal`, `Subscription` and the contract tests. The record path of the session becomes async, so that it can wait between tries. The wait of `Backoff` moves into a new type.
- `crates/mu-server`: `serve.rs` builds the memory journal with its limit. `service.rs` sends `first_seq` in `Hello` and maps a gap in a stream to `resource_exhausted`.
- `crates/mu-proto`: the field `first_seq` of `Hello`.
- `crates/mu-client`: no change of behavior. A resume already accepts a sequence number past the next one.
- `docs`: the Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule. The architecture page "Server and clients" says that the memory journal is bounded. The telemetry guide and the Telemetry decision page list the new end value and the two sums.
- Dependencies: `tracing-subscriber`, already in `[workspace.dependencies]`, becomes a dev-dependency of `mu-core` for the capture of a log in a test. No other crate is new.

## Choices the owner will notice

- The memory journal keeps at most 100,000 events. The limit is a constant, with no setting.
- After a long session on the memory journal, a client that subscribes from 1 gets the oldest kept event first, and not event 1. The terminal client shows no notice of the gap in this change.
- A failed append waits 100 ms, then doubles each wait up to 10 seconds per wait. The session stops before the sum of the waits passes 30 seconds, so the last try runs 22.7 seconds after the first failure. Then the world disconnects.
- While a world retries, it reads nothing from the game, and each API call to that world waits for the retry to end. Other worlds go on.
- When the world disconnects after the retries, the session tries once to record the disconnect, with no wait. If the journal still fails, the server drops that event and logs it. The server also writes an error to its log that names the world and the error, and counts the halt in a new metric. The world does not reconnect by itself, even with a reconnect policy. The user connects it again.
- A `Send` that halted the world reports that its line went to the game. A client that retries on `unavailable` does not send it twice.
- An event that waits in a retry keeps its place in the order of its world. Events of other worlds can take numbers before it.
- Untested: a journal that fails for only some worlds. The memory journal never fails, and the tests use a fake journal that fails on command.

## Not in this change

- The journal on disk and the choice of its engine (#57). The owner intends SQLite, for its FTS5 index and a later vector index. The trait does not depend on that choice.
- Search over the journal, text logs and HTML logs. They read the journal through a later seam.
- A notice of a gap in the terminal client.
- A setting for the limit of the memory journal or for the retry.
- An API call that reads the events of one world. The trait gets the read, and the API stays the same.
- A change of the `[reconnect]` fields of a world. They stay in whole seconds.

## Where this differs from the convention of the field

- Many event stores make the caller retry a failed write. Here the session retries for the caller, because the session owns the connection to the game and can stop reading from it.
- A ring buffer usually drops data with no sign. Here a stream ends with an error before it skips a dropped number. A new stream reports the oldest kept number, so a client can tell that events are missing.
