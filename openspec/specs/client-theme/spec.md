# client-theme Specification

## Purpose

Defines how the terminal client styles its chrome: the parts of the chrome and the style of each part. It also covers the table `[theme]`, the built-in theme, and 24-bit colors on a terminal without them.

## Requirements

### Requirement: Each part of the chrome has a style
The client SHALL draw each part of the chrome with the style of that part in the theme. The parts SHALL be `tab`, `tab-focus`, `tab-unseen`, `rule`, `rule-active`, `title`, `title-front`, `statusline` and `hint`. The style of a part SHALL apply to the cells of that part only. The lines of a game SHALL keep their own styles.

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

### Requirement: The built-in theme
The built-in theme SHALL set these values, and no part SHALL have a background color:

- `tab`: `fg = "#7f848e"`
- `tab-focus`: `fg = "#61afef"`, `bold = true`
- `tab-unseen`: `fg = "#e5c07b"`, `bold = true`
- `rule`: `fg = "#5c6370"`
- `rule-active`: `fg = "#61afef"`, `bold = true`
- `title`: `fg = "#7f848e"`
- `title-front`: `fg = "#61afef"`, `bold = true`
- `statusline`: `fg = "#9da5b4"`
- `hint`: `fg = "#7f848e"`, `italic = true`

#### Scenario: The defaults with their source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "#61afef"` and `theme.tab-focus.bold = true`, each with the source `default`
- **AND** stdout holds `theme.hint.italic = true` with the source `default`

#### Scenario: No background
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** each cell of the screen that is not part of a game line has the default background color

### Requirement: The theme table sets each field of a style
The table `[theme]` of a client layer SHALL hold one table for each part that it sets. The table of a part SHALL hold any of the fields `fg`, `bg`, `bold`, `dim`, `italic`, `underline` and `reverse`. Each field SHALL merge as any other field of a client layer, so a later layer SHALL change only the fields that it names.

#### Scenario: A device changes one field
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"`, and `clients/devices/laptop.toml` holds `[theme.tab-focus]` with `bold = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.tab-focus.fg = "green"` with the source `clients/global.toml`
- **AND** stdout holds `theme.tab-focus.bold = false` with the source `clients/devices/laptop.toml`

#### Scenario: The client draws the merged style
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "green"` and `underline = true`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client --device laptop`
- **THEN** the cells of `[alpha/aria]` are bold and underlined, with the foreground color green

### Requirement: The values of a color
A color SHALL be one of these values:

- `default`: the color of the terminal
- a name of the 16 colors: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan` and `white`, and each of these with the prefix `bright-`
- an integer from 0 to 255: that index of the 256-color table
- `#` and six hexadecimal digits, in either case: a 24-bit color

#### Scenario: An index
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `fg = 244`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `beta/bryn` have the foreground color of index 244

#### Scenario: Upper-case digits
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `fg = "#7F848E"`, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client` with the fake worlds `alpha/aria` and `beta/bryn`
- **THEN** the cells of `beta/bryn` have the foreground color red 127, green 132 and blue 142

#### Scenario: The default color
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "default"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the default foreground color, and are bold

### Requirement: A bad theme makes its layer bad
IF the table `[theme]` of a layer holds an unknown part, an unknown field, a bad color or an attribute that is not a boolean, THEN the layer SHALL be bad. The notice SHALL name the file of the layer and the path of the field.

#### Scenario: An unknown part
- **GIVEN** `clients/global.toml` holds `[theme.banner]` with `fg = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.banner`

#### Scenario: An unknown field of a theme
- **GIVEN** `clients/global.toml` holds `[theme.tab]` with `blink = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.tab.blink`

#### Scenario: A bad color
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `fg = "#12345"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.fg`

#### Scenario: An index out of range
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `fg = 256`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.fg`

#### Scenario: An attribute that is not a boolean
- **GIVEN** `clients/global.toml` holds `[theme.rule]` with `bold = "yes"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `theme.rule.bold`

### Requirement: A terminal without 24-bit color gets the closest indexed color
WHERE `COLORTERM` is neither `truecolor` nor `24bit`, the client SHALL draw each 24-bit theme color as the closest color of the 256-color table. A name, an index and `default` SHALL stay as they are.

#### Scenario: No COLORTERM
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is not set, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color of index 75

#### Scenario: 24bit
- **GIVEN** the configuration directory of the server holds no `clients` directory, `COLORTERM` is `24bit`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color red 97, green 175 and blue 239

#### Scenario: A name stays a name
- **GIVEN** `clients/global.toml` holds `[theme.tab-focus]` with `fg = "cyan"`, `COLORTERM` is not set, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the cells of `[alpha/aria]` have the foreground color cyan

### Requirement: The client applies a new theme live
WHEN an attached client gets a configuration with another theme, the client SHALL draw the new theme at the next draw.

#### Scenario: A reload changes a color
- **GIVEN** a client shows the fake world `alpha/aria` with the built-in theme
- **WHEN** the user writes `[theme.tab-focus]` with `fg = "magenta"` to `clients/global.toml`, and runs `mu config reload`
- **THEN** the cells of `[alpha/aria]` have the foreground color magenta
