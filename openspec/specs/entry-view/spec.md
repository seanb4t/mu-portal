# entry-view Specification

## Purpose

TBD - created by archiving change entry-view. Update Purpose after archive.

## Requirements

### Requirement: Help opens the entry view in the help layout
The command `/help` and the entry `help` SHALL open the entry view in the help layout, and F1 SHALL run `help` by default. The title of the view SHALL be `Help`. The help layout SHALL list the entries under the heading of their group, in the order of the groups. Inside a group, the entries SHALL keep the order of the registry. A heading SHALL be the name of its group, in the style of `modal-heading`. The client SHALL add no line to the notices output for help.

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
- **THEN** the view has nine headings
- **AND** from top to bottom they are `Editor`, `History`, `Scroll`, `Focus`, `Worlds`, `Panes`, `Layouts`, `Modal` and `Client`

### Requirement: Palette opens the entry view in the palette layout
The command `/commands` and the entry `commands` SHALL open the entry view in the palette layout. By default, Ctrl+Shift+P SHALL run `commands` in the panes and in a modal. The title of the view SHALL be `Commands`. The palette layout SHALL list each entry except the modal entries, in one flat list, in the order of the registry, with no heading.

#### Scenario: Ctrl+Shift+P opens the palette
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** a modal with the title `Commands` shows
- **AND** its first row of entries starts with `send`
- **AND** no row of it holds `Worlds` alone

#### Scenario: The palette lists no modal entry
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** no row of the list starts with `modal-`
- **AND** after Ctrl+Shift+P closes it and F1 opens the help, a row starts with `modal-run`

### Requirement: Help and palette close or switch the view
IF the view is open in the layout of `help` or `commands`, THEN that entry SHALL close it. IF the view is open in the other layout, THEN the entry SHALL switch the view to its own layout and keep the filter. In the argument step, `help` SHALL leave the step and switch to the help layout with the filter of the list. In the argument step, `commands` SHALL close the view. Arrange mode SHALL keep its keys, so `help` and `commands` SHALL do nothing while it is on.

#### Scenario: F1 closes the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user presses F1
- **THEN** no modal shows

#### Scenario: Switch from the help to the palette
- **GIVEN** the view is open in the help layout, and the filter holds `lay`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `lay`

#### Scenario: Ctrl+Shift+P closes the palette
- **GIVEN** the view is open in the palette layout
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** no modal shows

#### Scenario: F1 in the argument step
- **GIVEN** the view is open in the palette layout, the filter holds `conn`, and the user opened the argument step of `connect`
- **WHEN** the user presses F1
- **THEN** the title of the modal is `Help`
- **AND** the filter row holds `> conn`

#### Scenario: No help in arrange mode
- **GIVEN** arrange mode is on
- **WHEN** the user presses F1
- **THEN** no modal shows, and arrange mode is still on

### Requirement: A row shows the entry, its keys and its description
In the help layout, each row of an entry SHALL show its name and the text of its argument, then its keys, then its description. The text of the argument SHALL be `<word>` for a required argument and `[word]` for an optional one, with the word of its kind. In the rows of the view, the keys SHALL start in one column, and the descriptions SHALL start in a second column. A row wider than the view SHALL be cut at the right padding.

#### Scenario: The columns line up
- **GIVEN** the client runs on a screen of 160 columns and 60 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the description of `send` and the description of `connect` start in the same column

### Requirement: A row of the palette has no keys
In the palette layout, a row of an entry SHALL show its name and the text of its argument, then its description, with no keys. The descriptions SHALL start in one column.

#### Scenario: The palette has no keys column
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the row of `send` holds no `enter`

### Requirement: The detail area shows the selected entry
The entry view SHALL have a detail area at its bottom, inside the frame. The area SHALL hold a rule in the style of `modal-frame`, then two rows. The rows SHALL hold the keys of the selected entry in the style of `modal-key`, or `no key` for an entry with no key. Then they SHALL hold ` · ` and the full description of the entry, wrapped.

