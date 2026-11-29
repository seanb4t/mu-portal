# layout-editing Specification

## Purpose

Defines how a player changes the layout inside the terminal client: the commands, the mouse actions and arrange mode, and when the client saves a change to the server.

## Requirements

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
- **THEN** the screen shows a line that starts with `-- ` and contains `spawns`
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
- **THEN** the screen shows a line that starts with `-- ` and contains `editor`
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
- **AND** the screen shows a line that starts with `-- ` and contains `notices`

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
- **AND** the screen shows a line that starts with `-- ` and contains `line 2` and `main`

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
- **AND** the screen shows a line that starts with `-- ` and contains `plan`

### Requirement: A key or a click picks the block of a stack
The entry `pane-next` SHALL show the next block of the stack of `output`, and after the last block the first. A click on a name in a title row SHALL show that block.

#### Scenario: A click on a title
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices with main`
- **WHEN** the user clicks `notices` in the title row
- **THEN** the title row shows `main [notices]`

### Requirement: A drag of a divider resizes two panes
A press of the left button on a divider, then a drag left or right, SHALL move the divider with the mouse. The two panes SHALL change at each report of the mouse. Neither pane SHALL get smaller than 10 columns. At the release, the size of the placed block beside the divider SHALL be a whole percent of its split. A drag that starts on a divider SHALL select no text.

#### Scenario: A drag to the left
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on the divider, drags to column 40 and releases
- **THEN** the divider is in column 40
- **AND** `mu layout show` of the layout in use holds `output as notices right of main, 50%`

#### Scenario: A drag past the smallest pane
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, in a terminal of 80 columns
- **WHEN** the user drags the divider to column 78 and releases
- **THEN** the pane of `notices` is 10 columns wide

### Requirement: A drag of a title row resizes two panes
A pane with a title row can be below another pane of the same split. Then a drag of its title row up or down SHALL move the border between the two. Neither pane SHALL get smaller than 2 rows. A press and a release on one name with no move between SHALL be a click.

#### Scenario: A drag down
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main, 50%`, in a terminal of 80 columns and 24 rows
- **WHEN** the user drags the title row of `notices` down by 4 rows and releases
- **THEN** the pane of `notices` is 4 rows smaller

### Requirement: A drag inside a pane still selects text
Outside arrange mode, a drag that starts inside a pane of `output`, below its title row, SHALL select text as before.

#### Scenario: A selection beside a divider
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the fake world `alpha/aria` sent `Welcome, aria.`
- **WHEN** the user drags over `Welcome` in the pane of `main` and releases
- **THEN** the clipboard write holds `Welcome`
- **AND** the divider did not move

### Requirement: Arrange mode marks each block
The command `/arrange` and the entry `arrange`, with the default key Alt+L, SHALL start arrange mode. In arrange mode, each block on the screen SHALL show a letter at its top left corner, from `A` in the order of the screen. The last row of the screen SHALL show the keys of the mode. Typed text SHALL NOT reach the editor, and the editor SHALL keep its text. Events of the worlds SHALL still show.

#### Scenario: The letters
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+L
- **THEN** the tabs show `A`, the output shows `B`, the editor shows `C`, and the statusline shows `D`
- **AND** the last row contains `Enter` and `Esc`

#### Scenario: Typing in arrange mode
- **GIVEN** the user typed `draft` and then pressed Alt+L
- **WHEN** the user presses `z`, and then Esc
- **THEN** the editor holds `draft`

### Requirement: Arrange mode moves a block with three keys
The letter of a block SHALL pick it. Then the letter of a second block and an arrow key SHALL place the first block on that side of the second. In place of the arrow, `=` SHALL stack the first block with the second. The keys of the mode that are not letters leave each letter free for a block. The screen SHALL show the result at once. A move that the layout rules refuse SHALL change nothing, and the last row SHALL show the reason.

#### Scenario: The tabs go below the output
- **GIVEN** the layout `default` is in use, the world in focus is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

#### Scenario: A refused stack
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses `c`, `b` and `=`
- **THEN** the layout does not change
- **AND** the last row contains `editor`

### Requirement: Arrange mode adds, hides and resizes
With no block picked, `+` SHALL list the blocks that are not on the screen, each with a letter, and that letter SHALL pick the block. With a block picked, `>` SHALL make it 5 percent of its split larger, and `<` SHALL make it 5 percent smaller. `-` SHALL hide it. The key of the entry `undo` SHALL undo the last change of this mode. A plain letter SHALL always pick a block, even if `[keys]` binds it to `undo`.

#### Scenario: Add the statusline
- **GIVEN** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, the layout `bare` is in use, and arrange mode is on
- **WHEN** the user presses `+`, the letter of `statusline`, `b` and the Down key
- **THEN** the bottom row above the keys of the mode is the statusline

#### Scenario: Undo
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs with `a` and `-`
- **WHEN** the user presses Ctrl+Z
- **THEN** the tabs show again

#### Scenario: A letter bound to undo still picks
- **GIVEN** `clients/global.toml` holds `[keys]` with `a = "undo"`, the layout `default` is in use, the world in focus is `alpha/aria`, and arrange mode is on
- **WHEN** the user presses `a`, `b` and the Down key
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor

