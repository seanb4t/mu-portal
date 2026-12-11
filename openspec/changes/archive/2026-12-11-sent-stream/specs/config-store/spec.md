## MODIFIED Requirements

### Requirement: An attached client gets a new configuration
After a reload that changes `clients/`, the server SHALL send a new store hash to each watching client. The server SHALL keep no state about a client. A client SHALL fetch its configuration when the hash differs, and SHALL apply a new revision without a restart. After a gap in its watch stream, the client SHALL compare the hash again. If a layer that applies to the client is bad after the reload, the client SHALL show one notice for it.

#### Scenario: A new binding works without a restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the user writes `[keys]` with `"alt+n" = "focus-next"` to `clients/devices/laptop.toml`, runs `mu config reload`, and presses Alt+N in the client
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload while the stream is down
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, connects through a relay, and the top row shows `[alpha/aria]`
- **WHEN** the relay cuts the connection and holds, the user writes `[keys]` with `"alt+n" = "focus-next"` to `clients/devices/laptop.toml` and runs `mu config reload`, and then the relay releases
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload across a server restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the server stops, the user writes `[keys]` with `"alt+n" = "focus-next"` to `clients/devices/laptop.toml`, and a new server starts on the same socket with the same directory
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A bad layer after a reload
- **GIVEN** `mu client` runs with the device `laptop`, `clients/devices/laptop.toml` holds `echo = "hide"`, and the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user writes `echo = "loud"` to that file and runs `mu config reload`
- **THEN** the screen shows a notice with `clients/devices/laptop.toml` and `echo`
- **AND** after the user types `hello` and presses Enter, the cells of `> hello` are dim

#### Scenario: A clients directory that turns unlistable
- **GIVEN** the test runs as a user that is not root, and `mu client` runs with the device `laptop` on a server that serves `<dir>`
- **WHEN** the user sets the mode of `<dir>/clients` to 000 and runs `mu config reload`
- **THEN** the screen shows a notice that contains `clients`

### Requirement: A client gets the notices of its bad layers at attach
When `mu client` attaches, it SHALL show one notice for each bad layer that applies to it, and SHALL run with the good layers.

#### Scenario: A bad device layer at attach
- **GIVEN** `clients/global.toml` holds `echo = "show"`, `clients/devices/laptop.toml` holds `echo = "loud"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the screen shows a notice with `clients/devices/laptop.toml` and `echo`
- **AND** the screen shows `> hello`, and its cells are not dim

### Requirement: mu layout prints layouts
`mu layout list` SHALL print each layout of `ListLayouts` with a picture of its panes, each pane with the name of its block. `mu layout show <name>` SHALL print the numbered lines of one layout and its picture. If the name is of a bad layout file, it SHALL write the notice of the file to stderr and exit with status 1.

#### Scenario: The picture of classic
- **GIVEN** `<dir>/clients/layouts/classic.toml` holds `place` with the lines `output`, `tabs above main` and `editor below main`, and a server serves `<dir>`
- **WHEN** the user runs `mu layout show classic`
- **THEN** stdout holds the three lines of `classic`
- **AND** stdout holds a picture with the words `tabs`, `main` and `editor` from top to bottom

#### Scenario: The picture of default
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout show default`
- **THEN** stdout holds the five lines of `default`
- **AND** stdout holds a picture with the words `tabs`, `main`, `editor` and `statusline` from top to bottom

### Requirement: EditLayout refuses what it cannot save
For a built-in layout, `EditLayout` SHALL need the device name, and SHALL save under that name. A change that the layout rules refuse SHALL be an error with the reason, and SHALL write nothing.

#### Scenario: An edit of a built-in layout
- **GIVEN** a server serves `<dir>`, which holds no `clients` directory
- **WHEN** the user runs `mu layout hide default tabs --device laptop`
- **THEN** `<dir>/clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet sent`
- **AND** `mu config show --device laptop` holds `layout = "laptop"`

#### Scenario: A bad edit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output` and `editor below main`, and a server serves that directory
- **WHEN** the user runs `mu layout hide mine editor`
- **THEN** the exit status is 1, and stderr contains `editor`
- **AND** the file still holds two lines
