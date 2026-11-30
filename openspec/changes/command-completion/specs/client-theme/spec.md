# Spec Delta

## ADDED Requirements

### Requirement: The ghost text has a style
The client SHALL draw the ghost text of completion with the part `completion-ghost`. Its built-in style SHALL be `dim = true` and no other field. A layer SHALL set it in `[theme]`, as it sets each other part.

#### Scenario: The built-in style
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show`
- **THEN** stdout holds `theme.completion-ghost.dim = true` with the source `default`

#### Scenario: A layer sets the ghost text
- **GIVEN** `clients/global.toml` holds `[theme.completion-ghost]` with `fg = "green"`, and the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and no key comes for 250 ms
- **THEN** the cells of `onnect` have the foreground color green and the attribute `dim`