### Requirement: Arrange mode moves a block with a drag
In arrange mode, a drag that starts on a block and ends on another block SHALL move the first block. A release in the outer third of the second block on one side SHALL place it on that side. A release in the middle SHALL stack it. During the drag, the client SHALL mark the part of the second block where the first block lands.

#### Scenario: A drag to the right edge
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices below main`, and arrange mode is on
- **WHEN** the user drags from the pane of `notices` to the right edge of the pane of `main` and releases
- **THEN** the pane of `notices` is right of the pane of `main`

### Requirement: Enter saves and Esc restores
In arrange mode, Enter SHALL leave the mode and save the layout. If the mode changed nothing, Enter SHALL leave the mode and save nothing. Esc with no block picked SHALL leave the mode and restore the layout from before the mode. Esc with a block picked SHALL only drop the pick.

#### Scenario: Enter with no change
- **GIVEN** the layout `default` is in use, and arrange mode is on
- **WHEN** the user presses Enter
- **THEN** arrange mode is off, and the client asks the server for no save

#### Scenario: Esc restores
- **GIVEN** the layout `default` is in use, arrange mode is on, and the user hid the tabs
- **WHEN** the user presses Esc
- **THEN** the tabs show again, and the server got no save

### Requirement: Each finished change saves the layout
The client SHALL save the layout after each of these: a command that changed it, the release of a drag that resized a pane, and Enter in arrange mode. A command or a drag that leaves the plan as it was SHALL save nothing. If the layout on the screen is a player layout, the save SHALL replace it. If it is built in, the save SHALL write a new layout, and SHALL set the choice in use to that layout in the device layer.

#### Scenario: A command that changes nothing
- **GIVEN** the layout `default` is in use on the device `laptop`
- **WHEN** the user runs the command `/place tabs above main`
- **THEN** the client asks the server for no save, and the layout in use is still `default`

#### Scenario: A drag back to its start
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`
- **WHEN** the user drags the divider 10 columns to the left and back to its start, and releases
- **THEN** the client asks the server for no save, and the plan holds the same five lines

#### Scenario: A save from a built-in layout
- **GIVEN** `clients/` holds no layout, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main` and `statusline below editor`
- **AND** `mu config show --device laptop` holds `layout = "laptop"` with the source `clients/devices/laptop.toml`

#### Scenario: A save to a player layout
- **GIVEN** `clients/global.toml` holds `layout = "mine"`, and `clients/layouts/mine.toml` holds the lines `output` and `editor below main`
- **WHEN** the user of `mu client --device laptop` runs the command `/place tabs at top`
- **THEN** `clients/layouts/mine.toml` holds three lines, and the last is `tabs at top`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A second client gets the change
- **GIVEN** two clients show the player layout `mine`
- **WHEN** the user of the first client runs the command `/pane hide tabs`
- **THEN** the second client shows no tabs

### Requirement: A new configuration ends an edit of the layout
Arrange mode and a drag of a border SHALL end with no save when the client takes a configuration with a new revision, when a save fails, and when the focus moves to another world, because their layouts belong to the configuration and the world of their start. After a move of the focus, the layout from before the edit SHALL be back under that world. The client SHALL show a line that names what ended the edit.

#### Scenario: A new configuration ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on with a block picked
- **WHEN** the client takes a configuration with a new revision that names the layout `other`
- **THEN** arrange mode is off, and after Esc the layout `other` still holds its own lines

#### Scenario: A new configuration ends a drag
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **WHEN** the client takes a configuration with a new revision, and the user releases the mouse
- **THEN** the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

#### Scenario: The same configuration keeps arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** the client takes a configuration with the revision that it has
- **THEN** arrange mode is still on, and no notice says that it ended

#### Scenario: A failed save ends arrange mode
- **GIVEN** the layout `mine` is in use, and arrange mode is on
- **WHEN** a save of the layout fails
- **THEN** arrange mode is off, and one notice contains `did not take the change` and `arrange mode ended`

#### Scenario: A focus move ends arrange mode
- **GIVEN** the layout `mine` is in use for both worlds, arrange mode is on, and the user hid the tabs in the mode
- **WHEN** the entry `focus-next` runs
- **THEN** arrange mode is off, the layout holds the tabs again, and a notice contains `the focus moved`

#### Scenario: A focus move ends a drag
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%` as the player layout `mine`, and the user holds a drag of the divider 10 columns to the left
- **WHEN** the user runs the command `/focus beta/bryn`, and then moves and releases the mouse
- **THEN** the plan holds the same five lines, the client asks the server for no save, and the pane of `notices` shows a line that contains `the drag ended`

### Requirement: A resize with no room is refused
A resize of a block SHALL be refused if no percent from 10 to 90 leaves the block and the rest of its split at the smallest size of a pane. The client SHALL say why: in the last row in arrange mode, and as a line of the notices after a drag.

#### Scenario: A larger block in a small split
- **GIVEN** a terminal of 20 columns, a layout with `output as notices right of main, 30%`, and arrange mode with `notices` picked
- **WHEN** the user presses `>`
- **THEN** the line still holds `30%`, and the last row contains `no room`

