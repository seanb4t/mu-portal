# Design

## Context

See proposal.md, "Why". The facts that shape the approach:

- `Journal` has three methods: `append`, `subscribe` and `last`. `subscribe` copies the backlog and a `broadcast::Receiver` under one lock, so no event falls between them. `run_server_handlers` in `crates/mu-core/src/portal.rs` subscribes again from the next number after a lag, on the claim that the journal keeps every event. That claim ends with this change.
- The session records events through `Session::record` and `Session::record_in` in `crates/mu-core/src/session.rs`, at 13 call sites. The method is synchronous. Some callers are async handlers (`handle`, `on_bytes`, `on_connect`), and `down` is synchronous.
- The session task runs one `tokio::select!` over the request queue and the connection. When the task waits inside a handler, it reads nothing from the game and takes no request. The other worlds run in their own tasks.
- `Backoff` in `crates/mu-core/src/world/mod.rs` is the reconnect policy. It holds `initial` and `max` in whole seconds. It computes `min(initial * 2^(attempt-1), max)`, plus a jitter that grows with the attempt, from a draw that the caller gives. The world-sessions change made it its own type, because the jitter of `backon` does not grow with the attempt.
- `event_stream` in `crates/mu-server/src/service.rs` maps `Lagged` to `resource_exhausted`. The client in `crates/mu-client/src/lib.rs` subscribes again from `last + 1` after any end of a stream, and it accepts a sequence number past the next one.
- The boundary test `crates/mu-cli/tests/workspace_boundary.rs` limits the edges between workspace members and bans crates of the wire format from `mu-core`. It does not limit other third-party crates.

## Goals / Non-Goals

**Goals:**

- One trait that a ring buffer in memory and a SQLite journal can both implement without a change of the trait.
- One `Subscription` in `mu-core` for every journal, so that the order and the no-gap rule live in one place.
- No change of behavior on the happy path. With a journal that never fails, the session never awaits in `record`.
- One exponential wait in `mu-core`, for the reconnect and for the retry.

**Non-Goals:**

- Async I/O inside the trait. A disk journal does its own buffering behind a synchronous call.
- A cap on the wait of an API call to a world that retries.
- A change of the `[reconnect]` fields or of their checks.

## Decisions

### D1: The trait

```rust
pub trait Journal: Send + Sync + 'static {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError>;
    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError>;
    fn read_world(&self, world: &WorldId, from: Seq, limit: usize) -> Result<Vec<Event>, JournalError>;
    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError>;
    fn last(&self) -> Seq;
}
```

- `append` takes `&NewEvent`, so the session keeps the masked event and tries the same one again.
- `read` gives `Page { events, first, last }`: at most `limit` events from `max(from, first)`, and the bounds at the read. A `from` past `last` gives no event.
- `read_world` gives at most `limit` events of one world from `max(from, first)`. A `from` past `last` gives no event. SQLite serves it from an index on `(world, seq)`.
- `open` gives `Opened { first, last, receiver, events }`. The journal takes all four under the lock of its append: the bounds, a receiver that gets exactly the events after `last`, and the first page from `max(from, first)`. So no drop falls between the bounds and the first page.
- `JournalError` is a `thiserror` enum. Its one variant, `Failed`, boxes the cause. A disk journal puts its I/O or SQLite error there.
- `PortalError::PastEnd` gets the field `first`, so the `Hello` of a past-end stream carries it.

Rejected: a `subscribe` that each journal implements. Each journal then repeats the hard part, the meeting of the backlog and the live channel. Rejected: an async `append` (clarify Q3). The trait then needs boxed futures, and each of the 13 call sites awaits on the happy path. Rejected: a `live()` with no first page, because a drop between `live()` and the first read gives a false gap on a full ring.

### D2: One Subscription for every journal

`Subscription::open(journal, from)` and `Subscription::open_paged(journal, from, page)` live in `crates/mu-core/src/journal/subscription.rs`. `open` uses pages of 256. `open_paged` takes a `NonZeroUsize`, so a test can read in pages of 2.

