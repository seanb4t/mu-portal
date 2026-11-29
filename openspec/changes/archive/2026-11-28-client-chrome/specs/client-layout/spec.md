# Spec Delta

## MODIFIED Requirements

### Requirement: An output shows the lines of its id
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `showing` SHALL show the stream with the same name as its id. The output `main` with no `showing` SHALL show the streams `main` and `notices`.

#### Scenario: One output shows the notices too
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `Welcome, aria.` and a line that starts with `-- `

#### Scenario: An output for the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `editor below main` and `output as notices right of main`
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `-- `
- **AND** the pane of `main` shows `Welcome, aria.` and no line that starts with `-- `

#### Scenario: An output with no stream yet
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as channels right of main`
- **WHEN** the client draws the screen
- **THEN** the pane of `channels` shows its title row and no other line

### Requirement: A line stays in the output where it arrived
At the arrival of a line, the client SHALL put it into each `output` that shows one of its streams at that time. The client SHALL use the outputs for the world of the line. A later change of the layout SHALL NOT move the line. A notice SHALL be a line of the stream `notices` for the world in focus. The notice of a line that the server refused SHALL be a line of the stream `notices` for the world of that line, and SHALL come back after a Reset.

#### Scenario: A refused line goes to the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, and the server refuses it with the reason `down`
- **THEN** the last line of the pane of `notices` is `-- down`
- **AND** the pane of `main` shows no line that starts with `-- `

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, runs the command `/focus beta/bryn`, and the server then refuses the line with the reason `down`
- **THEN** no pane shows a line that starts with `-- `
- **AND** after the command `/focus alpha/aria`, the last line of the pane of `notices` is `-- down`

#### Scenario: A refused line after a Reset
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
- **WHEN** the server refuses a line of `alpha/aria` with the reason `down`, and then sends a Reset
- **THEN** the pane of `notices` shows the line `-- down` one time

#### Scenario: A line with no world goes to the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `-- `, and the pane of `main` shows none

#### Scenario: A notice shows under the world in focus only
- **GIVEN** the layout `default` is in use, a server has the fake worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the user runs the command `/focus nowhere/nobody`, and then the entry `focus-next`
- **THEN** the pane of `main` shows `Welcome, bryn.` and no line that contains `nowhere/nobody`

#### Scenario: An output that comes later starts with new lines
- **GIVEN** the layout `default` is in use, the world in focus is the fake world `alpha/aria`, and the user ran the command `/focus nowhere/nobody`
- **WHEN** the user runs the command `/place output as notices right of main`
- **THEN** the pane of `notices` shows its title row and no other line
- **AND** the pane of `main` shows a line that starts with `-- ` and contains `nowhere/nobody`

### Requirement: One editor has the input focus
Typed text and each entry that edits or sends SHALL go to the editor with the input focus. At the start, and after a new layout, the first editor of the plan SHALL have it. The entry `editor-next`, with the default key Alt+E, SHALL give it to the next editor of the plan, and after the last the first. A click in an editor SHALL give it to that editor. The terminal cursor SHALL be in the editor with the input focus.

#### Scenario: The key moves the input focus
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user presses Alt+E and types `x`
- **THEN** the editor `scratch` holds `x`, and the terminal cursor is in it

#### Scenario: A click moves the input focus
- **GIVEN** the layout of the scenario "The key moves the input focus"
- **WHEN** the user clicks in the editor `scratch` and types `x`
- **THEN** the editor `scratch` holds `x`

#### Scenario: One editor
- **GIVEN** the layout `default` is in use
- **WHEN** the user presses Alt+E and types `x`
- **THEN** the editor holds `x`

#### Scenario: The input focus after a change of the world
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "mine"`, and `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **AND** a server has the fake worlds `alpha/aria` and `beta/bryn`, and the user pressed Alt+E, so `scratch` has the input focus
- **WHEN** the user runs the entry `focus-next`, and types `x`
- **THEN** the editor of `beta/bryn` holds `x`

### Requirement: A layout is a plan of numbered lines
A layout SHALL be a plan: a list of 1 to 32 lines in order. mu SHALL show each line with its number, from 1, and each error about a line SHALL name its number. The first line SHALL be one block, which takes the whole screen. Each later line SHALL place one new block next to an anchor, a block of an earlier line: `<block> above <anchor>`, `below`, `left of` or `right of`. The new block SHALL take a part of the pane of the anchor, on that side.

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
- **THEN** stdout holds `1. output`, `2. tabs above main`, `3. editor below main` and `4. statusline below editor`

### Requirement: The editor grows with its text
The block `editor` SHALL take one row for each wrapped row of its text. That count SHALL be at least 1, at most its `max`, and at most half the rows of its split. A sentence SHALL set the most rows with `max N` after a comma, from 1 to 100. The default SHALL be 8. The editor SHALL refuse any other size. Beside another block in one row, the editor SHALL share the width as a block with no size.

#### Scenario: The editor stops at its max
- **GIVEN** the layout in use holds the lines `output` and `editor below main, max 3`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types five lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the bottom 3 rows

#### Scenario: The default max
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types twelve lines with Ctrl+J between them, in a terminal of 80 columns and 24 rows
- **THEN** the editor takes the 8 rows above the rule over the statusline

### Requirement: The built-in layouts
mu SHALL have one built-in layout, `default`, with the lines `output`, `tabs above main`, `editor below main` and `statusline below editor`. It SHALL be the default layout.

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
- **GIVEN** `clients/layouts/sidebar.toml` holds `place` with the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, `clients/global.toml` holds `layout = "sidebar"`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 shows `[alpha/aria]`, row 24 is the statusline, and a divider shows in column 56

#### Scenario: The sidebar keeps notices out of main
- **GIVEN** the layout of the scenario "The sidebar layout", and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `-- `, and the pane of `main` shows none

#### Scenario: One built-in layout
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and no other layout

#### Scenario: An old built-in name
- **GIVEN** `clients/global.toml` holds `layout = "classic"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines of `default`, and stderr holds one line that contains `clients/global.toml` and `classic`

