---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-05T14:03:38+00:00
head: 0ef9f119dcc649e04166222a3f171f81a34a05e9
round: 7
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
| R-21 | verify | blocker | in-change | the requirement 'The journal file is private' is PARTIAL: The code and the test hold the evident intent, but the scenario A new file and its directory contradicts itself: its GIVEN and THEN name <dir>/data, and its WHEN gives --journal-file <dir>/state/j.db, so <dir>/data never exists and the THEN that its mode is 0700 cannot hold. The test asserts the mode of <dir>/state. The fix is in the spec: write <dir>/state in the GIVEN and the THEN. The scenario An open directory holds. | review > requirement — "The journal file is private" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | should-fix | in-change | covered row 'Resume after a restart of the server' has no verification run | review > not-run — "Resume after a restart of the server" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-20 | should-fix | accepted | No code defect: the controller ran only the first of the two tests that the row names. resume_after_clean_end exited 0 at head 0ef9f11 after the merge, and round 8 runs it again. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 01c3391fe9e7af8fd60b482e4617edb29e7e76b6 | 8a0d6ee5cb89627ce31d5a7d81ac50fd82045d02022be79ad46728fb83fd7edf | 62e90b7d18d0 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 8774c377ce6f15899fa7ac0fd8038b198b59007c | 6f2c187bf3a3b817684da06ca0c8194afc64cb47cb007219fe6dd4b2a107b009 | b50bcd572e48 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | b7239de40278bca8e2badbac8e28b190a829fd9d | 359145959ffc0fcf2810b3147e2eb485ecd7f57997990cfd2624a18261b9fd03 | b50bcd572e48 | changes-requested | 3 | 0 | 0 | 14 |  |
| 4 | implementation | retry | 71978dceb7a3d8c6dabfb33c7654ca0cc60ae6ca | 359145959ffc0fcf2810b3147e2eb485ecd7f57997990cfd2624a18261b9fd03 | b50bcd572e48 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | 96886e9feaab8a927849a2bd162be030129418a4 | a949ca7ea9fdde0ba64d507036a2f8d62087a44b7c2bc5653ffac20ae692a0fb | ebdd72e34974 | approve-with-notes | 1 | 0 | 0 | 0 |  |
| 6 | implementation | pass | e159e07c31ec72976c33ad8d17d3c654be71aa32 | a949ca7ea9fdde0ba64d507036a2f8d62087a44b7c2bc5653ffac20ae692a0fb | ebdd72e34974 | approve | 0 | 0 | 0 | 1 |  |
| 7 | implementation | pass | 0ef9f119dcc649e04166222a3f171f81a34a05e9 | 8c8e3d523ee71d317fc18283fe65851da40140824375e052aa1410bcb82b4ff2 | 60f685f42e06 | changes-requested | 2 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The server keeps its journal in a file | MET | crates/mu-cli/src/journal.rs:78 — "xdg_base(data_home)"; crates/mu-cli/src/journal.rs:80 — ".or_else(\|\| xdg_base(home).map(\|home\| home.join(".local").join("share").join("mu")))"; crates/mu-cli/tests/journal.rs:611 — "assert!(data.join("mu/journal.db").is_file());"; crates/mu-cli/tests/journal.rs:623 — "assert!(home.join(".local/share/mu/journal.db").is_file());"; crates/mu-cli/tests/journal.rs:635 — "assert!(!other.exists());" |  | 7 |
| The server keeps its journal in memory on request | MET | crates/mu-cli/src/journal.rs:65 — "(JournalKind::Memory, Some(_)) => Err(FILE_WITH_MEMORY),"; crates/mu-cli/src/server.rs:109 — "Err(reason) => return usage_error(reason),"; crates/mu-cli/tests/journal.rs:654 — "assert!(!data.join("mu/journal.db").exists());"; crates/mu-cli/tests/journal.rs:602 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(output));" |  | 7 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:565 — "seq: inner.last.next(),"; crates/mu-core/src/journal/file.rs:553 — "last: Seq(seq),"; crates/mu-cli/tests/journal.rs:712 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:716 — "assert_eq!(next.seq, last + 1);"; crates/mu-core/src/journal/file.rs:745 — "assert_eq!(next.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:760 — "assert_eq!(texts, ["a1"]);" |  | 7 |
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:440 — "insert.execute(params!["journal_id", id.to_string()])?;"; crates/mu-core/src/journal.rs:212 — "id: Ulid::generate(),"; crates/mu-cli/tests/journal.rs:729 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:741 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:761 — "assert_ne!(after.journal_id, before.journal_id);" |  | 7 |
| The first message carries the journal id | MET | crates/mu-server/src/service.rs:100 — "journal_id: journal_id.to_string(),"; crates/mu-server/src/service.rs:553 — "Ok(hello(&self.instance_id, journal_id, first, last)),"; crates/mu-cli/tests/journal.rs:773 — "assert_eq!(past_end.journal_id, from_one.journal_id);"; crates/mu-cli/tests/journal.rs:774 — "assert_eq!(ended.as_deref(), Some("out_of_range"));" |  | 7 |
| Each event of the file records its origin | MET | crates/mu-core/src/journal/file.rs:575 — "let origin = (self.id, event.seq);"; crates/mu-core/src/journal/file.rs:134 — "hasher.update(origin.0.to_bytes());"; crates/mu-cli/tests/journal.rs:891 — "assert_eq!((journal, origin_seq), (id.clone(), seq), "event {seq}");" |  | 7 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:113 — "hasher.update(GENESIS_TAG);"; crates/mu-core/src/journal/file.rs:131 — "hasher.update(previous);"; crates/mu-cli/tests/journal.rs:856 — "let mut genesis = b"mu-journal-v1\\0".to_vec();"; crates/mu-cli/tests/journal.rs:869 — "assert_eq!(stored, computed, "event {count}");" |  | 7 |
| A journal file that does not match its chain stops the start | MET | crates/mu-core/src/journal/file.rs:533 — "if stored != computed {"; crates/mu-core/src/journal/file.rs:541 — "return Err(chain(seq.min(last_seq) + 1));"; crates/mu-cli/tests/journal.rs:907 — "assert_eq!(fs::read(path).ok(), before);"; crates/mu-cli/tests/journal.rs:921 — "assert!(!text.contains("event 4"), "{text}");"; crates/mu-cli/tests/journal.rs:933 — "assert!(text.contains(&format!("event {RECORDED}")), "{text}");" |  | 7 |
| A journal file that cannot open stops the start | MET | crates/mu-core/src/journal/file.rs:470 — "if application != APPLICATION_ID {"; crates/mu-cli/src/journal.rs:129 — "private_dir(journal_dir(path), current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/tests/journal.rs:942 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:957 — "assert!(text.contains(&file.display().to_string()), "{text}");" |  | 7 |
| One server for each journal file | MET | crates/mu-core/src/journal/file.rs:355 — "LockError::Held => OpenError::Held(path.to_owned()),"; crates/mu-cli/tests/journal.rs:974 — "assert!(text.contains("another server uses the journal"), "{text}");"; crates/mu-cli/tests/journal.rs:975 — "first.client().server_status().await.unwrap();" |  | 7 |
| The journal file is private | PARTIAL | specs/event-journal/spec.md > Scenario: A new file and its directory — "**THEN** the mode of `<dir>/data` is 0700 and the mode of `<dir>/state/j.db` is 0600"; crates/mu-core/src/journal/file.rs:393 — "private(path)?;"; crates/mu-cli/src/socket.rs:130 — ".mode(0o700)"; crates/mu-cli/tests/journal.rs:989 — "assert_eq!(mode(&state), 0o700);"; crates/mu-cli/tests/journal.rs:1018 — "assert!(!open.join("j.db").exists());" | The code and the test hold the evident intent, but the scenario A new file and its directory contradicts itself: its GIVEN and THEN name <dir>/data, and its WHEN gives --journal-file <dir>/state/j.db, so <dir>/data never exists and the THEN that its mode is 0700 cannot hold. The test asserts the mode of <dir>/state. The fix is in the spec: write <dir>/state in the GIVEN and the THEN. The scenario An open directory holds. | 7 |
| A journal behind the client resets the client | MET | crates/mu-client/src/lib.rs:597 — "if self.journal.as_ref() == Some(&journal_id) && last_seq >= self.last {"; crates/mu-client/src/lib.rs:601 — "self.last = 0;"; crates/mu-client/src/lib.rs:659 — "assert_eq!(resume.last, 0);"; crates/mu-client/src/lib.rs:660 — "assert_eq!(resume.hello("j1".to_owned(), 4), None);" |  | 7 |
| A client resumes without a gap | MET | crates/mu-client/src/lib.rs:597 — "if self.journal.as_ref() == Some(&journal_id) && last_seq >= self.last {"; crates/mu-client/src/lib.rs:602 — "if self.opened_from > 1 {"; crates/mu-server/src/service.rs:100 — "journal_id: journal_id.to_string(),"; crates/mu-cli/tests/resume.rs:166 — "assert_ne!(journal_of(&reset), journal_of(&first));"; crates/mu-cli/tests/resume.rs:214 — "assert_eq!(resets, 1, "{:?}", rig.seen);"; crates/mu-cli/tests/resume.rs:222 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-server/src/service.rs:1030 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));"; crates/mu-client/src/lib.rs:632 — "assert_eq!(resume.hello("j1".to_owned(), 6), Some(ClientEvent::Resumed));" |  | 7 |
| Each event has a unique id | MET | crates/mu-core/src/journal/file.rs:254 — "Some(last) if id <= last => last.increment().unwrap_or(id),"; crates/mu-core/src/journal/file.rs:563 — "let id = inner.next_id(time);"; crates/mu-core/src/journal/file.rs:770 — "assert!(id > last.id, "{id} {}", last.id);"; crates/mu-cli/tests/journal.rs:252 — "assert_eq!(ids_of(seen).len(), seen.len(), "{seen:?}");"; crates/mu-cli/tests/journal.rs:268 — "!before.is_empty() && before.is_disjoint(&after),"; crates/mu-cli/tests/journal.rs:1070 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:1073 — "assert!(old.is_disjoint(&new), "{old:?} {new:?}");" |  | 7 |
| mu server status reports the journal | MET | crates/mu-cli/src/server_control.rs:304 — "let _ = writeln!(text, "journal: {}", one_line(&self.server.journal));"; crates/mu-server/src/service.rs:485 — "journal: self.shown.journal.clone(),"; crates/mu-server/src/host.rs:352 — ".unwrap_or_else(\|\| (Arc::new(server_journal()), MEMORY.to_owned()));"; crates/mu-cli/src/journal.rs:102 — "std::path::absolute(&path)"; crates/mu-cli/src/server.rs:250 — "builder = builder.journal(journal, shown);"; crates/mu-cli/tests/server_control.rs:301 — "assert_eq!(line, format!("journal: {}", dir.join("j.db").display()));"; crates/mu-cli/tests/server_control.rs:311 — "assert_eq!(journal_line(server.socket()).await, "journal: memory");"; crates/mu-cli/tests/server_control.rs:287 — "exits(&output, 0);"; crates/mu-cli/tests/server_control.rs:328 — "assert_eq!(line, format!("journal: {}", absolute.display()));" |  | 7 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The default file | crates/mu-cli/tests/journal.rs: the_default_file | covered | pass | 7 |
| The default file with no data directory | crates/mu-cli/tests/journal.rs: the_default_file_with_no_data_directory | covered | pass | 7 |
| The flag names the file | crates/mu-cli/tests/journal.rs: the_flag_names_the_file | covered | pass | 7 |
| A memory journal writes no file | crates/mu-cli/tests/journal.rs: a_memory_journal_writes_no_file | covered | pass | 7 |
| A journal file with a memory journal | crates/mu-cli/tests/journal.rs: a_journal_file_with_a_memory_journal | covered | pass | 7 |
| A journal file variable with a memory journal | crates/mu-cli/tests/journal.rs: a_journal_file_variable_with_a_memory_journal | covered | pass | 7 |
| Events outlive a restart | crates/mu-cli/tests/journal.rs: events_outlive_a_restart; crates/mu-core/src/journal/file.rs: events_outlive_a_reopen | covered | pass | 7 |
| A read of one world after a restart | crates/mu-core/src/journal/file.rs: a_read_of_one_world_after_a_restart | covered | pass | 7 |
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | pass | 7 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | pass | 7 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | pass | 7 |
| The journal id in the first message | crates/mu-cli/tests/journal.rs: the_journal_id_in_the_first_message; crates/mu-server/tests/host.rs: hello_carries_the_journal_id | covered | pass | 7 |
| The origin of a recorded event | crates/mu-cli/tests/journal.rs: the_origin_of_a_recorded_event | covered | pass | 7 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 7 |
| A changed event | crates/mu-cli/tests/journal.rs: a_changed_event_stops_the_start | covered | pass | 7 |
| A deleted last event | crates/mu-cli/tests/journal.rs: a_deleted_last_event_stops_the_start; crates/mu-core/src/journal/file.rs: a_deleted_last_row_is_refused | covered | pass | 7 |
| A file that is not a journal | crates/mu-cli/tests/journal.rs: a_file_that_is_not_a_journal | covered | pass | 7 |
| A directory that cannot be made | crates/mu-cli/tests/journal.rs: a_directory_that_cannot_be_made | covered | pass | 7 |
| Two servers on one file | crates/mu-cli/tests/journal.rs: two_servers_on_one_file | covered | pass | 7 |
| A new file and its directory | crates/mu-cli/tests/journal.rs: a_new_file_and_its_directory | partial | pass | 7 |
| An open directory | crates/mu-cli/tests/journal.rs: an_open_directory | covered | pass | 7 |
| A journal behind the client | crates/mu-client/src/lib.rs: a_journal_behind_the_client | covered | pass | 7 |
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | pass | 7 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart (resets_after with SIGKILL), also resume_after_clean_end | covered | not-run | 7 |
| Resume after a restart of a server with a journal file | crates/mu-cli/tests/resume.rs: resume_after_restart_with_a_journal_file | covered | pass | 7 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | pass | 7 |
| Ids in one stream | crates/mu-cli/tests/journal.rs: ids_in_one_stream | covered | pass | 7 |
| Ids after a restart | crates/mu-cli/tests/journal.rs: ids_after_a_restart | covered | pass | 7 |
| Ids after a restart with a journal file | crates/mu-cli/tests/journal.rs: ids_after_a_restart_with_a_journal_file | covered | pass | 7 |
| A server with a journal file | crates/mu-cli/tests/server_control.rs: status_reports_the_journal_file | covered | pass | 7 |
| A server with a memory journal | crates/mu-cli/tests/server_control.rs: status_reports_a_memory_journal | covered | pass | 7 |

