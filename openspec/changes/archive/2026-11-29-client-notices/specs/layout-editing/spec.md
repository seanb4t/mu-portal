## MODIFIED Requirements

### Requirement: The place command puts a block on the screen
The command `/place <sentence>` SHALL take one placement sentence that is not a first line. If the block is on the screen, the command SHALL move it. If not, the command SHALL add it as the last line of the plan. The screen SHALL show the result at once. A bad sentence SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Add the notices
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place output as notices right of main, 30%`
- **THEN** the screen shows a divider, and the right pane shows `[notices]`

#### Scenario: Move the tabs
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/place tabs below main`
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor, with a rule above it and a rule below it

#### Scenario: A bad sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place spawns right of main`
- **THEN** the screen shows a warning line that contains `spawns`
- **AND** the layout does not change

### Requirement: The pane commands hide and resize a block
`/pane hide <id>` SHALL take the block off the screen, and the other blocks SHALL take its room. It SHALL refuse the last editor of the layout with a notice. If the hidden editor had the input focus, the first editor of the plan SHALL get it. `/pane size <id> <size>` SHALL set the size on the line of the block, and a size of `fill` SHALL remove it. For the block of the first line, it SHALL change nothing, and SHALL show a notice that names the blocks beside it that take a size.

#### Scenario: Hide the tabs
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** row 1 shows the output

#### Scenario: The editor stays
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide editor`
- **THEN** the screen shows a warning line that contains `editor`
- **AND** the editor still shows

#### Scenario: Hide a second editor
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`, and `scratch` has the input focus
- **WHEN** the user runs the command `/pane hide scratch` and types `x`
- **THEN** one editor shows, and it holds `x`

#### Scenario: Resize the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **WHEN** the user runs the command `/pane size notices 50%`
- **THEN** the divider is in column 40

#### Scenario: A size of the first block
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/pane size main 60%`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `notices`

### Requirement: The plan commands list and edit the lines
`/layout plan` SHALL show each line of the plan with its number and the id of its block. `/layout insert <number> <sentence>` SHALL put a new line at that number, and the lines from there SHALL move down. `/layout delete <line>` SHALL remove a line. `/layout edit <line> <sentence>` SHALL replace a line. A line SHALL be named by its number or by the id of its block. If the new plan is bad, the command SHALL change nothing, and SHALL show the reason with the number of the bad line.

#### Scenario: List the plan
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout plan`
- **THEN** the screen shows `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`

#### Scenario: Insert in the middle
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`
- **WHEN** the user runs the command `/layout insert 3 output as notices right of main`
- **THEN** the plan holds `output as notices right of main` as line 3, and `statusline below editor` as line 4
- **AND** the notices are beside the output only, and the editor takes the whole width

#### Scenario: Edit a line by its id
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/layout edit notices output as notices left of main, 20%`
- **THEN** the notices are left of the output
- **AND** each other line of the plan is as before

#### Scenario: Delete a line that others need
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout delete 1`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `line 2` and `main`

### Requirement: A change keeps the other lines of the plan
A change from `/place`, `/pane`, the mouse or arrange mode asks for one screen. It SHALL change only the line of its block, if that plan gives the screen. A line of a moved block SHALL go to the end of the plan if its new anchor comes later. If no such plan exists, mu SHALL write the whole plan again from the screen, and the client SHALL show a notice that the lines changed.

#### Scenario: Arrange mode writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`, and arrange mode is on
- **WHEN** the user picks `notices`, presses `-` and then Enter
- **THEN** the plan holds no `notices`, and the client shows a notice that contains `plan`

#### Scenario: A resize changes one line
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/pane size notices 40%`
- **THEN** line 5 of the plan is `output as notices right of main, 40%`, and lines 1 to 4 are as before

#### Scenario: A hide of an anchor writes the plan again
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices` and `editor at bottom`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows the tabs, the output and the editor, and no notices
- **AND** the screen shows an info line that contains `plan`

### Requirement: A failed save puts the layout of the server back
If the server refuses a save or does not answer, the client SHALL show a notice with the reason. It SHALL put back the layouts that its last configuration gave, and SHALL ask the server for its configuration again. So the screen shows what the server holds, and the next change saves as a first change does.

