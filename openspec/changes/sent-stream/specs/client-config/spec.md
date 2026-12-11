## MODIFIED Requirements

### Requirement: The echo field sets the echo line
The field `echo` SHALL be one of `show`, `dim` and `hide`, and its default SHALL be `dim`. With `show`, the client SHALL show the echo line of a send with no dim attribute. With `dim`, it SHALL show it with the dim attribute. With `hide`, it SHALL NOT show it. Each of these SHALL hold in each output that shows the stream `sent`.

#### Scenario: The default dims
- **GIVEN** no client layer holds `echo`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the cells of `> hello` are dim

#### Scenario: Show
- **GIVEN** `clients/global.toml` holds `echo = "show"`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `> hello`, and its cells are not dim

#### Scenario: Hide
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `

#### Scenario: A bad echo value
- **GIVEN** `clients/global.toml` holds `echo = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `echo`