### Not run

- Resume after a restart of the server: no verification run names also resume_after_clean_end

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
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_changed_event_stops_the_start$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_deleted_last_event_stops_the_start$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_directory_that_cannot_be_made$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_file_that_is_not_a_journal$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_journal_file_variable_with_a_memory_journal$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_journal_file_with_a_memory_journal$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_memory_journal_has_a_new_journal_id_at_each_start$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_memory_journal_writes_no_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_new_file_and_its_directory$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_new_file_has_a_new_journal_id$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)a_test_recomputes_the_chain$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)an_open_directory$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)events_outlive_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)ids_after_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)ids_after_a_restart_with_a_journal_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)ids_in_one_stream$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_default_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_default_file_with_no_data_directory$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_flag_names_the_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_journal_id_in_the_first_message$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_journal_id_of_a_file_outlives_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)the_origin_of_a_recorded_event$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(/(^|::)two_servers_on_one_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)resume_after_cut_connection$/)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)resume_after_restart_with_a_journal_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)resume_after_server_restart$/)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)status_reports_a_memory_journal$/)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)status_reports_the_journal_file$/)'`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_journal_behind_the_client$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_deleted_last_row_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_read_of_one_world_after_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)events_outlive_a_reopen$/)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_resume_after_the_journal_dropped_the_next_number$/)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(/(^|::)hello_carries_the_journal_id$/)'`
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_default_file_with_no_home)'`

