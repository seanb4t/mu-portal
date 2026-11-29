## MODIFIED Requirements

### Requirement: An output shows the lines of its id
Each line of text SHALL have one or more streams. The client SHALL take the streams of a line of a world from its event. The notices of the client SHALL be in the stream `notices`. An `output` with no `showing` SHALL show the stream with the same name as its id. The output `main` with no `showing` SHALL show the streams `main` and `notices`.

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

### Requirement: One output is the main output
Each layout SHALL hold exactly one `output` with the id `main`. A line `output` with no `as` SHALL make the block `main`, so each other `output` SHALL set its own id with `as`. The id `main` SHALL give the block no other role than its default `showing`.

#### Scenario: The main output is not the first output line
- **GIVEN** a layout holds the lines `editor`, `output as notices above editor` and `output as main showing main left of notices`
- **WHEN** a world sends the line `A line.`, and the user runs the command `/focus nowhere/nobody`
- **THEN** the pane of `main` shows `A line.`, and the pane of `notices` shows a warning line

#### Scenario: No main output
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor` and `output as side above editor`
- **WHEN** the user runs `mu layout show mine`
- **THEN** stderr holds one line that contains `clients/layouts/mine.toml` and `main`

### Requirement: A line stays in the output where it arrived
At the arrival of a line, the client SHALL put it into each `output` that shows one of its streams at that time. The client SHALL use the outputs for the world of the line. A later change of the layout SHALL NOT move the line. A notice SHALL be a line of the stream `notices` for the world in focus. The notice of a line that the server refused SHALL be a line of the stream `notices` for the world of that line, and SHALL come back after a Reset.

#### Scenario: A refused line goes to the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, and the server refuses it with the reason `down`
- **THEN** the last line of the pane of `notices` is the warning line `down`
- **AND** the pane of `main` shows no notice line

#### Scenario: A refused line of a world that lost the focus
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
- **WHEN** the user sends the line `hi`, runs the command `/focus beta/bryn`, and the server then refuses the line with the reason `down`
- **THEN** no pane shows a notice line
- **AND** after the command `/focus alpha/aria`, the last line of the pane of `notices` is the warning line `down`

#### Scenario: A refused line after a Reset
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and `alpha/aria` has the focus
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
- **THEN** the pane of `notices` shows a warning line, and the pane of `main` shows none

#### Scenario: One built-in layout
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server serves it
- **WHEN** the user runs `mu layout list`
- **THEN** stdout names `default` and no other layout

#### Scenario: An old built-in name
- **GIVEN** `clients/global.toml` holds `layout = "classic"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds the lines of `default`, and stderr holds one line that contains `clients/global.toml` and `classic`

### Requirement: The client checks the layout that it gets
The client SHALL check the lines of each layout that it gets with the same rules as the server. If the check fails, the client SHALL keep its layout and show a notice that names `layout`.

#### Scenario: A layout with no editor from the server
- **GIVEN** a client with the layout `default`
- **WHEN** it gets a configuration whose layout holds the one line `output`
- **THEN** the client keeps the layout `default`
- **AND** the screen shows an error line that contains `layout`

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


### Requirement: A layout always keeps main and the notices
A change can leave the layout with no `main`, or with no output that shows `notices`. Then the client SHALL refuse the change, also from a command, the mouse or arrange mode. The refusal SHALL change nothing, and SHALL show a notice with the reason.

#### Scenario: Hide the main output
- **GIVEN** the layout `default` is in use
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the pane of `main` still shows
- **AND** the pane of `main` shows a warning line that contains `main`

#### Scenario: Hide the only output of the notices
- **GIVEN** the layout in use holds the lines `output as main showing main`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`
- **WHEN** the user runs the command `/pane hide notices`
- **THEN** the pane of `notices` still shows, and its last line is a warning line that contains `notices`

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
- **THEN** the pane of `notices` shows a line that starts with `alpha/aria: 🔶 ` and contains `nowhere/nobody`

### Requirement: A line in an output of all worlds names its owner
In an output of all worlds, each line SHALL start with its owner and `: `. The owner of a line of a world SHALL be the id of the world. The owner of a notice of the client SHALL be the world that the notice belongs to. A notice that belongs to no world SHALL have the owner `client`. The prefix SHALL be dim.

#### Scenario: Two worlds in one pane
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** the layout in use holds the lines `output`, `editor below main` and `output as chat of all worlds right of main`, and the server has the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user sends `[Public] one` to `alpha/aria`, runs `/focus beta/bryn`, and sends `[Public] two`
- **THEN** the pane of `chat` shows `alpha/aria: You say, "[Public] one"` above `beta/bryn: You say, "[Public] two"`

#### Scenario: A notice in an output of all worlds
- **GIVEN** the layout in use holds the lines `output as main showing main`, `editor below main` and `output as notices of all worlds right of main`, and the server has no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the pane of `notices` shows a line that starts with `client: 🔶 `
