# client-config Specification

## Purpose
Defines the fields of a client layer that the server serves to a client: the keys table and the echo line, and how a bad binding makes its layer bad.

## Requirements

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

### Requirement: The echo field sets the echo line
The field `echo` SHALL be one of `show`, `dim` and `hide`, and its default SHALL be `dim`. With `show`, the client SHALL show the echo line of a send with no dim attribute. With `dim`, it SHALL show it with the dim attribute. With `hide`, it SHALL NOT show it.

#### Scenario: The default dims
- **GIVEN** the configuration directory of the server holds no `clients` directory, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the cells of `> hello` are dim

#### Scenario: Show
- **GIVEN** `clients/global.toml` holds `echo = "show"`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `> hello`, and its cells are not dim

#### Scenario: Hide
- **GIVEN** `clients/global.toml` holds `echo = "hide"`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `You say, "hello"`
- **AND** the screen shows no row that starts with `> `

#### Scenario: A bad echo value
- **GIVEN** `clients/global.toml` holds `echo = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `echo`

### Requirement: The fields of a client layer
A client layer SHALL hold only the field `echo` and the field `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]` and `[world-layouts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

#### Scenario: A server table
- **GIVEN** `clients/global.toml` holds `[server]` with `connect_wait_seconds = 2`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `server`

#### Scenario: An unknown field
- **GIVEN** `clients/global.toml` holds `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: Not TOML
- **GIVEN** `clients/global.toml` holds `echo = `, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and line 1

#### Scenario: A file that cannot be read
- **GIVEN** the test runs as a user that is not root, `<dir>/clients/global.toml` exists with mode 000, and a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`
- **AND** the exit status is 0

#### Scenario: The three new fields
- **GIVEN** `clients/global.toml` holds `layout = "bare"`, `[tabs]` with `label = "{character}"`, and `[statusline]` with `left = ["world"]`
- **AND** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
- **AND** stdout holds `layout = "bare"`, `label = "{character}"` and `left = ["world"]`, each with the source `clients/global.toml`

#### Scenario: A layout table
- **GIVEN** `clients/global.toml` holds `[layout]` with `shape = "wide"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `layout`

#### Scenario: An unknown field of tabs
- **GIVEN** `clients/global.toml` holds `[tabs]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: A world layouts table
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
- **AND** stdout holds `world-layouts."alpha/aria" = "bare"` with the source `clients/global.toml`

### Requirement: A bad binding makes its layer bad
A binding of `[keys]` SHALL make its layer bad in each of these cases:

- an unknown key or an unknown entry
- an entry that needs an argument
- a repeated modifier
- `shift` with a character that is not lowercase, such as a digit, a sign or a letter with no case
- a control character
- two names of one key in the same layer

The terminal reports Shift and such a character as the shifted character, such as `!`. The notice SHALL name the file and the binding.

#### Scenario: Two names of one key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "redo"` and `"shift+ctrl+z" = "undo"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `ctrl+shift+z` and `shift+ctrl+z`

#### Scenario: An uppercase key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+N" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `ctrl+N`

#### Scenario: A control character
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+\u007f" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`

#### Scenario: Shift with a digit
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+1" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `shift+1`

#### Scenario: An unknown entry
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "fly"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+n` and `fly`

#### Scenario: An unknown key name
- **GIVEN** `clients/global.toml` holds `[keys]` with `"hyper+n" = "quit"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml` and `hyper+n`

#### Scenario: An entry that needs an argument
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+f" = "focus"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr contains `clients/global.toml`, `alt+f` and `focus`

#### Scenario: A binding of Shift+Tab
- **GIVEN** `clients/global.toml` holds `[keys]` with `"shift+tab" = "focus-prev"`, and a server serves that directory with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user starts `mu client` and presses Shift+Tab
- **THEN** the top row shows `[gamma/gil]`

#### Scenario: A binding of Ctrl+Shift+Z
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+shift+z" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, types `h`, presses Ctrl+Z, and presses Ctrl+Shift+Z
- **THEN** the editor is empty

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
