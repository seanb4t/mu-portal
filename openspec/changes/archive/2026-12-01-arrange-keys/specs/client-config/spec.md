# Spec Delta

## MODIFIED Requirements

### Requirement: A bad binding of a modal key makes its layer bad
A binding of `[keys.modal]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not a modal entry, `help`, `commands` or `quit`, THEN it SHALL also make its layer bad. A binding of `[keys]` that names a modal entry SHALL make its layer bad. A table in `[keys]` other than `modal`, `completion` and `arrange` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+n" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `focus-next`

#### Scenario: A modal entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+x" = "modal-run"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+x` and `modal-run`

#### Scenario: An unknown key context
- **GIVEN** `clients/global.toml` holds `[keys.editor]` with `"q" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `editor`

### Requirement: The keys table holds the panes context
The table `[keys]` SHALL bind the keys of the panes context. The entries that run in the panes SHALL be each entry of the registry except the modal entries and the arrange entries. `[keys]` SHALL hold no table except `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`.

#### Scenario: The palette on a key of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+p" = "commands"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses Alt+P
- **THEN** a modal with the title `Commands` shows

#### Scenario: An arrange entry in the keys table
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+s" = "arrange-save"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+s` and `arrange-save`

## ADDED Requirements

### Requirement: The table keys.arrange binds the keys of arrange mode
The keys of the arrange context SHALL come from the table `[keys.arrange]`, inside `[keys]`. It SHALL map a key to the name of an arrange entry, to `undo`, to `quit`, or to `"none"`. It SHALL use the key names of `[keys]` and merge key by key. Each binding SHALL replace the default binding of that key in arrange mode. A key bound to `"none"` SHALL do nothing in arrange mode. The keys that no layer names SHALL keep their defaults.

#### Scenario: A rebound save key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"s" = "arrange-save"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L, `a`, `-` and then `s`
- **THEN** arrange mode is off
- **AND** the tabs do not show, and the client asked the server for a save

#### Scenario: A removed arrange key
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"esc" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses Alt+L and then Esc
- **THEN** arrange mode is still on

#### Scenario: The source of an arrange key
- **GIVEN** `clients/devices/laptop.toml` holds `[keys.arrange]` with `"q" = "arrange-cancel"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.arrange.q` with the value `arrange-cancel` and the source `clients/devices/laptop.toml`

### Requirement: A bad binding of an arrange key makes its layer bad
A binding of `[keys.arrange]` SHALL make its layer bad in each case that makes a binding of `[keys]` bad. IF it names an entry that is not an arrange entry, `undo` or `quit`, THEN it SHALL also make its layer bad. A binding of `[keys]`, `[keys.modal]` or `[keys.completion]` that names an arrange entry SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: An entry of the panes in the arrange table
- **GIVEN** `clients/global.toml` holds `[keys.arrange]` with `"ctrl+n" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+n` and `focus-next`

#### Scenario: An arrange entry in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"q" = "arrange-cancel"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `q` and `arrange-cancel`

### Requirement: A wheel name binds a step of the mouse wheel
The key names SHALL include `wheel-up` and `wheel-down`, one for each step of the mouse wheel. `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]` SHALL each take them, with the entries of that table. A binding of a wheel name SHALL replace the default of that step in its context. A wheel name bound to `"none"` SHALL make that step do nothing. A wheel step with a modifier held SHALL run the binding of the step.

#### Scenario: The wheel focuses the next world
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and turns the wheel down one step
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A removed wheel step in a modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"wheel-down" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and turns the wheel down one step
- **THEN** the first entry of the view is still selected

#### Scenario: The source of a wheel binding
- **GIVEN** `clients/devices/laptop.toml` holds `[keys]` with `"wheel-up" = "scroll-page-up"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `keys.wheel-up` with the value `scroll-page-up` and the source `clients/devices/laptop.toml`

### Requirement: A wheel name takes no modifier
A key name that joins a modifier and `wheel-up` or `wheel-down` SHALL make its layer bad. The notice SHALL name the file and the binding.

#### Scenario: Ctrl with the wheel
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+wheel-up" = "scroll-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+wheel-up`

### Requirement: The guide lists the default keys of each context
The part "Default keys" of `docs/src/content/docs/guides/client.md` SHALL hold one table for each key context: `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`. Each table SHALL list each default key and each default wheel step of its context, with its entry, and no other row.

#### Scenario: The arrange table of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the fourth table of the part "Default keys"
- **THEN** it holds the row `ctrl+z` with `undo`, the row `a` with `arrange-pick-1`, and no row of a wheel step

#### Scenario: The wheel rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the first table of the part "Default keys"
- **THEN** it holds the row `wheel-up` with `scroll-up` and the row `wheel-down` with `scroll-down`
