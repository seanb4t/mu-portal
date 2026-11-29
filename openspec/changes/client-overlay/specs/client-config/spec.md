## ADDED Requirements

### Requirement: The table keys.modal binds the keys of a modal
The keys of the modal context SHALL come from the table `[keys.modal]`, inside `[keys]`. It SHALL map a key to the name of a modal entry, to `help`, to `quit`, or to `"none"`. Its keys SHALL use the key names of `[keys]`. It SHALL merge key by key, as `[keys]` does. Each binding SHALL replace the default binding of that key in the modal context. A key bound to `"none"` SHALL do nothing in a modal. The keys that no layer names SHALL keep their defaults.

#### Scenario: A rebound key closes the modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f2" = "modal-close"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then F2
- **THEN** no modal shows

#### Scenario: A removed modal key
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"down" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and then Down
- **THEN** the modal still shows its first line on its first row

#### Scenario: The source of a modal key
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.modal]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.modal.q` with the value `modal-close` and the source `clients/devices/laptop.toml`

### Requirement: A bad binding of a modal key makes its layer bad
A binding of `[keys.modal]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. It SHALL also make its layer bad when it names an entry that is not a modal entry, `help` or `quit`. A binding of `[keys]` that names a modal entry SHALL make its layer bad. A table in `[keys]` other than `modal` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+n" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `focus-next`

#### Scenario: A modal entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+x" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+x` and `modal-close`

#### Scenario: An unknown key context
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"q" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `arrange`
