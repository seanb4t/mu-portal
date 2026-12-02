---
verdict: approve
phase: implementation
reviewed_at: 2026-12-02T19:04:01+00:00
head: d137fd16d58e7902b66e61cd39b10c3a99321324
round: 6
next_id: 23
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
| R-22 | verify | should-fix | in-change | D2 says Portal::start logs an error when it cannot subscribe at the start. At head, Portal::start logs nothing when the open fails with a journal error: it hands the task no subscription, and only the task logs a warning, and only if its own open also fails. design.md records no deviation. | design.md > D2: One Subscription for every journal — "`Portal::start` logs an error when it cannot subscribe at the start." | Either log the journal error in the Err(PortalError::Journal(_)) arm of Portal::start, or record in D2 that a failed open at the start is left to the task, which opens again at once and warns only if that open fails. |  |  | drift |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-17 | should-fix | accepted | The plan-fit lens stopped early. The approach and edges lenses read every spec file and every Reuse row it missed, so the owner accepts the gap. |  |
| R-22 | should-fix | deferred | Design drift of D2 about the log of Portal::start, found by the implementation review of journal-seam, deferred with the suite review notes. | https://github.com/seanb4t/mu-portal/issues/306 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 5572a35412fcc1070381092c9abf01457cf16af6 | e01da5e5d2f8115b7a36ca6f6ce80c1efe0779d8def48ba591153d1d32d99142 | 6e88f77b120d | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | c19e1f0e63c8ef2fd2b1732d106735f0e2052f5f | 1d412c6475a16c743ace88b8b7e547fd1c2f1f7dab0e0cbea19b7ba4906276d8 | 010adf2a505b | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | a65834380cac5158915baffa97f561ebd6265e73 | d20c14cea4a9d0a6f594af8b4d1b423e9a6e3f69b1ad1aca2161d8d5dc9aaf21 | 010adf2a505b | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 91419344fa38a1a7b77c191d5cd7454ed9180cae | 391f8548c6b9c50c235d5b9905ccd50f8192828451567262c84ed2e21e73f477 | 010adf2a505b | changes-requested | 4 | 0 | 0 | 16 |  |
| 5 | implementation | retry | 83a4ae839a7ce539d046c0b2eb27507abb038b5f | fd61a870f04d5bf15fc4b2e26caa130a61ee3940dbe7930df850103d689c232a | 010adf2a505b | approve | 0 | 0 | 0 | 4 |  |
| 6 | implementation | pass | d137fd16d58e7902b66e61cd39b10c3a99321324 | 5eab4b321b5345b7312d716db47342c56c21bbeb5093d0515f6dfae305a95666 | b15340085bf2 | approve-with-notes | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A stream starts from a sequence number | MET | crates/mu-server/src/service.rs:88 — "first_seq: first.0,"; crates/mu-server/src/service.rs:537 — "let items = [Ok(hello(&self.instance_id, first, last)), Err(status)];"; crates/mu-core/src/journal/subscription.rs:85 — "let from = from.max(Seq(1));"; crates/mu-cli/tests/journal.rs:165 — "assert_eq!((first, last), (1, 6));"; crates/mu-cli/tests/journal.rs:207 — "assert_eq!(stream.next().await.unwrap_err().code, "out_of_range");"; crates/mu-server/src/service.rs:968 — "assert_eq!(bounds(&stream.next().await.unwrap()), (0, 0));" |  | 6 |
| A client resumes without a gap | MET | crates/mu-core/src/journal/subscription.rs:99 — "from.max(opened.first)"; crates/mu-cli/tests/resume.rs:125 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:159 — "assert_eq!(Rig::seqs(after).first(), Some(&1));"; crates/mu-server/src/service.rs:1012 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-server/src/service.rs:1014 — "assert_eq!(texts(&mut stream, 4).await, expected);" |  | 6 |
| A stream from a dropped number starts at the oldest kept event | MET | crates/mu-core/src/journal.rs:155 — "let skip = usize::try_from(from.0.saturating_sub(self.first().0)).unwrap_or(usize::MAX);"; crates/mu-core/src/journal/subscription.rs:99 — "from.max(opened.first)"; crates/mu-server/src/service.rs:978 — "assert_eq!(bounds(&stream.next().await.unwrap()), (3, 6));"; crates/mu-server/src/service.rs:979 — "let expected = ["line 3", "line 4", "line 5", "line 6"];" |  | 6 |
| A stream never skips a number | MET | crates/mu-core/src/journal/subscription.rs:198 — "if event.seq != self.expected {"; crates/mu-core/src/journal/subscription.rs:188 — "return Err(StreamError::Gap {"; crates/mu-server/src/service.rs:142 — "Err(ConnectError::resource_exhausted(format!("; crates/mu-server/src/service.rs:997 — "assert_eq!(error.code, ErrorCode::ResourceExhausted);"; crates/mu-core/src/journal.rs:470 — "assert_eq!(again.first(), Seq(4));"; crates/mu-core/src/journal/contract.rs:391 — "watch.seen.windows(2).all(\|pair\| pair[1] == pair[0] + 1)," |  | 6 |
| The memory journal keeps a bounded number of events | MET | crates/mu-core/src/journal.rs:233 — "if inner.events.len() == self.limit {"; crates/mu-server/src/serve.rs:136 — "let portal = Portal::start(Arc::new(server_journal()), worlds, Vec::new());"; crates/mu-core/src/journal.rs:390 — "assert_eq!((page.first, page.last), (Seq(3), Seq(6)));"; crates/mu-server/src/service.rs:1024 — "assert_eq!(bounds(&stream.next().await.unwrap()), (2, 100_001));" |  | 6 |
| The journal reads the events of one world | MET | crates/mu-core/src/journal.rs:257 — "Ok(self.lock().from(from, limit, \|event\| event.world == *world))"; crates/mu-core/src/journal/contract.rs:161 — "assert_eq!(got, [(1, "a1"), (3, "a2")]);"; crates/mu-core/src/journal/contract.rs:179 — "assert_eq!(seqs(&second), [5, 7]);"; crates/mu-core/src/journal.rs:400 — "assert_eq!(seqs(&events.unwrap()), [3, 4, 5, 6]);"; crates/mu-core/src/journal/contract.rs:190 — "seqs(&journal.read_world(&alpha(), Seq(9), 10).unwrap())," |  | 6 |
| A failed record waits and tries again | MET | crates/mu-core/src/session.rs:720 — "let wait = RETRY.wait(failures, 0);"; crates/mu-core/src/session.rs:730 — "tokio::time::sleep(wait).await;"; crates/mu-core/tests/portal.rs:729 — "assert_eq!(seqs[2], seqs[1] + 1);"; crates/mu-core/tests/portal.rs:749 — "assert_eq!(tries[8].at - tries[0].at, Duration::from_millis(22_700));"; crates/mu-core/tests/portal.rs:773 — "assert!(texts.contains(&"two".to_owned()), "{texts:?}");" |  | 6 |
| A record that fails for 30 seconds disconnects the world | MET | crates/mu-core/src/session.rs:721 — "if waited + wait > RETRY_TOTAL {"; crates/mu-core/src/session.rs:760 — "self.down(Cause::Journal, "the journal failed", 0);"; crates/mu-core/src/connection.rs:118 — "(Cause::Journal, false, "journal", true),"; crates/mu-core/tests/portal.rs:802 — "assert!(errors[0].contains("so the world disconnected"), "{text}");"; crates/mu-core/tests/portal.rs:817 — "assert_eq!(journal.tries().len(), tries);"; crates/mu-core/tests/portal.rs:832 — "assert_eq!(connected, 2);"; crates/mu-core/tests/portal.rs:922 — "assert!(events.iter().all(\|event\| event.text != "one"));" |  | 6 |
| A line that went to the game is reported when its record fails | MET | crates/mu-core/src/session.rs:1315 — ".map_err(sent_not_recorded)?;"; crates/mu-core/src/error.rs:52 — "#[error("the line went to the game, but the journal failed to record it: {0}")]"; crates/mu-server/src/convert.rs:21 — "PortalError::SentNotRecorded(_) => ConnectError::internal(message),"; crates/mu-core/tests/portal.rs:952 — "assert!(error.to_string().contains("went to the game"), "{error}");"; crates/mu-core/tests/portal.rs:954 — "assert_eq!(sent, 1);"; crates/mu-server/src/convert.rs:144 — "ErrorCode::Internal," |  | 6 |
| A journal failure names its cause once | MET | crates/mu-core/src/journal.rs:43 — "#[error("the journal failed")]"; crates/mu-core/src/journal/subscription.rs:88 — ".map_err(\|error\| PortalError::Journal(error.cause()))?;"; crates/mu-core/src/error.rs:49 — "#[error("the journal failed: {0}")]"; crates/mu-core/tests/portal.rs:938 — "assert_eq!(error.to_string(), "the journal failed: the disk is full");" |  | 6 |
| A journal failure ends a stream with unavailable | MET | crates/mu-server/src/service.rs:151 — "Err(ConnectError::unavailable(format!("; crates/mu-server/src/service.rs:148 — ""a stream ended because the journal failed to read: {}","; crates/mu-server/src/service.rs:1075 — "assert_eq!(error.code, ErrorCode::Unavailable);" |  | 6 |
| A span for each connection of a world | MET | crates/mu-core/src/connection.rs:91 — "Self::Journal => "journal","; crates/mu-core/src/connection.rs:102 — "Self::ConnectFailed \| Self::Timeout \| Self::Lost \| Self::Journal"; crates/mu-core/src/session.rs:230 — "span.record("mu.connection.end", cause.end());"; crates/mu-core/src/session.rs:760 — "self.down(Cause::Journal, "the journal failed", 0);"; crates/mu-cli/tests/telemetry_engine.rs:637 — "assert_eq!(end.as_deref(), Some("journal"));"; crates/mu-cli/tests/telemetry_engine.rs:639 — "matches!(spans[0].status, opentelemetry::trace::Status::Error { .. }),"; crates/mu-core/src/connection.rs:118 — "(Cause::Journal, false, "journal", true),"; crates/mu-cli/tests/telemetry.rs:1039 — "Some("connect_failed")" |  | 6 |
| Metrics of a failing journal | MET | crates/mu-core/src/session.rs:741 — ""monotonic_counter.mu.journal.failures" = 1_u64,"; crates/mu-core/src/session.rs:751 — ""monotonic_counter.mu.journal.halts" = 1_u64,"; crates/mu-core/src/session.rs:671 — "self.count_failed_try();"; crates/mu-cli/tests/telemetry_engine.rs:654 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(2));"; crates/mu-cli/tests/telemetry_engine.rs:655 — "assert_eq!(memory.value("mu.journal.halts", &[world]), None);"; crates/mu-cli/tests/telemetry_engine.rs:668 — "assert_eq!(memory.value("mu.journal.halts", &[world]), Some(1));"; crates/mu-cli/tests/telemetry_engine.rs:670 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(10));" |  | 6 |
| A world does not reconnect after a journal halt | MET | crates/mu-core/src/session.rs:760 — "self.down(Cause::Journal, "the journal failed", 0);"; crates/mu-core/src/connection.rs:80 — "!matches!(self, Self::Requested(_) \| Self::Journal)"; crates/mu-core/src/session.rs:885 — "if !cause.reconnects() \|\| self.parts.stopped.load(Ordering::Acquire) {"; crates/mu-core/src/session.rs:542 — "if let Some(halt) = session.halted.take() {"; crates/mu-core/tests/portal.rs:816 — "pass(Duration::from_secs(60)).await;"; crates/mu-core/tests/portal.rs:817 — "assert_eq!(journal.tries().len(), tries);"; crates/mu-core/tests/portal.rs:818 — "assert_eq!(state_of(&portal, "alpha/aria"), WorldState::Disconnected);"; crates/mu-core/tests/portal.rs:826 — "wait_state(&portal, &id("alpha/aria"), WorldState::Connected).await;" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A stream from the middle | crates/mu-cli/tests/journal.rs: stream_from_the_middle | covered | pass | 6 |
| A stream from 0 | crates/mu-cli/tests/journal.rs: stream_from_zero | covered | pass | 6 |
| A stream from the next number | crates/mu-cli/tests/journal.rs: stream_from_the_next_number | covered | pass | 6 |
| A stream from an empty journal | crates/mu-server/src/service.rs: stream_from_an_empty_journal | covered | pass | 6 |
| A stream past the end carries the oldest number | crates/mu-cli/tests/journal.rs: stream_past_the_end | covered | pass | 6 |
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | pass | 6 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart | covered | pass | 6 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | pass | 6 |
| A subscribe below the oldest kept event | crates/mu-server/src/service.rs: a_stream_below_the_oldest_kept_event_carries_first_seq | covered | pass | 6 |
| The journal drops the next number while a stream reads | crates/mu-server/src/service.rs: a_gap_ends_the_stream_with_resource_exhausted; crates/mu-core/src/journal.rs: the_journal_drops_the_next_number | covered | pass | 6 |
| A full journal drops its oldest event | crates/mu-core/src/journal.rs: a_full_journal_drops_its_oldest_event | covered | pass | 6 |
| The limit of the server journal | crates/mu-server/src/service.rs: the_limit_of_the_server_journal | covered | pass | 6 |
| A read of one world | crates/mu-core/src/journal/contract.rs: a_read_of_one_world | covered | pass | 6 |
| A read of one world in pages | crates/mu-core/src/journal/contract.rs: a_read_of_one_world_in_pages | covered | pass | 6 |
| A read of one world below the oldest kept event | crates/mu-core/src/journal.rs: a_read_of_one_world_below_the_oldest_kept_event | covered | pass | 6 |
| A read past the last number | crates/mu-core/src/journal/contract.rs: a_read_past_the_last_number | covered | pass | 6 |
| The journal recovers during the wait | crates/mu-core/tests/portal.rs: the_journal_recovers_during_the_wait | covered | pass | 6 |
| The journal recovers on the last try | crates/mu-core/tests/portal.rs: the_journal_recovers_on_the_last_try | covered | pass | 6 |
| Other worlds go on during a wait | crates/mu-core/tests/portal.rs: other_worlds_go_on_during_a_wait | covered | pass | 6 |
| The journal fails for 30 seconds | crates/mu-core/tests/portal.rs: the_journal_fails_for_30_seconds | covered | pass | 6 |
| A connect after the journal recovers | crates/mu-core/tests/portal.rs: a_connect_after_the_journal_recovers | covered | pass | 6 |
| A halt records the disconnect when the journal works again | crates/mu-core/tests/portal.rs: a_halt_records_the_disconnect_when_the_journal_works_again | covered | pass | 6 |
| A send whose record fails | crates/mu-core/tests/portal.rs: a_halted_send_says_that_the_line_was_sent; crates/mu-server/src/convert.rs: portal_errors_map_to_codes | covered | pass | 6 |
| A subscribe on a journal that cannot read | crates/mu-core/tests/portal.rs: a_journal_failure_names_its_cause_once | covered | pass | 6 |
| A read that fails in the middle of a backlog | crates/mu-server/src/service.rs: a_journal_failure_ends_the_stream_with_unavailable | covered | pass | 6 |
| The connection of a fake world | crates/mu-cli/tests/telemetry.rs: connection_of_a_fake_world | covered | pass | 6 |
| A connect that fails | crates/mu-cli/tests/telemetry.rs: failed_connect_span_is_error | covered | pass | 6 |
| The game closes the connection | crates/mu-cli/tests/telemetry.rs: closed_connection_span_is_not_error | covered | pass | 6 |
| A connection that is lost | crates/mu-cli/tests/telemetry_engine.rs: lost_connection_span_is_error | covered | pass | 6 |
| A connection that the journal ends | crates/mu-cli/tests/telemetry_engine.rs: journal_halt_span_is_error | covered | pass | 6 |
| Failed tries of an append | crates/mu-cli/tests/telemetry_engine.rs: failed_tries_are_counted | covered | pass | 6 |
| A world that the journal halted | crates/mu-cli/tests/telemetry_engine.rs: a_halted_world_is_counted | covered | pass | 6 |
| A journal that fails for too long | crates/mu-core/tests/portal.rs: the_journal_fails_for_30_seconds | covered | pass | 6 |
| A connect after a halt | crates/mu-core/tests/portal.rs: a_connect_after_the_journal_recovers | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo build -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/world/)'`
- exit 0: `cargo nextest run -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-core --test portal --locked`
- exit 0: `cargo nextest run -p mu-core -p mu-server --locked`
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
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=closed_connection_span_is_not_error)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=connection_of_a_fake_world)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_connect_span_is_error)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=a_halted_world_is_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=failed_tries_are_counted)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=journal_halt_span_is_error)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=lost_connection_span_is_error)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_full_journal_drops_its_oldest_event)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world_below_the_oldest_kept_event)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::the_journal_drops_the_next_number)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_of_one_world_in_pages)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_read_past_the_last_number)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_connect_after_the_journal_recovers)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_halt_records_the_disconnect_when_the_journal_works_again)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_halted_send_says_that_the_line_was_sent)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=a_journal_failure_names_its_cause_once)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=other_worlds_go_on_during_a_wait)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_fails_for_30_seconds)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_recovers_during_the_wait)'`
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_journal_recovers_on_the_last_try)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=convert::tests::portal_errors_map_to_codes)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_gap_ends_the_stream_with_resource_exhausted)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_journal_failure_ends_the_stream_with_unavailable)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_resume_after_the_journal_dropped_the_next_number)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_stream_below_the_oldest_kept_event_carries_first_seq)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::stream_from_an_empty_journal)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::the_limit_of_the_server_journal)'`

