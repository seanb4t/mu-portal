## ADDED Requirements

### Requirement: A call that panics ends the client
IF the task of a call of the client to the server panics, THEN the client SHALL stop at once and draw no more frames. A timer of the client counts as a call here. `mu client` SHALL exit with status 1. Its last line on stderr SHALL be `mu client: the <call> call panicked`. `<call>` SHALL be `send`, `list`, `connect`, `disconnect`, `config`, `layout` or `timer`. The client SHALL NOT wait for the time limit of the call.

#### Scenario: A send whose task panics
- **GIVEN** a call that sends `one` to `alpha/aria`, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the send call panicked`

#### Scenario: A list whose task panics
- **GIVEN** a call that lists the worlds, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the list call panicked`
