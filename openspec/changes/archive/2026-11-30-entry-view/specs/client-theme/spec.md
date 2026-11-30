## ADDED Requirements

### Requirement: The entry view parts have a style
The client SHALL draw the entry view with five more parts of the chrome: `modal-heading`, `modal-key`, `modal-match`, `modal-selected` and `modal-filter`. A layer SHALL set them in `[theme]`, as it sets each other part.

#### Scenario: The parts show with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.modal-selected.reverse = true` with the source `default`
- **AND** stdout holds `theme.modal-key.fg = "#e5c07b"` with the source `default`

### Requirement: The built-in styles of the entry view parts
The built-in theme SHALL also set these values, with no background color:
- `modal-heading`: `fg = "#c678dd"`, `bold = true`
- `modal-key`: `fg = "#e5c07b"`
- `modal-match`: `fg = "#61afef"`, `bold = true`
- `modal-selected`: `reverse = true`
- `modal-filter`: `fg = "#5c6370"`

The style of `modal-match` and the style of `modal-selected` SHALL add to the style of the cell under them.

#### Scenario: The selected row
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** each cell of the row of `send` inside the padding has the attribute `reverse`
- **AND** no cell of the row of `send-lines` has the attribute `reverse`

#### Scenario: A heading and a key
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses F1
- **THEN** the cells of the heading `Editor` have the color `#c678dd` and bold
- **AND** the cells of `ctrl+n` in the row of `focus-next` have the color `#e5c07b`

#### Scenario: A theme that changes the selection
- **GIVEN** `clients/global.toml` holds `[theme.modal-selected]` with `reverse = false` and `underline = true`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the cells of the row of `send` have the attribute `underline` and not `reverse`
