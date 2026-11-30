## MODIFIED Requirements

### Requirement: A reply shows only in the notices output
A notice that answers a command of the user SHALL be a reply. The lines of `/layout list` and `/layout plan` SHALL be replies. Help SHALL show in the help modal and SHALL add no reply. A reply SHALL be an info line in the outputs that show the stream `notices`. It SHALL NOT show in the statusline.

#### Scenario: The list of the layouts
- **GIVEN** the layout `default` is in use, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/layout list`
- **THEN** the pane of `main` shows an info line that contains `layouts:` and `default`
- **AND** the row of the statusline holds no `layouts:`
