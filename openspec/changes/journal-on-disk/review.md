---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-05T19:54:26+00:00
head: ddf05cb9a7dcb878f95f65bf2b9c39a2899ad10c
round: 9
next_id: 64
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
| R-63 | verify | blocker | in-change | the requirement 'The client follows the list of the worlds after a reload' is PARTIAL: The code produces each THEN, and A new world appears and A change during a list are asserted. But the only test of A resume asks for the list passes with the count from 0 removed (3 changes before, 1 after), so the SHALL to count the changes from 0 at a resume is untested (ver-1). Fix the test and the GIVEN of the scenario so the counts before and after the resume are equal. | review > requirement — "The client follows the list of the worlds after a reload" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-22 | verify | should-fix | in-change | a_resume_asks_for_the_list_again cannot fail when the Resumed branch no longer counts the changes of the list from 0. The test holds 3 changes before the resume and sends ListChanges(1) after it. With the line model.list_changes = 0 removed, the model compares 1 with 3, which differ, so it still returns ListWorlds and the assertion passes. The clause of the requirement that the client counts the changes from 0 at a resume, which the test comment names, is therefore asserted by no test, and task 7.6 asks that the test fail if the fix is undone. The case that the count guards is a new instance whose count equals the old one: with old count 1 and one change of the new instance, a client with no reset ignores ListChanges(1) and misses the new list. | crates/mu-tui/tests/update.rs:3710 — "list_changes(&mut model, 3);" | Make the count before the resume equal the count after it: hold 1 change before the resume (and write `after 1 change of the list` in the GIVEN of the scenario A resume asks for the list), or also assert that ListChanges(3) after the resume reply returns ListWorlds. Then check that removing model.list_changes = 0 in the Resumed branch fails the test. |  |  | false-test |
| R-23 | verify | should-fix | in-change | covered row 'The default file' has no verification run | review > not-run — "The default file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-24 | verify | should-fix | in-change | covered row 'The default file with no data directory' has no verification run | review > not-run — "The default file with no data directory" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | covered row 'The flag names the file' has no verification run | review > not-run — "The flag names the file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-26 | verify | should-fix | in-change | covered row 'A memory journal writes no file' has no verification run | review > not-run — "A memory journal writes no file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-27 | verify | should-fix | in-change | covered row 'A journal file with a memory journal' has no verification run | review > not-run — "A journal file with a memory journal" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-28 | verify | should-fix | in-change | covered row 'A journal file variable with a memory journal' has no verification run | review > not-run — "A journal file variable with a memory journal" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | covered row 'Events outlive a restart' has no verification run | review > not-run — "Events outlive a restart" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-30 | verify | should-fix | in-change | covered row 'A read of one world after a restart' has no verification run | review > not-run — "A read of one world after a restart" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-31 | verify | should-fix | in-change | covered row 'The journal id of a file outlives a restart' has no verification run | review > not-run — "The journal id of a file outlives a restart" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-32 | verify | should-fix | in-change | covered row 'A new file has a new journal id' has no verification run | review > not-run — "A new file has a new journal id" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-33 | verify | should-fix | in-change | covered row 'A memory journal has a new journal id at each start' has no verification run | review > not-run — "A memory journal has a new journal id at each start" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-34 | verify | should-fix | in-change | covered row 'The journal id in the first message' has no verification run | review > not-run — "The journal id in the first message" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-35 | verify | should-fix | in-change | covered row 'The origin of a recorded event' has no verification run | review > not-run — "The origin of a recorded event" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-36 | verify | should-fix | in-change | covered row 'A test recomputes the chain' has no verification run | review > not-run — "A test recomputes the chain" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-37 | verify | should-fix | in-change | covered row 'A changed event' has no verification run | review > not-run — "A changed event" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-38 | verify | should-fix | in-change | covered row 'A changed event in the WAL' has no verification run | review > not-run — "A changed event in the WAL" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-39 | verify | should-fix | in-change | covered row 'A deleted last event' has no verification run | review > not-run — "A deleted last event" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-40 | verify | should-fix | in-change | covered row 'A file that is not a journal' has no verification run | review > not-run — "A file that is not a journal" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-41 | verify | should-fix | in-change | covered row 'A WAL with no journal' has no verification run | review > not-run — "A WAL with no journal" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-42 | verify | should-fix | in-change | covered row 'A linked journal file' has no verification run | review > not-run — "A linked journal file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-43 | verify | should-fix | in-change | covered row 'A directory that cannot be made' has no verification run | review > not-run — "A directory that cannot be made" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-44 | verify | should-fix | in-change | covered row 'Two servers on one file' has no verification run | review > not-run — "Two servers on one file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-45 | verify | should-fix | in-change | covered row 'A new file and its directory' has no verification run | review > not-run — "A new file and its directory" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-46 | verify | should-fix | in-change | covered row 'A shared directory above the file' has no verification run | review > not-run — "A shared directory above the file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-47 | verify | should-fix | in-change | covered row 'An open directory' has no verification run | review > not-run — "An open directory" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-48 | verify | should-fix | in-change | covered row 'A journal behind the client' has no verification run | review > not-run — "A journal behind the client" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-49 | verify | should-fix | in-change | covered row 'A journal id that is not a ULID' has no verification run | review > not-run — "A journal id that is not a ULID" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-50 | verify | should-fix | in-change | covered row 'A file that is not a journal fails the check' has no verification run | review > not-run — "A file that is not a journal fails the check" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-51 | verify | should-fix | in-change | covered row 'A missing directory passes the check' has no verification run | review > not-run — "A missing directory passes the check" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-52 | verify | should-fix | in-change | covered row 'A stream past the end' has no verification run | review > not-run — "A stream past the end" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-53 | verify | should-fix | in-change | covered row 'Resume after a cut connection' has no verification run | review > not-run — "Resume after a cut connection" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-54 | verify | should-fix | in-change | covered row 'Resume after a restart of a server with a journal file' has no verification run | review > not-run — "Resume after a restart of a server with a journal file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-55 | verify | should-fix | in-change | covered row 'Resume after the journal dropped the next number' has no verification run | review > not-run — "Resume after the journal dropped the next number" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-56 | verify | should-fix | in-change | covered row 'Ids in one stream' has no verification run | review > not-run — "Ids in one stream" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-57 | verify | should-fix | in-change | covered row 'Ids after a restart' has no verification run | review > not-run — "Ids after a restart" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-58 | verify | should-fix | in-change | covered row 'Ids after a restart with a journal file' has no verification run | review > not-run — "Ids after a restart with a journal file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-59 | verify | should-fix | in-change | covered row 'A server with a journal file' has no verification run | review > not-run — "A server with a journal file" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-60 | verify | should-fix | in-change | covered row 'A server with a memory journal' has no verification run | review > not-run — "A server with a memory journal" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-61 | verify | should-fix | in-change | covered row 'A new world appears' has no verification run | review > not-run — "A new world appears" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |
| R-62 | verify | should-fix | in-change | covered row 'A change during a list' has no verification run | review > not-run — "A change during a list" | run the covering test and record it in verification-runs.txt |  |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-20 | verify | should-fix | covered row 'Resume after a restart of the server' has no verification run | review > not-run — "Resume after a restart of the server" |

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-20 | should-fix | accepted | No code defect: the controller ran only the first of the two tests that the row names. resume_after_clean_end exited 0 at head 0ef9f11 after the merge, and round 8 runs it again. |  |
| R-23 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-24 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-25 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-26 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-27 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-28 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-29 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-30 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-31 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-32 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-33 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-34 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-35 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-36 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-37 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-38 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-39 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-40 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-41 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-42 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-43 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-44 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-45 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-46 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-47 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-48 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-49 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-50 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-51 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-52 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-53 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-54 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-55 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-56 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-57 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-58 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-59 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-60 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-61 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |
| R-62 | should-fix | accepted | The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |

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
| 8 | implementation | pass | aa26bca691fbb9d7da6e550514372f3f99b6ba33 | d70b7f300123e32aa52ac781491b877d6a690b1e21287be25780eabb54f8e39d | c358275a9a4f | approve | 0 | 0 | 0 | 1 |  |
| 9 | implementation | pass | ddf05cb9a7dcb878f95f65bf2b9c39a2899ad10c | 4e54706d8b68d4214a5905c0606d228104d22072d1e02804563963e9b7a61264 | e3bd42c4fb6d | changes-requested | 42 | 1 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The server keeps its journal in a file | MET | crates/mu-cli/src/journal.rs:83 — "xdg_base(data_home)"; crates/mu-cli/src/journal.rs:85 — ".or_else(\|\| xdg_base(home).map(\|home\| home.join(".local").join("share").join("mu")))"; crates/mu-core/src/journal/file.rs:477 — "if fresh {"; crates/mu-cli/tests/journal.rs:611 — "assert!(data.join("mu/journal.db").is_file());"; crates/mu-cli/tests/journal.rs:623 — "assert!(home.join(".local/share/mu/journal.db").is_file());"; crates/mu-cli/tests/journal.rs:635 — "assert!(!other.exists());" |  | 9 |
| The server keeps its journal in memory on request | MET | crates/mu-cli/src/journal.rs:70 — "(JournalKind::Memory, Some(_)) => Err(FILE_WITH_MEMORY),"; crates/mu-cli/src/server.rs:110 — "Err(reason) => return usage_error(reason),"; crates/mu-cli/src/server.rs:100 — "ExitCode::from(2)"; crates/mu-cli/tests/journal.rs:654 — "assert!(!data.join("mu/journal.db").exists());"; crates/mu-cli/tests/journal.rs:602 — "assert_eq!(output.status.code(), Some(2), "{}", stderr(output));"; crates/mu-cli/tests/journal.rs:679 — ".env("MU_JOURNAL_FILE", Some(&file))" |  | 9 |
| The journal file keeps each event across a restart | MET | crates/mu-core/src/journal/file.rs:850 — "seq: inner.last.next(),"; crates/mu-core/src/journal/file.rs:837 — "last: Seq(seq),"; crates/mu-core/src/journal/file.rs:1037 — "assert_eq!(page.events, written);"; crates/mu-core/src/journal/file.rs:1041 — "assert_eq!(next.seq, Seq(6));"; crates/mu-core/src/journal/file.rs:1056 — "assert_eq!(texts, ["a1"]);"; crates/mu-cli/tests/journal.rs:712 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:716 — "assert_eq!(next.seq, last + 1);" |  | 9 |
| Each journal has a journal id | MET | crates/mu-core/src/journal/file.rs:677 — "insert.execute(params!["journal_id", id.to_string()])?;"; crates/mu-core/src/journal/file.rs:732 — "id: Ulid::from_string(&text("journal_id")?)"; crates/mu-core/src/journal/contract.rs:105 — "assert_ne!(make().journal_id(), id);"; crates/mu-cli/tests/journal.rs:729 — "assert_eq!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:741 — "assert_ne!(after.journal_id, before.journal_id);"; crates/mu-cli/tests/journal.rs:761 — "assert_ne!(after.journal_id, before.journal_id);" |  | 9 |
| The first message carries the journal id | MET | crates/mu-server/src/service.rs:100 — "journal_id: journal_id.to_string(),"; crates/mu-server/src/service.rs:553 — "Ok(hello(&self.instance_id, journal_id, first, last)),"; crates/mu-cli/tests/journal.rs:773 — "assert_eq!(past_end.journal_id, from_one.journal_id);"; crates/mu-cli/tests/journal.rs:774 — "assert_eq!(ended.as_deref(), Some("out_of_range"));"; crates/mu-server/tests/host.rs:375 — "assert_eq!(past_end.journal_id, id);" |  | 9 |
| Each event of the file records its origin | MET | crates/mu-core/src/journal/file.rs:860 — "let origin = Origin {"; crates/mu-core/src/journal/file.rs:213 — "hasher.update(origin.journal.to_bytes());"; crates/mu-cli/tests/journal.rs:892 — "assert_eq!((journal, origin_seq), (id.clone(), seq), "event {seq}");" |  | 9 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:185 — "hasher.update(GENESIS_TAG);"; crates/mu-core/src/journal/file.rs:208 — "fn link(previous: &Hash, event: &Event, origin: Origin) -> Hash {"; crates/mu-cli/tests/journal.rs:857 — "let mut genesis = b"mu-journal-v1\\0".to_vec();"; crates/mu-cli/tests/journal.rs:870 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-core/src/journal/file.rs:1500 — "prop_assert_eq!(&stored, &expected);" |  | 9 |
| A journal file that does not match its chain stops the start | MET | crates/mu-core/src/journal/file.rs:809 — "if stored != computed {"; crates/mu-core/src/journal/file.rs:817 — "return Err(chain(seq.min(last_seq) + 1));"; crates/mu-core/src/journal/file.rs:487 — "conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)"; crates/mu-cli/tests/journal.rs:922 — "assert!(!text.contains("event 4"), "{text}");"; crates/mu-cli/tests/journal.rs:908 — "assert_eq!(fs::read(path).ok(), before);"; crates/mu-core/src/journal/file.rs:1226 — "assert_eq!(fs::read(&wal).unwrap(), wal_before);"; crates/mu-cli/tests/journal.rs:934 — "assert!(text.contains(&format!("event {RECORDED}")), "{text}");" |  | 9 |
| A journal file that cannot open stops the start | MET | crates/mu-core/src/journal/file.rs:469 — "Ok(metadata) if metadata.is_symlink() => return Err(OpenError::Link(path.to_owned())),"; crates/mu-core/src/journal/file.rs:478 — "leftover(path, "-wal")?;"; crates/mu-core/src/journal/file.rs:755 — "return Err(OpenError::NotAJournal(path.to_owned()));"; crates/mu-cli/tests/journal.rs:943 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:955 — "assert_eq!(fs::read_to_string(&wal).unwrap(), "pages");"; crates/mu-cli/tests/journal.rs:966 — "assert!(!target.exists());"; crates/mu-cli/tests/journal.rs:1029 — "assert!(text.contains(&file.display().to_string()), "{text}");" |  | 9 |
| One server for each journal file | MET | crates/mu-core/src/journal/file.rs:462 — "LockError::Held => OpenError::Held(path.to_owned()),"; crates/mu-core/src/journal/file.rs:64 — "#[error("another server uses the journal {}", .0.display())]"; crates/mu-cli/tests/journal.rs:1046 — "assert!(text.contains("another server uses the journal"), "{text}");"; crates/mu-cli/tests/journal.rs:1047 — "first.client().server_status().await.unwrap();" |  | 9 |
| The journal file is private | MET | crates/mu-core/src/journal/file.rs:482 — "private(path)?;"; crates/mu-cli/src/journal.rs:141 — "if mode & 0o022 != 0 && mode & 0o1000 == 0 {"; crates/mu-cli/src/journal.rs:180 — "private_dir(dir, current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/tests/journal.rs:1061 — "assert_eq!(mode(&state), 0o700);"; crates/mu-cli/tests/journal.rs:983 — "assert!(!shared.join("mu").exists());"; crates/mu-cli/tests/journal.rs:1090 — "assert!(!open.join("j.db").exists());" |  | 9 |
| A journal behind the client resets the client | MET | crates/mu-client/src/lib.rs:606 — "if id.is_some() && self.journal == id && last_seq >= self.last {"; crates/mu-client/src/lib.rs:610 — "self.last = 0;"; crates/mu-client/src/lib.rs:681 — "resume.hello(J1.to_owned(), 4),"; crates/mu-client/src/lib.rs:686 — "assert_eq!(resume.last, 0);" |  | 9 |
| A journal id that is not a ULID resets the client | MET | crates/mu-client/src/lib.rs:600 — "let id = journal_id.parse::<Ulid>().ok();"; crates/mu-client/src/lib.rs:606 — "if id.is_some() && self.journal == id && last_seq >= self.last {"; crates/mu-client/src/lib.rs:652 — "assert_eq!(resume.last, 0, "{id:?}");" |  | 9 |
| The check of a restart reads the journal file | MET | crates/mu-cli/src/server.rs:258 — "Some(path) if args.check => check_journal(&path)?,"; crates/mu-cli/src/journal.rs:164 — "Err(PrivateDirError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {"; crates/mu-core/src/journal/file.rs:549 — "if !header.starts_with(SQLITE_MAGIC) \|\| field(68) != Some(APPLICATION_ID) {"; crates/mu-cli/tests/journal.rs:1000 — "assert_eq!(fs::read_to_string(&path).unwrap(), "not a journal");"; crates/mu-cli/tests/journal.rs:1014 — "assert!(!mu.exists());"; crates/mu-core/src/journal/file.rs:1399 — "Err(OpenError::Format { found: 2, .. })" |  | 9 |
| A stream past the end ends | MET | crates/mu-server/src/service.rs:553 — "Ok(hello(&self.instance_id, journal_id, first, last)),"; crates/mu-cli/tests/journal.rs:234 — "assert_eq!(stream.next().await.unwrap_err().code, "out_of_range");"; crates/mu-server/tests/host.rs:375 — "assert_eq!(past_end.journal_id, id);" |  | 9 |
| A client resumes without a gap | MET | crates/mu-client/src/lib.rs:606 — "if id.is_some() && self.journal == id && last_seq >= self.last {"; crates/mu-client/src/lib.rs:568 — "Some(Message::Event(event)) if event.seq > self.last => {"; crates/mu-cli/tests/resume.rs:214 — "assert_eq!(resets, 1, "{:?}", rig.seen);"; crates/mu-cli/tests/resume.rs:222 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:166 — "assert_ne!(journal_of(&reset), journal_of(&first));"; crates/mu-server/src/service.rs:1030 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));" |  | 9 |
| Each event has a unique id | MET | crates/mu-core/src/journal/file.rs:335 — "Some(last) if id <= last => last"; crates/mu-core/src/journal/file.rs:848 — "let id = inner.next_id(time);"; crates/mu-cli/tests/journal.rs:252 — "assert_eq!(ids_of(seen).len(), seen.len(), "{seen:?}");"; crates/mu-cli/tests/journal.rs:1142 — "assert_eq!(kept, before);"; crates/mu-cli/tests/journal.rs:1145 — "assert!(old.is_disjoint(&new), "{old:?} {new:?}");"; crates/mu-core/src/journal/file.rs:1066 — "assert!(id > last.id, "{id} {}", last.id);" |  | 9 |
| mu server status reports the journal | MET | crates/mu-cli/src/server_control.rs:304 — "let _ = writeln!(text, "journal: {}", one_line(&self.server.journal));"; crates/mu-server/src/host.rs:350 — "let shown_journal = journal"; crates/mu-server/src/host.rs:352 — ".map_or_else(\|\| MEMORY.to_owned(), \|file\| file.display().to_string());"; crates/mu-server/src/service.rs:485 — "journal: self.shown.journal.clone(),"; crates/mu-cli/src/journal.rs:108 — "std::path::absolute(&path)"; crates/mu-cli/src/server.rs:267 — "builder = builder.journal(open_journal(&path)?);"; crates/mu-core/src/journal/file.rs:930 — "fn file(&self) -> Option<&Path> {"; crates/mu-cli/tests/server_control.rs:301 — "assert_eq!(line, format!("journal: {}", dir.join("j.db").display()));"; crates/mu-cli/tests/server_control.rs:311 — "assert_eq!(journal_line(server.socket()).await, "journal: memory");"; crates/mu-cli/tests/server_control.rs:287 — "exits(&output, 0);"; crates/mu-cli/tests/server_control.rs:328 — "assert_eq!(line, format!("journal: {}", absolute.display()));" |  | 9 |
| The client follows the list of the worlds after a reload | PARTIAL | crates/mu-tui/src/update.rs:1847 — "ClientEvent::Resumed => {"; crates/mu-tui/src/update.rs:1793 — "fn list_again(model: &mut Model) -> Option<Effect> {"; crates/mu-tui/src/update.rs:435 — "let again = model.listing == Listing::AskedBeforeChange;"; crates/mu-tui/tests/update.rs:3690 — "fn a_change_during_a_list_asks_again() {"; crates/mu-tui/tests/update.rs:3708 — "fn a_resume_asks_for_the_list_again() {"; crates/mu-tui/tests/app.rs:6112 — "fn a_reload_changes_the_tabs() {" | The code produces each THEN, and A new world appears and A change during a list are asserted. But the only test of A resume asks for the list passes with the count from 0 removed (3 changes before, 1 after), so the SHALL to count the changes from 0 at a resume is untested (ver-1). Fix the test and the GIVEN of the scenario so the counts before and after the resume are equal. | 9 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The default file | crates/mu-cli/tests/journal.rs: the_default_file | covered | not-run | 9 |
| The default file with no data directory | crates/mu-cli/tests/journal.rs: the_default_file_with_no_data_directory | covered | not-run | 9 |
| The flag names the file | crates/mu-cli/tests/journal.rs: the_flag_names_the_file | covered | not-run | 9 |
| A memory journal writes no file | crates/mu-cli/tests/journal.rs: a_memory_journal_writes_no_file | covered | not-run | 9 |
| A journal file with a memory journal | crates/mu-cli/tests/journal.rs: a_journal_file_with_a_memory_journal | covered | not-run | 9 |
| A journal file variable with a memory journal | crates/mu-cli/tests/journal.rs: a_journal_file_variable_with_a_memory_journal | covered | not-run | 9 |
| Events outlive a restart | crates/mu-cli/tests/journal.rs: events_outlive_a_restart; crates/mu-core/src/journal/file.rs: events_outlive_a_reopen | covered | not-run | 9 |
| A read of one world after a restart | crates/mu-core/src/journal/file.rs: a_read_of_one_world_after_a_restart | covered | not-run | 9 |
| The journal id of a file outlives a restart | crates/mu-cli/tests/journal.rs: the_journal_id_of_a_file_outlives_a_restart | covered | not-run | 9 |
| A new file has a new journal id | crates/mu-cli/tests/journal.rs: a_new_file_has_a_new_journal_id | covered | not-run | 9 |
| A memory journal has a new journal id at each start | crates/mu-cli/tests/journal.rs: a_memory_journal_has_a_new_journal_id_at_each_start | covered | not-run | 9 |
| The journal id in the first message | crates/mu-cli/tests/journal.rs: the_journal_id_in_the_first_message; crates/mu-server/tests/host.rs: hello_carries_the_journal_id | covered | not-run | 9 |
| The origin of a recorded event | crates/mu-cli/tests/journal.rs: the_origin_of_a_recorded_event | covered | not-run | 9 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain; crates/mu-core/src/journal/file.rs: chain_holds_for_any_events | covered | not-run | 9 |
| A changed event | crates/mu-cli/tests/journal.rs: a_changed_event_stops_the_start | covered | not-run | 9 |
| A changed event in the WAL | crates/mu-core/src/journal/file.rs: a_refused_file_keeps_its_wal | covered | not-run | 9 |
| A deleted last event | crates/mu-cli/tests/journal.rs: a_deleted_last_event_stops_the_start; crates/mu-core/src/journal/file.rs: a_deleted_last_row_is_refused | covered | not-run | 9 |
| A file that is not a journal | crates/mu-cli/tests/journal.rs: a_file_that_is_not_a_journal | covered | not-run | 9 |
| A WAL with no journal | crates/mu-cli/tests/journal.rs: a_wal_with_no_journal | covered | not-run | 9 |
| A linked journal file | crates/mu-cli/tests/journal.rs: a_linked_journal_file | covered | not-run | 9 |
| A directory that cannot be made | crates/mu-cli/tests/journal.rs: a_directory_that_cannot_be_made | covered | not-run | 9 |
| Two servers on one file | crates/mu-cli/tests/journal.rs: two_servers_on_one_file | covered | not-run | 9 |
| A new file and its directory | crates/mu-cli/tests/journal.rs: a_new_file_and_its_directory | covered | not-run | 9 |
| A shared directory above the file | crates/mu-cli/tests/journal.rs: a_shared_directory_above_the_file | covered | not-run | 9 |
| An open directory | crates/mu-cli/tests/journal.rs: an_open_directory | covered | not-run | 9 |
| A journal behind the client | crates/mu-client/src/lib.rs: a_journal_behind_the_client | covered | not-run | 9 |
| A journal id that is not a ULID | crates/mu-client/src/lib.rs: an_id_that_is_no_ulid_resets | covered | not-run | 9 |
| A file that is not a journal fails the check | crates/mu-cli/tests/journal.rs: the_check_of_a_restart_reads_the_file | covered | not-run | 9 |
| A missing directory passes the check | crates/mu-cli/tests/journal.rs: a_missing_directory_passes_the_check | covered | not-run | 9 |
| A stream past the end | crates/mu-cli/tests/journal.rs: stream_past_the_end; crates/mu-server/tests/host.rs: hello_carries_the_journal_id | covered | not-run | 9 |
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | not-run | 9 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart | covered | not-run | 9 |
| Resume after a restart of a server with a journal file | crates/mu-cli/tests/resume.rs: resume_after_restart_with_a_journal_file | covered | not-run | 9 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | not-run | 9 |
| Ids in one stream | crates/mu-cli/tests/journal.rs: ids_in_one_stream | covered | not-run | 9 |
| Ids after a restart | crates/mu-cli/tests/journal.rs: ids_after_a_restart | covered | not-run | 9 |
| Ids after a restart with a journal file | crates/mu-cli/tests/journal.rs: ids_after_a_restart_with_a_journal_file | covered | not-run | 9 |
| A server with a journal file | crates/mu-cli/tests/server_control.rs: status_reports_the_journal_file | covered | not-run | 9 |
| A server with a memory journal | crates/mu-cli/tests/server_control.rs: status_reports_a_memory_journal | covered | not-run | 9 |
| A new world appears | crates/mu-tui/tests/app.rs: a_reload_changes_the_tabs; crates/mu-cli/tests/world_reload.rs: the_watch_tells_each_change_of_the_list | covered | not-run | 9 |
| A change during a list | crates/mu-tui/tests/update.rs: a_change_during_a_list_asks_again | covered | not-run | 9 |
| A resume asks for the list | crates/mu-tui/tests/update.rs: a_resume_asks_for_the_list_again | partial | not-run | 9 |

