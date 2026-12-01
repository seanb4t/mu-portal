## ADDED Requirements

### Requirement: A key of the keys table can be a key sequence
A key of `[keys]` SHALL be a key name or a key sequence. A sequence SHALL be two to four steps with one space between them. Each step SHALL be a key name. The first step can also be the word `leader`. A sequence SHALL bind its entry as a key name does. `"none"` SHALL remove the sequence of that name, so that it shows in no list of keys. The canonical name of a sequence SHALL be the canonical name of each step, joined by one space.

#### Scenario: A sequence in a layer
- **GIVEN** `clients/devices/laptop.toml` holds `[keys]` with `"leader x n" = "layout-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"leader x n" = "layout-next" # clients/devices/laptop.toml`

#### Scenario: The canonical name of a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+ctrl+o w" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `"ctrl+shift+o w" = "focus-next"`

#### Scenario: None removes a default sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader f n" = "none"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G, F and N
- **THEN** the top row shows `[alpha/aria]`

### Requirement: A bad key sequence makes its layer bad
A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps. The notice SHALL name the file and the binding. These cases SHALL also make the layer bad:
- the word `leader` alone, or after the first step
- `esc` after the first step
- a wheel name in a sequence
- more than four steps, a space at an end, or two spaces in a row
- a sequence bound to `leader`
- a sequence in `[keys.modal]`, `[keys.completion]` or `[keys.arrange]`

#### Scenario: Too many steps
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o a b c d" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o a b c d`

#### Scenario: Two names of one sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+o w" = "quit"` and `"shift+ctrl+o w" = "help"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+shift+o w` and `shift+ctrl+o w`

#### Scenario: Four steps are a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o a b c" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `"ctrl+o a b c" = "quit"`
- **AND** stderr is empty

#### Scenario: The leader after the first step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o leader" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o leader`

#### Scenario: Esc as a later step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader esc" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `leader esc`

#### Scenario: A wheel step in a sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader wheel-up" = "scroll-top"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `leader wheel-up`

#### Scenario: A sequence that binds the leader
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o x" = "leader"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o x`

#### Scenario: A sequence in the modal table
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+o x" = "modal-close"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o x`

#### Scenario: A bad step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o hyper+x" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `hyper+x`

### Requirement: A key is not both a binding and the start of a sequence
IF one layer binds a key, and also a sequence whose first steps are that key, THEN the layer SHALL be bad. The notice SHALL name the file and both bindings. IF a binding of a later layer clashes in this way with an earlier binding, THEN only the later binding SHALL apply. An earlier binding is a binding of an earlier layer or of the defaults. The word `leader` SHALL clash only with the word `leader`.

#### Scenario: A clash in one layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "quit"` and `"ctrl+o w" = "focus-next"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+o and ctrl+o w clash`

#### Scenario: A later layer replaces a clashing sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o w" = "focus-next"`, and `clients/devices/laptop.toml` holds `[keys]` with `"ctrl+o" = "focus-prev"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the line `"ctrl+o" = "focus-prev" # clients/devices/laptop.toml`
- **AND** stdout holds no `ctrl+o w`

#### Scenario: A layer replaces a clashing default
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader f" = "focus-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Ctrl+G and F
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A sequence on the leader key replaces the default leader
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g x" = "focus-next"`, and a server serves that directory with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` and presses Ctrl+G and X
- **THEN** the top row shows `[beta/bryn]`

## MODIFIED Requirements

### Requirement: The guide lists the default keys of each context
The part "Default keys" of `docs/src/content/docs/guides/client.md` SHALL hold one table for each key context: `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`. Each table SHALL list the defaults of its context with their entries: each key, each key sequence and each wheel step. It SHALL hold no other row.

#### Scenario: The arrange table of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the fourth table of the part "Default keys"
- **THEN** it holds the row `ctrl+z` with `undo`, the row `a` with `arrange-pick-1`, and no row of a wheel step

#### Scenario: The wheel rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the first table of the part "Default keys"
- **THEN** it holds the row `wheel-up` with `scroll-up` and the row `wheel-down` with `scroll-down`

#### Scenario: The sequence rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the first table of the part "Default keys"
- **THEN** it holds the row `ctrl+g` with `leader` and the row `leader l n` with `layout-next`