## Dropped

None.

## Lens notes

- verify: design.md, Not covered, still says a failed read in the middle of a stream ends it with internal, while D6, the requirement A journal failure ends a stream with unavailable and the code at crates/mu-server/src/service.rs:151 use unavailable. The artifact line is stale.
- verify: D4 says the next connect of the world clears halted; the code takes halted right after the step (crates/mu-core/src/session.rs:542). No behaviour differs, because the no-reconnect rule comes from Cause::Journal, so this is no finding.
- verify: The requirement A journal failure ends a stream with unavailable also says the server logs the cause. The code logs it at crates/mu-server/src/service.rs:147, but no test asserts that log; the scenario THEN names only the code.
- verify: unlisted-edge: an Echo, an Emit or a script error on a world that is Reconnecting can halt it; the halt then calls down on a Waiting world, which cancels the scheduled reconnect and records a second disconnect event. No scenario or Not covered entry names a halt on a world that is not connected.
- verify: All 19 tasks of apply.json are done, and the 12 verification runs passed. Every invariant of this batch (I1 to I7, I9, I10) has its Enforced path and its named test at head.
- verify: The scenarios that the MODIFIED span requirement keeps unchanged (stopped, connect_failed, closed) are covered by unchanged tests of crates/mu-cli/tests/telemetry.rs; they ran in the passed run of mise run check, whose test task is cargo nextest run --workspace --locked.
- verify: a_halted_world_is_counted reads 10 failures after wait_state(Disconnected): down sets the state and then calls record_once in the same synchronous call, so on the current-thread runtime the tenth failure is counted before the test task resumes.
- verify: The docs of D7 for this batch hold: the telemetry guide has the row journal with ERROR, and the Telemetry decision page lists mu.journal.failures and mu.journal.halts with mu.world.
- verify: The halted_world fixture of the_journal_fails_for_30_seconds uses Backoff::new(1, 60, 0), where the default reconnect is 1 to 60 seconds with 30 attempts. The first reconnect wait is the same, and the halt bypasses the policy through Cause::reconnects, so the 60-second check still fails if a reconnect were scheduled.
- verify: The design says the next connect clears halted. At head the run loop clears it with Option::take before halt(), so a later Connect meets no halt state. The behaviour is the same.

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
| R-18 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-core/tests/portal.rs",799] | resolved | resolved in round 5 from fixed ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | the_journal_fails_for_30_seconds checks only that the WARN-level log contains the world and the cause. The warning of each failed try already holds both, so the test passes with the halt error removed. |
| R-19 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D4: One exponential wait, and the retry of a failed record"],"`down` becomes async, because it records the disconnect."] | resolved | resolved in round 5 from fixed ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  | scope? deviates-design 0.69 | D4 and task 2.2 make `down` async. At head `down` stays synchronous and records the disconnect through a new `record_once` with one try. The behaviour matches D4 (no retry), but design.md records no deviation. |
| R-20 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D4: One exponential wait, and the retry of a failed record"],"On `Err`, the session logs a warning on the first failure."] | resolved | resolved in round 5 from fixed ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | D4 logs a warning on the first failure only. The retry loop calls `append_failed`, which warns on every failed try, so a halt writes nine warnings before its error. |
| R-21 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A record that fails for 30 seconds disconnects the world"] | resolved | resolved in round 5 from fixed ab5dd1b7a43bd29a923e1b9e42d2c46c978fce7d | 4 |  |  | the requirement 'A record that fails for 30 seconds disconnects the world' is PARTIAL: The code logs the halt error and disconnects with no reconnect, but the only test of the error log passes on the per-try warnings alone (ver-1), so the THEN 'the log holds an error' is not proved. |
| R-22 | 6 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D2: One Subscription for every journal"],"`Portal::start` logs an error when it cannot subscribe at the start."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/306; reason: Design drift of D2 about the log of Portal::start, found by the implementation review of journal-seam, deferred with the suite review notes. |  |  |  | D2 says Portal::start logs an error when it cannot subscribe at the start. At head, Portal::start logs nothing when the open fails with a journal error: it hands the task no subscription, and only the task logs a warning, and only if its own open also fails. design.md records no deviation. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 69d5f7468fb49d96a452d031f9266a12d0fc5bad |
| crates/mu-cli/tests/journal.rs | ff1bc04985eeb12bd7b148dd52c482cb87fb41fc |
| crates/mu-cli/tests/source_rules.rs | 4a0344e30eb065e3de25c6dad674ac4761df0de9 |
| crates/mu-cli/tests/telemetry_engine.rs | 0dd6eef6879d6f12b49c401790c3daf3b1ed0477 |
| crates/mu-cli/tests/workspace_boundary.rs | 901e227c965811548cbcc0461d9506fd87681013 |
| crates/mu-core/Cargo.toml | e1ce8f3e98ea02498a451bcbb60ad3d31f4c1d82 |
| crates/mu-core/proptest-regressions/journal.txt | e289b5c55da3a3d6e6482964c7f6d3401cd5139c |
| crates/mu-core/src/connection.rs | baa0a15e9b5782aab281f315fe89fc7159fc7b22 |
| crates/mu-core/src/error.rs | 9c0db410312fa97ec7e2f9a3d7d7b296c0cc2c61 |
| crates/mu-core/src/journal.rs | a9a023f4f339bfe9920d2937745d086779d5c29f |
| crates/mu-core/src/journal/contract.rs | 7ec45ac9181accd34c0b517bcaf102ea8332d771 |
| crates/mu-core/src/journal/subscription.rs | 56cd195921ec7c67abf9109f2e4ecd956803dbab |
| crates/mu-core/src/lib.rs | 4a4de94bc2d419203e8d2bafc7e33753838e27d6 |
| crates/mu-core/src/portal.rs | 2ced9a2ab5f4b69958e4abedd6f2204e8c5a25c9 |
| crates/mu-core/src/session.rs | 0729dcdf3a3b5e6a3effa95f62fd3f41498ffd97 |
| crates/mu-core/src/world/mod.rs | dc515b3b2a3d84b15ee332a53125d630535e4565 |
| crates/mu-core/tests/portal.rs | bf7faa415006ca06cc0b06e0a57273ce551ca057 |
| crates/mu-core/tests/support/mod.rs | 4149873cc660b254187835f872bb27257ab41b68 |
| crates/mu-proto/proto/mu/v1/portal.proto | 73bcea5443bcd57ddfa9f71a00f05f6ad679e436 |
| crates/mu-server/src/convert.rs | 02740f24db78613d1fb6a5293e65b4ecc31487e3 |
| crates/mu-server/src/serve.rs | f93e37c068789d42abac9090f5f9b3de92206d74 |
| crates/mu-server/src/service.rs | c35cb69158193b4b5767d5c6c02273b95b0acbc5 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 57c48063f40d62b8d4a88fa3cc179dc40d09a8a7 |
| docs/src/content/docs/contributing/workspace.md | 4c257306783bcddc753e40594fb1bfe0f54fa199 |
| docs/src/content/docs/decisions/telemetry.md | e1c966dfcb7a87c0ef29dd5a6c2c56377afc1f9b |
| docs/src/content/docs/guides/telemetry.md | b8098360d3b2d3c81ecae669af27052e1418a1f5 |
| openspec/changes/journal-seam/.openspec.yaml | 329b13d1b0aee88a3bdc73e08e328117596edd62 |
| openspec/changes/journal-seam/clarify.md | 3f9bd41cddd1ae631f24e60e67abb86479f22c50 |
| openspec/changes/journal-seam/design.md | fd8b94cf31134676bfe88177128476fcd70b2c28 |
| openspec/changes/journal-seam/proposal.md | cb4732633fd7046f4ce0d6ff78f4ed263869376f |
| openspec/changes/journal-seam/specs/event-journal/spec.md | 28f98fd3380fe36e46ca39bd89008414add3688e |
| openspec/changes/journal-seam/specs/telemetry/spec.md | e2ed4b175e94641de77b3990cdc3acf36cafb476 |
| openspec/changes/journal-seam/specs/world-connection/spec.md | 4e4201e784e2050d7d387138d5111b01e790cba7 |
| openspec/changes/journal-seam/tasks.md | sha256:4b90a5c1caa6193e75b82a5739bfa90f4293e92f08d24fd864161d4e380b3f20 |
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
