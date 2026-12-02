## ADDED Requirements

### Requirement: A world does not reconnect after a journal halt
A world that the journal halted SHALL NOT connect again by itself, with any reconnect mode. This rule takes precedence over the requirement "A world reconnects after a drop". A `Connect` call SHALL connect the world again.

#### Scenario: A journal that fails for too long
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the state of `alpha/aria` is `disconnected`
- **AND** the world makes no new attempt to connect

#### Scenario: A connect after a halt
- **GIVEN** the world `alpha/aria` that the journal halted, and a journal that works again
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the state of `alpha/aria` becomes `connected`
