# Spec Delta

## MODIFIED Requirements

### Requirement: The default keys of arrange mode
By default, the arrange context SHALL bind these keys, and no other key and no wheel step:

- Enter to `arrange-save`, and Esc to `arrange-cancel`
- the letters `a` to `z` to `arrange-pick-1` to `arrange-pick-26`
- Up, Down, Left and Right to `arrange-above`, `arrange-below`, `arrange-left` and `arrange-right`
- `=` to `arrange-stack`, `>` to `arrange-grow`, and `<` to `arrange-shrink`
- `-` to `arrange-hide`, and `plus` to `arrange-add`
- Ctrl+Z to `undo`, and Ctrl+C and Ctrl+D to `quit`

#### Scenario: Ctrl+C quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+C
- **THEN** the client still runs, and arrange mode is still on
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Ctrl+D quits in arrange mode
- **GIVEN** no text waits for the server, and arrange mode is on
- **WHEN** the user presses Ctrl+D two times
- **THEN** the client quits

#### Scenario: Another key cancels a quit in arrange mode
- **GIVEN** no text waits for the server, arrange mode is on, and the user pressed Ctrl+C
- **WHEN** the user presses Tab, then Ctrl+C
- **THEN** the client still runs
- **WHEN** the user presses Ctrl+Z, then Ctrl+C
- **THEN** the client still runs

#### Scenario: The wheel does nothing in arrange mode
- **GIVEN** the layout `default` is in use, the output scrolled back, and arrange mode is on
- **WHEN** the user turns the wheel down one step
- **THEN** the output shows the same rows
