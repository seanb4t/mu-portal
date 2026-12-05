## ADDED Requirements

### Requirement: mu server status reports the journal
`mu server status` SHALL write one line that holds `journal` and the journal of the server. For a journal file, the line SHALL hold its absolute path. For a memory journal, it SHALL hold `memory`.

#### Scenario: A server with a journal file
- **GIVEN** a server with the journal file `<dir>/j.db` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `journal` and `<dir>/j.db`
- **AND** the exit status is 0

#### Scenario: A server with a memory journal
- **GIVEN** a server with `--journal-kind memory` serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** stdout holds a line that contains `journal` and `memory`
