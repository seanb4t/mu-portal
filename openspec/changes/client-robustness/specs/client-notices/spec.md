## ADDED Requirements

### Requirement: The alert bar keeps one notice for each world
The alert bar SHALL keep one warning or error for each world, and one for no world. A new warning or error SHALL replace only the one of its own world, or the one of no world. With a world in focus, the alert bar SHALL show the newer of the notice of that world and the notice of no world, of the ones that still show by their time. If the two came at the same time, the notice of the world SHALL show.

#### Scenario: A warning of another world keeps an error
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, and the alert bar of `alpha/aria` holds an error that the user did not dismiss
- **WHEN** a warning of `beta/bryn` comes, and the focus then moves to `alpha/aria`
- **THEN** the alert bar shows the error of `alpha/aria`
- **AND** when the focus moves to `beta/bryn` within 10 seconds, the alert bar shows the warning of `beta/bryn`

#### Scenario: A newer notice of no world
- **GIVEN** `alpha/aria` has the focus, and its alert bar holds a warning that came at the time 0 of the clock of the client
- **WHEN** a warning of no world comes at the time 1000 of the clock of the client
- **THEN** the alert bar shows the warning of no world

#### Scenario: A newer notice of the world
- **GIVEN** `alpha/aria` has the focus, and a warning of no world came at the time 0 of the clock of the client
- **WHEN** a warning of `alpha/aria` comes at the time 1000 of the clock of the client
- **THEN** the alert bar shows the warning of `alpha/aria`

#### Scenario: An older error shows again
- **GIVEN** `alpha/aria` has the focus, and its alert bar holds an error that came at the time 0 of the clock of the client
- **WHEN** a warning of no world comes at the time 1000 of the clock of the client
- **THEN** at the time 10999 the alert bar shows the warning of no world
- **AND** at the time 11000 the alert bar shows the error of `alpha/aria`

#### Scenario: Two notices at the same time
- **GIVEN** `alpha/aria` has the focus
- **WHEN** a warning of no world and a warning of `alpha/aria` both come at the time 0 of the clock of the client
- **THEN** the alert bar shows the warning of `alpha/aria`

## MODIFIED Requirements

### Requirement: A warning or an error shows in the alert bar
A warning or an error SHALL show in the alert bar: one row over the top row of the pane of `main` of the world in focus. The alert bar SHALL show the leader and the text of the newest warning or error that the requirement "The alert bar keeps one notice for each world" lets show. Its cells SHALL have the style of the part of its level, with `reverse` added. The alert bar SHALL NOT move a pane or change the rows of a pane. It SHALL cover the top row of `main` while it shows.

#### Scenario: A refused hide
- **GIVEN** the layout `default` is in use in a terminal of 80 columns and 24 rows
- **AND** the world in focus is the fake world `alpha/aria`
- **WHEN** the user runs the command `/pane hide main`
- **THEN** the top row of the pane of `main` starts with `🔶 ` and contains `main`
- **AND** the cells of that row are reversed
- **AND** each other pane has the same rows as before the command

#### Scenario: A newer warning replaces the alert bar
- **GIVEN** the alert bar shows the warning of the command `/pane hide main`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the alert bar contains `unknown command` and not `main`

#### Scenario: A bad layer at the start
- **GIVEN** the first configuration of the server holds the notice `clients/devices/laptop.toml: echo is no string`
- **WHEN** the client starts
- **THEN** the alert bar of the first frame shows a warning that contains `clients/devices/laptop.toml`

### Requirement: The alert bar goes after its time or a dismiss
A warning SHALL leave the alert bar 10 seconds after the client adds it, by the clock of the client. An error SHALL stay in the alert bar until the user dismisses it. The entry `alert-dismiss` SHALL remove the warning or error that the alert bar shows. An older notice that it hid SHALL then show. Esc SHALL run it by default. With no alert bar, `alert-dismiss` SHALL do nothing. A line of the notices output SHALL stay after the alert bar goes.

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
