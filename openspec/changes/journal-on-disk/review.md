---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-05T00:52:05+00:00
head: 01c3391fe9e7af8fd60b482e4617edb29e7e76b6
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

- osr-plan-edges: Must a mu client of this release work against a mu server of an earlier release (a Hello with no journal_id), or is a matching release required? The answer decides ped-6.

## Intent

| item | source | requirements |
|---|---|---|
| Do the journal on disk (#57). | goal | The server keeps its journal in a file; The server keeps its journal in memory on request; The journal file keeps each event across a restart; A journal file that cannot open stops the start; One server for each journal file; The journal file is private; A client resumes without a gap; Each event has a unique id; mu server status reports the journal |
| Include enough data in the event to allow for backup, import, export and a retention-based archive. | goal | The journal file keeps each event across a restart; Each journal has a journal id; Each event of the file is chained by a hash |
| Account for other potential projections as well. | goal | The journal file keeps each event across a restart; Each event of the file is chained by a hash |
| Journal ids probably a ULID and/or a content-addressable hash. | goal | Each journal has a journal id; The first message carries the journal id |
| Lean into PQC hashing and crypto. | goal | Each event of the file is chained by a hash; A journal file that does not match its chain stops the start |
| A second implementation of the `Journal` trait keeps the events in one SQLite file. It runs the contract tests of the trait. | what-changes | The server keeps its journal in a file; The journal file keeps each event across a restart |
| `mu server` keeps its journal on disk by default, at `mu/journal.db` under the XDG state directory. `--journal <path>` and `MU_JOURNAL` name another file. `--memory-journal` and `MU_MEMORY_JOURNAL` keep the memory ring buffer of 100,000 events and write no file. | what-changes | The server keeps its journal in a file; The server keeps its journal in memory on request |
| A restart of the server keeps the sequence. The next event after a restart takes the number after the last event in the file. | what-changes | The journal file keeps each event across a restart; Each event has a unique id |
| Each journal has a journal id. The id is a ULID. At the creation of the file, the server makes the id and stores it in the file. A memory journal gets a new journal id at each start. | what-changes | Each journal has a journal id |
| BREAKING (API): `Hello` gets the field `journal_id`. If the journal id changes, a client resets its events. A new server instance id alone no longer resets them. | what-changes | The first message carries the journal id; A client resumes without a gap |
| Each event in the file carries a SHA3-512 hash of its fields and of the hash of the event before it. The first link of the chain is a hash of the journal id. | what-changes | Each event of the file is chained by a hash |
| At the open of the file, the server checks the chain. If the file cannot open, the chain does not match, or another server uses the file, the server refuses to start. | what-changes | A journal file that does not match its chain stops the start; A journal file that cannot open stops the start; One server for each journal file |
| The journal file has mode 0600, and the server makes its directory with mode 0700, because the file holds the text of play. | what-changes | The journal file is private |
| `mu server status` writes a line with the journal file, or `memory` for a memory journal. | what-changes | mu server status reports the journal |
| A new decision page records the engine, the hash and the plan for the projections that read the journal. | what-changes | Each event of the file is chained by a hash |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The requirement fixes the hash before the first event as the SHA3-512 hash of the journal id, but D3 hashes a domain tag, a zero byte and the id, so the decision does not produce the stated value. | specs/event-journal/spec.md > Requirement: Each event of the file is chained by a hash — "The hash before the first event SHALL be the SHA3-512 hash of the journal id." | Make the requirement and D3 state one genesis: reword the requirement to the hash of the tag, a zero byte and the 16 bytes of the journal id, as the decision page states it, or drop the tag from D3. |  |  | unmet-requirement |
| R-2 | plan-approach | should-fix | in-change | The goal asks that the event hold enough data for import, but D12 leaves the origin of an imported event to a later column, against the design goal of no change to the events table; with no migration, that later format refuses every file this change writes. | .openspec.yaml > goal — "we must include enough data in the event to allow for backup, import, export, retention based archive" | In D2, store the origin now (for example nullable origin journal id and origin sequence columns, or a side table keyed by seq that format 1 already creates), or state in D12 how the import change upgrades a format-1 file in place, and fix the design goal to match. |  | severity? blocker 0.75 | next-change |
| R-3 | plan-edges | should-fix | in-change | The scenario A changed event asserts that stderr contains the bare digit 3; a temporary directory name or any other number in the error passes it without the sequence number of the first bad event. | specs/event-journal/spec.md > Scenario: A changed event — "stderr contains `<dir>/j.db` and `3`" | In a_changed_event_stops_the_start in crates/mu-cli/tests/journal.rs, assert the delimited phrase that the error type writes for the number (for example `event 3`) and that stderr does not name event 4; in a_changed_row_is_refused in crates/mu-core/src/journal/file.rs, match the error variant and assert its sequence field is 3. Verify with `cargo nextest run -p mu-cli --test journal --locked`. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | The check of the chain at open is tested only on a changed middle event; no test changes event 1, the last event or the meta journal_id, or deletes a row, so a check that skips the genesis link passes every planned test. | specs/event-journal/spec.md > Scenario: A changed event — "a test changed the text of event 3 in the file" | In task 2.2 add to crates/mu-core/src/journal/file.rs: a_changed_first_row_is_refused (refused at 1), a_changed_last_row_is_refused (refused at 5), a_changed_journal_id_is_refused (UPDATE of meta journal_id, refused at 1) and a_deleted_row_is_refused (row 3 deleted, refused at 4). Each asserts the sequence number of the error and the unchanged bytes. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal::file/)'`. |  | severity? blocker 0.67 | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | No task tests an append whose transaction fails; if the last number or last hash advance before the commit, the session's retry leaves a gap or a broken chain, and every later start refuses the file. | design.md > D6: Concurrency — "`FileJournal` holds one `Mutex` over the connection, the live sender, the ULID generator, the last number and the last h" | State in D6 that the last number and last hash change only after the commit returns Ok. In task 2.2 add a_failed_append_keeps_the_chain to crates/mu-core/src/journal/file.rs: cap the file with `PRAGMA max_page_count` through a test hook, append until Err, lift the cap, append again, assert the number is last + 1, then drop and reopen and assert the open passes. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal::file/)'`. |  | severity? blocker 0.64 | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The mode 0600 is tested only for a new file; an existing journal file or WAL with mode 0644, as a copy or restore gives, has no test that the open makes it private. | specs/event-journal/spec.md > Requirement: The journal file is private — "The server SHALL give the journal file the mode 0600." | Add an_existing_file_becomes_private to task 5.2 in crates/mu-cli/tests/journal.rs: run and stop a server with --journal <dir>/j.db, chmod j.db to 0644, start again, and assert j.db and j.db-wal have mode 0600 while the server serves. Verify with `cargo nextest run -p mu-cli --test journal --locked`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The status line must hold an absolute path, and the planned status test passes only an absolute --journal; a relative --journal has no test. | specs/server-process/spec.md > Requirement: mu server status reports the journal — "For a journal file, the line SHALL hold its absolute path." | In task 4.1 make the shown journal text with shown_dir of crates/mu-cli/src/config.rs. In task 4.3 add status_reports_a_relative_journal_as_absolute to crates/mu-cli/tests/server_control.rs: start the server with current_dir <dir> and --journal j.db, and assert the journal line holds the canonical <dir>/j.db. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The BREAKING Hello change has no scenario for a Hello with an empty journal_id; a server from before this change sends the proto3 default, so a client keyed on it never resets across that server's restart. | proposal.md > What Changes — "**BREAKING** (API): `Hello` gets the field `journal_id`. If the journal id changes, a client resets its events." | Add a scenario to the modified requirement for a Hello with an empty journal_id (the client keys on instance_id as before), and a unit test a_hello_with_no_journal_id_resets_on_a_new_instance in crates/mu-client/src/lib.rs under task 3.2. Verify with `cargo nextest run -p mu-client --locked`. Or state in Not covered that a client needs a server of the same release. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | The reopen is tested only with five events; a file with no event, where the last number and last hash must come from the anchor, has no test. | design.md > Invariants — "I1: The numbers in the file start after the anchor and grow by 1 with no gap." | Add an_empty_file_reopens to task 2.2 in crates/mu-core/src/journal/file.rs: open, drop with no append, reopen, assert last() is Seq(0) and the same journal id, append and assert seq 1, then drop and reopen and assert the open passes. Verify with `cargo nextest run -p mu-core --lib --locked -E 'test(/journal::file/)'`. |  |  | wrong-behaviour |
| R-10 | plan-fit | should-fix | in-change | D7 step 1 re-implements the lock-file logic of serve.rs lock in mu-core: same <path>.lock name, create/no-truncate open, try_lock mapping. A second copy that can drift apart. | design.md > D7: The open of the file — "Take the lock `<path>.lock` with `File::try_lock`, as `lock` in `crates/mu-server/src/serve.rs` does for the socket." | Name one shared lock helper in mu-core (path + try_lock, error as WouldBlock vs Io). Have serve::lock and FileJournal::open both call it, and say so in Reuse. Reuse says only 'follows'. |  |  | drift |
| R-11 | plan-approach | suggestion | in-change | D5 says EXCLUSIVE locking keeps SQLite from making a -shm file, but D7 sets the pragma only after the checks read the file; on a reopen the file is already in WAL mode, so that first read uses shared memory and SQLite makes the -shm file. | design.md > D5: Durability — "`locking_mode = EXCLUSIVE` keeps the WAL index in the memory of the process, so SQLite makes no `-shm` file" | Set `locking_mode = EXCLUSIVE` right after the open in step 3, before the first read, since it writes nothing, and keep `journal_mode = WAL` after the checks; or drop the claim of no -shm file. |  | severity? should-fix 0.79 |  |
| R-12 | plan-approach | suggestion | in-change | D8 names `Host::journal`, but at head the journal setter is on `HostBuilder`, and `Host` has no such method. | design.md > D8: Where the parts live — "It opens the journal and gives it to the host with `Host::journal`." | Write `HostBuilder::journal` in D8. |  | severity? blocker 0.76 |  |
| R-13 | plan-edges | suggestion | in-change | A variable of one kind with the flag of the other is unspecified; clap's conflicts_with counts a value from a variable as present, so MU_JOURNAL in the shell with --memory-journal exits 2. | specs/event-journal/spec.md > Requirement: The server keeps its journal in memory on request — "`--memory-journal` together with `--journal` SHALL be a usage error with exit status 2." | State in the requirement which of MU_JOURNAL, MU_MEMORY_JOURNAL and the two flags wins, and add a_flag_beats_the_variable_of_the_other_kind to crates/mu-cli/tests/journal.rs for MU_JOURNAL with --memory-journal and MU_MEMORY_JOURNAL=true with --journal. |  | severity? should-fix 0.76 |  |
| R-14 | plan-edges | suggestion | in-change | A journal with the same id but a last number below the client's, as a restored copy or a lost tail gives, makes the client resume past the end and skip the new events at numbers it already holds. | specs/event-journal/spec.md > Requirement: A client resumes without a gap — "A new server instance id with the same journal id SHALL NOT reset the client." | Reset the client when Hello.last_seq is below its last number with the same journal id, with a unit test a_journal_behind_the_client_resets in crates/mu-client/src/lib.rs; or list the case in Not covered of design.md. |  | severity? should-fix 0.70 |  |
| R-15 | plan-edges | suggestion | in-change | A zero-byte journal file, which a crash between the create and the schema transaction of step 2 leaves, is refused at every later start as another application. | design.md > D7: The open of the file — "If no file exists, create it with the mode 0600 before SQLite opens it. Then write the schema, the format and the `meta`" | Under the lock, treat a zero-byte file as new, and test it with an_empty_file_is_set_up in crates/mu-core/src/journal/file.rs; or list the zero-byte file in Not covered of design.md. |  | severity? should-fix 0.80 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 01c3391fe9e7af8fd60b482e4617edb29e7e76b6 | 8a0d6ee5cb89627ce31d5a7d81ac50fd82045d02022be79ad46728fb83fd7edf | 62e90b7d18d0 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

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

