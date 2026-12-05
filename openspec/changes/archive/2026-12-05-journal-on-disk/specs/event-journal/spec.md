## ADDED Requirements

### Requirement: The server keeps its journal in a file
By default, `mu server` SHALL keep its journal in the file `mu/journal.db` under `XDG_DATA_HOME`. An empty or relative `XDG_DATA_HOME` SHALL count as unset, and then the file SHALL be `.local/share/mu/journal.db` under `HOME`. This is the kind `db` of `--journal-kind`, the default. `--journal-file <path>`, then `MU_JOURNAL_FILE`, SHALL name another file. If the file does not exist, the server SHALL create it.

#### Scenario: The default file
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`, and no `--journal-kind`, `MU_JOURNAL_KIND`, `--journal-file` or `MU_JOURNAL_FILE` is set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria`
- **THEN** the file `<dir>/data/mu/journal.db` exists while the server serves

#### Scenario: The default file with no data directory
- **GIVEN** `XDG_DATA_HOME` is empty and `HOME` is `<dir>/home`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria`
- **THEN** the file `<dir>/home/.local/share/mu/journal.db` exists while the server serves

#### Scenario: The flag names the file
- **GIVEN** `MU_JOURNAL_FILE` is `<dir>/other.db`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --fake-world alpha/aria`
- **THEN** the file `<dir>/j.db` exists while the server serves
- **AND** no file `<dir>/other.db` exists

### Requirement: The server keeps its journal in memory on request
`--journal-kind memory`, or `MU_JOURNAL_KIND` with the value `memory`, SHALL make the server keep its journal in memory and write no journal file. A journal file, from `--journal-file` or from `MU_JOURNAL_FILE`, together with the kind `memory` SHALL be a usage error with exit status 2.

#### Scenario: A memory journal writes no file
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory --fake-world alpha/aria`, and a client sends `hi` to `alpha/aria`
- **THEN** the stream holds the player event `hi`
- **AND** no file `<dir>/data/mu/journal.db` exists

#### Scenario: A journal file with a memory journal
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory --journal-file <dir>/j.db`
- **THEN** the exit status is 2
- **AND** no file `<dir>/j.db` exists

#### Scenario: A journal file variable with a memory journal
- **GIVEN** `MU_JOURNAL_FILE` is `<dir>/j.db`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory`
- **THEN** the exit status is 2
- **AND** no file `<dir>/j.db` exists

### Requirement: The journal file keeps each event across a restart
A server that opens a journal file SHALL keep each event that the file holds, with its sequence number, its id and its fields. The next event that it records SHALL take the number after the last number in the file. The file SHALL keep every event, with no limit.

#### Scenario: Events outlive a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and one of them is the player event `before`
- **WHEN** the server stops, a new server starts with `--journal-file <dir>/j.db` and the fake world `alpha/aria`, and a client reads the stream from sequence 1
- **THEN** the stream holds the player event `before` with the same sequence number and the same `id` as before the restart
- **AND** the first event that the new server records has the number after the last number in the file

#### Scenario: A read of one world after a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`, and then stopped
- **WHEN** a new server starts with `--journal-file <dir>/j.db`, and a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `a1` and no event of `beta/bryn`

### Requirement: Each journal has a journal id
Each journal SHALL have a journal id, a ULID. At the creation of a journal file, the server SHALL make the id and store it in the file. A server that opens the same file again SHALL report the same id. A memory journal SHALL get a new id at each start of the server.

#### Scenario: The journal id of a file outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` served, and a client read the journal id from the first message of a stream
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, and the client subscribes again
- **THEN** the first message carries the same journal id, as 26 characters
- **AND** it carries a different server instance id

#### Scenario: A new file has a new journal id
- **GIVEN** a server with `--journal-file <dir>/a.db` served, and a client read its journal id
- **WHEN** the server restarts with `--journal-file <dir>/b.db`, and the client subscribes again
- **THEN** the first message carries a different journal id

#### Scenario: A memory journal has a new journal id at each start
- **GIVEN** a server with `--journal-kind memory` served, and a client read its journal id
- **WHEN** the server restarts with `--journal-kind memory`, and the client subscribes again
- **THEN** the first message carries a different journal id

### Requirement: The first message carries the journal id
The first message of each stream SHALL carry the journal id, beside the id of the server instance.

#### Scenario: The journal id in the first message
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` serves
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries a journal id of 26 characters and a server instance id
- **AND** a stream from sequence 99 carries the same journal id in its first message, and then ends with the code `out_of_range`

### Requirement: Each event of the file records its origin
Each event in a journal file SHALL record its origin: the journal id and the sequence number under which a journal first recorded it. An event that the server records SHALL have the journal id of its own file and its own sequence number as its origin. The hash of the event SHALL cover its origin.

#### Scenario: The origin of a recorded event
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **THEN** the origin of each event is the journal id of the file and the sequence number of that event

### Requirement: Each event of the file is chained by a hash
Each event in a journal file SHALL carry a SHA3-512 hash. The hash of event n SHALL cover the hash of event n-1 and each field of event n. The hash before the first event SHALL be the SHA3-512 hash of the text `mu-journal-v1`, a zero byte and the 16 bytes of the journal id. The decision page for the journal storage states the encoding.

#### Scenario: A test recomputes the chain
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`, and computes each hash from the journal id and the fields
- **THEN** each hash that the test computes equals the hash that the file holds for that event

