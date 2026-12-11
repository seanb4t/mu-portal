# Spec Delta

## MODIFIED Requirements

### Requirement: The client needs a screen of 40 columns and 8 rows
`mu client` SHALL draw its layout only on a screen of at least 40 columns and 8 rows. On a smaller screen it SHALL keep running, hide the cursor, and draw only the notice `need 40x8, have <columns>x<rows>` on the first row, cut at the right edge. WHILE a quit is armed, that row SHALL show the hint of the requirement "A small screen shows the hint of a quit" instead. The next draw on a big enough screen SHALL show the layout.

#### Scenario: A screen at the minimum
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 40 columns and 8 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

#### Scenario: A screen one column too narrow
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 39 columns and 24 rows
- **THEN** row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden

#### Scenario: A screen one row too short
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 7 rows
- **THEN** row 1 shows `need 40x8, have 80x7`, and the other rows are empty

#### Scenario: A screen of one cell
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 1 column and 1 row
- **THEN** the only cell shows `n`, and the client is still running

#### Scenario: A quit warning on a small screen
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and one line of `alpha/aria` waits to be sent
- **WHEN** the user presses Ctrl+C
- **THEN** the client is still running, and row 1 shows `1 unsent; ctrl+c again quits`

#### Scenario: The line is sent while a quit waits
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the server takes the line
- **THEN** row 1 shows `press ctrl+c again to quit`

#### Scenario: The screen grows back
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and shows the notice
- **WHEN** the terminal becomes 80 columns and 24 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

### Requirement: Below the minimum only quit acts
On a screen under 40 columns or under 8 rows, a key that runs the entry `quit` SHALL run it as on a larger screen. Each other key, each paste and each mouse event SHALL do nothing, except that another key SHALL cancel a quit that waits for its second press, whether a key or `/quit` armed it. A key sequence that waits for its next key SHALL end with no entry run.

#### Scenario: Typing does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows with the fake world `alpha/aria`, and the editor holds `draft`
- **WHEN** the user types `hi` and presses Enter, and then the terminal becomes 80 columns and 24 rows
- **THEN** the server records no player event, and the editor holds `draft`

#### Scenario: A paste does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and the editor is empty
- **WHEN** the user pastes `hello`, and then the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty

#### Scenario: Quit works
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and no line waits to be sent
- **WHEN** the user presses Ctrl+C two times
- **THEN** the client exits with status 0

#### Scenario: Another key cancels a quit
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the user presses `x` and then Ctrl+C
- **THEN** the client is still running, and the line still waits to be sent

#### Scenario: Another key cancels a /quit
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user submitted `/quit`
- **WHEN** the terminal becomes 30 columns and 24 rows, and the user presses `x` and then Ctrl+C
- **THEN** the client is still running, and the line still waits to be sent

#### Scenario: A key sequence ends
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows with the built-in keys, and the user pressed Ctrl+G
- **WHEN** the terminal becomes 30 columns and 24 rows, the user presses `h`, and the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty, and a key `h` after that goes into the editor

## ADDED Requirements

### Requirement: A small screen shows the hint of a quit
On a screen under 40 columns or under 8 rows, WHILE a key armed a quit, the first row SHALL show `press <key> again to quit`. IF lines also wait to be sent, THEN it SHALL show `<count> unsent; <key> again quits`. WHILE `/quit` armed a quit and lines wait to be sent, the row SHALL show `<count> unsent; quit again drops them`. The row SHALL show the size again after the arm ends.

#### Scenario: A quit hint on a small screen
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and no line waits to be sent
- **WHEN** the user presses Ctrl+C at the time 0 of the clock of the client
- **THEN** the client is still running, and row 1 shows `press ctrl+c again to quit`
- **WHEN** the clock of the client reaches 2000 milliseconds
- **THEN** row 1 shows `need 40x8, have 30x24`

#### Scenario: A /quit warning on a small screen
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user submitted `/quit`
- **WHEN** the terminal becomes 30 columns and 24 rows
- **THEN** row 1 starts with `1 unsent; quit again drops`
