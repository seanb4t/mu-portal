## ADDED Requirements

### Requirement: A layout names its quiet streams
The last line of a plan SHALL be a `quiet` line or the line of a block. The form is `quiet <pattern>, ...`. Its patterns SHALL follow each rule of the patterns after `showing`. A stream that the `quiet` line matches SHALL be a quiet stream of the layout. A `quiet` line SHALL place no block. The limits of a line SHALL hold for it as mu writes it.

#### Scenario: A plan keeps the quiet line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet sent, chan-*`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds the line `3. quiet sent, chan-*`

#### Scenario: A quiet line that is not the last line
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `quiet sent` and `editor below main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 2` and `quiet`

#### Scenario: Two quiet lines
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main`, `quiet sent` and `quiet chan-*`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `quiet`

#### Scenario: A quiet line alone
- **GIVEN** `clients/layouts/mine.toml` holds the line `quiet sent`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 1` and `quiet`

#### Scenario: A quiet line of only exclusions
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet !sent`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `quiet`

#### Scenario: A quiet line with no pattern
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `quiet`

#### Scenario: A quiet line with a bad pattern
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `quiet sent, re:chan`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `re:chan`

#### Scenario: A quiet line that mu writes with more than 256 characters
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and a `quiet` line of 256 characters whose patterns have bare commas between them
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `256`

#### Scenario: A quiet line counts in the limit of lines
- **GIVEN** `clients/layouts/mine.toml` holds 32 lines that place blocks, and then the line `quiet sent`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `32`

### Requirement: A quiet stream gets no notice
A stream that no output of the layout of its world shows, and that is a quiet stream of that layout, SHALL give no notice of a stream with no output. The client SHALL NOT remember its pair in the memory of those notices.

#### Scenario: A quiet stream by a glob
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet sent, chan-*`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one`
- **THEN** the screen shows no line that contains `chan-public`, and no line that contains `sent`

#### Scenario: An exclusion keeps the notice
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `quiet sent, chan-*, !chan-ooc`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Ooc] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-ooc`, and no line that contains `chan-public`

#### Scenario: A quiet stream does not fill the memory of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `quiet sent, chan-*`
- **AND** the client showed the notice of the stream `other` of `alpha/aria`
- **WHEN** lines of `alpha/aria` come in the streams `chan-0` to `chan-299`, one stream for each line
- **AND** a line of `other` comes for `alpha/aria` again
- **THEN** the client shows no second notice of `other`

#### Scenario: The quiet streams of the layout of the world of the line
- **GIVEN** the layout `default` is in use for `alpha/aria`, and `beta/bob` has a world layout with the lines `output` and `editor below main`
- **AND** `alpha/aria` has the focus
- **WHEN** a player event of `beta/bob` and a player event of `alpha/aria` come
- **THEN** the pane of `main` of `alpha/aria` shows no line that contains `sent`
- **AND** after the command `/focus beta/bob`, the pane of `main` shows one warning line that contains `sent` and `beta/bob`

### Requirement: The guide of the layouts describes the quiet line
The guide `docs/src/content/docs/guides/layouts.md` SHALL describe the `quiet` line and its rules, and SHALL list the five lines of the layout `default`. It SHALL show a line that places an output for the stream `sent`.

#### Scenario: The quiet line in the guide of the layouts
- **GIVEN** the file `docs/src/content/docs/guides/layouts.md` of the repository
- **WHEN** a reader reads the guide
- **THEN** it holds the line `quiet sent` among the lines of `default`, and the line `output as sent right of main`

## MODIFIED Requirements

### Requirement: An output shows the lines of its id
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `showing` SHALL show the stream with the same name as its id. The output `main` with no `showing` SHALL show the streams `main` and `notices`. It SHALL NOT show the stream `sent` of the echo.

#### Scenario: One output shows the notices too
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `Welcome, aria.` and a warning line

#### Scenario: An output for the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `editor below main` and `output as notices right of main`
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line
- **AND** the pane of `main` shows `Welcome, aria.` and no notice line

#### Scenario: An output with no stream yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as channels right of main`
- **WHEN** the client draws the screen
- **THEN** the pane of `channels` shows its title row and no other line

#### Scenario: The main output shows no echo
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `main` shows no row that starts with `> `

### Requirement: A layout is a plan of numbered lines
A layout SHALL be a plan: a list of 1 to 32 lines in order. mu SHALL show each line with its number, from 1, and each error about a line SHALL name its number. The first line SHALL be one block, which takes the whole screen. Each later block line SHALL place one new block next to an anchor, a block of an earlier line: `<block> above <anchor>`, `below`, `left of` or `right of`. The new block SHALL take a part of the pane of the anchor, on that side. A `quiet` line can end the plan.

#### Scenario: The output above the tabs
- **GIVEN** the layout in use holds the lines `output`, `tabs below main` and `editor below tabs`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 22 shows `[alpha/aria]`, and `Welcome, aria.` shows above it

#### Scenario: A block beside another
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main` and `output as notices right of main`
- **AND** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]` over the whole width
- **AND** `Welcome, aria.` shows in the left half of the rows between