#### Scenario: The detail of the selected entry
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `quit`
- **THEN** the detail area starts with `ctrl+c · leave the client`
- **AND** it ends with `the lines not sent yet`

#### Scenario: An entry with no key
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `layout-use`
- **THEN** the detail area starts with `no key · set the layout of this device`

### Requirement: The detail area follows the step and the size
In the argument step, the detail area SHALL show the entry of the step. With no entry selected, its rows SHALL be empty. IF the box has fewer than 2 rows for the list, THEN the view SHALL have no detail area.

#### Scenario: The detail in the argument step
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `connect` and presses Enter
- **THEN** the detail area starts with `no key · connect a world`

#### Scenario: No detail in a small box
- **GIVEN** the client runs on a screen of 40 columns and 9 rows
- **WHEN** the user presses F1
- **THEN** the modal holds no rule row under the list

### Requirement: The keys of an entry come from the keymaps in use
The keys of an entry SHALL be every key that binds the entry in the keymap in use. They SHALL show in its row of the help layout and in the detail area. That keymap includes the layers of the player. They SHALL show in the key names of the configuration, joined by `, `, in the style of `modal-key`. The keys of a modal entry SHALL come from the keymap of the modal context. The keys of every other entry SHALL come from the keymap of the panes.

#### Scenario: The keys of an entry
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `send` holds `enter, ctrl+m`
- **AND** the row of `focus-next` holds `ctrl+n`

#### Scenario: The keys of a layer
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+n" = "focus-next"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds `ctrl+n` and `alt+n`

#### Scenario: A removed key does not show
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+n" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `focus-next` holds no `ctrl+n`

### Requirement: The filter takes the typed text
The entry view SHALL have a filter row at its top, inside the frame. The row SHALL show `> ` and the text of the filter. With an empty filter, the row SHALL show `type to filter` in the style of `modal-filter`. A printable character with no modifier, or with only Shift, that `[keys.modal]` does not bind SHALL go to the end of the filter. The cursor of the terminal SHALL show at the end of the filter. The editor SHALL keep its text.

#### Scenario: Typed text goes to the filter
- **GIVEN** the editor holds `draft`, and the view is open in the palette layout
- **WHEN** the user types `foc`
- **THEN** the filter row holds `> foc`
- **AND** after Esc the editor holds `draft`
- **AND** the server records no player event

#### Scenario: A bound letter does not filter
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"q" = "modal-close"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client`, presses F1 and types `q`
- **THEN** no modal shows

### Requirement: Backspace and a paste edit the filter
A paste SHALL add its first line to the end of the filter. A carriage return SHALL end a line, as a line feed does, and a tab or a control character SHALL NOT reach the filter. `modal-erase` SHALL remove the last character of the filter. With an empty filter, `modal-erase` SHALL do nothing.

#### Scenario: Backspace removes a character
- **GIVEN** the view is open, and the filter holds `foc`
- **WHEN** the user presses Backspace
- **THEN** the filter row holds `> fo`

#### Scenario: Backspace on an empty filter
- **GIVEN** the view is open in the palette layout with an empty filter
- **WHEN** the user presses Down and then Backspace
- **THEN** the filter row holds `type to filter`
- **AND** the row of `send-lines` is selected

#### Scenario: A paste with a carriage return
- **GIVEN** the view is open with an empty filter
- **WHEN** the user pastes `lay`, a tab, `out`, a carriage return and `x`
- **THEN** the filter row holds `> layout`

#### Scenario: A paste goes to the filter
- **GIVEN** the view is open with an empty filter
- **WHEN** the user pastes `layout` and a line break and `x`
- **THEN** the filter row holds `> layout`

### Requirement: The filter ranks the entries that match
IF the filter holds text, THEN each layout SHALL show one flat list of the entries that match it, with no heading. The list SHALL be in the order of the score of the match. The match SHALL read the name of the entry and its description. The match SHALL ignore case, unless the filter holds an uppercase letter. Rows with the same score SHALL keep the order of the registry.

#### Scenario: A filter in the help
- **GIVEN** the view is open in the help layout
- **WHEN** the user types `discon`
- **THEN** the first row of entries starts with `disconnect`
- **AND** no row of the view holds `Worlds` alone

#### Scenario: Case does not matter
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `UNDO`, and then removes it and types `undo`
- **THEN** after `UNDO` the list shows `no match`
- **AND** after `undo` the first row of entries starts with `undo`

### Requirement: The view marks the match
The characters of a row that match the filter SHALL be in the style of `modal-match`. IF no entry matches, THEN the list SHALL show the one row `no match`.

#### Scenario: The matched characters
- **GIVEN** the client runs with the built-in theme, and the view is open in the palette layout
- **WHEN** the user types `quit`
- **THEN** the four cells of `quit` in the first row of entries have the color `#61afef` and bold

