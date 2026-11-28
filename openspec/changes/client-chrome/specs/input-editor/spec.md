## MODIFIED Requirements

### Requirement: The editor grows with its text
The editor SHALL take one row for each wrapped row of its text, and at least one row. It SHALL take at most 8 rows, and at most half the rows of the terminal, rounded down, but at least one. It SHALL leave each other pane of its split its smallest size. If the text has more rows, the editor SHALL scroll so that the row of the cursor shows.

#### Scenario: Three lines
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user types `one`, Ctrl+J, `two`, Ctrl+J and `three`
- **THEN** the editor takes rows 20 to 22 and shows `one`, `two` and `three`
- **AND** row 19 is the rule above the editor, and the output pane ends on row 18

#### Scenario: More rows than the limit
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user types the lines `1` to `12`, with Ctrl+J between each two
- **THEN** the editor takes rows 15 to 22 and shows the lines `5` to `12`

#### Scenario: A short terminal
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 10 rows
- **WHEN** the user types the lines `1` to `12`, with Ctrl+J between each two
- **THEN** the editor takes rows 6 to 8 and shows the lines `10` to `12`
- **AND** the output pane takes rows 3 and 4

#### Scenario: A terminal of 17 rows
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 17 rows
- **WHEN** the user types the lines `1` to `12`, with Ctrl+J between each two
- **THEN** the editor takes rows 8 to 15 and shows the lines `5` to `12`

#### Scenario: A terminal of 3 rows
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 3 rows
- **WHEN** the user types `one`, Ctrl+J, `two`, Ctrl+J and `three`
- **THEN** the editor takes row 3 and shows `three`

#### Scenario: A terminal of 1 row
- **GIVEN** the client runs in a terminal of 80 columns and 1 row
- **WHEN** the user types `one`, Ctrl+J, `two`, Ctrl+J and `three`
- **THEN** the client draws the frame, and the editor takes at most 1 row

#### Scenario: Back to one row
- **GIVEN** the editor shows 3 lines
- **WHEN** the user presses Enter
- **THEN** the editor takes 1 row, and the output pane takes the rows that the editor gave back

### Requirement: The terminal cursor is at the insertion point
After each frame, the client SHALL show the terminal cursor at the cell of the insertion point of the editor. An input method opens its box at that cell. If the text fills the last row of the editor exactly, the cursor SHALL be at the last column of that row.

#### Scenario: The cursor after typing
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user types `hello`
- **THEN** the terminal cursor shows, and it is on row 22 at column 6

#### Scenario: The cursor on a wrapped row after a wide grapheme
- **GIVEN** the client runs in a terminal of 20 columns
- **WHEN** the user types 18 letters `x`, then `漢字`
- **THEN** the terminal cursor is on the second row of the editor, at column 3, after `字`

#### Scenario: The cursor after a full row
- **GIVEN** the client runs in a terminal of 20 columns
- **WHEN** the user types 20 letters `x`
- **THEN** the editor takes 1 row, and the terminal cursor is on that row at column 20
