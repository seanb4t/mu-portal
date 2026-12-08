## MODIFIED Requirements

### Requirement: Quit by command
`/quit` SHALL do what Ctrl+C does, under the requirement "Ctrl+C quits the client only". If a `/quit` armed the quit because texts wait, the keys that type the next command SHALL NOT cancel the arm, except on a screen under 40 columns or under 8 rows, where another key SHALL cancel it, under the requirement "Below the minimum only quit acts". A second `/quit` SHALL then quit. Any other send or command, also a bad command, SHALL cancel the arm.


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

