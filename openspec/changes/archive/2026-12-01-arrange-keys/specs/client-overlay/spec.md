# Spec Delta

## MODIFIED Requirements

### Requirement: A modal takes the mouse while it is open
While a modal is open, each step of the mouse wheel SHALL run the binding of `wheel-up` or `wheel-down` in the key context of the modal. The entry view uses the modal context, and the completion menu uses the completion context. By default, both bind `wheel-up` to `modal-up` and `wheel-down` to `modal-down`. Every other mouse event SHALL do nothing. A move SHALL NOT light a rule. A press SHALL NOT close the modal, give the focus to a pane, start a drag or select text.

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

#### Scenario: The wheel moves the completion menu
- **GIVEN** the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user turns the wheel down one step
- **THEN** the second row of the menu is selected

#### Scenario: The completion table binds the wheel of the menu
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"wheel-down" = "none"`, the user typed `/la`, and pressed Ctrl+Space
- **WHEN** the user turns the wheel down one step
- **THEN** the first row of the menu is still selected
