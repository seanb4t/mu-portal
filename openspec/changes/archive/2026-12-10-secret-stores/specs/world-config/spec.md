# Spec Delta

## MODIFIED Requirements

### Requirement: A password is a secret reference
The field `login.secret` SHALL be a secret reference of a form that the requirement "The forms of a secret reference" of `secret-stores` names: `env:`, `keychain:` or `op://`. No field SHALL hold a password. Neither the resolution of the configuration nor `mu world` SHALL read the secret.

#### Scenario: A password in a file
- **GIVEN** the character sets `login.password = "hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.password`
- **AND** stderr does not contain `hunter2`
- **AND** the exit status is 1

#### Scenario: A secret that is not a reference
- **GIVEN** the character sets `login.secret = "hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and `login.secret`
- **AND** stderr does not contain `hunter2`
- **AND** the exit status is 1

#### Scenario: A value of the wrong type under login
- **GIVEN** the character sets `login.secret = 5`, or sets `login` to the string `"hunter2"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/alpha/aria.toml` and the field, `login.secret` or `login`
- **AND** stderr does not contain the value
- **AND** the exit status is 1

#### Scenario: Show does not read the secret
- **GIVEN** the character sets `login.name = "Aria"` and `login.secret = "env:ARIA_PW"`, and `ARIA_PW` is not set
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `env:ARIA_PW`
- **AND** the exit status is 0

#### Scenario: Show does not read a Keychain item
- **GIVEN** the character sets `login.name = "Aria"` and `login.secret = "keychain:mu/alpha/aria"`, and no such item exists
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `keychain:mu/alpha/aria`
- **AND** the exit status is 0
