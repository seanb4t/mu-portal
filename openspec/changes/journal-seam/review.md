---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-02T17:21:30+00:00
head: 5572a35412fcc1070381092c9abf01457cf16af6
round: 1
next_id: 18
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: partial
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Incomplete lenses

- plan-fit: partial, gaps: 1
  - specs/**/spec.md not read; Reuse rows for service.rs, session.rs and portal.proto were not opened.

The verdict covers only what the lenses checked. While the `ctl-lens` row of an incomplete lens is open, the verdict cannot be `approve`.

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| A trait that a journal in memory and a journal on disk can both implement (#289) | goal | A stream starts from a sequence number; A stream never skips a number; The journal reads the events of one world |
| An append that can fail, and a rule for what a session does when it fails. | goal | A failed record waits and tries again; A record that fails for 5 minutes disconnects the world |
| A subscription that the trait gives as a stream, and that reads the backlog in pages. | goal | A stream starts from a sequence number; A stream never skips a number |
| A read of the events of one world from a sequence number. | goal | The journal reads the events of one world |
| A bound on the memory journal, and a rule for a subscriber that asks for an event that the journal dropped. | goal | The memory journal keeps a bounded number of events; A stream from a dropped number starts at the oldest kept event |
| Contract tests that run against any implementation, so that #57 runs them against the journal on disk. | goal | A stream starts from a sequence number; A stream never skips a number; The journal reads the events of one world |
| Owner: the memory journal is for testing, with hard limits on size as a ring buffer. | goal | The memory journal keeps a bounded number of events |
| Owner: on a failed append, an exponential backoff for no more than 5 minutes, then disconnect and error. | goal | A failed record waits and tries again; A record that fails for 5 minutes disconnects the world |
| Owner: the append is sync and fallible. | goal | A failed record waits and tries again |
| Owner: a subscribe from a dropped number starts at the oldest kept event. | goal | A stream from a dropped number starts at the oldest kept event |
| Owner: the limit is 100,000 events. | goal | The memory journal keeps a bounded number of events |
| **BREAKING** (internal): `Journal::append` can fail. It returns the recorded event or a journal error. It stays synchronous. | what-changes | A failed record waits and tries again; A record that fails for 5 minutes disconnects the world |
| **BREAKING** (internal): three reads replace `subscribe`. `Subscription` becomes one type in `mu-core` that any journal uses, reads the backlog in pages, then the live events, and is a `Stream`. | what-changes | A stream starts from a sequence number; A stream never skips a number; The journal reads the events of one world |
| A failed append no longer goes unnoticed. The session retries with an exponential backoff, for 5 minutes at most, reading nothing from the game; then the world disconnects and the server logs an error. | what-changes | A failed record waits and tries again; A record that fails for 5 minutes disconnects the world |
| `MemoryJournal` becomes a ring buffer with a hard limit. When it is full, it drops the oldest event. | what-changes | The memory journal keeps a bounded number of events |
| A `Subscribe` from a number that the journal dropped starts at the oldest event that the journal holds. The `Hello` message gets the field `first_seq`. | what-changes | A stream from a dropped number starts at the oldest kept event; A stream starts from a sequence number |
| A stream never skips a number. If the journal drops the next number while a stream reads its backlog, the stream ends with `resource_exhausted`. | what-changes | A stream never skips a number |
| Contract tests for `Journal`, in `mu-core` behind a cargo feature, take any implementation. `MemoryJournal` runs them, and journal-on-disk runs them too. | what-changes | A stream starts from a sequence number; A stream never skips a number; The journal reads the events of one world |
| The Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | With backlog pages of 256, a ring of 4 events is read in one page before event 1 goes out, so events 2 to 4 are already in the subscription and 5 and 6 arrive live. The stream sends 1 to 6 with no gap and never ends with resource_exhausted. | specs/event-journal/spec.md > Scenario: The journal drops the next number while a stream reads — "**THEN** the stream of that subscriber ends with the code `resource_exhausted`" | Give `Subscription::open` a page size that the server sets to 256 and the scenario tests set to 1, or restate the scenario with a backlog longer than one page. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The What Changes item on the Contributing page has no requirement. D7 and task 4.1 build it, but no scenario states what the seam table holds after the change. | proposal.md > What Changes — "The Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule." | Move the item from What Changes to Impact, where the docs line already names it, or add a requirement with a scenario that states what the seam table of workspace.md holds. |  | severity? should-fix 0.64 | unmet-requirement |
| R-3 | plan-edges | blocker | in-change | With pages of 256, the first read buffers events 1 to 4, so the subscriber reads 2 next and no gap ever occurs; the planned tests cannot reach the THEN. | specs/event-journal/spec.md > Scenario: The journal drops the next number while a stream reads — "a subscriber from sequence 1 read event 1" | Give Subscription a page size that tests can set (for example `Subscription::open_paged(journal, from, page)`, crate-visible or behind the `contract` feature), and run `the_journal_drops_the_next_number` (crates/mu-core/src/journal.rs) and `a_gap_ends_the_stream_with_resource_exhausted` (crates/mu-server/src/service.rs) with a page of 1; or rewrite the scenario so the drop falls before the subscriber's first page read. Name the choice in D2 and task 1.3. |  | severity? should-fix 0.69 | unmet-requirement |
| R-4 | plan-edges | blocker | in-change | The unmodified requirement that a resume holds each number exactly once becomes false when the resume point was dropped; the change neither modifies it nor lists the edge. | openspec/specs/event-journal/spec.md:92 — "The events of both streams together SHALL hold each sequence number exactly once and in order." | Add a MODIFIED `A client resumes without a gap` to specs/event-journal/spec.md that excepts a resume from a number below `first_seq`, with a scenario (limit 4, client read 1, journal records 2-6, client resumes: first event 3 and `first_seq` 3), and a test for it in crates/mu-cli/tests/journal.rs or crates/mu-server/src/service.rs. |  | severity? should-fix 0.62 | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | D4 names the backon builder settings and the 17 waits they give, but backon 1.6.0 defaults to at most 3 tries, so the builder D4 names stops after 0.7 seconds and the world disconnects. The 3-failure and 5-minute tests both still pass. | design.md > D4: The session retries a failed record — "100 ms first, factor 2, at most 30 s for each wait, and at most 5 minutes in total" | Name `without_max_times()` in D4 beside `with_total_delay`, and add a test of the wait schedule, as `backoff_schedule` in crates/mu-client/src/lib.rs does. |  |  | wrong-behaviour |
| R-12 | plan-approach,plan-fit | should-fix | in-change | pfi-1: The plan adds backon and tracing-subscriber to mu-core but says no new dependency. The workspace_boundary allowlist for mu-core lists neither, so mise run check in task 4.2 fails.; pap-3: The proposal says no dependency is new, but `mu-core` does not use `backon` or `tracing-subscriber` at head, and its allowlist in the boundary test lists neither. No task adds them, so `mise run check` fails at task 4.2. | proposal.md > Impact — "Dependencies: none new. The backoff uses `backon`, which `mu-client` already uses." | pfi-1: Add a task to put backon in [dependencies] and tracing-subscriber in [dev-dependencies] of mu-core, add both to the mu-core row of ALLOWED_CRATES, and correct the Impact line.; pap-3: State in Impact that `mu-core` gains `backon` and the dev-dependency `tracing-subscriber`, and add both to the `mu-core` row of `ALLOWED_CRATES` in tasks 2.1 and 2.2. |  | severity? blocker 0.73 | wrong-behaviour |
| R-6 | plan-edges | should-fix | deviates-design | On a full ring, any append between `live()` at open and the first page read drops `max(from, first)`, so a subscribe below the oldest kept event ends with Gap instead of starting at the oldest kept event. | design.md > D2: One Subscription for every journal — "Its next number is `max(from, first)`."; scope basis: design.md > D2: One Subscription for every journal — "Each event must have the next number. A page or a live event with a larger number ends the stream with `StreamError::Gap" | In D2, when `from` is below `first` at open and no event has gone out yet, take the first number of the first page as the start (or read the first page under the lock of `live`), and keep Gap for a `from` at or above `first`. Add both sides in crates/mu-core/src/journal.rs: `a_drop_before_the_first_read_starts_at_the_new_oldest` (limit 4, events 1-6, open from 1, append 7, then read: first event 4, no error) and `a_drop_of_the_asked_number_before_the_first_read_is_a_gap` (open from 3, append 7, read: Gap). Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | No planned test pins the backoff schedule or its end; backon defaults to 3 retries, and both planned retry tests pass with that default. | backon@1.6.0:src/backoff/exponential.rs:62 — "max_times: Some(3)," | Add to task 2.2, in crates/mu-core/tests/portal.rs on a paused clock: `the_journal_recovers_on_the_last_try` (the fake fails 17 records: the world stays connected and records `one` at about 291 s) and `the_journal_fails_one_try_past_the_last` (fails 18: disconnected). Have the fake journal record the tokio instant of each try and assert the first gap is 100 ms and no gap passes 30 s. Name `without_max_times()` in D4. Verify with `cargo nextest run -p mu-core --test portal --locked`. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | No test reads one world from a number below the oldest kept event on a ring that dropped events; D3 indexes `from - first`, which underflows there. | specs/event-journal/spec.md > Requirement: The journal reads the events of one world — "A read from a number below the oldest kept event SHALL start at the oldest kept event of that world." | Add `a_read_of_one_world_below_the_oldest_kept_event` to crates/mu-core/src/journal.rs in task 1.3: limit 4, events 1-6 alternating `alpha/aria` and `beta/bryn`, `read_world(alpha, 1, 10)` gives 3 and 5, and `read(1, 10)` gives a page from 3. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`. |  | severity? blocker 0.78 | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | The contract reads go up to `last + 1` only; a `read` or `read_world` past it has no stated result and no test, and a VecDeque range past its length panics. | design.md > D5: Contract tests behind a feature — "C3 `read_pages`: `read` from 0, 1, the middle and `last + 1`, with `limit`." | State in D1 that a read past `last + 1` gives an empty page with the bounds, and add `last + 2` and `Seq(u64::MAX)` to C3 and C4, plus a `limit` of 0, in crates/mu-core/src/journal/contract.rs, so #57 inherits the edge. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`. |  |  | next-change |
| R-10 | plan-edges | should-fix | in-change | The past-end branch gets `first_seq` in task 3.1, but no task tests the Hello of a past-end stream, and `stream_past_the_end` is not among the tests 3.2 extends. | specs/event-journal/spec.md > Requirement: A stream starts from a sequence number — "It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal." | Add `stream_past_the_end` to task 3.2 with an assertion that `first_seq` is 1, and add `a_stream_past_the_end_carries_first_seq` to the tests module of crates/mu-server/src/service.rs (limit 4, events 1-6, subscribe from 8: `first_seq` 3). Verify with `cargo nextest run -p mu-server --locked`. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | in-change | On the auto-advancing paused clock, `alpha/aria` can run out its 291 s and halt before `two` lands; asserting only that `two` is recorded does not prove it landed while alpha waits. | specs/event-journal/spec.md > Scenario: Other worlds go on during a wait — "the journal records `two` while `alpha/aria` waits" | In `other_worlds_go_on_during_a_wait` (crates/mu-core/tests/portal.rs), assert at the record of `two` that `alpha/aria` is still connected, its failure count is below 18 and `one` is not recorded, and that the tokio instant is under 291 s from the first failure. |  |  | false-test |
| R-17 | plan-fit | should-fix | in-change | lens plan-fit reported partial, gaps: 1 | review > lens-status — "plan-fit partial" | rerun the lens or accept the gap in the review |  |  | unmet-requirement |
| R-13 | plan-approach | suggestion | in-change | D7 updates the part on the journal of the architecture page, but that page has no such part at head: its one mention of the journal is a sentence of the introduction. | design.md > D7: Documentation — "The part on the journal in `docs/src/content/docs/architecture/server-and-clients.mdx` states the ring buffer, its limit" | Say in D7 and task 4.1 whether the change adds a new section on the journal or extends the sentence of the introduction. |  | severity? should-fix 0.62 |  |
| R-14 | plan-edges | suggestion | in-change | C8 runs on `make()`, which gives a journal with no drops, so the property that a stream gives consecutive numbers or ends with Gap never meets a drop. | design.md > D5: Contract tests behind a feature — "C8 `streams_never_skip`: a proptest of appends and opens. Each stream gives consecutive numbers, or ends with an error." | Add a proptest with `proptest` (as in `interleaved_appends_and_subscribes_keep_order`, crates/mu-core/src/journal.rs) over a MemoryJournal with a limit from 1 to 8 and a small page: random appends, opens from 0 to last+1 and reads; each stream gives consecutive numbers starting at `max(from, first)`, or ends with Gap only when its next number is below the journal's `first`. |  |  |  |
| R-15 | plan-edges | suggestion | in-change | `run_server_handlers` resubscribes at once on any stream error; a journal that keeps failing reads (#57) makes it spin with no wait, and task 1.4 handles only Gap. | crates/mu-core/src/portal.rs:519 — "let Ok(event) = item else {" | State in D2 what `run_server_handlers` does on `StreamError::Journal` (wait by a backoff, or stop and log), or list it under `## Not covered`, and test it with the failing fake journal of task 2.1 if a read failure can be injected. |  | severity? should-fix 0.79 |  |
| R-16 | plan-fit | suggestion | in-change | D4 follows the backoff of mu-client and adds backon to mu-core. mu-core already has its own exponential Backoff for reconnects, and the design names neither it nor a reason to skip it, so there are two backoff mechanisms in the crate. | design.md > Reuse — "The backoff follows `backoff` in `crates/mu-client/src/lib.rs`, with `backon` from `Cargo.toml`." | State in D4 why world::Backoff (min 1 s first wait, config-validated, jitter) does not fit, or reuse it. |  | severity? should-fix 0.85 |  |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-17 | should-fix | accepted | The plan-fit lens stopped early. The approach and edges lenses read every spec file and every Reuse row it missed, so the owner accepts the gap. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5572a35412fcc1070381092c9abf01457cf16af6 | e01da5e5d2f8115b7a36ca6f6ce80c1efe0779d8def48ba591153d1d32d99142 | 6e88f77b120d | changes-requested | 17 | 0 | 0 | 0 |  |

## Judge

judge: 32 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: crates/mu-cli/tests/telemetry_engine.rs implements `Journal` for the test wrapper `Counted` and calls `journal.subscribe(Seq(1))`. No task or Impact line names that file, though the trait change breaks it.
- plan-approach: The goal parts on the trait and on contract tests are internal shapes that a spec does not state. They are mapped to the requirements that state the behaviour of any journal, which the contracts C1 to C8 of D5 check.
- plan-approach: The memory journal stays the journal of `mu server` until #57, against clarify Q2. The proposal and the risks of design.md record it, so it is no undocumented deviation.
- plan-edges: I1: The journal numbers events from 1 with no gap, across worlds and drops \| enforced at crates/mu-core/src/journal.rs append \| boundary test contract C1, a_full_journal_drops_its_oldest_event
- plan-edges: I2: After its first event, a stream gives each next number or ends with an error \| enforced at crates/mu-core/src/journal/subscription.rs \| boundary test contract C8 (no drops, see ped-10), the_journal_drops_the_next_number (cannot gap, see ped-1)
- plan-edges: I3: live takes first, last and the receiver under the append lock \| enforced at crates/mu-core/src/journal.rs \| boundary test contract C5
- plan-edges: I4: An event in a retry comes before each later event of its world \| enforced at crates/mu-core/src/session.rs \| boundary test the_journal_recovers_during_the_wait
- plan-edges: I5: The ring never holds more than its limit \| enforced at MemoryJournal::new and append \| boundary test ring_never_passes_its_limit, a_limit_of_zero_is_refused
- plan-edges: I6: A retry sends the masked event \| enforced at crates/mu-core/src/session.rs record_in \| boundary test a_retried_line_stays_masked
- plan-edges: I7 (unlisted): The backoff waits 100 ms first, doubles to 30 s, and ends within 5 minutes \| enforced at the backon builder of D4 \| boundary test none (ped-3)
- plan-edges: I8 (unlisted): read and read_world from below first start at the oldest kept event \| enforced at D3 index arithmetic \| boundary test none (ped-4)
- plan-edges: I9 (unlisted): Every Hello, past-end included, carries first_seq \| enforced at crates/mu-server/src/service.rs \| boundary test none for the past-end branch (ped-6)
- plan-edges: I10 (existing): A resume holds each number exactly once \| enforced at none after this change \| boundary test none (ped-7)
- plan-edges: I11 (unlisted): The next connect clears halted \| enforced at crates/mu-core/src/session.rs per D4 \| boundary test none. Left out of the findings by the cap of 10: a halted flag that survives a manual connect would halt the world at its first record.
- plan-edges: No enforcement point exists as a script; all are Rust code, so no probe was run.
- plan-edges: Property-test library: proptest (workspace Cargo.toml line 57).
- plan-fit: The Reuse rows for into_stream (journal.rs:92) and BrokenTransport (tests/support/mod.rs:201) point at real fitting patterns.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"**THEN** the stream of that subscriber ends with the code `resource_exhausted`"] |  |  |  |  |  | With backlog pages of 256, a ring of 4 events is read in one page before event 1 goes out, so events 2 to 4 are already in the subscription and 5 and 6 arrive live. The stream sends 1 to 6 with no gap and never ends with resource_exhausted. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule."] |  |  |  |  | severity? should-fix 0.64 | The What Changes item on the Contributing page has no requirement. D7 and task 4.1 build it, but no scenario states what the seam table holds after the change. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"a subscriber from sequence 1 read event 1"] |  |  |  |  | severity? should-fix 0.69 | With pages of 256, the first read buffers events 1 to 4, so the subscriber reads 2 next and no gap ever occurs; the planned tests cannot reach the THEN. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["path","openspec/specs/event-journal/spec.md",92] |  |  |  |  | severity? should-fix 0.62 | The unmodified requirement that a resume holds each number exactly once becomes false when the resume point was dropped; the change neither modifies it nor lists the edge. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The session retries a failed record"],"100 ms first, factor 2, at most 30 s for each wait, and at most 5 minutes in total"] |  |  |  |  |  | D4 names the backon builder settings and the 17 waits they give, but backon 1.6.0 defaults to at most 3 tries, so the builder D4 names stops after 0.7 seconds and the world disconnects. The 3-failure and 5-minute tests both still pass. |
| R-6 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D2: One Subscription for every journal"],"Its next number is `max(from, first)`."] |  |  |  |  |  | On a full ring, any append between `live()` at open and the first page read drops `max(from, first)`, so a subscribe below the oldest kept event ends with Gap instead of starting at the oldest kept event. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["dependency",["backon@1.6.0","src/backoff/exponential.rs"],62] |  |  |  |  |  | No planned test pins the backoff schedule or its end; backon defaults to 3 retries, and both planned retry tests pass with that default. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal reads the events of one world"],"A read from a number below the oldest kept event SHALL start at the oldest kept event of that world."] |  |  |  |  | severity? blocker 0.78 | No test reads one world from a number below the oldest kept event on a ring that dropped events; D3 indexes `from - first`, which underflows there. |
| R-9 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D5: Contract tests behind a feature"],"C3 `read_pages`: `read` from 0, 1, the middle and `last + 1`, with `limit`."] |  |  |  |  |  | The contract reads go up to `last + 1` only; a `read` or `read_world` past it has no stated result and no test, and a VecDeque range past its length panics. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: A stream starts from a sequence number"],"It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal."] |  |  |  |  |  | The past-end branch gets `first_seq` in task 3.1, but no task tests the Hello of a past-end stream, and `stream_past_the_end` is not among the tests 3.2 extends. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: Other worlds go on during a wait"],"the journal records `two` while `alpha/aria` waits"] |  |  |  |  |  | On the auto-advancing paused clock, `alpha/aria` can run out its 291 s and halt before `two` lands; asserting only that `two` is recorded does not prove it landed while alpha waits. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Impact"],"Dependencies: none new. The backoff uses `backon`, which `mu-client` already uses."] |  |  |  |  | severity? blocker 0.73 | pfi-1: The plan adds backon and tracing-subscriber to mu-core but says no new dependency. The workspace_boundary allowlist for mu-core lists neither, so mise run check in task 4.2 fails.; pap-3: The proposal says no dependency is new, but `mu-core` does not use `backon` or `tracing-subscriber` at head, and its allowlist in the boundary test lists neither. No task adds them, so `mise run check` fails at task 4.2. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: Documentation"],"The part on the journal in `docs/src/content/docs/architecture/server-and-clients.mdx` states the ring buffer, its limit and `first_seq`."] |  |  |  |  | severity? should-fix 0.62 | D7 updates the part on the journal of the architecture page, but that page has no such part at head: its one mention of the journal is a sentence of the introduction. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Contract tests behind a feature"],"C8 `streams_never_skip`: a proptest of appends and opens. Each stream gives consecutive numbers, or ends with an error."] |  |  |  |  |  | C8 runs on `make()`, which gives a journal with no drops, so the property that a stream gives consecutive numbers or ends with Gap never meets a drop. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/portal.rs",519] |  |  |  |  | severity? should-fix 0.79 | `run_server_handlers` resubscribes at once on any stream error; a journal that keeps failing reads (#57) makes it spin with no wait, and task 1.4 handles only Gap. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The backoff follows `backoff` in `crates/mu-client/src/lib.rs`, with `backon` from `Cargo.toml`."] |  |  |  |  | severity? should-fix 0.85 | D4 follows the backoff of mu-client and adds backon to mu-core. mu-core already has its own exponential Backoff for reconnects, and the design names neither it nor a reason to skip it, so there are two backoff mechanisms in the crate. |
| R-17 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-fit partial"] | accepted | ticket: none; reason: The plan-fit lens stopped early. The approach and edges lenses read every spec file and every Reuse row it missed, so the owner accepts the gap. |  |  |  | lens plan-fit reported partial, gaps: 1 |