### Not run

- The default file: no verification run names this row
- The default file with no data directory: no verification run names this row
- The flag names the file: no verification run names this row
- A memory journal writes no file: no verification run names this row
- A journal file with a memory journal: no verification run names this row
- A journal file variable with a memory journal: no verification run names this row
- Events outlive a restart: no verification run names events_outlive_a_restart
- A read of one world after a restart: no verification run names this row
- The journal id of a file outlives a restart: no verification run names this row
- A new file has a new journal id: no verification run names this row
- A memory journal has a new journal id at each start: no verification run names this row
- The journal id in the first message: no verification run names the_journal_id_in_the_first_message
- The origin of a recorded event: no verification run names this row
- A test recomputes the chain: no verification run names a_test_recomputes_the_chain
- A changed event: no verification run names this row
- A changed event in the WAL: no verification run names this row
- A deleted last event: no verification run names a_deleted_last_event_stops_the_start
- A file that is not a journal: no verification run names this row
- A WAL with no journal: no verification run names this row
- A linked journal file: no verification run names this row
- A directory that cannot be made: no verification run names this row
- Two servers on one file: no verification run names this row
- A new file and its directory: no verification run names this row
- A shared directory above the file: no verification run names this row
- An open directory: no verification run names this row
- A journal behind the client: no verification run names this row
- A journal id that is not a ULID: no verification run names this row
- A file that is not a journal fails the check: no verification run names this row
- A missing directory passes the check: no verification run names this row
- A stream past the end: no verification run names stream_past_the_end
- Resume after a cut connection: no verification run names this row
- Resume after a restart of the server: no verification run names this row
- Resume after a restart of a server with a journal file: no verification run names this row
- Resume after the journal dropped the next number: no verification run names this row
- Ids in one stream: no verification run names this row
- Ids after a restart: no verification run names this row
- Ids after a restart with a journal file: no verification run names this row
- A server with a journal file: no verification run names this row
- A server with a memory journal: no verification run names this row
- A new world appears: Covered in two parts: the watch count grows on mu config reload, and a changed count asks the list and the tabs show bryn. No single end-to-end test of mu client; the scenario is unchanged by this change.
- A change during a list: no verification run names this row
- A resume asks for the list: The test asserts both ListWorlds effects, but with 3 changes before and 1 after, the second one also comes with no count from 0, so the assertion does not check the condition the GIVEN sets up (ver-1).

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
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/lock::/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/event::/)'`
- exit 0: `cargo nextest run -p mu-cli --lib --test journal --locked`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=signal_during_restart_exits)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: an empty --journal-file or MU_JOURNAL_FILE with --journal-kind memory counts as no file and starts a memory journal (crates/mu-cli/src/journal.rs choice, the_choice_of_the_flags case 5); no scenario and no line of Not covered names an empty value. Not a blocker: an empty path names no journal file.
- verify: events_outlive_a_restart asserts that the first new event is the last number in the file plus 1, read after the stop, because the stop records the disconnect as event 6. The literal number 6 of the scenario is asserted by the unit test events_outlive_a_reopen in crates/mu-core/src/journal/file.rs.
- verify: a_journal_behind_the_client uses the numbers 6 and 4 where the scenario names 5 and 3; it asserts the Reset, the last number 0 and the quiet Hello of the new stream from 1, which is the same case.
- verify: Prior rows R-16, R-18 and R-21 that touch this batch are not present at head: the socket lock is tried before the journal lock (crates/mu-cli/src/server.rs:262-267, covered by a_second_server_on_a_socket_with_a_journal_file), events_outlive_a_restart reads the last number from the file, and the scenario A new file and its directory names <dir>/state in its GIVEN, WHEN and THEN.
- verify: unlisted-edge: the check of a restart reads only the header, so a leftover -wal or -journal file, or a link at <path>-wal, that appears beside the held file while the old server serves passes the check, and the exec'd run then refuses to start after the old server stopped. No scenario states the check on those files, and Risks names only a file that goes bad after the check.
- verify: The past-end THEN is asserted across two tests: stream_past_the_end asserts the instance id, the last number 6 and out_of_range, and hello_carries_the_journal_id and the_journal_id_in_the_first_message assert the journal id of a past-end Hello.
- verify: an_id_that_is_no_ulid_resets starts from a client whose earlier journal id is the same non-ULID text, the harder case. With a valid earlier id the reset follows from the inequality of the ids alone.
- verify: status_reports_a_memory_journal passes --journal-kind memory, and test_env also sets MU_JOURNAL_KIND=memory, so the flag is redundant there; the assertion is still exact and the file case is asserted separately, so it can fail if the line is wrong.
- verify: The status line passes the path through the control-character filter of the other status lines, so a journal path with a control character shows filtered; this matches the config line and no scenario names such a path.
- verify: The code of the Resumed branch at crates/mu-tui/src/update.rs:1847-1852 matches D9: it resets the count to 0 and asks the list through list_again; only its test is weak.
- verify: Verification runs 8 (mu-client and mu-tui) and 10 (mu-cli) passed and include each test cited in the matrix.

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
| R-20 | 7 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Resume after a restart of the server"] | accepted | ticket: none; reason: No code defect: the controller ran only the first of the two tests that the row names. resume_after_clean_end exited 0 at head 0ef9f11 after the merge, and round 8 runs it again. |  |  |  | covered row 'Resume after a restart of the server' has no verification run |
| R-21 | 7 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The journal file is private"] | resolved | resolved in round 8 from fixed 53c8d967c256fe32f5a082a7b3593caccd6b12f8 | 7 |  |  | the requirement 'The journal file is private' is PARTIAL: The code and the test hold the evident intent, but the scenario A new file and its directory contradicts itself: its GIVEN and THEN name <dir>/data, and its WHEN gives --journal-file <dir>/state/j.db, so <dir>/data never exists and the THEN that its mode is 0700 cannot hold. The test asserts the mode of <dir>/state. The fix is in the spec: write <dir>/state in the GIVEN and the THEN. The scenario An open directory holds. |
| R-22 | 9 | 9 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",3710] | fixed | c305a21761c23825248e22ba55a58d8b2904b554 | 9 |  |  | a_resume_asks_for_the_list_again cannot fail when the Resumed branch no longer counts the changes of the list from 0. The test holds 3 changes before the resume and sends ListChanges(1) after it. With the line model.list_changes = 0 removed, the model compares 1 with 3, which differ, so it still returns ListWorlds and the assertion passes. The clause of the requirement that the client counts the changes from 0 at a resume, which the test comment names, is therefore asserted by no test, and task 7.6 asks that the test fail if the fix is undone. The case that the count guards is a new instance whose count equals the old one: with old count 1 and one change of the new instance, a client with no reset ignores ListChanges(1) and misses the new list. |
| R-23 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The default file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The default file' has no verification run |
| R-24 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The default file with no data directory"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The default file with no data directory' has no verification run |
| R-25 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The flag names the file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The flag names the file' has no verification run |
| R-26 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A memory journal writes no file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A memory journal writes no file' has no verification run |
| R-27 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A journal file with a memory journal"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A journal file with a memory journal' has no verification run |
| R-28 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A journal file variable with a memory journal"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A journal file variable with a memory journal' has no verification run |
| R-29 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Events outlive a restart"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Events outlive a restart' has no verification run |
| R-30 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A read of one world after a restart"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A read of one world after a restart' has no verification run |
| R-31 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The journal id of a file outlives a restart"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The journal id of a file outlives a restart' has no verification run |
| R-32 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A new file has a new journal id"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A new file has a new journal id' has no verification run |
| R-33 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A memory journal has a new journal id at each start"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A memory journal has a new journal id at each start' has no verification run |
| R-34 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The journal id in the first message"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The journal id in the first message' has no verification run |
| R-35 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"The origin of a recorded event"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'The origin of a recorded event' has no verification run |
| R-36 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A test recomputes the chain"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A test recomputes the chain' has no verification run |
| R-37 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A changed event"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A changed event' has no verification run |
| R-38 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A changed event in the WAL"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A changed event in the WAL' has no verification run |
| R-39 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A deleted last event"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A deleted last event' has no verification run |
| R-40 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A file that is not a journal"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A file that is not a journal' has no verification run |
| R-41 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A WAL with no journal"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A WAL with no journal' has no verification run |
| R-42 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A linked journal file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A linked journal file' has no verification run |
| R-43 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A directory that cannot be made"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A directory that cannot be made' has no verification run |
| R-44 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Two servers on one file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Two servers on one file' has no verification run |
| R-45 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A new file and its directory"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A new file and its directory' has no verification run |
| R-46 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A shared directory above the file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A shared directory above the file' has no verification run |
| R-47 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"An open directory"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'An open directory' has no verification run |
| R-48 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A journal behind the client"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A journal behind the client' has no verification run |
| R-49 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A journal id that is not a ULID"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A journal id that is not a ULID' has no verification run |
| R-50 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A file that is not a journal fails the check"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A file that is not a journal fails the check' has no verification run |
| R-51 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A missing directory passes the check"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A missing directory passes the check' has no verification run |
| R-52 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A stream past the end"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A stream past the end' has no verification run |
| R-53 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Resume after a cut connection"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Resume after a cut connection' has no verification run |
| R-54 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Resume after a restart of a server with a journal file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Resume after a restart of a server with a journal file' has no verification run |
| R-55 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Resume after the journal dropped the next number"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Resume after the journal dropped the next number' has no verification run |
| R-56 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Ids in one stream"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Ids in one stream' has no verification run |
| R-57 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Ids after a restart"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Ids after a restart' has no verification run |
| R-58 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"Ids after a restart with a journal file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'Ids after a restart with a journal file' has no verification run |
| R-59 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A server with a journal file"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A server with a journal file' has no verification run |
| R-60 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A server with a memory journal"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A server with a memory journal' has no verification run |
| R-61 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A new world appears"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A new world appears' has no verification run |
| R-62 | 9 | 9 | should-fix | in-change | unmet-requirement | ["artifact",["review","not-run"],"A change during a list"] | accepted | ticket: none; reason: The tests passed in the full mise run check of round 9; round 10 runs each covered test by itself, by the operator's choice. |  |  |  | covered row 'A change during a list' has no verification run |
| R-63 | 9 | 9 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client follows the list of the worlds after a reload"] | fixed | c305a21761c23825248e22ba55a58d8b2904b554 | 9 |  |  | the requirement 'The client follows the list of the worlds after a reload' is PARTIAL: The code produces each THEN, and A new world appears and A change during a list are asserted. But the only test of A resume asks for the list passes with the count from 0 removed (3 changes before, 1 after), so the SHALL to count the changes from 0 at a resume is untested (ver-1). Fix the test and the GIVEN of the scenario so the counts before and after the resume are equal. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | a4373438164b917a29c983078994ef2593bb5459 |
| Cargo.toml | e51687ef3444e062e6c513c9ba8ae8ab66029ca3 |
| crates/mu-cli/Cargo.toml | 2a0fb36029ddf0e2404d683e0b07a8592e82cfbe |
| crates/mu-cli/src/journal.rs | 8e4de384ca2a4d8335a106666d4ffacd2a889ac0 |
| crates/mu-cli/src/lib.rs | 3a27b68a6b80610786e9472ab7e878d8faa581a1 |
| crates/mu-cli/src/server.rs | 330b06da3c7a92d5ca62c83d1bd6130440d6f57f |
| crates/mu-cli/src/server_control.rs | d1af1177b87edf78e018d4c882a278657ae4e8bd |
| crates/mu-cli/tests/journal.rs | 04834b4d88540e7ad06a5d9d282e5909247fe562 |
| crates/mu-cli/tests/resume.rs | 0f401639e6451ecefbd836ce005548253de09c4b |
| crates/mu-cli/tests/server_control.rs | 4dee8d3fa5afcd659e48d5431ca185fe7536e3b2 |
| crates/mu-cli/tests/support/mod.rs | e3b856a6f807ddaca90e8289e0349d722664da49 |
| crates/mu-cli/tests/support/process.rs | 0cda4a1359c2dae1fc23755619e25dd4e8d8817f |
| crates/mu-cli/tests/telemetry_engine.rs | cc62e117f5868e40046cac035185b0a734e80dfb |
| crates/mu-cli/tests/workspace_boundary.rs | 325dacaeff0b9a0f146b91cdce20b44e1289a1d8 |
| crates/mu-client/Cargo.toml | ad78ce30e29c18b23f00579dcb9d847ac00336b4 |
| crates/mu-client/src/lib.rs | 3eeac0d01d588a1e295de893e84ff650b7a3c7af |
| crates/mu-core/Cargo.toml | 0e9b0aa8ed74771d648cce959fc40127490bb672 |
| crates/mu-core/proptest-regressions/journal/file.txt | 392dc349f2f635414a185ff5834cdd9f59fc818c |
| crates/mu-core/src/event.rs | 98bc5f716af369b1d9c65ce71ef8f1c88ab68e87 |
| crates/mu-core/src/journal.rs | b54fa8c36b7617559e3d48d9f3ab3ea1bed6cf1e |
| crates/mu-core/src/journal/contract.rs | 5bb737f78cdadff8bb539b3ba4ac91fe82ac1a16 |
| crates/mu-core/src/journal/file.rs | debef784daf9d0390cbec62ce53ab78b773ef6d4 |
| crates/mu-core/src/lib.rs | dd5654cde57c344f41d360b2493225690e758785 |
| crates/mu-core/src/lock.rs | 805cd3eba4e53e3a98f0001c4c082254e647e922 |
| crates/mu-core/tests/support/mod.rs | e8090421b28da1809ea9644d8be119cbae1de638 |
| crates/mu-proto/proto/mu/v1/portal.proto | 021cd3479bfa7cfe2085933db507f1c857cf9e59 |
| crates/mu-server/src/host.rs | c964540b06620beab7426d1006a30a3b5918f302 |
| crates/mu-server/src/serve.rs | 4ed38edb734f9a6a73e291e80155e50a6e01308f |
| crates/mu-server/src/service.rs | b57603c07a5c350c7ef8dc479d75880dc0bdf969 |
| crates/mu-server/tests/host.rs | 165e1f9113520fc7d034212e3877dba537f7231f |
| crates/mu-tui/src/update.rs | 0c21ad0faca24dd3c8946558538a3630929d4b91 |
| crates/mu-tui/tests/app.rs | d792fdaa82b54a32fd12b872302934433222bce1 |
| crates/mu-tui/tests/update.rs | 722f27506d0cf1f0a72a3c5893701191107cbd73 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 4593a1d1adb05b32eb7dfd4f4d2e98b6f9f79a2d |
| docs/src/content/docs/decisions/connectrpc-api.md | c1e5a89253e54bb5a90764578c0a166841106350 |
| docs/src/content/docs/decisions/journal-storage.md | a5205b8b2962f1b9bd17111220bb9b74736fcbef |
| docs/src/content/docs/guides/server.md | f9b11190e36eed66946427977a3b9f7d1d17a44a |
| openspec/changes/journal-on-disk/.openspec.yaml | 28f8ef96046eebc0b86097eb252ef436f9a8e5e6 |
| openspec/changes/journal-on-disk/clarify.md | 1086ecde5534df3d6d7b7c9cb41bfb36bb214ed4 |
| openspec/changes/journal-on-disk/design.md | 1bcf2f2503ec10b76a6b5311fdbed7b143cad18b |
| openspec/changes/journal-on-disk/proposal.md | 8ecafd2aab2855c6b37d047f06ea648ad92cc6dc |
| openspec/changes/journal-on-disk/specs/event-journal/spec.md | 3f6cfb729fb399eb2acf6a833a51a13f8bf729fb |
| openspec/changes/journal-on-disk/specs/server-process/spec.md | 71bf48c9d4bfdc037557628f1007c321da328244 |
| openspec/changes/journal-on-disk/specs/terminal-client/spec.md | 04d223f947ddc8441c07631b0a1c8c1c26b73555 |
| openspec/changes/journal-on-disk/tasks.md | sha256:2c3b700d5a3e466243957978dfa1887bc8b296bc32bc9b748e8e1e8c784f546b |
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
