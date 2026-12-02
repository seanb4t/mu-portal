---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-02T18:01:05+00:00
head: 91419344fa38a1a7b77c191d5cd7454ed9180cae
round: 4
next_id: 22
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-21 | verify | blocker | in-change | the requirement 'A record that fails for 30 seconds disconnects the world' is PARTIAL: The code logs the halt error and disconnects with no reconnect, but the only test of the error log passes on the per-try warnings alone (ver-1), so the THEN 'the log holds an error' is not proved. | review > requirement — "A record that fails for 30 seconds disconnects the world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-18 | verify | should-fix | in-change | the_journal_fails_for_30_seconds checks only that the WARN-level log contains the world and the cause. The warning of each failed try already holds both, so the test passes with the halt error removed. | crates/mu-core/tests/portal.rs:799 — "assert!(text.contains("alpha/aria"), "{text}");" | Assert on the halt error itself: a line at the ERROR level with the text 'so the world disconnected', the world and the cause, or capture at the ERROR level only. |  |  | false-test |
| R-19 | verify | should-fix | in-change | D4 and task 2.2 make `down` async. At head `down` stays synchronous and records the disconnect through a new `record_once` with one try. The behaviour matches D4 (no retry), but design.md records no deviation. | design.md > D4: One exponential wait, and the retry of a failed record — "`down` becomes async, because it records the disconnect." | Record the deviation in D4: `down` stays synchronous and records the disconnect with `record_once`, one try and no wait. |  | scope? deviates-design 0.69 | drift |
| R-20 | verify | should-fix | in-change | D4 logs a warning on the first failure only. The retry loop calls `append_failed`, which warns on every failed try, so a halt writes nine warnings before its error. | design.md > D4: One exponential wait, and the retry of a failed record — "On `Err`, the session logs a warning on the first failure." | Warn only when `failures == 1` and keep the counter on each try, or record in D4 that each failed try is logged. |  |  | drift |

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
| 2 | plan | check | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1d412c6475a16c743ace88b8b7e547fd1c2f1f7dab0e0cbea19b7ba4906276d8 | 010adf2a505b | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | a65834380cac5158915baffa97f561ebd6265e73 | d20c14cea4a9d0a6f594af8b4d1b423e9a6e3f69b1ad1aca2161d8d5dc9aaf21 | 010adf2a505b | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 91419344fa38a1a7b77c191d5cd7454ed9180cae | 391f8548c6b9c50c235d5b9905ccd50f8192828451567262c84ed2e21e73f477 | 010adf2a505b | changes-requested | 4 | 0 | 0 | 16 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A stream starts from a sequence number | MET | crates/mu-server/src/service.rs:88 — "first_seq: first.0,"; crates/mu-server/src/service.rs:525 — "let items = [Ok(hello(&self.instance_id, first, last)), Err(status)];"; crates/mu-cli/tests/journal.rs:165 — "assert_eq!((first, last), (1, 6));"; crates/mu-cli/tests/journal.rs:207 — "assert_eq!(stream.next().await.unwrap_err().code, "out_of_range");"; crates/mu-server/src/service.rs:956 — "assert_eq!(bounds(&stream.next().await.unwrap()), (0, 0));" |  | 4 |
| A client resumes without a gap | MET | crates/mu-core/src/journal/subscription.rs:99 — "from.max(opened.first)"; crates/mu-server/src/service.rs:1000 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-cli/tests/resume.rs:125 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:156 — "assert_ne!(instance(&reset), instance(&first));" |  | 4 |
| A stream from a dropped number starts at the oldest kept event | MET | crates/mu-core/src/journal.rs:144 — "let skip = usize::try_from(from.0.saturating_sub(self.first().0)).unwrap_or(usize::MAX);"; crates/mu-server/src/service.rs:966 — "assert_eq!(bounds(&stream.next().await.unwrap()), (3, 6));"; crates/mu-core/src/journal.rs:439 — "assert_eq!(ready(&mut subscription), [3, 4, 5, 6]);" |  | 4 |
| A stream never skips a number | MET | crates/mu-core/src/journal/subscription.rs:196 — "if event.seq != self.expected {"; crates/mu-server/src/service.rs:140 — "Err(StreamError::Gap { expected, .. }) => Err(ConnectError::resource_exhausted(format!("; crates/mu-server/src/service.rs:985 — "assert_eq!(error.code, ErrorCode::ResourceExhausted);"; crates/mu-core/src/journal.rs:459 — "assert_eq!(again.first(), Seq(4));" |  | 4 |
| The memory journal keeps a bounded number of events | MET | crates/mu-core/src/journal.rs:222 — "if inner.events.len() == self.limit {"; crates/mu-server/src/serve.rs:136 — "let portal = Portal::start(Arc::new(server_journal()), worlds, Vec::new());"; crates/mu-core/src/journal.rs:379 — "assert_eq!((page.first, page.last), (Seq(3), Seq(6)));"; crates/mu-server/src/service.rs:1012 — "assert_eq!(bounds(&stream.next().await.unwrap()), (2, 100_001));" |  | 4 |
| The journal reads the events of one world | MET | crates/mu-core/src/journal.rs:246 — "Ok(self.lock().from(from, limit, \|event\| event.world == *world))"; crates/mu-core/src/journal/contract.rs:161 — "assert_eq!(got, [(1, "a1"), (3, "a2")]);"; crates/mu-core/src/journal/contract.rs:179 — "assert_eq!(seqs(&second), [5, 7]);"; crates/mu-core/src/journal.rs:389 — "assert_eq!(seqs(&events.unwrap()), [3, 4, 5, 6]);" |  | 4 |
| A failed record waits and tries again | MET | crates/mu-core/src/session.rs:695 — "let wait = RETRY.wait(failures, 0);"; crates/mu-core/src/world/mod.rs:637 — "[100, 200, 400, 800, 1600, 3200, 6400, 10_000, 10_000]"; crates/mu-core/tests/portal.rs:749 — "assert_eq!(tries[8].at - tries[0].at, Duration::from_millis(22_700));"; crates/mu-core/tests/portal.rs:729 — "assert_eq!(seqs[2], seqs[1] + 1);"; crates/mu-core/tests/portal.rs:774 — "assert!(!texts.contains(&"one".to_owned()), "{texts:?}");" |  | 4 |
| A record that fails for 30 seconds disconnects the world | PARTIAL | crates/mu-core/src/session.rs:725 — "tracing::error!("; crates/mu-core/src/connection.rs:80 — "!matches!(self, Self::Requested(_) \| Self::Journal)"; crates/mu-core/tests/portal.rs:804 — "assert_eq!(journal.tries().len(), tries);"; crates/mu-core/tests/portal.rs:819 — "assert_eq!(connected, 2);" | The code logs the halt error and disconnects with no reconnect, but the only test of the error log passes on the per-try warnings alone (ver-1), so the THEN 'the log holds an error' is not proved. | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A stream from the middle | crates/mu-cli/tests/journal.rs: stream_from_the_middle | covered | pass | 4 |
| A stream from 0 | crates/mu-cli/tests/journal.rs: stream_from_zero | covered | pass | 4 |
| A stream from the next number | crates/mu-cli/tests/journal.rs: stream_from_the_next_number | covered | pass | 4 |
| A stream from an empty journal | crates/mu-server/src/service.rs: stream_from_an_empty_journal | covered | pass | 4 |
| A stream past the end carries the oldest number | crates/mu-cli/tests/journal.rs: stream_past_the_end | covered | pass | 4 |
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | pass | 4 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart | covered | pass | 4 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | pass | 4 |
| A subscribe below the oldest kept event | crates/mu-server/src/service.rs: a_stream_below_the_oldest_kept_event_carries_first_seq | covered | pass | 4 |
| The journal drops the next number while a stream reads | crates/mu-server/src/service.rs: a_gap_ends_the_stream_with_resource_exhausted; crates/mu-core/src/journal.rs: the_journal_drops_the_next_number | covered | pass | 4 |
| A full journal drops its oldest event | crates/mu-core/src/journal.rs: a_full_journal_drops_its_oldest_event | covered | pass | 4 |
| The limit of the server journal | crates/mu-server/src/service.rs: the_limit_of_the_server_journal | covered | pass | 4 |
| A read of one world | crates/mu-core/src/journal/contract.rs: a_read_of_one_world | covered | pass | 4 |
| A read of one world in pages | crates/mu-core/src/journal/contract.rs: a_read_of_one_world_in_pages | covered | pass | 4 |
| A read of one world below the oldest kept event | crates/mu-core/src/journal.rs: a_read_of_one_world_below_the_oldest_kept_event | covered | pass | 4 |
| A read past the last number | crates/mu-core/src/journal/contract.rs: a_read_past_the_last_number | covered | pass | 4 |
| The journal recovers during the wait | crates/mu-core/tests/portal.rs: the_journal_recovers_during_the_wait | covered | pass | 4 |
| The journal recovers on the last try | crates/mu-core/tests/portal.rs: the_journal_recovers_on_the_last_try | covered | pass | 4 |
| Other worlds go on during a wait | crates/mu-core/tests/portal.rs: other_worlds_go_on_during_a_wait | covered | pass | 4 |
| The journal fails for 30 seconds | crates/mu-core/tests/portal.rs: the_journal_fails_for_30_seconds | partial | pass | 4 |
| A connect after the journal recovers | crates/mu-core/tests/portal.rs: a_connect_after_the_journal_recovers | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo build -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/world/)'`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-core --test portal --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `mise run check`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate journal-seam --strict`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=stream_from_the_middle)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=stream_from_the_next_number)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=stream_from_zero)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=stream_past_the_end)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_cut_connection)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_server_restart)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_full_journal_drops_its_oldest_event)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world_below_the_oldest_kept_event)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::the_journal_drops_the_next_number)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world_in_pages)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_past_the_last_number)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_connect_after_the_journal_recovers)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=other_worlds_go_on_during_a_wait)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_fails_for_30_seconds)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_recovers_during_the_wait)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_recovers_on_the_last_try)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_gap_ends_the_stream_with_resource_exhausted)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_resume_after_the_journal_dropped_the_next_number)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_stream_below_the_oldest_kept_event_carries_first_seq)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::stream_from_an_empty_journal)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::the_limit_of_the_server_journal)'`

## Dropped

None.

## Lens notes

- verify: All rows of prior.json are closed or their defects are gone at head: R-1/R-3 have pages of 2, R-6 takes the first page under the lock, R-9 reads past the end with skip, R-12 adds tracing-subscriber to the boundary allowlist, R-15 waits after a failed read.
- verify: Naming-level differences from the design with the same behaviour: `record` returns `Result<Event, PortalError>` and not `Result<Event, Halted>`; `MemoryJournal::new(capacity)` keeps `MEMORY_LIMIT` and `with_limit(capacity, limit)` takes the limit; `Opened` names its receiver `live`.
- verify: The halt clears `halted` right after the step that set it, not at the next connect as D4 says; the result is the same, because the world is down until a connect.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"**THEN** the stream of that subscriber ends with the code `resource_exhausted`"] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | With backlog pages of 256, a ring of 4 events is read in one page before event 1 goes out, so events 2 to 4 are already in the subscription and 5 and 6 arrive live. The stream sends 1 to 6 with no gap and never ends with resource_exhausted. |
| R-2 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.64 | The What Changes item on the Contributing page has no requirement. D7 and task 4.1 build it, but no scenario states what the seam table holds after the change. |
| R-3 | 1 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"a subscriber from sequence 1 read event 1"] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.69 | With pages of 256, the first read buffers events 1 to 4, so the subscriber reads 2 next and no gap ever occurs; the planned tests cannot reach the THEN. |
| R-4 | 1 | 4 | blocker | in-change | unmet-requirement | ["path","openspec/specs/event-journal/spec.md",92] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.62 | The unmodified requirement that a resume holds each number exactly once becomes false when the resume point was dropped; the change neither modifies it nor lists the edge. |
| R-5 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The session retries a failed record"],"100 ms first, factor 2, at most 30 s for each wait, and at most 5 minutes in total"] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | D4 names the backon builder settings and the 17 waits they give, but backon 1.6.0 defaults to at most 3 tries, so the builder D4 names stops after 0.7 seconds and the world disconnects. The 3-failure and 5-minute tests both still pass. |
| R-6 | 1 | 4 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D2: One Subscription for every journal"],"Its next number is `max(from, first)`."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | On a full ring, any append between `live()` at open and the first page read drops `max(from, first)`, so a subscribe below the oldest kept event ends with Gap instead of starting at the oldest kept event. |
| R-7 | 1 | 4 | should-fix | in-change | false-test | ["dependency",["backon@1.6.0","src/backoff/exponential.rs"],62] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | No planned test pins the backoff schedule or its end; backon defaults to 3 retries, and both planned retry tests pass with that default. |
| R-8 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal reads the events of one world"],"A read from a number below the oldest kept event SHALL start at the oldest kept event of that world."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? blocker 0.78 | No test reads one world from a number below the oldest kept event on a ring that dropped events; D3 indexes `from - first`, which underflows there. |
| R-9 | 1 | 4 | should-fix | in-change | next-change | ["artifact",["design.md","D5: Contract tests behind a feature"],"C3 `read_pages`: `read` from 0, 1, the middle and `last + 1`, with `limit`."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | The contract reads go up to `last + 1` only; a `read` or `read_world` past it has no stated result and no test, and a VecDeque range past its length panics. |
| R-10 | 1 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: A stream starts from a sequence number"],"It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | The past-end branch gets `first_seq` in task 3.1, but no task tests the Hello of a past-end stream, and `stream_past_the_end` is not among the tests 3.2 extends. |
| R-11 | 1 | 4 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: Other worlds go on during a wait"],"the journal records `two` while `alpha/aria` waits"] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | On the auto-advancing paused clock, `alpha/aria` can run out its 291 s and halt before `two` lands; asserting only that `two` is recorded does not prove it landed while alpha waits. |
| R-12 | 1 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Impact"],"Dependencies: none new. The backoff uses `backon`, which `mu-client` already uses."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? blocker 0.73 | pfi-1: The plan adds backon and tracing-subscriber to mu-core but says no new dependency. The workspace_boundary allowlist for mu-core lists neither, so mise run check in task 4.2 fails.; pap-3: The proposal says no dependency is new, but `mu-core` does not use `backon` or `tracing-subscriber` at head, and its allowlist in the boundary test lists neither. No task adds them, so `mise run check` fails at task 4.2. |
| R-13 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D7: Documentation"],"The part on the journal in `docs/src/content/docs/architecture/server-and-clients.mdx` states the ring buffer, its limit and `first_seq`."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.62 | D7 updates the part on the journal of the architecture page, but that page has no such part at head: its one mention of the journal is a sentence of the introduction. |
| R-14 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","D5: Contract tests behind a feature"],"C8 `streams_never_skip`: a proptest of appends and opens. Each stream gives consecutive numbers, or ends with an error."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | C8 runs on `make()`, which gives a journal with no drops, so the property that a stream gives consecutive numbers or ends with Gap never meets a drop. |
| R-15 | 1 | 4 | suggestion | in-change |  | ["path","crates/mu-core/src/portal.rs",519] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.79 | `run_server_handlers` resubscribes at once on any stream error; a journal that keeps failing reads (#57) makes it spin with no wait, and task 1.4 handles only Gap. |
| R-16 | 1 | 4 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The backoff follows `backoff` in `crates/mu-client/src/lib.rs`, with `backon` from `Cargo.toml`."] | resolved | resolved in round 4 from fixed c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.85 | D4 follows the backoff of mu-client and adds backon to mu-core. mu-core already has its own exponential Backoff for reconnects, and the design names neither it nor a reason to skip it, so there are two backoff mechanisms in the crate. |
| R-17 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-fit partial"] | accepted | ticket: none; reason: The plan-fit lens stopped early. The approach and edges lenses read every spec file and every Reuse row it missed, so the owner accepts the gap. |  |  |  | lens plan-fit reported partial, gaps: 1 |
| R-18 | 4 | 4 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/portal.rs",799] | fixed | ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | the_journal_fails_for_30_seconds checks only that the WARN-level log contains the world and the cause. The warning of each failed try already holds both, so the test passes with the halt error removed. |
| R-19 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D4: One exponential wait, and the retry of a failed record"],"`down` becomes async, because it records the disconnect."] | fixed | ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  | scope? deviates-design 0.69 | D4 and task 2.2 make `down` async. At head `down` stays synchronous and records the disconnect through a new `record_once` with one try. The behaviour matches D4 (no retry), but design.md records no deviation. |
| R-20 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D4: One exponential wait, and the retry of a failed record"],"On `Err`, the session logs a warning on the first failure."] | fixed | ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | D4 logs a warning on the first failure only. The retry loop calls `append_failed`, which warns on every failed try, so a halt writes nine warnings before its error. |
| R-21 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A record that fails for 30 seconds disconnects the world"] | fixed | ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | the requirement 'A record that fails for 30 seconds disconnects the world' is PARTIAL: The code logs the halt error and disconnects with no reconnect, but the only test of the error log passes on the per-try warnings alone (ver-1), so the THEN 'the log holds an error' is not proved. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 69d5f7468fb49d96a452d031f9266a12d0fc5bad |
| crates/mu-cli/tests/journal.rs | ff1bc04985eeb12bd7b148dd52c482cb87fb41fc |
| crates/mu-cli/tests/source_rules.rs | 4a0344e30eb065e3de25c6dad674ac4761df0de9 |
| crates/mu-cli/tests/telemetry_engine.rs | a2d8dbd8b7c7c678a3f79a55f6be21d22cfdefbb |
| crates/mu-cli/tests/workspace_boundary.rs | 901e227c965811548cbcc0461d9506fd87681013 |
| crates/mu-core/Cargo.toml | e1ce8f3e98ea02498a451bcbb60ad3d31f4c1d82 |
| crates/mu-core/proptest-regressions/journal.txt | e289b5c55da3a3d6e6482964c7f6d3401cd5139c |
| crates/mu-core/src/connection.rs | 0b2755412d38381a8184c0e9cd0cf69451f0a01d |
| crates/mu-core/src/error.rs | 003a199833e5edd2c76ab799b95fdd2d06418826 |
| crates/mu-core/src/journal.rs | f61dd30e0c9bc701fa62c7d6265bc93514696f5f |
| crates/mu-core/src/journal/contract.rs | 3ae334f43682fab06a9ee0c8a9940026458c951a |
| crates/mu-core/src/journal/subscription.rs | 609ab29e47b92304ac065b129e9d6ae8e73fb197 |
| crates/mu-core/src/lib.rs | 4a4de94bc2d419203e8d2bafc7e33753838e27d6 |
| crates/mu-core/src/portal.rs | c9a676e62c29ecc7dccddb2e68cef7fab7117b52 |
| crates/mu-core/src/session.rs | e3e56c54e646681bad64bcfd5db399f19a3dd186 |
| crates/mu-core/src/world/mod.rs | 2889c704d7adde90aae20628f736794ddbb20ad7 |
| crates/mu-core/tests/portal.rs | be46f026f5413233fa98fca2b00d75d3518e3c56 |
| crates/mu-core/tests/support/mod.rs | 4149873cc660b254187835f872bb27257ab41b68 |
| crates/mu-proto/proto/mu/v1/portal.proto | 73bcea5443bcd57ddfa9f71a00f05f6ad679e436 |
| crates/mu-server/src/convert.rs | 095d772b0c894c4ca74aac3229b642a65d7244f7 |
| crates/mu-server/src/serve.rs | f93e37c068789d42abac9090f5f9b3de92206d74 |
| crates/mu-server/src/service.rs | 9f48fa349484f17ffb49b9d715d434047a272523 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 4c74604a28c01fba88de580e856dadf22be00e7e |
| docs/src/content/docs/contributing/workspace.md | 4c257306783bcddc753e40594fb1bfe0f54fa199 |
| openspec/changes/journal-seam/.openspec.yaml | 329b13d1b0aee88a3bdc73e08e328117596edd62 |
| openspec/changes/journal-seam/clarify.md | 3f9bd41cddd1ae631f24e60e67abb86479f22c50 |
| openspec/changes/journal-seam/design.md | e6cbe3909a3e0549bca87a7ffbe472d49f0b9367 |
| openspec/changes/journal-seam/proposal.md | 09ba7d1f9745a567f6d57e893d7832ef39593bad |
| openspec/changes/journal-seam/specs/event-journal/spec.md | 7f8a359d155de43e46d1a0051ef2cfbeabbc4ee0 |
| openspec/changes/journal-seam/tasks.md | sha256:cbe831954e1094d9c152363bce47ac79220faf8f2f7b2a7c7746745ed7c0b937 |
| openspec/review.json | absent |

## Plan review (2026-12-02)

Verdict approve at head a65834380cac5158915baffa97f561ebd6265e73.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
