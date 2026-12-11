## ADDED Requirements

### Requirement: The plan commands take the quiet line
`/layout insert`, `/layout edit` and `/layout delete` SHALL take a `quiet` line as they take the line of a block. The new plan SHALL follow the rules of a plan, so a `quiet` line SHALL stay the last line. The verbs `mu layout insert`, `mu layout edit` and `mu layout delete` SHALL do the same.

#### Scenario: An edit of the quiet line from the command line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet sent`, and a server serves that directory
- **WHEN** the user runs `mu layout edit mine 3 quiet sent, chan-*`
- **THEN** `mu layout show mine` prints `3. quiet sent, chan-*`

#### Scenario: Edit the quiet line
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout edit 5 quiet sent, chan-*`
- **THEN** the plan holds `quiet sent, chan-*` as line 5, and each other line of the plan is as before

#### Scenario: Delete the quiet line
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout delete 5`, types `hello` and presses Enter
- **THEN** the plan has 4 lines
- **AND** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

#### Scenario: Insert a quiet line at the end
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`
- **WHEN** the user runs the command `/layout insert 4 quiet sent`
- **THEN** the plan holds `quiet sent` as line 4

#### Scenario: Insert a quiet line in the middle
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `statusline below editor`
- **WHEN** the user runs the command `/layout insert 2 quiet sent`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `line 2` and `quiet`

#### Scenario: Insert a block after the quiet line
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout insert 6 output as notices right of main`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `line 5` and `quiet`

#### Scenario: Edit a block line into a quiet line
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout edit 4 quiet chan-*`
- **THEN** the layout does not change
- **AND** the screen shows a warning line that contains `quiet`

## MODIFIED Requirements

### Requirement: The place command puts a block on the screen
The command `/place <sentence>` SHALL take one placement sentence that is not a first line. If the block is on the screen, the command SHALL move it. If not, the command SHALL add it after the last block line of the plan, before a `quiet` line. The screen SHALL show the result at once. A bad sentence SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Add the notices
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place output as notices right of main, 30%`
- **THEN** the screen shows a divider, and the right pane shows `[notices]`
- **AND** the plan holds `output as notices right of main, 30%` as line 5, and `quiet sent` as line 6

#### Scenario: Move the tabs
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/place tabs below main`
- **THEN** the row that shows `[alpha/aria]` is between the output and the editor, with a rule above it and a rule below it

#### Scenario: A bad sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place spawns right of main`
- **THEN** the screen shows a warning line that contains `spawns`
- **AND** the layout does not change

#### Scenario: A quiet line is no placement sentence
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/place quiet chan-*`
- **THEN** the screen shows a warning line that contains `quiet`
- **AND** the layout does not change

### Requirement: The plan commands list and edit the lines
`/layout plan` SHALL show each line of the plan with its number and the id of its block. `/layout insert <number> <sentence>` SHALL put a new line at that number, and the lines from there SHALL move down. `/layout delete <line>` SHALL remove a line. `/layout edit <line> <sentence>` SHALL replace a line. A line SHALL be named by its number or by the id of its block. If the new plan is bad, the command SHALL change nothing, and SHALL show the reason with the number of the bad line.

#### Scenario: List the plan
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/layout plan`
- **THEN** the screen shows `1. output`, `2. tabs above main`, `3. editor below main`, `4. statusline below editor` and `5. quiet sent`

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
A change from `/place`, `/pane`, the mouse or arrange mode asks for one screen. It SHALL change only the line of its block, if that plan gives the screen. A line of a moved block SHALL go to the end of the plan if its new anchor comes later. If no such plan exists, mu SHALL write the whole plan again from the screen, and the client SHALL show a notice that the lines changed. Each of these changes SHALL keep the `quiet` line as the last line.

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

#### Scenario: A rewrite keeps the quiet line
- **GIVEN** the layout in use holds the lines `output`, `output as notices right of main`, `tabs above notices`, `editor at bottom` and `quiet sent`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows an info line that contains `plan`
- **AND** the last line of the plan is `quiet sent`

#### Scenario: A moved block goes before the quiet line
- **GIVEN** the layout in use holds the lines `output`, `editor below main`, `output as notices right of main` and `quiet sent`
- **WHEN** the user runs the command `/place editor below notices`
- **THEN** the plan holds `editor below notices` as line 3, and `quiet sent` as line 4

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
- **THEN** `clients/layouts/laptop.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet sent`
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

### Requirement: The name of a layout saved from a built-in layout
If the field `layout` is the choice in use, the new layout SHALL have the name of the device. If an entry of `[world-layouts]` is the choice in use, the name SHALL have three parts: the device name, then `.`, then the key of the entry. Each `/` of the key SHALL become `.`. If that name is not a good name of a layout file, the client SHALL NOT save. Such a name has more than 64 characters, is the name of a built-in layout, or is `.` or `..`. It SHALL show a notice that names `/layout save`.

#### Scenario: A save from the built-in layout of one world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "default"`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user of `mu client --device laptop` runs the command `/pane hide tabs`
- **THEN** `clients/layouts/laptop.alpha.aria.toml` holds the lines `output`, `editor below main`, `statusline below editor` and `quiet sent`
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
