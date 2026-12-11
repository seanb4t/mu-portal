# Spec Delta

## ADDED Requirements

### Requirement: The hint of a quit is no notice
The hint of a quit, under the requirement "The first press of a quit shows a hint", SHALL cover the alert bar only while the quit is armed. It SHALL NOT take the place of a notice, and the time of a warning SHALL NOT apply to it. WHILE the hint shows, `alert-dismiss` SHALL end the quit and remove only the hint.

#### Scenario: Esc on the hint of a quit
- **GIVEN** the alert bar shows an error of no world, and the user pressed Ctrl+C
- **WHEN** the user presses Esc
- **THEN** the alert bar shows the error
- **AND** a Ctrl+C then shows `press ctrl+c again to quit`, and the client still runs
