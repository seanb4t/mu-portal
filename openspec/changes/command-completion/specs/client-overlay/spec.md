# Spec Delta

## MODIFIED Requirements

### Requirement: A modal draws over the panes and moves none
The client SHALL show at most one modal. It SHALL draw the modal after every pane, the alert bar and the statusline, so the modal covers them. The client SHALL clear each cell under the modal before it draws the modal. Each pane SHALL keep its place and its rows. Each cell outside the modal SHALL show what it shows with no modal, in the style of `modal-backdrop` added to its own style. A modal of the kind `completion` SHALL add no backdrop.

#### Scenario: The panes keep their place
- **GIVEN** the client runs on a screen of 80 columns and 24 rows with the fake world `alpha/aria`, and `main` shows the line `hello`
- **WHEN** the user presses F1
- **THEN** a modal shows in the middle of the screen
- **AND** each row of `main` outside the modal shows the same text as before F1
- **AND** the row of the statusline shows the same text as before F1

#### Scenario: Events still show under the modal
- **GIVEN** the help modal is open, and the fake world `alpha/aria` has the focus
- **WHEN** the game sends the line `later`
- **THEN** after the user presses Esc, `main` shows the line `later`

#### Scenario: The completion menu has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** a modal shows, and no cell outside it has the attribute `dim`

### Requirement: The content of a modal gives its size
The width of a modal SHALL be its longest line, plus 2 columns of frame and 1 column of padding on each side. Its height SHALL be its lines, plus 2 rows of frame. The lines of the entry view SHALL be its filter row and the rows of its full help layout. The modal SHALL leave at least 2 columns on the left and on the right, and 1 row above and below. A modal that does not fit SHALL take the largest size inside that margin. The client SHALL center a modal of the entry view on the screen.

#### Scenario: A modal in the center
- **GIVEN** the client runs on a screen of 120 columns and 40 rows
- **WHEN** the user presses F1
- **THEN** the columns to the left and to the right of the frame of the modal differ in count by at most 1
- **AND** the rows above and below the frame differ in count by at most 1

#### Scenario: A screen too small for the help
- **GIVEN** the client runs on a screen of 40 columns and 12 rows
- **WHEN** the user presses F1
- **THEN** the frame of the modal starts in column 3 and row 2, and ends in column 38 and row 11

#### Scenario: The size follows a resize
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows
- **WHEN** the screen becomes 50 columns and 14 rows
- **THEN** the frame of the modal ends at least 2 columns before the right edge and at least 1 row before the bottom edge

## ADDED Requirements

### Requirement: The completion menu sits on the editor
A modal of the kind `completion` SHALL take the place of its lines and frame directly above the editor that has the input focus. Its left edge SHALL be at the column of the `/` of the command. IF it does not fit above the editor, THEN it SHALL show the rows that fit, from the first row of the screen. It SHALL NOT cover the editor. It SHALL fit inside the screen width.

#### Scenario: Above the editor
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the bottom row of the frame of the modal is row 21, the row above the rule of the editor
- **AND** the left edge of the frame is in column 1
- **AND** the editor row still shows `/disc`

#### Scenario: A short screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 8 rows, and the user typed `/la`
- **WHEN** the user presses Ctrl+Space
- **THEN** the frame of the modal starts in row 1 and ends above the rule of the editor
- **AND** the editor row still shows `/la`

### Requirement: The completion menu gives typing to the editor
WHILE a modal of the kind `completion` is open, a printable character SHALL go to the editor and not to a filter. This holds for each such character that the context does not bind. A paste SHALL close the menu and go to the editor. Each other key that the context does not bind SHALL close the menu and then go to the keymap of the panes.

#### Scenario: A letter reaches the editor
- **GIVEN** the user typed `/dis` and pressed Ctrl+Space
- **WHEN** the user types `c`
- **THEN** the editor holds `/disc`, and the menu is still open

#### Scenario: Left closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Left and types `x`
- **THEN** no modal shows, and the editor holds `/disxc`

### Requirement: Tab and Ctrl+Space in the modal context
By default, the modal context SHALL bind Tab to `modal-down`, Shift+Tab to `modal-up` and Ctrl+Space to `modal-close`. A layer SHALL be able to bind each of these keys in `[keys.modal]`, as it binds each other key of the context.

#### Scenario: Tab moves the selection
- **GIVEN** the view is open in the help layout, and the first entry is selected
- **WHEN** the user presses Tab, then Shift+Tab
- **THEN** after the Tab the second entry is selected
- **AND** after the Shift+Tab the first entry is selected

#### Scenario: Ctrl+Space closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+Space
- **THEN** no modal shows, and the editor holds `/disc`
