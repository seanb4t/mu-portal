## ADDED Requirements

### Requirement: The echo of a send is in the stream sent
The client SHALL give the echo line of each player event the one stream `sent`, whatever streams the event carries. So the echo SHALL show only in an output that shows `sent`.

#### Scenario: The default layout shows no echo
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `, and no line that contains `sent`

#### Scenario: An output for the echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and no row that starts with `> `

#### Scenario: An output for the echo of all worlds
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent of all worlds right of main`, and the fake worlds `alpha/aria` and `beta/bob` exist
- **WHEN** the user sends `one` to `alpha/aria` and `two` to `beta/bob`
- **THEN** the pane of `sent` shows `alpha/aria: > one` and `beta/bob: > two`

## MODIFIED Requirements

### Requirement: Lines show their source
The client SHALL show a line from the game with the styles of its SGR sequences, and drop each other escape sequence. It SHALL show a line from the player with the prefix `> `. It SHALL show an event of the system or a credential as a system line. After that, the client SHALL show a tab as a space and each other control character as U+FFFD. Thus no text sends a sequence to the terminal.

#### Scenario: Prefixes
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the client shows `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and the system line `connect aria ****`

#### Scenario: Control characters
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line that holds BEL, DEL, a tab and the C1 character U+009B
- **THEN** the screen shows U+FFFD for each of BEL, DEL and U+009B, and a space for the tab

#### Scenario: Colors
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[1;31mred` ESC `[0m plain`
- **THEN** the screen shows `red plain`
- **AND** the cells of `red` are bold and red, and the cells of `plain` have the default style

#### Scenario: Other escape sequences
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` BEL `b` ESC `[2Jc`
- **THEN** the screen shows `abc`
- **AND** the rows of the screen above that line do not change

### Requirement: The echo line shows each line of a pose
The client SHALL split the echo line of a send at each `line_break` of its world, and show each part on its own row. The first row SHALL have the prefix `> ` and each other row two spaces. A world with no known `line_break` SHALL show the text in one row.

#### Scenario: The echo of a pose of two lines
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **AND** the world in focus is the fake world `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the pane of `sent` shows a row `> one` and the next row `  two`
- **AND** the screen shows no row that holds `one%rtwo` and starts with `> `