1. It treats 0 as 1, and calls `journal.open(from, page)`.
2. A `from` past `last + 1` fails with `PortalError::PastEnd { from, first, last }`.
3. It sends the events of the first page. Each later event must have the number after the event before.
4. It reads more of the backlog with `read`, a page at a time, while the next number is at or below `last`. A page can hold events past `last`, which were appended after the open. The subscription drops each of them, because the receiver delivers them. The first page from `open` holds no such event, because `open` takes it under the same lock as `last`.
5. A page that starts above the expected number ends the stream with `StreamError::Gap { expected, found }`.
6. After the backlog, it reads only the receiver. The receiver gets exactly the events after `last`, so no event comes twice. As a guard, the subscription also drops a live event at or below the last number it sent.

The item type becomes `Result<Event, StreamError>`, with three variants: `Lagged(u64)`, `Gap { expected, found }` and `Journal(JournalError)`. `Subscription` is a `Stream`, and `first()` and `last()` give the bounds at the open.

`run_server_handlers` subscribes again from its next number after `Lagged` or `Gap`, at once. After `StreamError::Journal` or a failed open, it waits by the exponential of D4, with no end, and then subscribes again. So a journal whose reads keep failing does not make it spin. The task logs a warning on the first failure of a run, a warning on a gap with the number of events that it skipped, and an error before it ends. `Portal::start` logs an error when it cannot subscribe at the start.

### D3: The ring buffer

`MemoryJournal::new(capacity, limit)` keeps a `VecDeque<Event>` with at most `limit` events. When it is full, an append drops the front event. The index of a number is `from.saturating_sub(first)`, so a `from` below the oldest kept event reads from the front. A read from an index past the end gives no event. `append` never fails. `read_world` scans from the index of `from`. `MEMORY_LIMIT = 100_000` is the limit of `mu server`. A `limit` of 0 is refused with the same error type as a bad capacity.

### D4: One exponential wait, and the retry of a failed record

`Exponential { first: Duration, cap: Duration }` in `crates/mu-core/src/world/mod.rs` computes `wait(attempt, draw)`: `min(first * 2^(attempt-1), cap)`, plus the growing jitter of today's `Backoff`, with the same draw. `Backoff` keeps its fields in seconds and its checks, and its `wait` calls `Exponential` with `first = initial` seconds and `cap = max` seconds. The reconnect waits stay the same to the nanosecond, and the existing tests of `Backoff` hold that.

`record` and `record_in` become `async` and return `Result<Event, Halted>`.

- On `Err`, the session logs a warning on the first failure. It counts each failed try in `monotonic_counter.mu.journal.failures`. It waits `Exponential { first: 100 ms, cap: 10 s }` with the draw 0, so the retry has no jitter. The wait uses `tokio::time::sleep`, so the tests run on a paused clock.
- The session stops before the sum of the waits passes 30 seconds. The waits are 0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.4 and 10 seconds, which sum to 22.7 seconds. The next wait of 10 seconds passes 30, so the ninth try, at 22.7 seconds, is the last.
- When the tries end, `record` sets `halted` on the session and returns `Err(Halted)`. Each caller stops its work with `?`. `handle` answers the waiting caller with the new `PortalError::Journal`, which the API maps to `unavailable`. A `Send` or a `Login` has written its line to the game before the record, so its error is the new `PortalError::SentNotRecorded`, which the API maps to `internal`. Its text says that the line went to the game, so a client does not send it again.
- After the step, the run loop sees `halted`. It closes the connection, sets the state to disconnected, and schedules no reconnect. It tries once to record the disconnect, as `down` does. It logs an error with `mu.world`, the number of tries, the time that the session waited and the cause, and counts the halt in `monotonic_counter.mu.journal.halts`. The next connect of the world clears `halted`.
- `down` stays synchronous. It records the disconnect with `record_once`, which makes one try and no wait. The world is already going down, so a retry would only hold the end of the connection. If that try fails, `record_once` counts it in `mu.journal.failures` and logs that it dropped the event, with the kind of the event.
- Only the first failed try of a record logs a warning, and each failed try counts in `mu.journal.failures`.
- A halt ends the work of the current step at once. The session drops the rest of that step and records none of it. That rest is the other lines and the partial line of the read buffer, the rules and handlers of the event, and the commands of those handlers. The close of the connection drops what the game sends later. A request that waits in the queue runs after the halt, on a disconnected world, and gets the answer of a disconnected world.

