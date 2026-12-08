## ADDED Requirements

### Requirement: A panic ends the client
IF a task of the client panics, THEN the client SHALL stop at once, and `mu client` SHALL exit with status 1. After the panic hook ran, the client SHALL begin no new frame, and it SHALL act on no other key, event or reply. The client SHALL NOT wait for a key or for the time limit of a call.

#### Scenario: No frame after the panic hook
- **GIVEN** the panic hook of the client ran for a task of the call `send`
- **WHEN** the client comes to draw its next frame
- **THEN** it draws nothing on the screen
- **AND** it ends with the error `the send call panicked`

#### Scenario: A panic while the client waits for a key
- **GIVEN** the event loop waits, with no key, event or reply to take
- **WHEN** the panic hook of the client runs for a task that is no call
- **THEN** the loop ends with the error `a task of the client panicked`, with no key pressed

#### Scenario: A key after the panic hook
- **GIVEN** the panic hook of the client ran for a task of the call `send`, and the editor holds `hi`
- **WHEN** the event loop takes the key Enter
- **THEN** the loop ends with the error `the send call panicked`
- **AND** the editor still holds `hi`, and the client sends nothing

### Requirement: The error of a panic names its task
IF the task that panicked was a call of the client to the server, THEN the last line of `mu client` on stderr SHALL be `mu client: the <call> call panicked`. A timer of the client counts as a call here. `<call>` SHALL be `send`, `list`, `connect`, `disconnect`, `config`, `layout` or `timer`. For any other task, the last line SHALL be `mu client: a task of the client panicked`.

#### Scenario: A send whose task panics
- **GIVEN** a call that sends `one` to `alpha/aria`, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the send call panicked`

#### Scenario: A list whose task panics
- **GIVEN** a call that lists the worlds, and the task of the call panics
- **WHEN** the event loop takes the end of the call
- **THEN** the loop ends with the error `the list call panicked`

#### Scenario: A panic outside a call
- **GIVEN** the panic hook of the client ran for a task that is no call
- **WHEN** the client comes to draw its next frame
- **THEN** it draws nothing on the screen
- **AND** it ends with the error `a task of the client panicked`
