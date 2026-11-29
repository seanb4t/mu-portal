## MODIFIED Requirements

### Requirement: One registry names each entry
The client SHALL have one registry of entries. Each entry SHALL have a unique name in lowercase words joined with `-`, and a description of one line. Its argument SHALL be none, an optional world, a required world, text, the id of a block of the layout, or the name of a layout. A key of the keymap SHALL reach the client only through an entry. A command SHALL reach the client only through an entry. The help SHALL list the entries from the same registry.

#### Scenario: Help lists the entries
- **GIVEN** the client runs
- **WHEN** the user types `/help` and presses Enter
- **THEN** the help modal shows a line that holds `connect`
- **AND** the help modal shows a line that holds `focus-next`
- **AND** the server records no player event

#### Scenario: An entry takes the id of a block
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the client lists the values of the argument of the entry `pane-hide`
- **THEN** the values are `main`, `editor` and `scratch`
### Requirement: Quit by command
`/quit` SHALL do what Ctrl+C does, under the requirement "Ctrl+C quits the client only". If a `/quit` armed the quit because texts wait, the keys that type the next command SHALL NOT cancel the arm. A second `/quit` SHALL then quit. Any other send or command, also a bad command, SHALL cancel the arm.

#### Scenario: Quit
- **GIVEN** no text of a world waits for the server
- **WHEN** the user types `/quit` and presses Enter
- **THEN** the client exits with status 0
- **AND** the server is still running

#### Scenario: Quit twice while a text waits
- **GIVEN** a text of `alpha/aria` waits for the server
- **WHEN** the user types `/quit` and presses Enter
- **THEN** the screen shows a warning line and holds `1 line not sent yet`
- **WHEN** the user types `/quit` and presses Enter again
- **THEN** the client exits with status 0

#### Scenario: Another command cancels the quit
- **GIVEN** a text of `alpha/aria` waits for the server
- **WHEN** the user types `/quit` and presses Enter, then types `/fly` and presses Enter, presses Ctrl+U to clear the editor, then types `/quit` and presses Enter
- **THEN** the client is still running
- **AND** after the last Enter the screen shows a warning line and holds `1 line not sent yet`

#### Scenario: A command with no world in focus
- **GIVEN** a server with no world
- **WHEN** the user types `/help` and presses Enter
- **THEN** the help modal shows a line that holds `connect`
- **AND** the client is still running