#### Scenario: The server refuses
- **GIVEN** `clients/devices/laptop.toml` holds `echo = `, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows a warning line that contains `clients/devices/laptop.toml`
- **AND** the screen shows the tabs again, and `clients/layouts/laptop.toml` does not exist

#### Scenario: The last good layout comes back
- **GIVEN** the client took the layout `default`, and then a configuration whose layout it cannot read, so `default` stayed
- **WHEN** a save of `/pane hide tabs` fails
- **THEN** the layout in use is `default` with its four lines, and the notice of the bad layout shows one time

#### Scenario: A change after a failed save
- **GIVEN** the layout `default` is in use on the device `laptop`, and a save of `/pane hide tabs` failed
- **WHEN** the user runs the command `/pane hide tabs` again
- **THEN** the client asks the server to save the layout `laptop`, and to set the field `layout` of the device to it

### Requirement: The layout commands choose and name a layout
`/layout use <name>` SHALL set the field `layout` of the device layer. `/layout save <name>` SHALL save the layout on the screen under that name, and SHALL set the choice in use to it. `/layout list` SHALL show the name of each layout. The entry `layout-next` SHALL set the choice in use to the next layout in the order of the names, and after the last the first. An unknown name and the name of a built-in layout in a save SHALL give a notice and change nothing.

#### Scenario: Use a built-in layout
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the layout `bare`
- **WHEN** the user runs the command `/layout use default`
- **THEN** the bottom row is the statusline
- **AND** `mu config show --device laptop` holds `layout = "default"`

#### Scenario: Save under a name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout save evening`
- **THEN** `clients/layouts/evening.toml` holds the lines of `default`

#### Scenario: A save over a built-in name
- **GIVEN** `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/layout save default`
- **THEN** the screen shows a warning line that contains `default`
- **AND** no file `clients/layouts/default.toml` exists

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the name of the device. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the device name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client --device laptop` runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "laptop.alpha.aria"` with the source `clients/devices/laptop.toml`
- **AND** it holds `layout = "default"` with the source `default`

#### Scenario: The other world keeps its layout
- **GIVEN** the client of the scenario "A save from the built-in layout of one world", after the command
- **WHEN** the user runs the entry `focus-next`
- **THEN** row 1 shows the tab `[beta/bryn]`

#### Scenario: A name that is too long
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and the device name of the client has 60 characters
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout save`
- **AND** the directory `clients/layouts` holds no file

#### Scenario: A device with a built-in name
- **GIVEN** the device name of the client is `default`, and the client shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows no tabs, and a warning line that contains `/layout save`
- **AND** the directory `clients/layouts` holds no file

### Requirement: The layout here command sets the layout of one world
`/layout here <name>` SHALL set the entry of the world in focus in `[world-layouts]` of the device layer, and the client SHALL draw that layout. `/layout here` with no name SHALL remove that entry. With no world in focus, and for an unknown name, the command SHALL give a notice and change nothing. If an entry is the choice in use, `/layout use` SHALL also show a notice that names `/layout here`.

#### Scenario: A layout for this world
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, `mu client --device laptop` shows the fake worlds `alpha/aria` and `beta/bryn` with the layout `default`, and `alpha/aria` has the focus
- **WHEN** the user runs the command `/layout here bare`
- **THEN** row 1 shows no tab
- **AND** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` with the source `clients/devices/laptop.toml`

#### Scenario: Remove the layout of this world
- **GIVEN** the client of the scenario "A layout for this world", after the command
- **WHEN** the user runs the command `/layout here`
- **THEN** row 1 shows `[alpha/aria]`
- **AND** `mu config show --device laptop` holds no line that starts with `world-layouts`

#### Scenario: No world in focus
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` on a server with no world
- **WHEN** the user runs the command `/layout here bare`
- **THEN** the screen shows a warning line that contains `world`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: An unknown layout for this world
- **GIVEN** `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout here gone`
- **THEN** the screen shows a warning line that contains `gone`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A use behind an entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout use default`
- **THEN** `mu config show --device laptop` holds `layout = "default"` with the source `clients/devices/laptop.toml`
- **AND** the screen shows a warning line that contains `/layout here`
- **AND** row 1 shows no tab

#### Scenario: The next layout of a world entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, the server holds only the layout file `bare`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the entry `layout-next`
- **THEN** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` and `layout = "default"`