#### Scenario: No match
- **GIVEN** the view is open
- **WHEN** the user types `zzzz`
- **THEN** the list shows the one row `no match`
- **AND** after Enter the modal still shows

### Requirement: The view has a selection
The entry view SHALL select one row of an entry, in the style of `modal-selected`. When the view opens, and when the filter changes, the selection SHALL be on the first row of an entry. A heading and the row `no match` SHALL NOT be selected. The view SHALL scroll so the selected row is in view.

#### Scenario: End selects the last entry
- **GIVEN** the view is open on a screen of 80 columns and 24 rows
- **WHEN** the user presses End
- **THEN** the last entry of the list is selected and shows in the view

### Requirement: The move entries move the selection
`modal-up` and `modal-down` SHALL move the selection by one row of an entry. `modal-page-up` and `modal-page-down` SHALL move it by the rows in view less one, and by at least one row. `modal-top` and `modal-bottom` SHALL move it to the first and the last row of an entry. A move SHALL stop at the first and the last row of an entry.

#### Scenario: Down moves the selection
- **GIVEN** the view is open in the palette layout, and `send` is selected
- **WHEN** the user presses Down
- **THEN** the row of `send-lines` is selected
- **AND** the editor keeps its text and the history of sends is not walked

#### Scenario: Down skips a heading
- **GIVEN** the view is open in the help layout, and the last entry of the group `Editor` is selected
- **WHEN** the user presses Down
- **THEN** the first entry of the group `History` is selected

#### Scenario: Up at the first entry
- **GIVEN** the view is open, and the first entry is selected
- **WHEN** the user presses Up, PageUp and Home
- **THEN** the first entry is still selected

#### Scenario: The wheel moves the selection
- **GIVEN** the view is open, and the first entry is selected
- **WHEN** the user turns the wheel down one step
- **THEN** the second entry is selected

### Requirement: Enter runs the selected entry
In the help layout, `modal-run` SHALL do nothing. In the palette layout, `modal-run` SHALL run the selected entry. IF the entry takes an argument, THEN `modal-run` SHALL open the argument step instead. Every entry SHALL close the view, then run as a key runs it. An entry that acts on the text of the editor SHALL act on the editor. An entry that opens a modal SHALL replace the view.

#### Scenario: Enter in the help runs nothing
- **GIVEN** the editor holds `hi`, the fake world `alpha/aria` has the focus, and the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the modal still shows
- **AND** the server records no player event
- **AND** after Esc the editor holds `hi`

#### Scenario: Run an entry from the palette
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the view is open in the palette layout
- **WHEN** the user types `focus-next` and presses Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

#### Scenario: Run an editing entry
- **GIVEN** the editor holds `hi`, and the view is open in the palette layout
- **WHEN** the user types `undo` and presses Enter
- **THEN** no modal shows
- **AND** the editor is empty

#### Scenario: Help from the palette
- **GIVEN** the view is open in the palette layout
- **WHEN** the user types `help` and presses Enter
- **THEN** a modal with the title `Help` shows