Rejected: `backon` in `mu-core`. It counts in `Duration`, but then the crate has a second exponential wait beside `Backoff`.

### D5: Contract tests behind a feature

`crates/mu-core/src/journal/contract.rs` holds the macro `journal_contract!(make)`. It expands to one test for each contract, and each test takes a fresh journal from `make()`. The module compiles under `cfg(any(test, feature = "contract"))`. `MemoryJournal` runs the macro in `journal.rs`, and the disk journal (#57) enables the feature in its dev-dependencies.

The contracts:

- C1 `sequence_has_no_gap`: numbers start at 1 and grow by 1 across worlds.
- C2 `ids_sort_in_the_order_of_seq`: ids are unique and sort as the numbers do.
- C3 `read_pages`: `read` from 0, 1, the middle, `last + 1` and past it, with `limit`.
- C4 `a_read_of_one_world`, `a_read_of_one_world_in_pages` and `a_read_past_the_last_number`: `read_world` holds only its world, in order, with `limit`, and gives no event past `last`.
- C5 `live_meets_the_backlog`: concurrent appends and opens, with no gap and no repeat. This is today's test `subscribe_takes_backlog_and_live_under_one_lock`, run through `Subscription`.
- C6 `resume_has_no_gap_for_any_cut`: today's proptest, run through `Subscription`.
- C7 `subscribe_past_end`: the error carries `first` and `last`.
- C8 `streams_never_skip`: a proptest of appends and opens. Each stream gives consecutive numbers, or ends with an error.

The tests of the ring buffer itself stay in `journal.rs` and are not part of the contract: the limit, the drop, the read of one world below the oldest kept event, and `streams_never_skip_on_a_small_ring`. That proptest runs C8 on rings of 1 to 8 events with pages of 1 to 4, so it meets drops.

### D6: The API

`Hello` gets `uint64 first_seq = 3`. `event_stream` sends `subscription.first()`. The past-end branch of `subscribe` in `service.rs` sends `first` from `PortalError::PastEnd`. `StreamError::Gap` maps to `resource_exhausted`, with the text "the journal dropped event {expected}, and the oldest event that it holds is {found}, so subscribe again". `StreamError::Journal` maps to `unavailable`, and the server logs its cause. `PortalError::Journal` maps to `unavailable`, and `PortalError::SentNotRecorded` maps to `internal`. A journal error prints its cause once: `JournalError` prints "the journal failed" and holds the cause as its source, and the errors that carry the cause as text print it after the words "the journal failed: ".

### D7: Documentation

- The seam table of `docs/src/content/docs/contributing/workspace.md` loses "The trait `Journal`" from its last column.
- The architecture page `docs/src/content/docs/architecture/server-and-clients.mdx` names the journal in one sentence of its introduction and has no part of its own. After that sentence, one sentence states that the memory journal keeps a bounded number of recent events, and that `MEMORY_LIMIT` in `crates/mu-core/src/journal.rs` holds the number. One more states that the first message of a stream names the oldest number that the journal holds.
- The telemetry guide `docs/src/content/docs/guides/telemetry.md` gets a row `journal` in its table of `mu.connection.end` values. The Telemetry decision page `docs/src/content/docs/decisions/telemetry.md` gets the sums `mu.journal.failures` and `mu.journal.halts` in its table of names.

## Risks / Trade-offs

- [Risk] The async ripple through the record path changes the order of work in a handler. → With a journal that never fails, `record` never awaits, so the order stays. The existing tests of `crates/mu-core/tests/portal.rs` and `crates/mu-cli/tests/journal.rs` run unchanged.
- [Risk] The move of the wait out of `Backoff` changes a reconnect wait. → `Backoff` keeps its tests, which pin the waits and the jitter cap, and they run unchanged.
- [Risk] An API call to a waiting world waits up to 22.7 seconds. → A cap is a non-goal.
- [Risk] The production server runs on the ring buffer until #57. A client that subscribes again from 1 after a long session does not get the oldest events. → `first_seq` reports it. 100,000 events cover several evenings.
- [Trade-off] `read_world` on the ring buffer is a linear scan. → Only tests and a server that keeps nothing use it. #57 gives an index.

## Requirement map

| Requirement | Decision |
|---|---|
| A stream starts from a sequence number | D1, D2, D6 |
| A client resumes without a gap | D2, D3 |
| A stream from a dropped number starts at the oldest kept event | D1, D2, D3, D6 |
| A stream never skips a number | D2, D6 |
| The memory journal keeps a bounded number of events | D3 |
| The journal reads the events of one world | D1, D3 |
| A failed record waits and tries again | D4 |
| A record that fails for 30 seconds disconnects the world | D4 |
| A line that went to the game is reported when its record fails | D4, D6 |
| A journal failure names its cause once | D6 |
| A journal failure ends a stream with unavailable | D6 |
| A world does not reconnect after a journal halt | D4 |
| A span for each connection of a world | D4, D7 |
| Metrics of a failing journal | D4, D7 |

## Reuse

- The trait and the ring buffer stay in `crates/mu-core/src/journal.rs`.
- `Subscription` moves to `crates/mu-core/src/journal/subscription.rs` (new). It follows the `unfold` stream of `into_stream` in `crates/mu-core/src/journal.rs`.
- The contract macro is in `crates/mu-core/src/journal/contract.rs` (new). Its tests come from the tests module of `crates/mu-core/src/journal.rs`.
- `Exponential` comes out of `Backoff::wait` in `crates/mu-core/src/world/mod.rs`.
- The fake journal that fails on command follows `BrokenTransport` in `crates/mu-core/tests/support/mod.rs`.
- The log capture in the session tests follows `tracing::subscriber::with_default` in `crates/mu-cli/src/telemetry/pipeline.rs`, with `tracing-subscriber` from `Cargo.toml` as a new dev-dependency of `crates/mu-core/Cargo.toml`.
- The `Hello` field is in `crates/mu-proto/proto/mu/v1/portal.proto`. The mapping is in `event_stream` in `crates/mu-server/src/service.rs`.
- The halt of the session follows the disconnect causes of `down` in `crates/mu-core/src/session.rs`.

## Invariants

- I1: The journal numbers events from 1 with no gap, across worlds and across drops. Enforced: `crates/mu-core/src/journal.rs`. Test: contract C1, and `a_full_journal_drops_its_oldest_event`.
- I2: After its first event, a stream gives each next number, or it ends with an error. Enforced: `crates/mu-core/src/journal/subscription.rs`. Test: contract C8, and `streams_never_skip_on_a_small_ring`.
- I3: `open` takes the bounds, the receiver and the first page under the lock of `append`. Enforced: `crates/mu-core/src/journal.rs`. Test: contract C5.
- I4: An event that waits in a retry comes before each later event of its world. Enforced: `crates/mu-core/src/session.rs`. Test: `the_journal_recovers_during_the_wait`.
- I5: The ring buffer never holds more than its limit. Enforced: `crates/mu-core/src/journal.rs`. Test: `ring_never_passes_its_limit` (proptest).
- I9: After a halt, the session records nothing more of the step that halted. Enforced: `crates/mu-core/src/session.rs`. Test: `a_halt_drops_the_rest_of_the_read`.
- I10: A stream never sends one number twice, also when appends race the backlog. Enforced: `crates/mu-core/src/journal/subscription.rs`. Test: `a_backlog_page_past_last_is_cut`, and contract C5.
- I6: A retry sends the event that was masked before the first try, so a retry never records a password. Enforced: `crates/mu-core/src/session.rs`. Test: `a_retried_line_stays_masked`.
- I7: A read from any number, below the oldest kept event or past the last, never panics. Enforced: `crates/mu-core/src/journal.rs`. Test: `ring_reads_any_number` (proptest).
- I8: The reconnect waits of `Backoff` do not change. Enforced: `crates/mu-core/src/world/mod.rs`. Test: the existing tests of `Backoff` in that file.

## Not covered

- A journal that fails only for some worlds is a test fake. Neither real journal fails per world.
- A failed read in the middle of a stream ends it with `internal`. The client resumes, and no binary test covers it, because the memory journal never fails a read.
- The 30 seconds count on the monotonic clock of tokio. On macOS that clock can stop while the machine sleeps, so a wait can last longer in wall time.
- The disconnect after the retries has one try. If the journal still fails, no event records it, and clients see it only as the state of the world.
- Script handlers do not run while a world waits, because they run after the record.
