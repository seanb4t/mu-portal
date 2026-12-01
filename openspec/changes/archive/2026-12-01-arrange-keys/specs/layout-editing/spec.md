# Spec Delta

## MODIFIED Requirements

### Requirement: Arrange mode marks each block
The command `/arrange` and the entry `arrange`, with the default key Alt+L, SHALL start arrange mode. In arrange mode, each block on the screen SHALL show a mark at its top left corner. The last row of the screen SHALL show the keys of the mode. Typed text SHALL NOT reach the editor, and the editor SHALL keep its text. Events of the worlds SHALL still show.

#### Scenario: The letters
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show `A`, the output shows `B`, the editor shows `C`, and the statusline shows `D`
- **AND** the last row contains `enter` and `esc`

#### Scenario: Typing in arrange mode
- **GIVEN** the user typed `draft` and then pressed Alt+L
- **WHEN** the user presses `z`, and then Esc
- **THEN** the editor holds `draft`

### Requirement: Arrange mode moves a block with three keys
The key of a pick slot SHALL pick the block of that slot. Then the key of a second slot names the second block. The key of `arrange-above`, `arrange-below`, `arrange-left` or `arrange-right` SHALL then place the first block on that side of the second. In place of that key, the key of `arrange-stack` SHALL stack the first block with the second. The screen SHALL show the result at once. A move that the layout rules refuse SHALL change nothing, and the last row SHALL show the reason.

#### Scenario: The tabs go below the output
- **GIVEN** the layout `default` is in use, the world in focus is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: A refused stack
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `c`, `b` and `=`
- **THEN** the layout does not change
- **AND** the last row contains `editor`

### Requirement: Arrange mode adds, hides and resizes
With no block picked, the key of `arrange-add` SHALL list the blocks that are not on the screen. Each one shows the key of the next free pick slot, and that key SHALL pick the block. With a block picked, the key of `arrange-grow` SHALL make it 5 percent of its split larger. The key of `arrange-shrink` SHALL make it 5 percent smaller. The key of `arrange-hide` SHALL hide it. The key of `undo` in `[keys.arrange]` SHALL undo the last change of this mode.

#### Scenario: Add the statusline
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the letter of `statusline`, `b` and the Down key
- **THEN** the bottom row above the keys of the mode is the statusline

#### Scenario: Undo
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user presses Ctrl+Z
- **THEN** the tabs show again

#### Scenario: A letter bound to undo still picks
- **GIVEN** `clients/global.toml` holds `[keys]` with `a = "undo"`, the layout `default` is in use, the world in focus is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: Undo on another key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"u" = "undo"`, and the layout `default` is in use
- **AND** arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user presses `u`
- **THEN** the tabs show again

### Requirement: Enter saves and Esc restores
In arrange mode, `arrange-save`, with the default key Enter, SHALL leave the mode and save the layout. If the mode changed nothing, it SHALL leave the mode and save nothing. `arrange-cancel`, with the default key Esc, with no block picked SHALL leave the mode and restore the layout from before the mode. With a block picked, it SHALL only drop the pick.

#### Scenario: Enter with no change
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses Enter
- **THEN** arrange mode is off, and the client asks the server for no save

#### Scenario: Esc restores
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses Esc
- **THEN** the tabs show again, and the server got no save

## ADDED Requirements

### Requirement: Arrange mode has its own key context
While arrange mode is on, each key and each wheel step SHALL go to the arrange context, and not to the keymap of the panes. A key that the context binds SHALL run its entry. A key with modifiers and no binding of its own SHALL run the binding of the same key with no modifier. Every other key SHALL do nothing. The arrange entries SHALL NOT run as commands.

#### Scenario: An entry of the panes does nothing
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and arrange mode is on
- **WHEN** the user presses Ctrl+N, then Esc
- **THEN** `alpha/aria` still has the focus

#### Scenario: An arrange entry is no command
- **GIVEN** the client runs with the fake world `alpha/aria`, and arrange mode is off
- **WHEN** the user types `/arrange-save` and presses Enter
- **THEN** the screen shows a warning line
- **AND** the editor holds `/arrange-save`

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind these keys, and no other key and no wheel step:

- Enter to `arrange-save`, and Esc to `arrange-cancel`
- the letters `a` to `z` to `arrange-pick-1` to `arrange-pick-26`
- Up, Down, Left and Right to `arrange-above`, `arrange-below`, `arrange-left` and `arrange-right`
- `=` to `arrange-stack`, `>` to `arrange-grow`, and `<` to `arrange-shrink`
- `-` to `arrange-hide`, and `plus` to `arrange-add`
- Ctrl+Z to `undo`, and Ctrl+C to `quit`

#### Scenario: Ctrl+C quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+C
- **THEN** the client quits

#### Scenario: The wheel does nothing in arrange mode
- **GIVEN** the layout `default` is in use, the output scrolled back, and arrange mode is on
- **WHEN** the user turns the wheel down one step
- **THEN** the output shows the same rows

### Requirement: The marks and the last row show the keys of the arrange keymap
The mark of the block in slot N, in the order of the screen, SHALL be the first key bound to `arrange-pick-N`. The mark SHALL be the key name in uppercase, such as `A` or `F2`. A block whose slot has no key SHALL show no mark. The last row SHALL name each key of the mode by its key name.

#### Scenario: A rebound pick key moves the mark
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"f2" = "arrange-pick-2"` and `"b" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the output shows `F2`

#### Scenario: The last row follows a rebind
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"` and `"enter" = "none"`, and the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the last row contains `s save`
- **AND** the last row does not contain `enter`