#### Scenario: Quit from the palette
- **GIVEN** no text waits for the server, and the view is open in the palette layout
- **WHEN** the user types `quit` and presses Enter
- **THEN** the client quits

### Requirement: The argument step asks for the argument
The argument step SHALL show in the same view. Its title SHALL be the name of the entry. Its filter row SHALL take the text of the argument. Its list SHALL hold the values of the argument now. These are the worlds in the order of the top row, the block ids of the layout, or the layout names. A text argument SHALL have no list. The text SHALL filter the values as the filter does. `modal-close` SHALL leave the step and show the list again, with its filter and its selection.

#### Scenario: The title of the step
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `connect` and presses Enter
- **THEN** the title of the modal is `connect`
- **AND** the list holds `alpha/aria` and `beta/bryn`

#### Scenario: Esc returns to the list
- **GIVEN** the view is open in the palette layout, the filter holds `conn`, and the user opened the argument step of `connect`
- **WHEN** the user presses Esc
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `> conn`
- **AND** the row of `connect` is selected

### Requirement: Enter in the argument step runs the entry
With an empty input, no value SHALL be selected until a move entry selects one. Text in the input SHALL select the first value that matches it. `modal-run` SHALL run the entry with the selected value. With no value selected and text in the input, `modal-run` SHALL run the entry with the text. IF the input is empty and no value is selected, THEN `modal-run` SHALL run an entry with an optional argument with no argument. In that case it SHALL do nothing for an entry with a required argument.

#### Scenario: Pick a world
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the view is open in the palette layout
- **WHEN** the user types `focus`, selects the row of `focus`, presses Enter, types `bry` and presses Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

#### Scenario: Text for a text argument
- **GIVEN** the view is open in the palette layout
- **WHEN** the user selects the row of `layout-save`, presses Enter, types `mine` and presses Enter
- **THEN** no modal shows
- **AND** the layout `mine` exists

#### Scenario: An optional argument left empty
- **GIVEN** the fake world `alpha/aria` has the focus and is connected, and the view is open in the palette layout
- **WHEN** the user selects the row of `disconnect`, presses Enter, and presses Enter again
- **THEN** no modal shows
- **AND** `alpha/aria` is disconnected

#### Scenario: A required argument left empty
- **GIVEN** the view is open in the palette layout
- **WHEN** the user selects the row of `pane-hide`, presses Enter, and presses Enter again
- **THEN** the title of the modal is still `pane-hide`
- **AND** no block of the layout is hidden

#### Scenario: Text that matches no value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the user opened the argument step of `focus`
- **WHEN** the user types `zzz` and presses Enter
- **THEN** no modal shows
- **AND** the alert bar shows a warning that holds `zzz`
- **AND** the top row shows `[alpha/aria]`

### Requirement: A move selects a value in the argument step
In the argument step with no value selected, `modal-down`, `modal-page-down` and `modal-top` SHALL select the first value. From there, `modal-up`, `modal-page-up` and `modal-bottom` SHALL select the last value.

#### Scenario: Down selects the first value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `beta/bryn` has the focus, and the user opened the argument step of `focus`
- **WHEN** the user presses Down and Enter
- **THEN** no modal shows
- **AND** the top row shows `[alpha/aria]`

#### Scenario: Up selects the last value
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the user opened the argument step of `focus`
- **WHEN** the user presses Up and Enter
- **THEN** no modal shows
- **AND** the top row shows `[beta/bryn]`

### Requirement: The view keeps its size while the filter changes
When the entry view opens, it SHALL take the size of the full help layout, its filter row and its detail area. That size SHALL stay inside the margin of the modal. The view SHALL keep that size while the filter, the layout or the step changes. A resize SHALL compute the size again.

#### Scenario: A filter does not shrink the view
- **GIVEN** the view is open in the palette layout on a screen of 120 columns and 40 rows
- **WHEN** the user types `quit`
- **THEN** the frame of the modal has the same columns and rows as before
