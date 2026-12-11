## MODIFIED Requirements

### Requirement: The client names itself to the server
`mu client` SHALL ask the server for the configuration of the kind `tui`, the OS of the machine, and its device name. The OS SHALL be `macos` on macOS and `linux` on Linux.

#### Scenario: The kind layer applies
- **GIVEN** `clients/kinds/tui.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The device layer applies
- **GIVEN** `clients/devices/laptop.toml` holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `

#### Scenario: The OS layer applies
- **GIVEN** `clients/os/<os>.toml` for the OS of the test holds `echo = "hide"`, and a server serves that directory with the fake world `alpha/aria`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user starts `mu client --device laptop`, types `hello` and presses Enter
- **THEN** the pane of `sent` shows no row that starts with `> `
