# Spec Delta

## MODIFIED Requirements

### Requirement: Help opens the entry view in the help layout
The command `/help` and the entry `help` SHALL open the entry view in the help layout, and F1 SHALL run `help` by default. The title of the view SHALL be `Help`. The help layout SHALL list the entries under the heading of their group, in the order of the groups. Inside a group, the entries SHALL keep the order of the registry. A heading SHALL be a rule that holds the name of its group. The client SHALL add no line to the notices output for help.

#### Scenario: /help opens the help layout
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/help` and presses Enter
- **THEN** a modal with the title `Help` shows, and a row of it holds `Worlds`
- **AND** a later row of it starts with `connect [world]`
- **AND** the editor is empty
- **AND** after Esc, no row of `main` holds `connect [world]`

#### Scenario: The groups are in order
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the view has ten headings
- **AND** from top to bottom they are `Editor`, `History`, `Scroll`, `Focus`, `Worlds`, `Panes`, `Layouts`, `Arrange`, `Modal` and `Client`

### Requirement: Palette opens the entry view in the palette layout
The command `/commands` and the entry `commands` SHALL open the entry view in the palette layout. By default, Ctrl+Shift+P SHALL run `commands` in the panes and in a modal. The title of the view SHALL be `Commands`. The palette layout SHALL list each entry except the modal entries and the arrange entries, in one flat list, in the order of the registry, with no heading.

#### Scenario: Ctrl+Shift+P opens the palette
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** a modal with the title `Commands` shows
- **AND** its first row of entries starts with `send`
- **AND** no row of it holds `Worlds` alone

#### Scenario: The palette lists no modal entry
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** no row of the list starts with `modal-` or `arrange-`
- **AND** after Ctrl+Shift+P closes it and F1 opens the help, a row starts with `modal-run` and a row starts with `arrange-save`

### Requirement: The keys of an entry come from the keymaps in use
The keys of an entry SHALL be every key that binds it in the keymap of its context: the modal context for a modal entry, the arrange context for an arrange entry, and the panes for every other entry. That keymap includes the layers of the player. The keys SHALL show in the row of the help layout and in the detail area, in the key names of the configuration, joined by `, `, in the style of `modal-key`.

#### Scenario: The keys of an entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `send` holds `enter, ctrl+m`
- **AND** the row of `focus-next` holds `ctrl+n`

#### Scenario: The keys of an arrange entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `arrange-save` holds `enter`

#### Scenario: The keys of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds `ctrl+n` and `alt+n`

#### Scenario: A removed key does not show
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds no `ctrl+n`
