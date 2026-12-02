---
verdict: approve
phase: plan
reviewed_at: 2026-12-02T17:34:40+00:00
head: a65834380cac5158915baffa97f561ebd6265e73
round: 3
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

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"**THEN** the stream of that subscriber ends with the code `resource_exhausted`"] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | With backlog pages of 256, a ring of 4 events is read in one page before event 1 goes out, so events 2 to 4 are already in the subscription and 5 and 6 arrive live. The stream sends 1 to 6 with no gap and never ends with resource_exhausted. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The Contributing page for the workspace no longer lists `Journal` as a seam that breaks the rule."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.64 | The What Changes item on the Contributing page has no requirement. D7 and task 4.1 build it, but no scenario states what the seam table holds after the change. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Scenario: The journal drops the next number while a stream reads"],"a subscriber from sequence 1 read event 1"] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.69 | With pages of 256, the first read buffers events 1 to 4, so the subscriber reads 2 next and no gap ever occurs; the planned tests cannot reach the THEN. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["path","openspec/specs/event-journal/spec.md",92] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.62 | The unmodified requirement that a resume holds each number exactly once becomes false when the resume point was dropped; the change neither modifies it nor lists the edge. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The session retries a failed record"],"100 ms first, factor 2, at most 30 s for each wait, and at most 5 minutes in total"] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | D4 names the backon builder settings and the 17 waits they give, but backon 1.6.0 defaults to at most 3 tries, so the builder D4 names stops after 0.7 seconds and the world disconnects. The 3-failure and 5-minute tests both still pass. |
| R-6 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D2: One Subscription for every journal"],"Its next number is `max(from, first)`."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | On a full ring, any append between `live()` at open and the first page read drops `max(from, first)`, so a subscribe below the oldest kept event ends with Gap instead of starting at the oldest kept event. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["dependency",["backon@1.6.0","src/backoff/exponential.rs"],62] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | No planned test pins the backoff schedule or its end; backon defaults to 3 retries, and both planned retry tests pass with that default. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The journal reads the events of one world"],"A read from a number below the oldest kept event SHALL start at the oldest kept event of that world."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? blocker 0.78 | No test reads one world from a number below the oldest kept event on a ring that dropped events; D3 indexes `from - first`, which underflows there. |
| R-9 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D5: Contract tests behind a feature"],"C3 `read_pages`: `read` from 0, 1, the middle and `last + 1`, with `limit`."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | The contract reads go up to `last + 1` only; a `read` or `read_world` past it has no stated result and no test, and a VecDeque range past its length panics. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: A stream starts from a sequence number"],"It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | The past-end branch gets `first_seq` in task 3.1, but no task tests the Hello of a past-end stream, and `stream_past_the_end` is not among the tests 3.2 extends. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: Other worlds go on during a wait"],"the journal records `two` while `alpha/aria` waits"] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | On the auto-advancing paused clock, `alpha/aria` can run out its 291 s and halt before `two` lands; asserting only that `two` is recorded does not prove it landed while alpha waits. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Impact"],"Dependencies: none new. The backoff uses `backon`, which `mu-client` already uses."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? blocker 0.73 | pfi-1: The plan adds backon and tracing-subscriber to mu-core but says no new dependency. The workspace_boundary allowlist for mu-core lists neither, so mise run check in task 4.2 fails.; pap-3: The proposal says no dependency is new, but `mu-core` does not use `backon` or `tracing-subscriber` at head, and its allowlist in the boundary test lists neither. No task adds them, so `mise run check` fails at task 4.2. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: Documentation"],"The part on the journal in `docs/src/content/docs/architecture/server-and-clients.mdx` states the ring buffer, its limit and `first_seq`."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.62 | D7 updates the part on the journal of the architecture page, but that page has no such part at head: its one mention of the journal is a sentence of the introduction. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Contract tests behind a feature"],"C8 `streams_never_skip`: a proptest of appends and opens. Each stream gives consecutive numbers, or ends with an error."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  |  | C8 runs on `make()`, which gives a journal with no drops, so the property that a stream gives consecutive numbers or ends with Gap never meets a drop. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/portal.rs",519] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.79 | `run_server_handlers` resubscribes at once on any stream error; a journal that keeps failing reads (#57) makes it spin with no wait, and task 1.4 handles only Gap. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The backoff follows `backoff` in `crates/mu-client/src/lib.rs`, with `backon` from `Cargo.toml`."] | fixed | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1 |  | severity? should-fix 0.85 | D4 follows the backoff of mu-client and adds backon to mu-core. mu-core already has its own exponential Backoff for reconnects, and the design names neither it nor a reason to skip it, so there are two backoff mechanisms in the crate. |
| R-17 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-fit partial"] | accepted | ticket: none; reason: The plan-fit lens stopped early. The approach and edges lenses read every spec file and every Reuse row it missed, so the owner accepts the gap. |  |  |  | lens plan-fit reported partial, gaps: 1 |
