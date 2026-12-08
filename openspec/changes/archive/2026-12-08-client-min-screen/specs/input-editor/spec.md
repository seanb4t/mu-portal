## MODIFIED Requirements

### Requirement: The editor wraps a long line
The editor SHALL wrap a line that is wider than its area at a space. It SHALL break inside a word only where the word is wider than the area. A wrap SHALL NOT change the text of the editor.

#### Scenario: A line wider than the editor
- **GIVEN** the client runs in a terminal of 40 columns
- **WHEN** the user types 10 words of 5 letters each, with a space between each two, and presses Enter
- **THEN** before the Enter, the editor shows the words on 2 rows, and no row starts or ends inside a word
- **AND** the server records one player event with the 59 characters as typed

#### Scenario: A word wider than the editor
- **GIVEN** the client runs in a terminal of 40 columns
- **WHEN** the user types 50 letters `x` with no space
- **THEN** the editor shows 40 letters on its first row and 10 on its second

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
- **WHEN** the user types `one`, Ctrl+J, `two`, Ctrl+J and `three`, and then the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty

#### Scenario: A terminal of 1 row
- **GIVEN** the client runs in a terminal of 80 columns and 1 row
- **WHEN** the user types `one`, Ctrl+J, `two`, Ctrl+J and `three`
- **THEN** row 1 shows `need 40x8, have 80x1`, and the client is still running

#### Scenario: A terminal of 8 rows
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 8 rows
- **WHEN** the user types the lines `1` to `12`, with Ctrl+J between each two
- **THEN** the last row of the editor shows `12`, the output pane takes 2 rows, and row 8 is the statusline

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
- **GIVEN** the client runs in a terminal of 40 columns
- **WHEN** the user types 38 letters `x`, then `漢字`
- **THEN** the terminal cursor is on the second row of the editor, at column 3, after `字`

#### Scenario: The cursor after a full row
- **GIVEN** the client runs in a terminal of 40 columns
- **WHEN** the user types 40 letters `x`
- **THEN** the editor takes 1 row, and the terminal cursor is on that row at column 40
