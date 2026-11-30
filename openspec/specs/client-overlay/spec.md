# client-overlay Specification

## Purpose

Defines the modal of the terminal client, one box that the client draws over its panes. It covers the place, the size and the scroll of the modal, its key context, the mouse while it is open, and the help modal.

## Requirements

### Requirement: A modal draws over the panes and moves none
The client SHALL show at most one modal. It SHALL draw the modal after every pane, the alert bar and the statusline, so the modal covers them. The client SHALL clear each cell under the modal before it draws the modal. Each pane SHALL keep its place and its rows. Each cell outside the modal SHALL show what it shows with no modal, in the style of `modal-backdrop` added to its own style.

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

### Requirement: The content of a modal gives its size
The width of a modal SHALL be its longest line, plus 2 columns of frame and 1 column of padding on each side. Its height SHALL be its lines, plus 2 rows of frame. The lines of the entry view SHALL be its filter row and the rows of its full help layout. The modal SHALL leave at least 2 columns on the left and on the right, and 1 row above and below. A modal that does not fit SHALL take the largest size inside that margin. The client SHALL center the modal on the screen.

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

### Requirement: A modal has a frame and a title
A modal SHALL have a frame with rounded corners in the style of `modal-frame`. Its title SHALL be on the top row of the frame, in the style of `modal-title`. Its lines SHALL be in the style of `modal`. The cells of the modal SHALL keep the background of the terminal unless the theme sets one.

#### Scenario: The frame of the help
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses F1
- **THEN** the top left cell of the modal holds `╭`
- **AND** the top row of the frame holds `Help` in the color `#61afef` and bold
- **AND** no cell of the modal has a background color

### Requirement: A modal scrolls its lines
A modal SHALL open at its first line. IF the lines of a modal do not fit, THEN the bottom row of its frame SHALL show the rows in view as `<first>-<last>/<count>`. The move entries `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom` SHALL move the selection of the entry view. The modal SHALL scroll the fewest lines that bring the selected row into view.

#### Scenario: Page down in the help
- **GIVEN** the view is open in the help layout on a screen of 80 columns and 24 rows
- **AND** the modal shows its first line on its first row
- **WHEN** the user presses PageDown twice
- **THEN** the selected row shows in the modal
- **AND** the modal no longer shows its first line on its first row
- **AND** the bottom row of the frame holds a range that does not start with `1-`

#### Scenario: Down moves one line
- **GIVEN** the view is open in the help layout, does not fit, and the first entry is selected
- **WHEN** the user presses Down
- **THEN** the second entry is selected
- **AND** the modal still shows its first line on its first row
- **AND** the editor keeps its text and the history of sends is not walked

### Requirement: A scroll stays inside the lines of a modal
A scroll SHALL NOT go before the first line or past the last line. The last line SHALL be at most at the last row in view. This SHALL hold after a resize too.

#### Scenario: The scroll stops at the end
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows
- **WHEN** the user presses End, and then PageDown
- **THEN** the last row in the modal shows the last entry of the registry
- **AND** the bottom row of the frame ends its range with the count of the lines

#### Scenario: Up at the first line
- **GIVEN** the help modal is open and shows its first line
- **WHEN** the user presses Up, PageUp and Home
- **THEN** the modal still shows its first line on its first row

#### Scenario: A modal that fits does not scroll
- **GIVEN** the client runs on a screen of 200 columns and 80 rows, and the help modal is open
- **WHEN** the user presses Down, PageDown and End
- **THEN** the modal still shows its first line on its first row
- **AND** the bottom row of the frame holds no `/`

#### Scenario: A resize after the end
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows, and the user pressed End
- **WHEN** the screen becomes 200 columns and 80 rows
- **THEN** the modal shows its first line on its first row, and no row of the modal is empty

### Requirement: A modal has its own key context
While a modal is open, each key SHALL go to the key context of the modal, and not to the keymap of the panes. A key that the context binds SHALL run its entry. A printable character with no modifier, or with only Shift, that the context does not bind SHALL go to the filter of the entry view. A paste SHALL go to the filter of the entry view. Every other key that the context does not bind SHALL do nothing. The editor SHALL keep its text. No key SHALL send a text to a world while a modal is open.

#### Scenario: Typed text does not reach the editor
- **GIVEN** the editor holds `draft`, and the view is open in the help layout
- **WHEN** the user types `xyz`, pastes `pasted`, and presses Enter
- **THEN** the modal is still open
- **AND** the filter row holds `> xyzpasted`
- **AND** after Esc the editor holds `draft`
- **AND** the server records no player event

#### Scenario: An entry of the panes does nothing
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the view is open in the help layout
- **WHEN** the user presses Ctrl+N
- **THEN** after Esc `alpha/aria` still has the focus

### Requirement: The default keys of the modal context
By default, the modal context SHALL bind Esc to `modal-close`, Enter to `modal-run` and Backspace to `modal-erase`. It SHALL bind F1 to `help`, Ctrl+Shift+P to `commands` and Ctrl+C to `quit`. A first `quit` that waits for a second press SHALL close the modal, so its warning shows. Up, Down, PageUp, PageDown, Home and End SHALL run `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom`. A modal entry SHALL NOT run as a command.

#### Scenario: Ctrl+C still quits
- **GIVEN** no text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+C
- **THEN** the client quits

#### Scenario: Ctrl+C with a text that waits closes the modal
- **GIVEN** a text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+C
- **THEN** the modal closes
- **AND** the alert bar shows the warning that the text is not sent yet
- **AND** the client still runs

#### Scenario: A modal entry is no command
- **GIVEN** the client runs with the fake world `alpha/aria`, and no modal is open
- **WHEN** the user types `/modal-run` and presses Enter
- **THEN** the screen shows a warning line
- **AND** the editor holds `/modal-run`

### Requirement: The modal closes before the alert bar
IF a modal is open, THEN Esc SHALL run `modal-close` and do nothing else. In the argument step of the entry view, `modal-close` SHALL show the list again. Otherwise it SHALL close the modal. When the modal closes, each pane SHALL show what it shows with no modal. The next key SHALL go to the keymap of the panes.

#### Scenario: Esc closes the modal and keeps the alert bar
- **GIVEN** the alert bar shows an error, and the view is open in the help layout
- **WHEN** the user presses Esc
- **THEN** no modal shows
- **AND** the alert bar still shows the error
- **AND** after a second Esc the top row of the pane of `main` shows no alert bar

### Requirement: A modal takes the mouse while it is open
While a modal is open, each step of the mouse wheel SHALL run `modal-up` or `modal-down`. Every other mouse event SHALL do nothing. A move SHALL NOT light a rule. A press SHALL NOT close the modal, give the focus to a pane, start a drag or select text.

#### Scenario: A click under the modal
- **GIVEN** the editor has the input focus, the view is open in the help layout, and a second editor shows outside the modal
- **WHEN** the user presses the left button on the second editor
- **THEN** the modal is still open
- **AND** after Esc the first editor still has the input focus

#### Scenario: A move over a rule
- **GIVEN** the view is open in the help layout, and a rule between two panes shows outside the modal
- **WHEN** the mouse moves onto a cell of that rule
- **THEN** the cells of the rule keep the style of `rule`

#### Scenario: The wheel scrolls the modal
- **GIVEN** the view is open in the help layout, and the first entry is selected
- **WHEN** the user turns the wheel down one step
- **THEN** the second entry is selected