#### Scenario: The numbers of the lines
- **GIVEN** a server serves `<dir>`
- **WHEN** the user runs `mu layout show default`
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main`, `4. statusline below editor` and `5. quiet sent`

### Requirement: A plan that mu writes again gives the same screen
When mu writes a plan again from a screen, the new plan SHALL give the same screen at each terminal size. It SHALL keep the id of each block, and the `quiet` line as the last line.

#### Scenario: Any layout reads back
- **GIVEN** any valid layout, with or without a `quiet` line
- **WHEN** mu writes a plan from it and reads that plan
- **THEN** the second layout equals the first, and each block has the same id
- **AND** the second layout has the same quiet streams as the first

### Requirement: The built-in layouts
mu SHALL have one built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `quiet sent`. It SHALL be the default layout.

#### Scenario: The default layout
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `layout = "default"` with the source `default`

#### Scenario: The default screen
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, and rows 2, 21 and 23 are rules
- **AND** row 22 is the editor, and row 24 is the statusline

#### Scenario: The sidebar layout
- **GIVEN** `clients/layouts/sidebar.toml` holds `place` with the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `quiet sent`, `clients/global.toml` holds `layout = "sidebar"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, row 24 is the statusline, and a divider shows in column 56

#### Scenario: The sidebar keeps notices out of main
- **GIVEN** the layout of the scenario "The sidebar layout", and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: One built-in layout
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and no other layout

#### Scenario: An old built-in name
- **GIVEN** `clients/global.toml` holds `layout = "classic"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines of `default`, and stderr holds one line that contains `clients/global.toml` and `classic`

### Requirement: A stream with no output gets one notice
A line can have a stream that no output of the layout of its world shows. Then the client SHALL show one warning that names the stream and the world, as a line of the stream `notices` of the world of the line. It SHALL show no other such notice for that pair until the client starts again, or until 256 newer pairs got the notice. A Reset SHALL make the client forget each pair, so the replay of the journal shows the notice again. The line SHALL stay in the journal.

#### Scenario: A channel with no output
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Public] two`
- **THEN** the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`
- **AND** the pane of `main` shows neither `You say, "[Public] one"` nor `You say, "[Public] two"`

#### Scenario: The notice of a stream comes back after a Reset
- **GIVEN** the layout `default` is in use, and a line of the stream `chan-public` of `alpha/aria` gave the notice of a stream with no output
- **WHEN** the server sends a Reset, and the replay of the journal sends that line again
- **THEN** the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice of a stream goes to the world of the line
- **GIVEN** the layout `default` is in use, the fake worlds `alpha/aria` and `beta/bob` exist, and `beta/bob` has the focus
- **WHEN** a line of the stream `chan-public` of `alpha/aria` comes
- **THEN** the pane of `main` of `beta/bob` shows no line that contains `chan-public`
- **AND** after the command `/focus alpha/aria`, the pane of `main` shows one line that contains `chan-public`

#### Scenario: The notice comes back after 256 newer pairs
- **GIVEN** the client showed the notice of the stream `chan-public` of `alpha/aria`
- **WHEN** lines of 256 other streams with no output come for `alpha/aria`
- **AND** a line of `chan-public` comes for `alpha/aria` again
- **THEN** the client shows the notice of `chan-public` a second time

#### Scenario: The echo with no quiet line
- **GIVEN** the layout in use holds the lines `output` and `editor below main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `one` and `two`
- **THEN** the pane of `main` shows one warning line that contains `sent` and `alpha/aria`

### Requirement: One output is the main output
Each layout SHALL hold exactly one `output` with the id `main`. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own id with `as`. The id `main` SHALL give the block no other role than its default `showing`.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor`, `output as main showing main left of notices` and `quiet sent`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `main`

### Requirement: A line stays in the output where it arrived
At the arrival of a line, the client SHALL put it into each `output` that shows one of its streams at that time. The client SHALL use the outputs for the world of the line. A later change of the layout SHALL NOT move the line. A notice SHALL be a line of the stream `notices` for the world in focus. The notice of a line that the server refused SHALL be a line of the stream `notices` for the world of that line, and SHALL come back after a Reset.

#### Scenario: A refused line goes to the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `quiet sent`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, and the server refuses it with the reason `down`
- **THEN** the last line of the pane of `notices` is the warning line `down`
- **AND** the pane of `main` shows no notice line

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `quiet sent`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, runs the command `/focus beta/bryn`, and the server then refuses the line with the reason `down`
- **THEN** no pane shows a notice line
- **AND** after the command `/focus alpha/aria`, the last line of the pane of `notices` is the warning line `down`

#### Scenario: A refused line after a Reset
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor`, `output as notices right of main, 30%` and `quiet sent`, and `alpha/aria` has the focus
- **WHEN** the server refuses a line of `alpha/aria` with the reason `down`, and then sends a Reset
- **THEN** the pane of `notices` shows the warning line `down` one time

#### Scenario: A line with no world goes to the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: A notice shows under the world in focus only
- **GIVEN** the layout `default` is in use, a server has the fake worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the user runs the command `/focus nowhere/nobody`, and then the entry `focus-next`
- **THEN** the pane of `main` shows `Welcome, bryn.` and no line that contains `nowhere/nobody`

#### Scenario: An output that comes later starts with new lines
- **GIVEN** the layout `default` is in use, the world in focus is the fake world `alpha/aria`, and the user ran the command `/focus nowhere/nobody`
- **WHEN** the user runs the command `/place output as notices right of main`
- **THEN** the pane of `notices` shows its title row and no other line
- **AND** the pane of `main` shows a warning line that contains `nowhere/nobody`
