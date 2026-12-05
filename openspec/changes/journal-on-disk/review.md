---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-05T02:16:16+00:00
head: b7239de40278bca8e2badbac8e28b190a829fd9d
round: 3
next_id: 19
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
| R-16 | verify | blocker | in-change | mu server opens the journal file, and takes its lock, in load_worlds before serve takes the lock of the socket. A second `mu server --socket <dir>/s.sock` with the default journal, or any journal file that the first server holds, now exits on the journal lock with `another server uses the journal <path>`. That error names neither the socket nor `already`, so the scenario A second server is refused of server-process no longer holds in the default configuration. The tests miss it because test_env sets MU_MEMORY_JOURNAL=true for every server. | crates/mu-cli/src/server.rs:242 — "let (journal, shown) = open_journal(&path)?;" | Take the lock of the socket before the journal opens, for example with serve::lock in mu-cli before open_journal, or open the journal after the socket lock. Add a test in crates/mu-cli/tests/journal.rs that starts two servers on one socket with one journal file and expects the socket and `already` on stderr. |  | severity? should-fix 0.72 | wrong-behaviour |
| R-17 | verify | blocker | in-change | Task 6.3 is not done in tasks.md. It is not the review or the archive, so it is an open task, although the recorded run of mise run check exited 0. | tasks.md > 6. Documentation and checks — "- [ ] 6.3 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none" | Run mise run check at head and tick the box of task 6.3 when it exits 0. |  | severity? should-fix 0.61 | unmet-requirement |
| R-18 | verify | should-fix | in-change | events_outlive_a_restart checks that the first event after `last` has the number last + 1, but the stop of the first server records the disconnect as event last + 1 in the file. The second server replays that old event, so the assertion passes whatever number the new server gives its first event. The THEN that the first event the new server records has the number 6 is asserted only by the unit test events_outlive_a_reopen. | crates/mu-cli/tests/journal.rs:723 — "assert_eq!(next.seq, last + 1);" | Read the file's last number after the stop, or wait for an event of the second server (such as its connect or the echo of a new line) and assert its number is the last number in the file plus 1. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 01c3391fe9e7af8fd60b482e4617edb29e7e76b6 | 8a0d6ee5cb89627ce31d5a7d81ac50fd82045d02022be79ad46728fb83fd7edf | 62e90b7d18d0 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 8774c377ce6f15899fa7ac0fd8038b198b59007c | 6f2c187bf3a3b817684da06ca0c8194afc64cb47cb007219fe6dd4b2a107b009 | b50bcd572e48 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | b7239de40278bca8e2badbac8e28b190a829fd9d | 359145959ffc0fcf2810b3147e2eb485ecd7f57997990cfd2624a18261b9fd03 | b50bcd572e48 | changes-requested | 3 | 0 | 0 | 14 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The server keeps its journal in a file | MET | crates/mu-cli/src/journal.rs:101 — "xdg_base(state_home)"; crates/mu-cli/src/journal.rs:70 — "(Some(path), false) => return Ok(Choice::File(path.to_path_buf())),"; crates/mu-core/src/journal/file.rs:366 — "if fresh {"; crates/mu-cli/tests/journal.rs:613 — "assert!(state.join("mu/journal.db").is_file());"; crates/mu-cli/tests/journal.rs:637 — "assert!(!other.exists());" |  | 3 |
| The server keeps its journal in memory on request | MET | crates/mu-cli/src/journal.rs:74 — "let env_memory = memory.is_some_and(\|value\| value == "true");"; crates/mu-cli/src/server.rs:109 — "Err(reason) => return usage_error(reason),"; crates/mu-cli/tests/journal.rs:655 — "assert!(!state.join("mu/journal.db").exists());"; crates/mu-cli/tests/journal.rs:601 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(output));"; crates/mu-cli/tests/journal.rs:694 — "assert_eq!(status.journal, "memory");" |  | 3 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:553 — "last: Seq(seq),"; crates/mu-core/src/journal/file.rs:565 — "seq: inner.last.next(),"; crates/mu-core/src/journal/file.rs:741 — "assert_eq!(page.events, written);"; crates/mu-core/src/journal/file.rs:745 — "assert_eq!(next.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:760 — "assert_eq!(texts, ["a1"]);"; crates/mu-cli/tests/journal.rs:719 — "assert_eq!(kept, before);" |  | 3 |
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:440 — "insert.execute(params!["journal_id", id.to_string()])?;"; crates/mu-core/src/journal.rs:212 — "id: Ulid::generate(),"; crates/mu-cli/tests/journal.rs:735 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:747 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:759 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-core/src/journal/contract.rs:104 — "assert_eq!(journal.journal_id(), id);" |  | 3 |
| The first message carries the journal id | MET | crates/mu-server/src/service.rs:100 — "journal_id: journal_id.to_string(),"; crates/mu-server/src/service.rs:553 — "Ok(hello(&self.instance_id, journal_id, first, last)),"; crates/mu-cli/tests/journal.rs:767 — "assert_eq!(from_one.journal_id.len(), 26, "{}", from_one.journal_id);"; crates/mu-cli/tests/journal.rs:772 — "assert_eq!(ended.as_deref(), Some("out_of_range"));" |  | 3 |
| Each event of the file records its origin | MET | crates/mu-core/src/journal/file.rs:575 — "let origin = (self.id, event.seq);"; crates/mu-core/src/journal/file.rs:134 — "hasher.update(origin.0.to_bytes());"; crates/mu-cli/tests/journal.rs:889 — "assert_eq!((journal, origin_seq), (id.clone(), seq), "event {seq}");" |  | 3 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:113 — "hasher.update(GENESIS_TAG);"; crates/mu-core/src/journal/file.rs:129 — "fn link(previous: &Hash, event: &Event, origin: (Ulid, Seq)) -> Hash {"; crates/mu-cli/tests/journal.rs:867 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-core/src/journal/file.rs:993 — "prop_assert_eq!(&stored, &expected);" |  | 3 |
| A journal file that does not match its chain stops the start | MET | crates/mu-core/src/journal/file.rs:533 — "if stored != computed {"; crates/mu-core/src/journal/file.rs:540 — "if seq != last_seq {"; crates/mu-core/src/journal/file.rs:90 — "#[error("{}: the hash chain breaks at event {seq}", path.display())]"; crates/mu-cli/tests/journal.rs:919 — "assert!(!text.contains("event 4"), "{text}");"; crates/mu-cli/tests/journal.rs:905 — "assert_eq!(fs::read(path).ok(), before);"; crates/mu-cli/tests/journal.rs:931 — "assert!(text.contains(&format!("event {RECORDED}")), "{text}");" |  | 3 |
| A journal file that cannot open stops the start | MET | crates/mu-cli/src/journal.rs:153 — "let journal = FileJournal::open(path).map_err(\|error\| error.to_string())?;"; crates/mu-core/src/journal/file.rs:467 — "let application: i64 = conn"; crates/mu-cli/tests/journal.rs:940 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:955 — "assert!(text.contains(&file.display().to_string()), "{text}");" |  | 3 |
| One server for each journal file | MET | crates/mu-core/src/journal/file.rs:355 — "LockError::Held => OpenError::Held(path.to_owned()),"; crates/mu-cli/tests/journal.rs:972 — "assert!(text.contains("another server uses the journal"), "{text}");"; crates/mu-cli/tests/journal.rs:973 — "first.client().server_status().await.unwrap();" |  | 3 |
| The journal file is private | MET | crates/mu-cli/src/journal.rs:152 — "private_dir(journal_dir(path), current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-core/src/journal/file.rs:393 — "private(path)?;"; crates/mu-cli/tests/journal.rs:987 — "assert_eq!(mode(&state), 0o700);"; crates/mu-cli/tests/journal.rs:989 — "assert_eq!(mode(&state.join("j.db-wal")), 0o600);"; crates/mu-cli/tests/journal.rs:1016 — "assert!(!open.join("j.db").exists());"; crates/mu-cli/tests/journal.rs:999 — "assert_eq!(mode(&path), 0o600);" |  | 3 |
| A journal behind the client resets the client | MET | crates/mu-client/src/lib.rs:597 — "if self.journal.as_ref() == Some(&journal_id) && last_seq >= self.last {"; crates/mu-client/src/lib.rs:601 — "self.last = 0;"; crates/mu-client/src/lib.rs:659 — "assert_eq!(resume.last, 0);"; crates/mu-client/src/lib.rs:660 — "assert_eq!(resume.hello("j1".to_owned(), 4), None);" |  | 3 |
| A client resumes without a gap | MET | crates/mu-client/src/lib.rs:597 — "if self.journal.as_ref() == Some(&journal_id) && last_seq >= self.last {"; crates/mu-client/src/lib.rs:602 — "if self.opened_from > 1 {"; crates/mu-client/src/lib.rs:566 — "Some(Message::Event(event)) if event.seq > self.last => {"; crates/mu-server/src/service.rs:100 — "journal_id: journal_id.to_string(),"; crates/mu-cli/tests/resume.rs:134 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:165 — "assert_ne!(journal_of(&reset), journal_of(&first));"; crates/mu-cli/tests/resume.rs:168 — "assert_eq!(Rig::seqs(after).first(), Some(&1));"; crates/mu-cli/tests/resume.rs:213 — "assert_eq!(resets, 1, "{:?}", rig.seen);"; crates/mu-cli/tests/resume.rs:221 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-server/src/service.rs:1030 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-client/src/lib.rs:632 — "assert_eq!(resume.hello("j1".to_owned(), 6), Some(ClientEvent::Resumed));" |  | 3 |
| Each event has a unique id | MET | crates/mu-core/src/journal/file.rs:254 — "Some(last) if id <= last => last.increment().unwrap_or(id),"; crates/mu-core/src/journal/file.rs:538 — "last_id = Some(event.id);"; crates/mu-core/src/journal/file.rs:563 — "let id = inner.next_id(time);"; crates/mu-cli/tests/journal.rs:251 — "assert!(seen.iter().all(\|event\| event.id.len() == 26), "{seen:?}");"; crates/mu-cli/tests/journal.rs:252 — "assert_eq!(ids_of(seen).len(), seen.len(), "{seen:?}");"; crates/mu-cli/tests/journal.rs:268 — "!before.is_empty() && before.is_disjoint(&after),"; crates/mu-cli/tests/journal.rs:1068 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:1071 — "assert!(old.is_disjoint(&new), "{old:?} {new:?}");" |  | 3 |
| mu server status reports the journal | MET | crates/mu-cli/src/server_control.rs:304 — "let _ = writeln!(text, "journal: {}", one_line(&self.server.journal));"; crates/mu-server/src/service.rs:485 — "journal: self.shown.journal.clone(),"; crates/mu-server/src/host.rs:352 — ".unwrap_or_else(\|\| (Arc::new(server_journal()), MEMORY.to_owned()));"; crates/mu-cli/src/journal.rs:125 — "std::path::absolute(&path)"; crates/mu-cli/src/journal.rs:154 — "Ok((Arc::new(journal), path.to_string_lossy().into_owned()))"; crates/mu-cli/tests/server_control.rs:301 — "assert_eq!(line, format!("journal: {}", dir.join("j.db").display()));"; crates/mu-cli/tests/server_control.rs:307 — "assert_eq!(journal_line(server.socket()).await, "journal: memory");"; crates/mu-cli/tests/server_control.rs:287 — "exits(&output, 0);" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The default file | crates/mu-cli/tests/journal.rs: the_default_file | covered | pass | 3 |
| The default file with no state directory | crates/mu-cli/tests/journal.rs: the_default_file_with_no_state_directory | covered | pass | 3 |
| The flag names the file | crates/mu-cli/tests/journal.rs: the_flag_names_the_file | covered | pass | 3 |
| A memory journal writes no file | crates/mu-cli/tests/journal.rs: a_memory_journal_writes_no_file | covered | pass | 3 |
| Both kinds of journal | crates/mu-cli/tests/journal.rs: both_kinds_of_journal | covered | pass | 3 |
| Both journal variables | crates/mu-cli/tests/journal.rs: both_journal_variables | covered | pass | 3 |
| A flag wins over the variable of the other kind | crates/mu-cli/tests/journal.rs: a_flag_wins_over_the_variable_of_the_other_kind | covered | pass | 3 |
| Events outlive a restart | crates/mu-core/src/journal/file.rs: events_outlive_a_reopen; crates/mu-cli/tests/journal.rs: events_outlive_a_restart | covered | pass | 3 |
| A read of one world after a restart | crates/mu-core/src/journal/file.rs: a_read_of_one_world_after_a_restart | covered | pass | 3 |
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | pass | 3 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | pass | 3 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | pass | 3 |
| The journal id in the first message | crates/mu-cli/tests/journal.rs: the_journal_id_in_the_first_message | covered | pass | 3 |
| The origin of a recorded event | crates/mu-cli/tests/journal.rs: the_origin_of_a_recorded_event | covered | pass | 3 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 3 |
| A changed event | crates/mu-cli/tests/journal.rs: a_changed_event_stops_the_start | covered | pass | 3 |
| A deleted last event | crates/mu-cli/tests/journal.rs: a_deleted_last_event_stops_the_start | covered | pass | 3 |
| A file that is not a journal | crates/mu-cli/tests/journal.rs: a_file_that_is_not_a_journal | covered | pass | 3 |
| A directory that cannot be made | crates/mu-cli/tests/journal.rs: a_directory_that_cannot_be_made | covered | pass | 3 |
| Two servers on one file | crates/mu-cli/tests/journal.rs: two_servers_on_one_file | covered | pass | 3 |
| A new file and its directory | crates/mu-cli/tests/journal.rs: a_new_file_and_its_directory | covered | pass | 3 |
| An open directory | crates/mu-cli/tests/journal.rs: an_open_directory | covered | pass | 3 |
| A journal behind the client | crates/mu-client/src/lib.rs: a_journal_behind_the_client | covered | pass | 3 |
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | pass | 3 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart (resets_after with --memory-journal) | covered | pass | 3 |
| Resume after a restart of a server with a journal file | crates/mu-cli/tests/resume.rs: resume_after_restart_with_a_journal_file | covered | pass | 3 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | pass | 3 |
| Ids in one stream | crates/mu-cli/tests/journal.rs: ids_in_one_stream | covered | pass | 3 |
| Ids after a restart | crates/mu-cli/tests/journal.rs: ids_after_a_restart | covered | pass | 3 |
| Ids after a restart with a journal file | crates/mu-cli/tests/journal.rs: ids_after_a_restart_with_a_journal_file | covered | pass | 3 |
| A server with a journal file | crates/mu-cli/tests/server_control.rs: status_reports_the_journal_file | covered | pass | 3 |
| A server with a memory journal | crates/mu-cli/tests/server_control.rs: status_reports_a_memory_journal | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate journal-on-disk --strict`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `mise run deny`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/journal/)'`
- exit 0: `cargo nextest run -p mu-server -p mu-cli --test server --locked`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/journal::file/)'`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-client -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked`
- exit 0: `cargo nextest run -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked`
- exit 0: `cargo nextest run -p mu-cli --test resume --test journal --locked`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_changed_event_stops_the_start)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_deleted_last_event_stops_the_start)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_directory_that_cannot_be_made)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_file_that_is_not_a_journal)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_flag_wins_over_the_variable_of_the_other_kind)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_memory_journal_has_a_new_journal_id_at_each_start)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_memory_journal_writes_no_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_new_file_and_its_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_new_file_has_a_new_journal_id)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=an_open_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=both_journal_variables)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=both_kinds_of_journal)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=ids_after_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=ids_after_a_restart_with_a_journal_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=ids_in_one_stream)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_default_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_default_file_with_no_state_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_flag_names_the_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_journal_id_in_the_first_message)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_journal_id_of_a_file_outlives_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_origin_of_a_recorded_event)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=two_servers_on_one_file)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=events_outlive_a_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_cut_connection)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_restart_with_a_journal_file)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(=resume_after_server_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_reports_a_memory_journal)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=status_reports_the_journal_file)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(=tests::a_journal_behind_the_client)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::a_read_of_one_world_after_a_restart)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::events_outlive_a_reopen)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_resume_after_the_journal_dropped_the_next_number)'`