### Requirement: The client draws dividers and title rows
Between two panes, the client SHALL draw a rule. A pane of `output` SHALL show a title row in two cases: its pane is a stack, or the layout holds more than one `output`. The title row SHALL show the id of each block of the pane. The title row SHALL be the first row of the pane.

#### Scenario: Two text panes
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the client draws the screen
- **THEN** the first row of the left pane shows `[main]`, and the first row of the right pane shows `[notices]`

#### Scenario: One text pane has no title row
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** no row shows `[main]`

### Requirement: The client applies a new layout live
When an attached client gets a configuration with another layout, it SHALL draw the new layout at the next draw. The scroll position of each pane and the text of each editor SHALL stay.

#### Scenario: A reload changes the layout
- **GIVEN** a client shows the fake world `alpha/aria` with the layout `default`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and the user typed `draft`
- **WHEN** the user writes `layout = "bare"` to `clients/global.toml`, and runs `mu config reload`
- **THEN** the bottom row is the editor
- **AND** the editor holds `draft`

### Requirement: The client checks the layout that it gets
The client SHALL check the lines of each layout that it gets with the same rules as the server. If the check fails, the client SHALL keep its layout and show a notice that names `layout`.

#### Scenario: A layout with no editor from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout holds the one line `output`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows a line that starts with `-- ` and contains `layout`

### Requirement: The client draws the layout of the world in focus
The client SHALL draw the layout of the world in focus. That SHALL be the layout of the `[world-layouts]` entry of its world id. With no such entry, it SHALL be the layout of the entry of its game. With neither, and with no world in focus, it SHALL be the layout of the field `layout`. The entry or the field that gives the layout on the screen is the choice in use.

#### Scenario: A world with its own layout
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 is not the tab row, and row 24 is the editor

#### Scenario: The focus moves to a world with no entry
- **GIVEN** the client of the scenario "A world with its own layout"
- **WHEN** the user runs the entry `focus-next`
- **THEN** the tab of `beta/bryn` has the focus, and row 24 is the statusline

#### Scenario: A layout for a game
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows no tab

#### Scenario: The world entry comes before the game entry
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `alpha = "bare"` and `"alpha/aria" = "default"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** row 1 shows `[alpha/aria]`

#### Scenario: No world in focus
- **GIVEN** `clients/global.toml` holds `layout = "default"` and `[world-layouts]` with `alpha = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server with no world
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 is the statusline

#### Scenario: A world keeps its text across a change of layout
- **GIVEN** the client of the scenario "A world with its own layout", and the user typed `draft`
- **WHEN** the user runs the entry `focus-next`, and then the entry `focus-prev`
- **THEN** the editor holds `draft`, and row 24 is the editor

### Requirement: A line shows in each output that matches it
A line SHALL show in each output that shows one of its streams. One output SHALL show a line one time. This SHALL also hold if the output shows more than one of the streams of the line.

