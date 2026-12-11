# Spec Delta

## MODIFIED Requirements

### Requirement: Quit by command
`/quit`, and the entry `quit` that the entry view runs, SHALL quit at once, with no hint. IF texts wait for the server, THEN the first `/quit` SHALL NOT quit. It SHALL show a warning line with their count and arm the quit. The keys that type the next command SHALL NOT cancel that arm, except as "Below the minimum only quit acts" says. A second `/quit` or a key of `quit` SHALL then quit. Any other send or command, also a bad command, SHALL cancel the arm.

#### Scenario: Quit
- **GIVEN** no text of a world waits for the server
- **WHEN** the user types `/quit` and presses Enter
- **THEN** the client exits with status 0
- **AND** the server is still running

#### Scenario: Quit from the list of commands
- **GIVEN** no text of a world waits for the server
- **WHEN** the user presses Ctrl+Shift+P, types `quit` and presses Enter
- **THEN** the client quits

#### Scenario: Quit twice while a text waits
- **GIVEN** a text of `alpha/aria` waits for the server
- **WHEN** the user types `/quit` and presses Enter
- **THEN** the screen shows a warning line and holds `1 line not sent yet`
- **WHEN** the user types `/quit` and presses Enter again
- **THEN** the client exits with status 0

#### Scenario: A key of quit after a /quit while a text waits
- **GIVEN** a text of `alpha/aria` waits for the server, and the user submitted `/quit` at the time 0 of the clock of the client
- **WHEN** the user presses Ctrl+C at the time 5000 milliseconds
- **THEN** the client quits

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
