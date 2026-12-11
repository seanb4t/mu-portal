# Spec Delta

## MODIFIED Requirements

### Requirement: The default keys of the modal context
By default, the modal context SHALL bind Esc to `modal-close`, Enter to `modal-run` and Backspace to `modal-erase`. It SHALL bind F1 to `help`, Ctrl+Shift+P to `commands`, and Ctrl+C and Ctrl+D to `quit`. A first press of `quit` SHALL close the modal, so its hint shows. Up, Down, PageUp, PageDown, Home and End SHALL run `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom`. A modal entry SHALL NOT run as a command.

#### Scenario: Ctrl+C still quits
- **GIVEN** no text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+C
- **THEN** the modal closes, the alert bar shows `press ctrl+c again to quit`, and the client still runs
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Ctrl+D quits from a modal
- **GIVEN** no text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+D two times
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

### Requirement: The default keys of the completion context
By default, the completion context SHALL bind Tab to `modal-down`, Shift+Tab to `modal-up`, Enter to `modal-run`, Esc and Ctrl+Space to `modal-close`, Backspace to `modal-erase`, and Ctrl+C and Ctrl+D to `quit`. It SHALL bind no other key. The modal context SHALL keep its default keys.

#### Scenario: Tab moves the selection of the menu
- **GIVEN** the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user presses Tab, then Shift+Tab
- **THEN** after the Tab the second row of the menu is selected
- **AND** after the Shift+Tab the first row is selected

#### Scenario: Ctrl+Space closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+Space
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: Ctrl+D quits from the menu
- **GIVEN** no text waits for the server, and the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+D two times
- **THEN** the client quits

#### Scenario: Tab in the help does nothing
- **GIVEN** the view is open in the help layout, and the first entry is selected
- **WHEN** the user presses Tab
- **THEN** the first entry is still selected