#### Scenario: Two outputs show main
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as log showing main right of main`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the client draws the screen
- **THEN** the panes of `main` and `log` each show `Welcome, aria.`

#### Scenario: A line in two streams of one output
- **GIVEN** `global.toml` has the rule `page` with `pattern = '^You say, "page'` and `stream = ["pages", "main"]`
- **AND** the layout `default` is in use with the line `output` replaced by `output as main showing main, notices, pages`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `page hi`
- **THEN** the pane of `main` shows `You say, "page hi"` one time

### Requirement: A stream with no output gets one notice
A line can have a stream that no output of the layout of its world shows. Then the client SHALL show one notice that names the stream and the world. It SHALL show no other such notice for that stream and world until the client starts again. The notice SHALL be a line of the stream `notices` for the world of the line. A Reset SHALL make the client forget each such stream and world, so the replay of the journal shows the notice again. The line SHALL stay in the journal.

#### Scenario: A channel with no output
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[(\w+)\] '` and `stream = "chan-$1"`
- **AND** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user sends `[Public] one` and `[Public] two`
- **THEN** the pane of `main` shows one line that starts with `-- ` and contains `chan-public` and `alpha/aria`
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

### Requirement: The client remembers a limited number of streams with no output
The client SHALL remember at most 256 pairs of a stream and a world that got the notice of a stream with no output. If a new pair comes past that limit, the client SHALL forget the oldest pair. A forgotten pair SHALL get the notice again.

#### Scenario: The oldest stream gets its notice again
- **GIVEN** the layout `default` is in use, and lines of `alpha/aria` came in the streams `chan-0` to `chan-256`, one stream for each line
- **WHEN** a line of `chan-1` comes, and then a line of `chan-0`
- **THEN** the line of `chan-1` gives no notice
- **AND** the line of `chan-0` gives the notice that names `chan-0`

### Requirement: A layout always keeps main and the notices
A change can leave the layout with no `main`, or with no output that shows `notices`. Then the client SHALL refuse the change, also from a command, the mouse or arrange mode. The refusal SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Hide the main output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the pane of `main` still shows
- **AND** the pane of `main` shows a line that starts with `-- ` and contains `main`

#### Scenario: Hide the only output of the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the pane of `notices` still shows, and its last line starts with `-- ` and contains `notices`

#### Scenario: Hide a second output of the notices
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the screen shows no pane of `notices`

### Requirement: An output can show the streams of all worlds
The form `output as <id> of all worlds` SHALL place an output that shows its streams for every world. The words `of all worlds` SHALL come right after the id, and before `showing`. Such an output SHALL be one pane for all worlds. If the focus moves, it SHALL keep its lines. The output `main` SHALL NOT take this form. The words `all`, `worlds` and `showing` SHALL be words of the sentences.

#### Scenario: A page from another world
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `/focus beta/bryn`, types `[Public] hi`, presses Enter, and runs `/focus alpha/aria`
- **THEN** the pane of `chat` shows `beta/bryn: You say, "[Public] hi"`
- **AND** the pane of `main` shows `Welcome, aria.`

#### Scenario: Patterns of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as comms of all worlds showing chan-*, pages right of main, 30%`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stdout holds the line `output as comms of all worlds showing chan-*, pages right of main, 30%`

#### Scenario: The main output of all worlds
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output as main of all worlds` and `editor below main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 1` and `main`

#### Scenario: The id all
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as all right of main`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3` and `all`

#### Scenario: The scope after the place
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as chat right of main of all worlds`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `line 3`

#### Scenario: A place command with the scope
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/place output as notices of all worlds right of main` and then `/focus nowhere/nobody`
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: -- ` and contains `nowhere/nobody`

### Requirement: A world sends a line by its own layout
A line of a world SHALL go to the panes that the layout of that world names for its streams. A pane of all worlds SHALL show the lines of each world whose layout has an output of all worlds with that id. If the focus moves to a world whose layout has no such output, that pane SHALL NOT show.

#### Scenario: A world with another layout
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the world `alpha/aria` has a layout with the lines `output`, `editor below main` and `output as chat of all worlds right of main`, and the world `beta/bryn` has the layout `default`
- **WHEN** the user sends `[Public] two` to `beta/bryn`, and runs `/focus alpha/aria`
- **THEN** the pane of `chat` does not show `beta/bryn: You say, "[Public] two"`

## ADDED Requirements

### Requirement: A rule lies between each two panes
The client SHALL draw a rule of one column of `│` between two parts of a split of columns, and a rule of one row of `─` between two parts of a split of rows. Where two rules meet, it SHALL draw the box character that joins them. It SHALL draw no rule on the outer edge of the screen. Each rule SHALL take its row or its column from the parts beside it.

#### Scenario: The joins of a rule
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 2 holds `─` in each column and `┬` in column 56
- **AND** the rule above the editor holds `┴` in column 56, and column 56 holds `│` in each row between

#### Scenario: No rule on the outer edge
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** column 1 and column 80 hold no `│`, and row 1 and row 24 hold no `─`
