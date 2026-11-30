## MODIFIED Requirements

### Requirement: The entry view parts have a style
The client SHALL draw the entry view with eight more parts of the chrome: `modal-heading`, `modal-key`, `modal-match`, `modal-selected`, `modal-filter`, `modal-name`, `modal-argument` and `modal-description`. A layer SHALL set them in `[theme]`, as it sets each other part.

#### Scenario: The parts show with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.modal-selected.reverse = true` with the source `default`
- **AND** stdout holds `theme.modal-key.fg = "#e5c07b"` with the source `default`
- **AND** stdout holds `theme.modal-name.fg = "#abb2bf"` with the source `default`

#### Scenario: A layer sets a new part
- **GIVEN** `clients/global.toml` holds `[theme.modal-description]` with `fg = "green"`
- **WHEN** the user presses F1
- **THEN** the cells of the description of `send` have the color green

## ADDED Requirements

### Requirement: The built-in styles of the row parts
The built-in theme SHALL also set these values, with no background color:
- `modal-name`: `fg = "#abb2bf"`, `bold = true`
- `modal-argument`: `fg = "#5c6370"`
- `modal-description`: `fg = "#7f848e"`

The style of `modal-match` and the style of `modal-selected` SHALL add to these styles.

#### Scenario: A layer sets the argument part
- **GIVEN** `clients/global.toml` holds `[theme.modal-argument]` with `fg = "green"`
- **WHEN** the user presses F1
- **THEN** the cells of `[world]` in the row of `connect` have the color green
- **AND** the cells of the filter hint `type to filter` keep the color `#5c6370`

#### Scenario: A match on a name
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses Ctrl+Shift+P and types `undo`
- **THEN** the cells of `undo` in the row of `undo` have the color `#61afef` and bold