### Requirement: A journal file that does not match its chain stops the start
At start, the server SHALL check the hash of each event in the journal file, and that the chain ends at the last event that the file recorded. If a hash does not match, the server SHALL exit with status 1. Its error on stderr SHALL name the file and the first bad event, as `event <n>`. The server SHALL NOT change the file or its `-wal` file, also when the last change of the file is still in the `-wal` file.

#### Scenario: A changed event
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test changed the text of event 3 in the file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `event 3`
- **AND** stderr does not contain `event 4`
- **AND** the exit status is 1
- **AND** the file `<dir>/j.db` holds the same bytes as before the run

#### Scenario: A changed event in the WAL
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test changed the text of event 3 through SQLite and left the change in `<dir>/j.db-wal`
- **WHEN** the file journal opens `<dir>/j.db`
- **THEN** the open fails with `event 3`
- **AND** `<dir>/j.db-wal` holds the same bytes as before the open

#### Scenario: A deleted last event
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test deleted event 5 from the file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `event 5`
- **AND** the exit status is 1

### Requirement: A journal file that cannot open stops the start
If the server cannot open or create its journal file, it SHALL exit with status 1, and its error on stderr SHALL name the file and the cause. It SHALL NOT fall back to a memory journal. A path that is a symbolic link or not a plain file SHALL stop the start. A `-journal` file with data next to the file SHALL stop the start, and so SHALL a `-wal` file with data next to a missing or empty file, with an error that names the `-wal` file. The server SHALL NOT change these paths.

#### Scenario: A file that is not a journal
- **GIVEN** `<dir>/j.db` holds the text `not a journal`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` still holds the text `not a journal`

#### Scenario: A WAL with no journal
- **GIVEN** `<dir>/j.db-wal` holds the text `pages`, and no file `<dir>/j.db` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db-wal`
- **AND** the exit status is 1
- **AND** no file `<dir>/j.db` exists, and `<dir>/j.db-wal` still holds the text `pages`

#### Scenario: A linked journal file
- **GIVEN** `<dir>/j.db` is a symbolic link to `<dir>/real.db`, which does not exist
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `symbolic link`
- **AND** the exit status is 1
- **AND** no file `<dir>/real.db` exists

#### Scenario: A directory at the path of the file
- **GIVEN** `<dir>/j.db` is a directory with the mode 0755
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `not a file`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` keeps the mode 0755

#### Scenario: A directory that cannot be made
- **GIVEN** `<dir>/f` is a file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/f/j.db`
- **THEN** stderr contains `<dir>/f`
- **AND** the exit status is 1

### Requirement: One server for each journal file
Only one server SHALL use a journal file at a time. A second server that names the same file SHALL exit with status 1. Its error SHALL name the file and say that another server uses it.

#### Scenario: Two servers on one file
- **GIVEN** a server serves `<dir>/a.sock` with `--journal-file <dir>/j.db`
- **WHEN** the user runs `mu server --socket <dir>/b.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** the first server still serves `<dir>/a.sock`

### Requirement: The journal file is private
The server SHALL give the journal file the mode 0600. If the directory of the file does not exist, the server SHALL create it with the mode 0700. An existing directory can give access to the group or to others, or another user can own it. Then the server SHALL exit with status 1, with an error that names the directory. A directory above it SHALL also stop the start if another user than root owns it, or if the group or others can write it with no sticky bit. Its error SHALL name that directory.

#### Scenario: A new file and its directory
- **GIVEN** no directory `<dir>/state` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/state/j.db`
- **THEN** the mode of `<dir>/state` is 0700 and the mode of `<dir>/state/j.db` is 0600

#### Scenario: A shared directory above the file
- **GIVEN** the directory `<dir>/shared` has the mode 0777
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/shared/mu/j.db`
- **THEN** stderr contains `<dir>/shared`
- **AND** the exit status is 1
- **AND** no directory `<dir>/shared/mu` exists

#### Scenario: An open directory
- **GIVEN** the directory `<dir>/open` has the mode 0755
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/open/j.db`
- **THEN** stderr contains `<dir>/open`
- **AND** the exit status is 1
- **AND** no file `<dir>/open/j.db` exists

### Requirement: A journal behind the client resets the client
If the first message of a stream carries the journal id that the client knows, but a last sequence number below the last number that the client read, the client SHALL drop its events and subscribe from sequence 1. A restored copy of a journal file gives this case.