## Dropped

None.

## Lens notes

- verify: Task 6.2 is open, and its only step is this review, so it is no open-task finding.
- verify: The end-to-end tests of Events outlive a restart, A test recomputes the chain and A deleted last event count six events, because the stop of a server records the disconnect as event 6. They assert the rule (last + 1, the last event) and not the literal numbers 6 and 5 of the scenarios. The unit tests events_outlive_a_reopen and a_deleted_last_row_is_refused assert the literal numbers on the journal.
- verify: Task 2.2 says each refusal test checks that the bytes of the file did not change, but a_held_lock_is_refused in crates/mu-core/src/journal/file.rs checks no bytes. The lock refusal comes before any access to the file, so no scenario depends on it.
- verify: Prior rows R-16, R-18 and R-19 were checked at head: the socket lock comes before the journal lock (crates/mu-cli/src/server.rs:248), events_outlive_a_restart asserts last + 1 and the connect kind, and the no-home error names --journal-file. Each defect is gone.
- verify: Task 6.2 is open, but its only step is this review, so it gets no open-task finding.
- verify: The unit tests a_new_instance_with_the_same_journal_resumes, a_new_journal_resets and a_journal_behind_the_client in crates/mu-client/src/lib.rs call Resume::hello directly; the end-to-end tests in resume.rs cover the same branches through the relay.
- verify: ids_after_a_reopen_sort_after_the_file in crates/mu-core/src/journal/file.rs fails if next_id ignores last_id, because a new generator fed an hour-earlier time gives an id below the last id of the file.
- verify: status_reports_a_relative_journal_as_absolute (server_control.rs line 315) also asserts the absolute path for a relative --journal-file, which closes the earlier row R-7; it ran in the recorded run of the whole server_control test file, which exited 0.
- verify: The unit test status_filters_control_characters in crates/mu-cli/src/server_control.rs now expects 7 lines instead of 6; the added journal line requires that change, and status_of_running_server in tests/server_control.rs is unchanged.
- verify: unlisted-edge: a journal path that is not UTF-8 is sent as path.to_string_lossy() in open_journal (crates/mu-cli/src/journal.rs line 131), so the status line shows replacement characters and not the exact path; the proto field is a string, and the config line has the same limit.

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
| R-16 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-cli/src/server.rs",242] | resolved | resolved in round 4 from fixed 16d1d2f61a792fb1c70cb44fa98ee336d713170f | 3 |  | severity? should-fix 0.72 | mu server opens the journal file, and takes its lock, in load_worlds before serve takes the lock of the socket. A second `mu server --socket <dir>/s.sock` with the default journal, or any journal file that the first server holds, now exits on the journal lock with `another server uses the journal <path>`. That error names neither the socket nor `already`, so the scenario A second server is refused of server-process no longer holds in the default configuration. The tests miss it because test_env sets MU_MEMORY_JOURNAL=true for every server. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Documentation and checks"],"- [ ] 6.3 Run every check of the workspace. Make sure that it passes. Verify with `mise run check`. Covers: none"] | resolved | resolved in round 4 from fixed c7e3c91da144e8c6b8a382838645cb404bcc98c4 | 3 |  | severity? should-fix 0.61 | Task 6.3 is not done in tasks.md. It is not the review or the archive, so it is an open task, although the recorded run of mise run check exited 0. |
| R-18 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/journal.rs",723] | resolved | resolved in round 4 from fixed 16d1d2f61a792fb1c70cb44fa98ee336d713170f | 3 |  |  | events_outlive_a_restart checks that the first event after `last` has the number last + 1, but the stop of the first server records the disconnect as event last + 1 in the file. The second server replays that old event, so the assertion passes whatever number the new server gives its first event. The THEN that the first event the new server records has the number 6 is asserted only by the unit test events_outlive_a_reopen. |
| R-19 | 5 | 6 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-cli/src/journal.rs",98] | resolved | resolved in round 6 from fixed 939b31ca29a39e1924289cf7ede9a2fb88625bdf | 5 |  |  | ver-1.1: The error for a default journal with no XDG_STATE_HOME and no HOME tells the user to give --journal, a flag that commit 673ddf3 removed. The flag is now --journal-file, so the advice that the error gives is refused by clap as an unknown argument.; ver-3.1: The error for a default journal file with no XDG_STATE_HOME and no HOME tells the user to give --journal, a flag that the rename to --journal-kind and --journal-file removed. A user who follows the hint gets a usage error with exit 2. |
| R-20 | 7 | 7 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Resume after a restart of the server"] | accepted | ticket: none; reason: No code defect: the controller ran only the first of the two tests that the row names. resume_after_clean_end exited 0 at head 0ef9f11 after the merge, and round 8 runs it again. |  |  |  | covered row 'Resume after a restart of the server' has no verification run |
| R-21 | 7 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The journal file is private"] | fixed | 53c8d967c256fe32f5a082a7b3593caccd6b12f8 | 7 |  |  | the requirement 'The journal file is private' is PARTIAL: The code and the test hold the evident intent, but the scenario A new file and its directory contradicts itself: its GIVEN and THEN name <dir>/data, and its WHEN gives --journal-file <dir>/state/j.db, so <dir>/data never exists and the THEN that its mode is 0700 cannot hold. The test asserts the mode of <dir>/state. The fix is in the spec: write <dir>/state in the GIVEN and the THEN. The scenario An open directory holds. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | c0eef6d9d4604f465e3eb54fff79c73cc97691eb |
| Cargo.toml | cd5c65ac495ebb501f4cfb1adbf0e7eb1d54bafe |
| crates/mu-cli/Cargo.toml | e758bd5cffc9fde2e101c4a7c55992165a195526 |
| crates/mu-cli/src/journal.rs | 71672d98cf0dada87d5fc928e3fceff8204714a5 |
| crates/mu-cli/src/lib.rs | 3a27b68a6b80610786e9472ab7e878d8faa581a1 |
| crates/mu-cli/src/server.rs | 4b2caee275323974b262b1269d1fa0236b7ef6c3 |
| crates/mu-cli/src/server_control.rs | d1af1177b87edf78e018d4c882a278657ae4e8bd |
| crates/mu-cli/tests/journal.rs | b542847fc06469942d5f242bfc099641ef9731a2 |
| crates/mu-cli/tests/resume.rs | 0f401639e6451ecefbd836ce005548253de09c4b |
| crates/mu-cli/tests/server_control.rs | 4dee8d3fa5afcd659e48d5431ca185fe7536e3b2 |
| crates/mu-cli/tests/support/mod.rs | e3b856a6f807ddaca90e8289e0349d722664da49 |
| crates/mu-cli/tests/support/process.rs | 0cda4a1359c2dae1fc23755619e25dd4e8d8817f |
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
| docs/src/content/docs/decisions/journal-storage.md | 141112d7ca2edf9f4f6c6a602406aed59afbb785 |
| docs/src/content/docs/guides/server.md | 0b13c371afd8b4ff560e0e9c17481c6881fbfb51 |
| openspec/changes/journal-on-disk/.openspec.yaml | 28f8ef96046eebc0b86097eb252ef436f9a8e5e6 |
| openspec/changes/journal-on-disk/clarify.md | 1086ecde5534df3d6d7b7c9cb41bfb36bb214ed4 |
| openspec/changes/journal-on-disk/design.md | 3aa2219bb6ad03d508c3121f1eb839f5f1d15559 |
| openspec/changes/journal-on-disk/proposal.md | 8ecafd2aab2855c6b37d047f06ea648ad92cc6dc |
| openspec/changes/journal-on-disk/specs/event-journal/spec.md | a76c41c89c60240714c4e36400e2d93fdbb27f87 |
| openspec/changes/journal-on-disk/specs/server-process/spec.md | 71bf48c9d4bfdc037557628f1007c321da328244 |
| openspec/changes/journal-on-disk/tasks.md | sha256:17ad886a6fab53aa0f22ff401b74d3fb7c95256d0d6d529fc83365dc73455964 |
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
