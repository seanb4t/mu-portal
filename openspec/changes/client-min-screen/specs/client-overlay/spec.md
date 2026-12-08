## MODIFIED Requirements

### Requirement: The completion menu sits on the editor
A modal of the kind `completion` SHALL put the bottom row of its frame on the row above the editor that has the input focus. If a rule is above that editor, it SHALL go above the rule. Its left edge SHALL be at the column of the `/`, and it SHALL move left to stay inside the screen. Its width SHALL be at most the width of the screen. IF only its frame and some of its rows fit above the editor, THEN it SHALL show the rows that fit, from the first row of the screen.

#### Scenario: Above the editor
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the bottom row of the frame of the modal is the row above the rule of the editor
- **AND** the left edge of the frame is in column 1
- **AND** the editor row still shows `/disc`

#### Scenario: A short screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 8 rows, and the user typed `/la`
- **WHEN** the user presses Ctrl+Space
- **THEN** the frame of the modal starts in row 1 and ends above the rule of the editor
- **AND** the bottom row of the frame shows the rows in view as `1-<rows>/8`
- **AND** the editor row still shows `/la`

#### Scenario: A narrow screen
- **GIVEN** the client runs on a screen of 40 columns and 24 rows with a world whose id is 50 characters long, and the user typed `/connect `
- **WHEN** the user presses Ctrl+Space
- **THEN** the frame of the modal starts in column 1 and ends in column 40

### Requirement: The completion menu needs room above the editor
The frame and one row of the completion menu need 3 columns and 3 rows. IF they fit neither above nor below the editor, THEN `complete-menu` SHALL do nothing.

#### Scenario: No room above the editor
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the user typed `/disc`, and the screen changes to 80 columns and 3 rows
- **WHEN** the user presses Ctrl+Space, and the screen changes back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: No room on a screen of 2 columns
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the user typed `/disc`, and the screen changes to 2 columns and 24 rows
- **WHEN** the user presses Ctrl+Space, and the screen changes back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: An editor at the top of the screen
- **GIVEN** a layout whose first block on a screen of 80 columns and 24 rows is the editor, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the top row of the frame of the modal is the first row below the editor and the rule under it
- **AND** the editor row still shows `/disc`