#### Scenario: A border that cannot move
- **GIVEN** a terminal of 20 columns, and a layout with `output as notices right of main, 50%`
- **WHEN** the user drags the divider 3 columns to the left and releases
- **THEN** the client asks the server for no save, and the screen shows a line that contains `has no room`

### Requirement: A failed save puts the layout of the server back
If the server refuses a save or does not answer, the client SHALL show a notice with the reason. It SHALL put back the layouts that its last configuration gave, and SHALL ask the server for its configuration again. So the screen shows what the server holds, and the next change saves as a first change does.

#### Scenario: The server refuses
- **GIVEN** `clients/devices/laptop.toml` holds `echo = `, and `mu client --device laptop` shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows a line that starts with `-- ` and contains `clients/devices/laptop.toml`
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
- **THEN** the screen shows a line that starts with `-- ` and contains `default`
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
- **THEN** the screen shows no tabs, and a line that starts with `-- ` and contains `/layout save`
- **AND** the directory `clients/layouts` holds no file

#### Scenario: A device with a built-in name
- **GIVEN** the device name of the client is `default`, and the client shows the layout `default`
- **WHEN** the user runs the command `/pane hide tabs`
- **THEN** the screen shows no tabs, and a line that starts with `-- ` and contains `/layout save`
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
- **THEN** the screen shows a line that starts with `-- ` and contains `world`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: An unknown layout for this world
- **GIVEN** `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout here gone`
- **THEN** the screen shows a line that starts with `-- ` and contains `gone`
- **AND** no file `clients/devices/laptop.toml` exists

#### Scenario: A use behind an entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout use default`
- **THEN** `mu config show --device laptop` holds `layout = "default"` with the source `clients/devices/laptop.toml`
- **AND** the screen shows a line that starts with `-- ` and contains `/layout here`
- **AND** row 1 shows no tab

#### Scenario: The next layout of a world entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, the server holds only the layout file `bare`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and `mu client --device laptop` shows the fake world `alpha/aria`
- **WHEN** the user runs the entry `layout-next`
- **THEN** `mu config show --device laptop` holds `world-layouts."alpha/aria" = "bare"` and `layout = "default"`

### Requirement: A drag of a rule of rows resizes two panes
WHEN the user presses the left button on a rule between two parts of a split of rows and drags up or down, the rule SHALL follow the mouse, if a drag can move it. The limits and the save SHALL be those of a drag of a title row. A drag that starts on a rule SHALL select no text. A press and a release with no move SHALL change nothing.

#### Scenario: A drag of the rule up
- **GIVEN** the layout in use holds the lines `output`, `output as notices below main, 30%`, `editor below notices` and `tabs above main`, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on the rule between `main` and `notices`, drags 4 rows up and releases
- **THEN** that rule is 4 rows higher
- **AND** `mu layout show` of the layout in use holds a line `output as notices below main` with a whole percent larger than 30%

#### Scenario: A press on a rule with no move
- **GIVEN** the layout of the scenario "A drag of the rule up"
- **WHEN** the user presses and releases the left button on the rule between `main` and `notices`
- **THEN** the layout does not change, and the client asks the server for no save

#### Scenario: A rule that no drag can move
- **GIVEN** the layout `default` is in use, in a terminal of 80 columns and 24 rows
- **WHEN** the user presses the left button on row 2, drags 3 rows down and releases
- **THEN** the layout does not change, and row 2 is still a rule

### Requirement: The active rule shows the accent
WHILE the mouse is over a rule that a drag can move, the client SHALL draw that rule in the style `rule-active` of the theme. WHILE a drag of a rule or of a title row goes on, the client SHALL draw the rule of that border in `rule-active`. Each other rule SHALL have the style `rule`.

#### Scenario: Hover over a divider
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, `COLORTERM` is `truecolor`, in a terminal of 80 columns and 24 rows
- **WHEN** the user moves the mouse with no button down onto column 56 of row 10
- **THEN** the cells of column 56 between the rules are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of row 2 have the foreground color red 92, green 99 and blue 112

#### Scenario: The mouse moves away
- **GIVEN** the client of the scenario "Hover over a divider"
- **WHEN** the user moves the mouse onto column 10 of row 10
- **THEN** the cells of column 56 between the rules are not bold, with the foreground color red 92, green 99 and blue 112

#### Scenario: Hover over a rule that no drag can move
- **GIVEN** the layout `default` is in use, and `COLORTERM` is `truecolor`
- **WHEN** the user moves the mouse with no button down onto row 2
- **THEN** the cells of row 2 are not bold, with the foreground color red 92, green 99 and blue 112

#### Scenario: The rule of a drag
- **GIVEN** the layout of the scenario "A drag of the rule up", and `COLORTERM` is `truecolor`
- **WHEN** the user presses the left button on the rule between `main` and `notices`, and drags 2 rows up with the button down
- **THEN** the cells of that rule at its new row are bold, with the foreground color red 97, green 175 and blue 239
- **AND** the cells of the row where the rule was are not cells of a rule
