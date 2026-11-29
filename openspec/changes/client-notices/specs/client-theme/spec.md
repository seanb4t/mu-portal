## MODIFIED Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline`, `hint`, `notice-info`, `notice-warning`, `notice-error` and `system`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles.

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

### Requirement: The theme table sets each field of a style
The table `[theme]` of a client layer SHALL hold one table for each part that it sets. The table of a part SHALL hold any of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline` and `reverse`. The table of `notice-info`, `notice-warning`, `notice-error` or `system` SHALL also hold the field `leader`. Each field SHALL merge as any other field of a client layer, so a later layer SHALL change only the fields that it names.

#### Scenario: A device changes one field
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/laptop.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/laptop.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device laptop`
- **THEN** the cells of `[alpha/aria]` are bold and underlined, with the foreground color green

## ADDED Requirements

### Requirement: The built-in styles of the notice parts
The built-in theme SHALL also set these values, with no background color:

- `notice-info`: `fg = "#61afef"`, `leader = "💬"`
- `notice-warning`: `fg = "#e5c07b"`, `leader = "🔶"`
- `notice-error`: `fg = "#e06c75"`, `bold = true`, `leader = "⛔"`
- `system`: `fg = "#7f848e"`, `leader = "🔌"`

#### Scenario: The leader defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.notice-error.leader = "⛔"` and `theme.notice-error.bold = true`, each with the source `default`
- **AND** stdout holds `theme.system.fg = "#7f848e"` with the source `default`

### Requirement: The leader of a part
A `leader` SHALL be a string of at most 4 graphemes with no control character. It SHALL merge as any other field of a client layer. IF a layer sets `leader` on a part other than `notice-info`, `notice-warning`, `notice-error` and `system`, THEN the layer SHALL be bad. IF a leader is too long, holds a control character or is not a string, THEN the layer SHALL be bad. The notice SHALL name the file of the layer and the path of the field.

#### Scenario: A leader of the user
- **GIVEN** `clients/global.toml` holds `[theme.notice-warning]` with `leader = "!!"`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the pane of `main` shows a line that starts with `!! ` and contains `unknown command`

#### Scenario: A leader on another part
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `leader = "x"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.tab.leader`

#### Scenario: A leader that is too long
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "abcde"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: A leader with a control character
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "\u001b"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: Four flags
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "🇺🇸🇺🇸🇺🇸🇺🇸"`, eight chars and four graphemes
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.system.leader` with the source `clients/global.toml`

#### Scenario: Five flags
- **GIVEN** `clients/global.toml` holds `[theme.system]` with `leader = "🇺🇸🇺🇸🇺🇸🇺🇸🇺🇸"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.system.leader`

#### Scenario: Four wide graphemes
- **GIVEN** `clients/global.toml` holds `[theme.notice-info]` with `leader = "🔵🔵🔵🔵"`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.notice-info.leader = "🔵🔵🔵🔵"` with the source `clients/global.toml`
