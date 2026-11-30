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
- **THEN** the view has nine headings
- **AND** from top to bottom they are `Editor`, `History`, `Scroll`, `Focus`, `Worlds`, `Panes`, `Layouts`, `Modal` and `Client`

### Requirement: The view has a selection
The entry view SHALL select one row of an entry, in the style of `modal-selected`. When the view opens, and when the filter changes, the selection SHALL be on the first row of an entry. A heading, an empty row and the row `no match` SHALL NOT be selected. The view SHALL scroll so the selected row is in view.

#### Scenario: End selects the last entry
- **GIVEN** the view is open on a screen of 80 columns and 24 rows
- **WHEN** the user presses End
- **THEN** the last entry of the list is selected and shows in the view

#### Scenario: Down skips the empty row and the heading
- **GIVEN** the view is open in the help layout, and the last entry of the group `Editor` is selected
- **WHEN** the user presses Down
- **THEN** the first entry of the group `History` is selected

### Requirement: Enter runs the selected entry
In the help layout, `modal-run` SHALL open the page of the selected entry and SHALL run no entry. In the palette layout, `modal-run` SHALL run the selected entry. IF the entry takes an argument, THEN `modal-run` SHALL open the argument step instead. Every entry SHALL close the view, then run as a key runs it. An entry that acts on the text of the editor SHALL act on the editor. An entry that opens a modal SHALL replace the view.

#### Scenario: Enter in the help runs nothing
- **GIVEN** the editor holds `hi`, the fake world `alpha/aria` has the focus, and the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the modal still shows, with the title `send`
- **AND** the server records no player event
- **AND** after Esc twice the editor holds `hi`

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

### Requirement: The view keeps its size while the filter changes
When the entry view opens, it SHALL take the size of the full help layout, its filter row and its detail area. That size SHALL stay inside the margin of the modal. The view SHALL keep that size while the filter, the layout, the step or the page changes. A resize SHALL compute the size again.

#### Scenario: A filter does not shrink the view
- **GIVEN** the view is open in the palette layout on a screen of 120 columns and 40 rows
- **WHEN** the user types `quit`
- **THEN** the frame of the modal has the same columns and rows as before

#### Scenario: The page does not shrink the view
- **GIVEN** the view is open in the help layout on a screen of 120 columns and 40 rows
- **WHEN** the user presses Enter
- **THEN** the frame of the modal has the same columns and rows as before

## ADDED Requirements

### Requirement: A heading is a rule across the list
A heading SHALL start with `── `, then the name of its group in the style of `modal-heading`. A space and `─` to the right padding of the list SHALL follow. The `─` cells SHALL be in the style of `modal-frame`. An empty row SHALL separate the last entry of a group from the next heading. With a filter, the list SHALL have no heading and no empty row.

#### Scenario: A heading is a rule with the name of its group
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** the row of the heading `History` starts with `── History ─`, and its last cell inside the padding holds `─`
- **AND** the cells of `History` have the color `#c678dd` and bold, and the `─` cells have the color `#61afef`
- **AND** the row above the heading `History` is empty

#### Scenario: A filter has no rule
- **GIVEN** the client runs on a screen of 120 columns and 40 rows
- **WHEN** the user presses F1 and types `conn`
- **THEN** no row of the list holds `──`

### Requirement: The parts of a row have their styles
In both layouts, the name of an entry SHALL be in the style of `modal-name`. The text of its argument SHALL be in the style of `modal-argument`. Its description SHALL be in the style of `modal-description`, in the row and in the detail area. A value of the argument step SHALL be in the style of `modal-name`.

#### Scenario: The columns of the help have their styles
- **GIVEN** the client runs with the built-in theme on a screen of 160 columns and 100 rows
- **WHEN** the user presses F1
- **THEN** the cells of `connect` in its row have the color `#abb2bf` and bold
- **AND** the cells of `[world]` in that row have the color `#5c6370`
- **AND** the cells of `connect a world` in that row have the color `#7f848e`

#### Scenario: The columns of the palette have their styles
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 40 rows
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the cells of `send-lines` in its row have the color `#abb2bf` and bold, and none of them has the attribute `reverse`
- **AND** the cells of `send each line` in that row have the color `#7f848e`

#### Scenario: The description of the detail has its style
- **GIVEN** the client runs with the built-in theme and the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+Shift+P and types `quit`
- **THEN** the cells of `leave the client` in the detail area have the color `#7f848e`

