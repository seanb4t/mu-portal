# Spec Delta

## MODIFIED Requirements

### Requirement: The secret is read at each connect
The server SHALL read the secret of a world at the start of each connect of that world, and not before. Each automatic attempt is a connect. If the secret of a `Connect` call cannot be read, the call SHALL fail with `failed_precondition`. The message SHALL name the secret reference, and the server SHALL record no event.

#### Scenario: A missing variable
- **GIVEN** a configured world `alpha/aria` with `login.secret = "env:ARIA_PW"`, and `ARIA_PW` is not set
- **WHEN** the server starts, and a client calls `Connect` for `alpha/aria`
- **THEN** the start succeeds
- **AND** the call fails with `failed_precondition`, and the message contains `ARIA_PW`
- **AND** the server records no event

#### Scenario: A missing 1Password field
- **GIVEN** a configured world `alpha/aria` with `login.secret = "op://MUSH/aria/password"`, a service account, and a fake `op` that exits with status 1
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the call fails with `failed_precondition`, and the message contains `op://MUSH/aria/password`
- **AND** the server records no event

#### Scenario: The login line hides the password
- **GIVEN** a configured world `alpha/aria` with `login.name = "Aria"`, `login.secret = "env:ARIA_PW"` and `ARIA_PW` set to `s3cret-pw`, connected to a fake game on TCP
- **WHEN** the world logs in
- **THEN** the game gets the login line with `s3cret-pw`
- **AND** no event of the journal contains `s3cret-pw`

### Requirement: A reconnect stops when the secret is gone
If the secret of an automatic attempt cannot be read, the world SHALL go to the state `disconnected`. It SHALL record a disconnect event that names the secret reference. It SHALL then make no more attempts.

#### Scenario: A secret that is gone at a reconnect
- **GIVEN** a world on a paused clock with a login, whose secret store gives the secret once and then fails
- **WHEN** the world connects, and the game closes the connection
- **THEN** the journal holds a disconnect event that names the secret reference
- **AND** the world is in the state `disconnected`
- **AND** the game saw exactly 1 connect
