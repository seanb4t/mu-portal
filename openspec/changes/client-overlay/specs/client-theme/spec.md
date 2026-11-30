## MODIFIED Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error`, `system`, `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles, and only `modal-backdrop` adds to them.

#### Scenario: The tab in focus
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `beta/bryn` are not bold, with the foreground color red 127, green 132 and blue 142

#### Scenario: The rules and the statusline
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the cells of row 2 have the foreground color red 92, green 99 and blue 112
- **AND** the cells of `alpha/aria` in row 24 have the foreground color red 157, green 165 and blue 180

#### Scenario: A title row
- **GIVEN** the layout in use holds the lines `output`, `output as notices with main` and `editor below main`, `COLORTERM` is `truecolor`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[main]` are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of `notices` in the title row have the foreground color red 127, green 132 and blue 142

#### Scenario: A game line keeps its colors
- **GIVEN** `clients/global.toml` holds `[theme.title]` with `bg = "blue"` and `italic = true`, the world in focus is the fake world `alpha/aria`, and `COLORTERM` is `truecolor`
- **WHEN** the world sends a line whose text is red by an SGR sequence, and then a line with no SGR sequence
- **THEN** the cells of the first line have the foreground color red, and not a color of the theme
- **AND** the cells of the second line have the default foreground and background colors, and are not italic

## ADDED Requirements

### Requirement: The built-in styles of the modal parts
The built-in theme SHALL set these values, with no background color:
- `modal`: `fg = "#9da5b4"`
- `modal-frame`: `fg = "#61afef"`
- `modal-title`: `fg = "#61afef"`, `bold = true`
- `modal-backdrop`: no field

The style of `modal-backdrop` SHALL apply to each cell outside an open modal, on top of the style of that cell.

#### Scenario: The built-in backdrop changes no cell
- **GIVEN** the client runs with the built-in theme, and `main` shows a line of a game in red
- **WHEN** the user presses F1
- **THEN** each cell of that line outside the modal keeps its red color and has no `dim`

#### Scenario: A backdrop that dims
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`
- **WHEN** the user presses F1
- **THEN** each cell outside the modal has the attribute `dim`
- **AND** after Esc no cell has the attribute `dim`