#### Scenario: A value has the style of a name
- **GIVEN** the client runs with the built-in theme, the fake worlds `alpha/aria` and `beta/bryn`, and the view is open in the palette layout
- **WHEN** the user selects the row of `connect` and presses Enter
- **THEN** the cells of `alpha/aria` in the list have the color `#abb2bf` and bold

### Requirement: The page of an entry shows its full help
The page SHALL show in the view, with the name of the entry as its title, and with no filter row and no detail area. Its first row SHALL hold the name and the text of the argument. The next rows SHALL hold `group` and the name of the group, then `keys` and the keys of the entry or `no key`. Then an empty row and the full description, wrapped, SHALL follow. The parts SHALL have the styles that they have in a row.

#### Scenario: The page of an entry with keys
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `quit` and presses Enter
- **THEN** the title of the modal is `quit`
- **AND** a row starts with `group` and holds `Client`, and a row starts with `keys` and holds `ctrl+c`
- **AND** the page holds the full description of `quit`

#### Scenario: The page of an entry with an argument and no key
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `connect` and presses Enter
- **THEN** the first row of the page starts with `connect [world]`
- **AND** a row starts with `keys` and holds `no key`

#### Scenario: The parts of the page have their styles
- **GIVEN** the client runs with the built-in theme and the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `quit` and presses Enter
- **THEN** the cells of `quit` in the first row of the page have the color `#abb2bf` and bold
- **AND** the cells of `ctrl+c` have the color `#e5c07b`
- **AND** the cells of `leave the client` have the color `#7f848e`

#### Scenario: A description longer than the detail area
- **GIVEN** the client runs on a screen of 40 columns and 40 rows, and the view is open in the help layout
- **AND** the detail area of `layout-insert` cannot hold its description
- **WHEN** the user types `layout-insert` and presses Enter
- **THEN** the page holds each word of the description of `layout-insert`

### Requirement: The labels and the hint of the page
The words `group` and `keys` SHALL be in the style of `modal-filter`, and their values SHALL start in one column. The last row of the page SHALL hold the keys of `modal-close` in the style of `modal-key`, or `no key`, then ` · back`.

#### Scenario: The labels of the page
- **GIVEN** the client runs with the built-in theme on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user types `quit` and presses Enter
- **THEN** the value `Client` of `group` and the value `ctrl+c` of `keys` start in the same column
- **AND** the cells of `group` and of `keys` have the color `#5c6370`

#### Scenario: The hint of the page
- **GIVEN** the client runs with the built-in keys on a screen of 120 columns and 40 rows
- **AND** the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the last row inside the frame holds `esc · back`

#### Scenario: A layer changes the key of the hint
- **GIVEN** `clients/global.toml` binds `ctrl+q` to `modal-close` in `[keys.modal]`, and the view is open in the help layout
- **WHEN** the user presses Enter
- **THEN** the last row inside the frame holds `ctrl+q`

### Requirement: The page leaves to the list
On the page, `modal-close` SHALL leave the page and show the list again, with its filter and its selection. The move entries, `modal-run`, `modal-erase`, typed text and a paste SHALL change nothing on the page.

#### Scenario: Esc returns to the help
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `connect`
- **WHEN** the user presses Esc
- **THEN** the title of the modal is `Help`
- **AND** the filter row holds `> conn`
- **AND** the row of `connect` is selected

#### Scenario: Enter on no match
- **GIVEN** the view is open in the help layout, and the filter holds `zzzz`
- **WHEN** the user presses Enter
- **THEN** the title of the modal is `Help`, and the list shows `no match`

#### Scenario: Keys do nothing on the page
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `connect`
- **WHEN** the user presses Down, PageDown, End, Enter and Backspace, turns the wheel, pastes `x` and types `x`
- **THEN** the title of the modal is `connect`
- **AND** after Esc the filter row holds `> conn`

### Requirement: Help and commands on the page
On the page, `help` SHALL close the view, and `commands` SHALL switch the view to the palette layout with the filter of the list.

#### Scenario: F1 on the page closes the view
- **GIVEN** the view is open in the help layout, and the user opened the page of `connect`
- **WHEN** the user presses F1
- **THEN** no modal shows

#### Scenario: Ctrl+Shift+P on the page
- **GIVEN** the view is open in the help layout, the filter holds `conn`, and the user opened the page of `connect`
- **WHEN** the user presses Ctrl+Shift+P
- **THEN** the title of the modal is `Commands`
- **AND** the filter row holds `> conn`
