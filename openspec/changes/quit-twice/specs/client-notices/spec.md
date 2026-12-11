# Spec Delta

## MODIFIED Requirements

### Requirement: The alert bar goes after its time or a dismiss
A warning SHALL leave the alert bar 10 seconds after the client adds it, by the clock of the client. The hint of a quit SHALL leave after 2 seconds. An error SHALL stay in the alert bar until the user dismisses it. The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL then show. Esc SHALL run it by default. With no alert bar, `alert-dismiss` SHALL do nothing. A line of the notices output SHALL stay after the alert bar goes.

#### Scenario: A warning goes after 10 seconds
- **GIVEN** the alert bar shows a warning that came at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 9999 milliseconds
- **THEN** the alert bar still shows the warning
- **AND** when the clock reaches 10000 milliseconds, the top row of the pane of `main` shows no alert bar

#### Scenario: An error stays
- **GIVEN** the alert bar shows an error that came at the time 0 of the clock of the client
- **WHEN** the clock of the client reaches 60 seconds
- **THEN** the alert bar still shows the error

#### Scenario: Esc dismisses the alert bar
- **GIVEN** the alert bar shows an error, and the editor holds `hi`
- **WHEN** the user presses Esc
- **THEN** the top row of the pane of `main` shows no alert bar
- **AND** the editor holds `hi`
- **AND** the outputs that show the stream `notices` still show the error line

#### Scenario: Esc with no alert bar
- **GIVEN** no alert bar shows, and the editor holds `hi`
- **WHEN** the user presses Esc
- **THEN** the editor holds `hi`, and each pane shows the same rows as before

#### Scenario: Esc keeps the alert bar of another world
- **GIVEN** the server refused a line of `alpha/aria` with the reason `down` while `beta/bryn` has the focus
- **WHEN** the user presses Esc, and then moves the focus to `alpha/aria`
- **THEN** the alert bar shows the warning `down`

#### Scenario: Esc shows the older notice
- **GIVEN** `alpha/aria` has the focus, its alert bar holds an error, and a warning of no world came after it
- **WHEN** the user presses Esc
- **THEN** the alert bar shows the error of `alpha/aria`
- **AND** when the user presses Esc again, the top row of the pane of `main` shows no alert bar