#### Scenario: A journal behind the client
- **GIVEN** a client read events 1 to 5 from a journal, and the server then restarted with the same journal id and the last sequence number 3
- **WHEN** the client resumes
- **THEN** the client drops its events and subscribes from sequence 1

### Requirement: A journal id that is not a ULID resets the client
A journal id that is not a ULID, such as an empty one, SHALL match no journal. So the client SHALL drop its events and subscribe from sequence 1.

#### Scenario: A journal id that is not a ULID
- **GIVEN** a client read events 1 to 6 from a journal
- **WHEN** the first message of its next stream carries an empty journal id
- **THEN** the client drops its events and subscribes from sequence 1

### Requirement: The check of a restart reads the journal file
The check mode of a restart SHALL check the directories of the journal file and read the header of the file, with no lock. A file that is not a journal of mu, or a journal of another format, SHALL fail the check with an error that names the file. A missing file or a missing directory SHALL pass the check, and the check SHALL NOT create it. The check SHALL NOT change the file.

#### Scenario: A file that is not a journal fails the check
- **GIVEN** `<dir>/j.db` holds the text `not a journal`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` still holds the text `not a journal`

#### Scenario: A missing directory passes the check
- **GIVEN** no directory `<dir>/mu` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/mu/j.db --check`
- **THEN** the exit status is 0
- **AND** no directory `<dir>/mu` exists

## MODIFIED Requirements

### Requirement: A stream past the end ends
The first number of a `Subscribe` call can be greater than the last sequence number plus 1. Then the stream SHALL send the first message and end with the code `out_of_range`. Thus a client that resumes after a restart reads the journal id and the new server instance id first.

#### Scenario: A stream past the end
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 8
- **THEN** the first message carries the journal id, the id of the server instance and the last sequence number 6
- **AND** the stream then ends with the code `out_of_range`

### Requirement: A client resumes without a gap
A client that loses its stream SHALL subscribe again from the sequence number after the last event it read. The events of both streams together SHALL hold each sequence number that the journal holds, exactly once and in order. A new journal id SHALL tell the client that the journal is a new one. In that case the client SHALL drop its events and subscribe from sequence 1. A new server instance id with the same journal id SHALL NOT reset the client.

#### Scenario: Resume after a cut connection
- **GIVEN** a client reads the stream through a relay
- **WHEN** the relay cuts the connection, the server records two events, and the client resumes
- **THEN** the client reads each sequence number once, in order, with no gap

#### Scenario: Resume after a restart of the server
- **GIVEN** a client read events 1 to 5 from a server with `--journal-kind memory`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-kind memory`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the first message of the new stream carries a different journal id
- **AND** the first event that the client holds after the reset has the sequence number 1
- **AND** the client holds no event with the text `before`

#### Scenario: Resume after a restart of a server with a journal file
- **GIVEN** a client read events 1 to 5 from a server with `--journal-file <dir>/j.db`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the client does not reset, and it still holds the event with the text `before`
- **AND** the next event that the client reads has the sequence number 6
- **AND** the client reads the event with the text `after` once, with no gap before it

#### Scenario: Resume after the journal dropped the next number
- **GIVEN** a memory journal with a limit of 4 events, and a client that read events 1 and 2 and then lost its stream
- **WHEN** the journal records events 3 to 7, so it holds events 4 to 7, and the client subscribes again from sequence 3
- **THEN** the first message carries the oldest sequence number 4
- **AND** the client then reads the events 4, 5, 6 and 7, each once and in order

### Requirement: Each event has a unique id
Each event SHALL carry the field `id`. The `id` SHALL be a ULID, and the server SHALL make it at the record of the event. No two events SHALL have the same id, also across a restart of the server. A stream from an earlier sequence number SHALL carry the same id for each event as the live stream. This SHALL hold also across a restart of a server with a journal file. The sequence number SHALL stay the order and the point of resume.

#### Scenario: Ids in one stream
- **GIVEN** a server runs with the fake world `alpha/aria`
- **WHEN** a client sends `one`, `two` and `three` to `alpha/aria` and reads the stream
- **THEN** each event on the stream has an `id` of 26 characters
- **AND** no two events on the stream have the same `id`

#### Scenario: Ids after a restart
- **GIVEN** a client read the ids of the events of a server with `--journal-kind memory` and the fake world `alpha/aria`
- **AND** the server then restarted with the same flags
- **WHEN** the client reads the stream from sequence 1
- **THEN** no event on the new stream has an `id` that the client read before

#### Scenario: Ids after a restart with a journal file
- **GIVEN** a client read the events 1 to 5 and their ids from a server with `--journal-file <dir>/j.db`, and the server then restarted with `--journal-file <dir>/j.db`
- **WHEN** a test sends `after` to `alpha/aria`, and the client reads the stream from sequence 1
- **THEN** the events 1 to 5 carry the same ids as before the restart
- **AND** no event after event 5 has an id that the client read before
