## MODIFIED Requirements

### Requirement: The table keys.completion binds the keys of the completion menu
The keys of the completion context SHALL come from the table `[keys.completion]`, inside `[keys]`. It SHALL map a key to `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase`, `quit` or `"none"`. It SHALL use the key names of `[keys]` and merge key by key. A key bound to `"none"` SHALL do nothing while the menu is open. The menu SHALL stay open, and the editor SHALL NOT change.

#### Scenario: A rebound key of the menu
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"down" = "modal-down"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Down
- **THEN** the menu is still open, and its second row is selected

#### Scenario: The source of a completion key
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.completion]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.completion.q` with the value `modal-close` and the source `clients/devices/laptop.toml`

#### Scenario: A key of the menu bound to none
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"tab" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Tab
- **THEN** the menu is still open, and its first row is selected
- **AND** the editor holds `/la`
