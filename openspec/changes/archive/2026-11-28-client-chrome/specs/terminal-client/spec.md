# Spec Delta

## MODIFIED Requirements

### Requirement: The screen has three parts
The client SHALL use the alternate screen. With the layout `default`, the top row SHALL list the worlds in order by game part and then by character part. The world in focus SHALL be in square brackets, and with no world the row SHALL show `no worlds`. The pose editor SHALL be above the statusline, and SHALL take one row with no text. The rows between SHALL show the output pane of the world in focus, at its bottom at the start. Another layout SHALL place these parts as its plan says.

#### Scenario: The first view
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** the top row shows `[alpha/aria]` and then `beta/bryn`
- **AND** the rows between show `Welcome, aria.`
- **AND** the screen shows no line of `beta/bryn`
- **AND** the editor takes only row 22, and row 24 is the statusline

#### Scenario: The order of the worlds
- **GIVEN** a server with the fake worlds `alpha-2/cy`, `alpha/bea` and `alpha/aria`
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `[alpha/aria]`, then `alpha/bea`, then `alpha-2/cy`

#### Scenario: No worlds
- **GIVEN** a server with no world
- **WHEN** the user starts `mu client`
- **THEN** the top row shows `no worlds`
- **AND** the main output shows the hint of no worlds

### Requirement: The top row is the tabs block
In this spec, the top row SHALL be the block `tabs` of the layout. With the layout `default`, it SHALL be the first row of the screen. The text of each world in it SHALL be the tab label of the world, which is the world id by default.

#### Scenario: The default layout puts the tabs first
- **GIVEN** the configuration directory of the server holds no `clients` directory, and the server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 1 of the screen shows `[alpha/aria]`

## ADDED Requirements

### Requirement: A hint with no world
WHILE the server has no world, the main output SHALL show a hint in the style `hint` of the theme. The hint SHALL say that the server has no worlds, how to add one, and that `/help` lists the commands. After the first world arrives, the hint SHALL go.

#### Scenario: The hint
- **GIVEN** a server with no world, and `COLORTERM` is `truecolor`
- **WHEN** the user starts `mu client`
- **THEN** the main output shows a row that contains `No worlds yet` and a row that contains `/help`
- **AND** the cells of those rows are italic, with the foreground color red 127, green 132 and blue 142

#### Scenario: The hint goes
- **GIVEN** a model with no world, whose screen shows the hint
- **WHEN** the model gets a list of worlds that holds `alpha/aria`
- **THEN** the screen shows no row that contains `No worlds yet`
