---
verdict: approve
phase: plan
reviewed_at: 2026-12-05T01:43:32+00:00
head: 8774c377ce6f15899fa7ac0fd8038b198b59007c
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 01c3391fe9e7af8fd60b482e4617edb29e7e76b6 | 8a0d6ee5cb89627ce31d5a7d81ac50fd82045d02022be79ad46728fb83fd7edf | 62e90b7d18d0 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 8774c377ce6f15899fa7ac0fd8038b198b59007c | 6f2c187bf3a3b817684da06ca0c8194afc64cb47cb007219fe6dd4b2a107b009 | b50bcd572e48 | approve | 0 | 0 | 0 | 0 |  |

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