- plan-approach: proposal.md Impact says mu-proto adds the field journal_id to GetServerStatusResponse and service.rs sends journal_id in GetServerStatus, while D9 adds `string journal = 6` (the path or memory) and no journal_id there. The requirements follow D9; the Impact list should match it.
- plan-approach: Checked at head and found to hold: the Hello and GetServerStatusResponse field numbers of D9 are free, `lock` in serve.rs uses `File::try_lock`, `private_dir` refuses a non-directory and an open or foreign directory, `xdg_base` treats empty and relative values as unset, `shown_dir` makes the path absolute, mu-core cannot depend on mu-proto, and the session retries a failed append up to RETRY_TOTAL.
- plan-approach: Adding `journal_id` to the `Journal` trait also touches the test impls in crates/mu-cli/tests/telemetry_engine.rs, crates/mu-core/tests/support/mod.rs and crates/mu-server/src/service.rs; tasks 1.2 and 4.2 run those suites, so they surface it.
- plan-edges: I1: The numbers in the file start after the anchor and grow by 1 with no gap \| enforced at crates/mu-core/src/journal/file.rs (planned) \| boundary test sequence_has_no_gap (contract), no empty-file reopen (ped-7), no failed append (ped-3)
- plan-edges: I2: The stored hash of each event equals the D3 hash \| enforced at file.rs open check (planned) \| boundary test chain_holds_for_any_events and a_test_recomputes_the_chain; refusal only at a middle event (ped-2)
- plan-edges: I3: A refused open does not change the file bytes \| enforced at the order of D7 \| boundary test a_changed_event_stops_the_start, a_file_that_is_not_a_journal
- plan-edges: I4: The file never holds a password \| enforced at the mask in crates/mu-core/src/session.rs before append \| boundary test the_file_never_holds_the_password
- plan-edges: I5: Ids sort in the order of seq, also after a restart \| enforced at D6 in file.rs \| boundary test ids_sort_in_the_order_of_seq, ids_after_a_reopen_sort_after_the_file (earlier clock)
- plan-edges: I6: One process at a time opens a journal file \| enforced at the <path>.lock of D7, like lock in crates/mu-server/src/serve.rs \| boundary test two_servers_on_one_file, a_held_lock_is_refused
- plan-edges: I7: The journal file and its WAL have mode 0600 \| enforced at D7 step 5 \| boundary test a_new_file_and_its_directory; no existing-file test (ped-4)
- plan-edges: I8: The journal id of a file does not change \| enforced at the meta row \| boundary test journal_id_is_stable, the_journal_id_of_a_file_outlives_a_restart
- plan-edges: I9: A stream name holds no space, so the join by one space round-trips \| enforced at StreamName/BlockId in crates/mu-config/src/stream.rs, 1 to 8 names \| boundary test existing mu-config stream tests
- plan-edges: I10: The journal directory is owned by the user and gives no group or other access \| enforced at private_dir/checked_dir in crates/mu-cli/src/socket.rs \| boundary test private_dir_refuses_group_access, private_dir_refuses_another_owner, an_open_directory
- plan-edges: I11: An empty or relative XDG_STATE_HOME or HOME counts as unset \| enforced at xdg_base in crates/mu-cli/src/env_path.rs \| boundary test relative_base_is_none, the_default_file_with_no_state_directory
- plan-edges: I12: The status line holds an absolute path \| enforced at none named (shown_dir is the existing helper) \| boundary test none for a relative path (ped-5)
- plan-edges: No probe ran: the enforcement points of this change do not exist yet, and the existing ones (private_dir, xdg_base) have unit tests on their edges.
- plan-edges: Past 10 findings, dropped at suggestion rank: property-candidate, extend chain_holds_for_any_events (proptest, as operations() in crates/mu-core/src/journal/contract.rs) to drop and reopen the journal and compare every field read back, so a lossy column (text with NUL, depth 255, 8 streams) fails before a later start refuses the file; unlisted-edge, deleting the last rows passes the check of D7 although D3 says a deleted row breaks the chain, and the next append reuses the number.
- plan-edges: D5 says locking_mode EXCLUSIVE keeps SQLite from making a -shm file, but D7 sets it after the reads of steps 3 and 4, so a reopen of a WAL file first reads in normal locking mode; task 0.2 reads that SQLite page and should settle the order. No test asserts the absence of j.db-shm.
- plan-edges: The spec says the genesis is the SHA3-512 hash of the journal id; D3 hashes a domain prefix, a zero byte and the id. a_test_recomputes_the_chain follows one of them.
- plan-fit: Other Reuse rows (xdg_base, private_dir, shown_dir, journal_contract!, MemoryJournal shape) point at fitting patterns. sha3 is a new crate beside the existing sha2, and D3 gives the owner's reason.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: Each event of the file is chained by a hash"],"The hash before the first event SHALL be the SHA3-512 hash of the journal id."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The requirement fixes the hash before the first event as the SHA3-512 hash of the journal id, but D3 hashes a domain tag, a zero byte and the id, so the decision does not produce the stated value. |
| R-2 | 1 | 1 | should-fix | in-change | next-change | ["artifact",[".openspec.yaml","goal"],"we must include enough data in the event to allow for backup, import, export, retention based archive"] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.75 | The goal asks that the event hold enough data for import, but D12 leaves the origin of an imported event to a later column, against the design goal of no change to the events table; with no migration, that later format refuses every file this change writes. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A changed event"],"stderr contains `<dir>/j.db` and `3`"] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The scenario A changed event asserts that stderr contains the bare digit 3; a temporary directory name or any other number in the error passes it without the sequence number of the first bad event. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Scenario: A changed event"],"a test changed the text of event 3 in the file"] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.67 | The check of the chain at open is tested only on a changed middle event; no test changes event 1, the last event or the meta journal_id, or deletes a row, so a check that skips the genesis link passes every planned test. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Concurrency"],"`FileJournal` holds one `Mutex` over the connection, the live sender, the ULID generator, the last number and the last hash."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.64 | No task tests an append whose transaction fails; if the last number or last hash advance before the commit, the session's retry leaves a gap or a broken chain, and every later start refuses the file. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: The journal file is private"],"The server SHALL give the journal file the mode 0600."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The mode 0600 is tested only for a new file; an existing journal file or WAL with mode 0644, as a copy or restore gives, has no test that the open makes it private. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/server-process/spec.md","Requirement: mu server status reports the journal"],"For a journal file, the line SHALL hold its absolute path."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The status line must hold an absolute path, and the planned status test passes only an absolute --journal; a relative --journal has no test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"**BREAKING** (API): `Hello` gets the field `journal_id`. If the journal id changes, a client resets its events."] | refuted | The owner answered that a client and a server come from the same release; the project keeps no backward compatibility before the first published release. |  |  |  | The BREAKING Hello change has no scenario for a Hello with an empty journal_id; a server from before this change sends the proto3 default, so a client keyed on it never resets across that server's restart. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: The numbers in the file start after the anchor and grow by 1 with no gap."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | The reopen is tested only with five events; a file with no event, where the last number and last hash must come from the anchor, has no test. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D7: The open of the file"],"Take the lock `<path>.lock` with `File::try_lock`, as `lock` in `crates/mu-server/src/serve.rs` does for the socket."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  |  | D7 step 1 re-implements the lock-file logic of serve.rs lock in mu-core: same <path>.lock name, create/no-truncate open, try_lock mapping. A second copy that can drift apart. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Durability"],"`locking_mode = EXCLUSIVE` keeps the WAL index in the memory of the process, so SQLite makes no `-shm` file"] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.79 | D5 says EXCLUSIVE locking keeps SQLite from making a -shm file, but D7 sets the pragma only after the checks read the file; on a reopen the file is already in WAL mode, so that first read uses shared memory and SQLite makes the -shm file. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D8: Where the parts live"],"It opens the journal and gives it to the host with `Host::journal`."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? blocker 0.76 | D8 names `Host::journal`, but at head the journal setter is on `HostBuilder`, and `Host` has no such method. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: The server keeps its journal in memory on request"],"`--memory-journal` together with `--journal` SHALL be a usage error with exit status 2."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.76 | A variable of one kind with the flag of the other is unspecified; clap's conflicts_with counts a value from a variable as present, so MU_JOURNAL in the shell with --memory-journal exits 2. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/event-journal/spec.md","Requirement: A client resumes without a gap"],"A new server instance id with the same journal id SHALL NOT reset the client."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.70 | A journal with the same id but a last number below the client's, as a restored copy or a lost tail gives, makes the client resume past the end and skip the new events at numbers it already holds. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The open of the file"],"If no file exists, create it with the mode 0600 before SQLite opens it. Then write the schema, the format and the `meta` rows in one transaction."] | fixed | 8b5876897bf284ede2f908b1183ffb029cc8aa8a | 1 |  | severity? should-fix 0.80 | A zero-byte journal file, which a crash between the create and the schema transaction of step 2 leaves, is refused at every later start as another application. |
