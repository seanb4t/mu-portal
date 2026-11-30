## MODIFIED Requirements

### Requirement: The keys table binds a key to an entry
`[keys]` SHALL map a key to the name of an entry that runs in the panes, or to `"none"`. A key SHALL be modifiers from `ctrl`, `alt`, `shift` and `super`, then one key, joined with `+`. That key SHALL be `plus`, `period`, a special key name, or one character other than an uppercase letter, a control character or `+`. `.` and `period` SHALL be one key. A binding SHALL replace the default of its key. A key bound to `"none"` SHALL do nothing. Keys that no layer names SHALL keep their defaults.

#### Scenario: A new binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: The default keys stay
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed binding
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+N
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A binding replaces a default
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "focus-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Ctrl+N
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: None on a key with a modifier
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+enter" = "none"`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hi` and presses Alt+Enter
- **THEN** the server records no player event
- **AND** the editor holds `hi`


### Requirement: The table keys.modal binds the keys of a modal
The keys of the modal context SHALL come from the table `[keys.modal]`, inside `[keys]`. It SHALL map a key to the name of a modal entry, to `help`, to `commands`, to `quit`, or to `"none"`. Its keys SHALL use the key names of `[keys]`. It SHALL merge key by key, as `[keys]` does. Each binding SHALL replace the default binding of that key in the modal context. A key bound to `"none"` SHALL do nothing in a modal. The keys that no layer names SHALL keep their defaults.

#### Scenario: A rebound key closes the modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f2" = "modal-close"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then F2
- **THEN** no modal shows

#### Scenario: A removed modal key
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"down" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then Down
- **THEN** the first entry of the view is still selected

#### Scenario: The source of a modal key
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.modal]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.modal.q` with the value `modal-close` and the source `clients/devices/laptop.toml`

#### Scenario: A modal key that runs the entry run
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"tab" = "modal-run"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`, presses Ctrl+Shift+P, types `focus-next` and presses Tab
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

### Requirement: A bad binding of a modal key makes its layer bad
A binding of `[keys.modal]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not a modal entry, `help`, `commands` or `quit`, THEN it SHALL also make its layer bad. A binding of `[keys]` that names a modal entry SHALL make its layer bad. A table in `[keys]` other than `modal` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+n" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `focus-next`

#### Scenario: A modal entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+x" = "modal-run"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+x` and `modal-run`

#### Scenario: An unknown key context
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"q" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `arrange`

## ADDED Requirements

### Requirement: The keys table holds the panes context
The table `[keys]` SHALL bind the keys of the panes context. The entries that run in the panes SHALL be each entry of the registry except the modal entries. `[keys]` SHALL hold no table except `[keys.modal]`.

#### Scenario: The palette on a key of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+p" = "commands"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses Alt+P
- **THEN** a modal with the title `Commands` shows
