## ADDED Requirements

### Requirement: The echo of an anti-idle line
The client SHALL show an `input` event of the source `system` in the stream `sent`, whatever streams its event carries. It SHALL show the text as an echo line, with the prefix `> `, in the style of a system line. The `echo` field of the client configuration SHALL NOT hide it. The layout `default` shows no output of `sent`, so it SHALL show no such line.

#### Scenario: An anti-idle line in a pane of sent
- **GIVEN** a layout with the line `output as sent right of main`, and the connected fake world `alpha/aria` in focus
- **WHEN** the server sends an `input` event of `alpha/aria` with the source `system` and the text `@@`
- **THEN** the pane of `sent` shows a row `> @@`
- **AND** the pane of `main` shows no row that holds `@@`

#### Scenario: An anti-idle line in the default layout
- **GIVEN** the layout `default` is in use, and the connected fake world `alpha/aria` in focus
- **WHEN** the server sends an `input` event of `alpha/aria` with the source `system` and the text `@@`
- **THEN** the screen shows no row that holds `@@`
- **AND** the screen shows no notice of a stream with no output
