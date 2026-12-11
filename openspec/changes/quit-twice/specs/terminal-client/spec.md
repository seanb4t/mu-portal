# Spec Delta

## MODIFIED Requirements

### Requirement: Ctrl+C quits the client only
By default, Ctrl+C and Ctrl+D SHALL run the entry `quit`. The first press of a key of `quit` SHALL NOT quit. A second press less than 2000 milliseconds after it, by the clock of the client, SHALL quit. The client SHALL then leave the alternate screen, restore the terminal and exit with status 0. The server and its worlds SHALL keep running. A later press SHALL count as a first press again. Any other key between the two SHALL cancel the quit.

#### Scenario: Quit
- **GIVEN** the client is attached to a server
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client exits with status 0
- **AND** `ListWorlds` on the server still returns each world in the state `connected`

#### Scenario: One press does not quit
- **GIVEN** the client is attached to a server, and no text waits for the server
- **WHEN** the user presses Ctrl+C
- **THEN** the client still runs

#### Scenario: Ctrl+D quits
- **GIVEN** the client is attached to a server, and the editor holds `hi`
- **WHEN** the user presses Ctrl+D
- **THEN** the client still runs, and the editor holds `hi`
- **WHEN** the user presses Ctrl+D again
- **THEN** the client exits with status 0

#### Scenario: A key sequence of quit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "quit"`
- **WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds
- **THEN** the client quits

#### Scenario: Two different keys of quit
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+C and then Ctrl+D
- **THEN** the client quits

#### Scenario: The second press just in time
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the user presses Ctrl+C at the time 1999 milliseconds
- **THEN** the client quits

#### Scenario: The second press too late
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the user presses Ctrl+C at the time 2000 milliseconds
- **THEN** the client does not quit, and the alert bar shows `press ctrl+c again to quit`
- **WHEN** the user presses Ctrl+C at the time 3000 milliseconds
- **THEN** the client quits

#### Scenario: Quit while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a warning line that contains `3 lines not sent yet`
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Quit while only the line with the server waits
- **GIVEN** the user typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a line that contains `1 line not sent yet`

#### Scenario: Another key between the two
- **GIVEN** the user pressed Ctrl+C, and the client did not quit
- **WHEN** the user types `x` and presses Ctrl+C
- **THEN** the client does not quit

### Requirement: The client restores the terminal
The client SHALL turn on mouse capture and bracketed paste at the start. When it exits, it SHALL turn off mouse capture, bracketed paste and each mode that it turned on, mode 2027 included. If it pushed kitty keyboard flags, it SHALL pop them. Then it SHALL leave the alternate screen.

#### Scenario: The modes at exit
- **GIVEN** a terminal that reports mode 2027 as known and off, so the client turned on mouse capture and mode 2027
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequences that turn off mouse capture and mode 2027 before it exits

#### Scenario: Mode 2027 was already on
- **GIVEN** a terminal that reports mode 2027 as on
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client writes the sequence that turns off mouse capture
- **AND** the client writes no sequence that turns off mode 2027

#### Scenario: Bracketed paste at the start and at exit
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes ESC `[?2004h` before its first frame
- **AND** the client writes ESC `[?2004l` before it exits

### Requirement: The client turns on the kitty keyboard protocol
The startup probe SHALL ask the terminal for its kitty keyboard flags, before the device attributes query. If the terminal answers, the client SHALL push the flag that disambiguates escape codes before its first frame. If the terminal does not answer before the probe stops, the client SHALL push no flag. A late answer SHALL NOT reach the editor.

#### Scenario: A terminal with the protocol
- **GIVEN** a terminal that answers the kitty keyboard query with ESC `[?0u`
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes ESC `[>1u` before its first frame
- **AND** the client writes ESC `[<1u` before it exits

#### Scenario: A terminal without the protocol
- **GIVEN** a terminal that answers the device attributes query and not the kitty keyboard query
- **WHEN** the user starts `mu client` and presses Ctrl+C two times
- **THEN** the client writes no ESC `[>1u` and no ESC `[<1u`

#### Scenario: Shift+Enter with the protocol
- **GIVEN** the client pushed the kitty keyboard flag, and the editor holds `a`
- **WHEN** the terminal sends ESC `[13;2u` and the user types `b`
- **THEN** the editor holds `a` and `b` on 2 rows
- **AND** the server records no event

#### Scenario: A late answer of the kitty keyboard query
- **GIVEN** a terminal that answers the queries only after the client draws its first frame
- **WHEN** the answers arrive, the kitty keyboard answer among them
- **THEN** the input line stays empty
- **AND** the client writes no ESC `[>1u`

## ADDED Requirements

### Requirement: The first press of a quit shows a hint
The first press of a key of `quit` SHALL show the hint `press <key> again to quit` in the alert bar, with the key name or the key sequence of that press. IF texts wait for the server, THEN the hint SHALL be `<count> not sent yet; press <key> again to quit and drop them`. The hint SHALL show only while the quit is armed. It SHALL replace no notice, and it SHALL add no line to the notices output. When it goes, the alert bar SHALL show what it showed before.

#### Scenario: The hint names the key
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+D
- **THEN** the alert bar shows `press ctrl+d again to quit`

#### Scenario: The hint names a key sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "quit"`
- **WHEN** the user presses Ctrl+G and then Q
- **THEN** the alert bar shows `press leader q again to quit`

#### Scenario: The hint with a text that waits
- **GIVEN** the user typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user presses Ctrl+C
- **THEN** the alert bar shows `1 line not sent yet; press ctrl+c again to quit and drop them`

#### Scenario: The hint goes after 2 seconds
- **GIVEN** the user pressed Ctrl+C at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 1999 milliseconds
- **THEN** the alert bar still shows `press ctrl+c again to quit`
- **WHEN** the clock of the client reaches 2000 milliseconds
- **THEN** the top row of the pane of `main` shows no alert bar

#### Scenario: Another key removes the hint
- **GIVEN** the user pressed Ctrl+C
- **WHEN** the user types `x`
- **THEN** the top row of the pane of `main` shows no alert bar, and the editor holds `x`

#### Scenario: The hint adds no line
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Ctrl+C
- **THEN** no output that shows the stream `notices` holds `press ctrl+c`

#### Scenario: The hint keeps an error of the world
- **GIVEN** the alert bar shows an error of `alpha/aria`, which has the focus
- **WHEN** the user presses Ctrl+C, and then types `x`
- **THEN** after the Ctrl+C the alert bar shows `press ctrl+c again to quit`
- **AND** after the `x` the alert bar shows the error

#### Scenario: The count follows the lines that wait
- **GIVEN** the user typed `one` and pressed Enter, the server did not answer yet, and the user pressed Ctrl+C
- **WHEN** the server takes the line
- **THEN** the alert bar shows `press ctrl+c again to quit`