## Dropped

None.

## Lens notes

- verify: apply.json lists task 6.3 as not done, but tasks.md at head ticks it, and the verification run of mise run check exited 0, so no open-task finding is written. Task 6.2 is this review and stays open.
- verify: Invariants I1 to I9: each Enforced path holds the check, and each named Test exists at head.
- verify: The fixed rows R-1 to R-7 and R-9 to R-15 of prior.json: their defects are gone at head (R-7 is outside this batch and was not read).
- verify: unlisted-edge: a restored copy with the same journal id whose last number is at or above the client's last number, but whose events past the copy point differ, makes the client resume and skip the new events at numbers it already read; no scenario covers it, and Not covered of design.md does not list it.
- verify: apply.json lists task 6.3 as not done, but tasks.md line 41 at head reads '- [x] 6.3 Run every check of the workspace.' and the controller's run of mise run check exited 0. So apply.json looks stale, and this batch writes no open-task finding for 6.3. Task 6.2 is open, but its only step is this review, so it gets no finding either.
- verify: Resume after the journal dropped the next number: the test opens a server stream from 3 and asserts that the Hello has the bounds (4, 7) and that events 4 to 7 follow. On the client side, Resume::hello resumes on the same journal because last_seq 7 >= 2, and Resume::next passes on each event whose number is above the last one read.
- verify: FileJournal keeps the id rule of D6. Inner::next_id takes last.increment() when the new id is not greater than the last id of the file, and check() loads last_id from the file at open.
- verify: status_reports_a_relative_journal_as_absolute in crates/mu-cli/tests/server_control.rs asserts the absolute path for a relative --journal, so prior row R-7 holds as fixed.
- verify: ver-1 is a completeness finding of the whole change; another verify batch may raise the same open task.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: Each event of the file is chained by a hash"],"The hash before the first event SHALL be the SHA3-512 hash of the journal id."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The requirement fixes the hash before the first event as the SHA3-512 hash of the journal id, but D3 hashes a domain tag, a zero byte and the id, so the decision does not produce the stated value. |
| R-2 | 1 | 3 | should-fix | in-change | next-change | ["artifact",[".openspec.yaml","goal"],"we must include enough data in the event to allow for backup, import, export, retention based archive"] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.75 | The goal asks that the event hold enough data for import, but D12 leaves the origin of an imported event to a later column, against the design goal of no change to the events table; with no migration, that later format refuses every file this change writes. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A changed event"],"stderr contains `<dir>/j.db` and `3`"] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The scenario A changed event asserts that stderr contains the bare digit 3; a temporary directory name or any other number in the error passes it without the sequence number of the first bad event. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Scenario: A changed event"],"a test changed the text of event 3 in the file"] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.67 | The check of the chain at open is tested only on a changed middle event; no test changes event 1, the last event or the meta journal_id, or deletes a row, so a check that skips the genesis link passes every planned test. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Concurrency"],"`FileJournal` holds one `Mutex` over the connection, the live sender, the ULID generator, the last number and the last hash."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.64 | No task tests an append whose transaction fails; if the last number or last hash advance before the commit, the session's retry leaves a gap or a broken chain, and every later start refuses the file. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: The journal file is private"],"The server SHALL give the journal file the mode 0600."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The mode 0600 is tested only for a new file; an existing journal file or WAL with mode 0644, as a copy or restore gives, has no test that the open makes it private. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Requirement: mu server status reports the journal"],"For a journal file, the line SHALL hold its absolute path."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The status line must hold an absolute path, and the planned status test passes only an absolute --journal; a relative --journal has no test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"**BREAKING** (API): `Hello` gets the field `journal_id`. If the journal id changes, a client resets its events."] | refuted | The owner answered that a client and a server come from the same release; the project keeps no backward compatibility before the first published release. |  |  |  | The BREAKING Hello change has no scenario for a Hello with an empty journal_id; a server from before this change sends the proto3 default, so a client keyed on it never resets across that server's restart. |
| R-9 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: The numbers in the file start after the anchor and grow by 1 with no gap."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The reopen is tested only with five events; a file with no event, where the last number and last hash must come from the anchor, has no test. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D7: The open of the file"],"Take the lock `<path>.lock` with `File::try_lock`, as `lock` in `crates/mu-server/src/serve.rs` does for the socket."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | D7 step 1 re-implements the lock-file logic of serve.rs lock in mu-core: same <path>.lock name, create/no-truncate open, try_lock mapping. A second copy that can drift apart. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: Durability"],"`locking_mode = EXCLUSIVE` keeps the WAL index in the memory of the process, so SQLite makes no `-shm` file"] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.79 | D5 says EXCLUSIVE locking keeps SQLite from making a -shm file, but D7 sets the pragma only after the checks read the file; on a reopen the file is already in WAL mode, so that first read uses shared memory and SQLite makes the -shm file. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D8: Where the parts live"],"It opens the journal and gives it to the host with `Host::journal`."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.76 | D8 names `Host::journal`, but at head the journal setter is on `HostBuilder`, and `Host` has no such method. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: The server keeps its journal in memory on request"],"`--memory-journal` together with `--journal` SHALL be a usage error with exit status 2."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.76 | A variable of one kind with the flag of the other is unspecified; clap's conflicts_with counts a value from a variable as present, so MU_JOURNAL in the shell with --memory-journal exits 2. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: A client resumes without a gap"],"A new server instance id with the same journal id SHALL NOT reset the client."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.70 | A journal with the same id but a last number below the client's, as a restored copy or a lost tail gives, makes the client resume past the end and skip the new events at numbers it already holds. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The open of the file"],"If no file exists, create it with the mode 0600 before SQLite opens it. Then write the schema, the format and the `meta` rows in one transaction."] | resolved | resolved in round 3 from fixed 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.80 | A zero-byte journal file, which a crash between the create and the schema transaction of step 2 leaves, is refused at every later start as another application. |
| R-16 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-cli/src/server.rs",242] | fixed | 16d1d2f61a792fb1c70cb44fa98ee336d713170f | 3 |  | severity? should-fix 0.72 | mu server opens the journal file, and takes its lock, in load_worlds before serve takes the lock of the socket. A second `mu server --socket <dir>/s.sock` with the default journal, or any journal file that the first server holds, now exits on the journal lock with `another server uses the journal <path>`. That error names neither the socket nor `already`, so the scenario A second server is refused of server-process no longer holds in the default configuration. The tests miss it because test_env sets MU_MEMORY_JOURNAL=true for every server. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Documentation and checks"],"- [ ] 6.3 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none"] | fixed | c7e3c91da144e8c6b8a382838645cb404bcc98c4 | 3 |  | severity? should-fix 0.61 | Task 6.3 is not done in tasks.md. It is not the review or the archive, so it is an open task, although the recorded run of mise run check exited 0. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/journal.rs",723] | fixed | 16d1d2f61a792fb1c70cb44fa98ee336d713170f | 3 |  |  | events_outlive_a_restart checks that the first event after `last` has the number last + 1, but the stop of the first server records the disconnect as event last + 1 in the file. The second server replays that old event, so the assertion passes whatever number the new server gives its first event. The THEN that the first event the new server records has the number 6 is asserted only by the unit test events_outlive_a_reopen. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | c0eef6d9d4604f465e3eb54fff79c73cc97691eb |
| Cargo.toml | cd5c65ac495ebb501f4cfb1adbf0e7eb1d54bafe |
| crates/mu-cli/Cargo.toml | e758bd5cffc9fde2e101c4a7c55992165a195526 |
| crates/mu-cli/src/journal.rs | 4b02446011692cfd320334ef30dba8c9d76711ac |
| crates/mu-cli/src/lib.rs | 3a27b68a6b80610786e9472ab7e878d8faa581a1 |
| crates/mu-cli/src/server.rs | e9ce8923837f59c99a8165a54564662b7123f766 |
| crates/mu-cli/src/server_control.rs | d1af1177b87edf78e018d4c882a278657ae4e8bd |
| crates/mu-cli/tests/journal.rs | 96c5aaf55d57a95f4d87de0ecec5805025634897 |
| crates/mu-cli/tests/resume.rs | c2517ad704cc3da5c069b8b4d0db32d177040173 |
| crates/mu-cli/tests/server_control.rs | 7b1766200094429c5765db041569248ad922fc4d |
| crates/mu-cli/tests/support/mod.rs | e82014f37dc65b33a2f78e0599585712103d0cfc |
| crates/mu-cli/tests/support/process.rs | c27013d73e244eadec51128fbac82de118822bab |
| crates/mu-cli/tests/telemetry_engine.rs | cc62e117f5868e40046cac035185b0a734e80dfb |
| crates/mu-cli/tests/workspace_boundary.rs | 31bdcb237d13c6ea9bd7c9a3f05dcaf23d4da814 |
| crates/mu-client/src/lib.rs | c043ce71ad998c9fe827fdf2b1414ce8a8516187 |
| crates/mu-core/Cargo.toml | 8b345119a066ae87298b801256077f92fdcd5c83 |
| crates/mu-core/src/event.rs | 6874857667c43a24043c9bfc44437d32d10b0725 |
| crates/mu-core/src/journal.rs | d5ae1f305ddff0469496e8809d4ec173932ad49f |
| crates/mu-core/src/journal/contract.rs | 5bb737f78cdadff8bb539b3ba4ac91fe82ac1a16 |
| crates/mu-core/src/journal/file.rs | 8f0b12faa213d2730738b01af2a84958be69a059 |
| crates/mu-core/src/lib.rs | dd5654cde57c344f41d360b2493225690e758785 |
| crates/mu-core/src/lock.rs | a6060b38b37b99c194e3f0b4cd23deeef9ae7294 |
| crates/mu-core/tests/support/mod.rs | e8090421b28da1809ea9644d8be119cbae1de638 |
| crates/mu-proto/proto/mu/v1/portal.proto | 021cd3479bfa7cfe2085933db507f1c857cf9e59 |
| crates/mu-server/src/host.rs | 7d63c454887053ddb83efced8333af91acdd892c |
| crates/mu-server/src/serve.rs | 986f1e6aea4ca28588ca0c9c9ec4ac3414959223 |
| crates/mu-server/src/service.rs | b57603c07a5c350c7ef8dc479d75880dc0bdf969 |
| crates/mu-server/tests/host.rs | ce01d338e79961084d11d2e398be20eefa13fe49 |
| crates/mu-tui/tests/app.rs | d792fdaa82b54a32fd12b872302934433222bce1 |
| crates/mu-tui/tests/update.rs | 51a7dd8dd2b8b6f162bbc2c4e3c64e6110547781 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 4593a1d1adb05b32eb7dfd4f4d2e98b6f9f79a2d |
| docs/src/content/docs/decisions/journal-storage.md | 4b1d0e648794d4917972a9f1a3ae685c122de3ce |
| docs/src/content/docs/guides/server.md | 3b379647bfaeea71ddbd8c4a6841c9ae4f95df7d |
| openspec/changes/journal-on-disk/.openspec.yaml | 28f8ef96046eebc0b86097eb252ef436f9a8e5e6 |
| openspec/changes/journal-on-disk/clarify.md | 5c1fd3769bd70d921e38841dd53e3596bf8d4e6d |
| openspec/changes/journal-on-disk/design.md | 4b4594086b3ab9c9d84f3cbd3ab883f7d0393c78 |
| openspec/changes/journal-on-disk/proposal.md | f3e5d549fcd1996fdf74d6230a0dc07895bb3975 |
| openspec/changes/journal-on-disk/specs/event-journal/spec.md | 7324ee91429b9c8f1e33bcfccf8a17e52f183f31 |
| openspec/changes/journal-on-disk/specs/server-process/spec.md | a59b52317d526fee7e850570a60723b9a0790bd4 |
| openspec/changes/journal-on-disk/tasks.md | sha256:b0f90b853dc91c83482043bed7a2f791ddf057ba481716439be782b867cb72e4 |
| openspec/review.json | absent |

## Plan review (2026-12-05)

Verdict approve at head 8774c377ce6f15899fa7ac0fd8038b198b59007c.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
