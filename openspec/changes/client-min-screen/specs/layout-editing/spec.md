## MODIFIED Requirements

### Requirement: A new configuration ends an edit of the layout
Arrange mode and a drag of a border SHALL end with no save when the client takes a configuration with a new revision, when a save fails, when the focus moves to another world, and when the screen goes under 40 columns or under 8 rows. After a move of the focus, the layout from before the edit SHALL be back under that world. The client SHALL show a line that names what ended the edit, and after a small screen it SHALL show that line at the first frame that is big enough again.

#### Scenario: A new configuration ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on with a block picked
- **WHEN** the client takes a configuration with a new revision that names the layout `other`
- **THEN** arrange mode is off, and after Esc the layout `other` still holds its own lines

#### Scenario: A new configuration ends a drag
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **WHEN** the client takes a configuration with a new revision, and the user releases the mouse
- **THEN** the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: The same configuration keeps arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** the client takes a configuration with the revision that it has
- **THEN** arrange mode is still on, and no notice says that it ended

#### Scenario: A failed save ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** a save of the layout fails
- **THEN** arrange mode is off, and one notice contains `did not take the change` and `arrange mode ended`

#### Scenario: A focus move ends arrange mode
- **GIVEN** the layout `mine` is in use for both worlds, arrange mode is on, and the user hid the tabs in the mode
- **WHEN** the entry `focus-next` runs
- **THEN** arrange mode is off, the layout holds the tabs again, and a notice contains `the focus moved`

#### Scenario: A focus move ends a drag
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **WHEN** the user runs the command `/focus beta/bryn`, and then moves and releases the mouse
- **THEN** the plan holds the same five lines, the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: A small screen ends arrange mode
- **GIVEN** the layout `mine` is in use in a terminal of 80 columns and 24 rows, and arrange mode is on with a block picked
- **WHEN** the terminal becomes 30 columns and 24 rows, and then 80 columns and 24 rows
- **THEN** arrange mode is off, the layout `mine` holds the lines that it held before arrange mode, and a notice contains `the screen was too small`

### Requirement: A resize with no room is refused
A resize of a block SHALL be refused if no percent from 10 to 90 leaves the block and the rest of its split at the smallest size of a pane. The client SHALL say why: in the last row in arrange mode, and as a line of the notices after a drag.

#### Scenario: A larger block in a small split
- **GIVEN** a terminal of 40 columns and 24 rows, the layout `output`, `editor below main`, `output as x right of main`, `output as y below x`, `output as z1 right of y` and `output as z2 right of z1`, and arrange mode with `z1` picked
- **WHEN** the user presses `>`
- **THEN** the layout does not change, and the last row contains `no room`

#### Scenario: A border that cannot move
- **GIVEN** a terminal of 40 columns and 24 rows, and the layout `output`, `editor below main`, `output as x right of main`, `output as y below x`, `output as z1 right of y` and `output as z2 right of z1`
- **WHEN** the user drags the divider left of `z1` 3 columns to the left and releases
- **THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`
