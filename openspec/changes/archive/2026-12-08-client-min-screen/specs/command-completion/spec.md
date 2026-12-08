## MODIFIED Requirements

### Requirement: A whole name shows its argument and description
WHEN the name of a command is the name of an entry that runs as a command, no argument is typed, and the cursor is at the end, the editor SHALL show an argument hint at once, with no pause. The hint SHALL be the argument as `<word>` or `[word]`, two spaces and the description. For an entry with no argument, it SHALL be the description. It SHALL start one column after the name, use the style `completion-ghost`, and stop at the right edge of the editor.

#### Scenario: A required argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/focus `
- **THEN** with no pause the editor row shows `/focus <world>  give the focus to a world`
- **AND** the cells after `/focus ` have the style of `completion-ghost`
- **AND** the editor holds `/focus `

#### Scenario: An optional argument with no space yet
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/connect`
- **THEN** the editor row shows `/connect [world]  connect a world, the world in focus by default`

#### Scenario: No argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/quit`
- **THEN** the editor row shows `/quit  leave the client; a second quit drops the lines not sent yet`

#### Scenario: A typed argument hides the hint
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus b`
- **THEN** with no pause the editor row shows `/focus b` and no more

#### Scenario: The hint stops at the edge
- **GIVEN** the client runs on a screen of 40 columns with the fake world `alpha/aria`
- **WHEN** the user types `/connect`
- **THEN** the editor row shows `/connect [world]  connect a world, the w`, cut at the last column of the editor

#### Scenario: A hint is not part of the text
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `/quit` and the editor shows its hint
- **THEN** the editor holds `/quit`
