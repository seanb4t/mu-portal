# Spec Delta

## MODIFIED Requirements

### Requirement: A bad binding of a modal key makes its layer bad
A binding of `[keys.modal]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not a modal entry, `help`, `commands` or `quit`, THEN it SHALL also make its layer bad. A binding of `[keys]` that names a modal entry SHALL make its layer bad. A table in `[keys]` other than `modal` and `completion` SHALL make its layer bad. The notice SHALL name the file and the binding.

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

### Requirement: The keys table holds the panes context
The table `[keys]` SHALL bind the keys of the panes context. The entries that run in the panes SHALL be each entry of the registry except the modal entries. `[keys]` SHALL hold no table except `[keys.modal]` and `[keys.completion]`.

#### Scenario: The palette on a key of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+p" = "commands"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses Alt+P
- **THEN** a modal with the title `Commands` shows

## ADDED Requirements

### Requirement: The table keys.completion binds the keys of the completion menu
The keys of the completion context SHALL come from the table `[keys.completion]`, inside `[keys]`. It SHALL map a key to `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase`, `quit` or `"none"`. It SHALL use the key names of `[keys]` and merge key by key. A key bound to `"none"` SHALL close the menu and go to the keymap of the panes, as a key with no binding does.

#### Scenario: A rebound key of the menu
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"down" = "modal-down"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `/la`, presses Ctrl+Space and then Down
- **THEN** the menu is still open, and its second row is selected

#### Scenario: The source of a completion key
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.completion]` with `"q" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.completion.q` with the value `modal-close` and the source `clients/devices/laptop.toml`

### Requirement: A bad binding of a completion key makes its layer bad
IF a binding of `[keys.completion]` names an entry other than `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase` or `quit`, THEN it SHALL make its layer bad. Each case that makes a binding of `[keys]` bad SHALL also make it bad. The notice SHALL name the file and the binding.

#### Scenario: A modal entry that the menu does not use
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"home" = "modal-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `home` and `modal-top`
