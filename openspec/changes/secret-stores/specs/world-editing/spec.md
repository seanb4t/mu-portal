# Spec Delta

## REMOVED Requirements

### Requirement: An add takes no password
**Reason**: `mu world add` now asks for the password of a login and gives it to the server, which stores it. `--secret` takes each form of a secret reference.
**Migration**: Three requirements replace it: "An add asks for the password", "--secret takes a reference and asks nothing" and "The server stores the password of an add". No release had the old rule.

## ADDED Requirements

### Requirement: --secret takes a reference and asks nothing
`--secret` SHALL take each form of a secret reference: `env:`, `keychain:` and `op://`. IF it has another form, THEN the command SHALL exit with status 2 and an error that names `--secret`. The error SHALL NOT hold the value. `--secret` without `--login-name` SHALL exit with status 2. With `--secret`, neither the add nor the server SHALL read the secret, and the add SHALL ask nothing.

#### Scenario: A password as the secret
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret hunter2`
- **THEN** stderr names `--secret` and holds the usage of `mu world add`, and does not contain `hunter2`
- **AND** the exit status is 2

#### Scenario: A password that starts with two hyphens
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret --hunter2`
- **THEN** stderr names `--secret` and holds the usage of `mu world add`, and does not contain `hunter2`
- **AND** the exit status is 2

#### Scenario: A secret with no name
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --secret env:ARIA_PW`
- **THEN** stderr names `--login-name`
- **AND** the exit status is 2

#### Scenario: The secret is not read
- **GIVEN** a server serves `<dir>/conf`, which holds no world, and `ARIA_PW` is not set
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret env:ARIA_PW`
- **THEN** the exit status is 0

#### Scenario: A 1Password reference
- **GIVEN** a server serves `<dir>/conf`, which holds no world, with no service account
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria --secret op://MUSH/aria/password`
- **THEN** `characters/alpha/aria.toml` holds `secret = "op://MUSH/aria/password"`, and the exit status is 0

### Requirement: An add asks for the password
WHEN `mu world add` has `--login-name` and no `--secret`, the command SHALL ask for the password. On a terminal, it SHALL ask twice on stderr with no echo. IF the two answers differ, THEN it SHALL write nothing and exit with status 1. WHEN stdin is not a terminal, it SHALL read one line from stdin. IF that line is empty or stdin is empty, THEN the command SHALL exit with status 2 and name `--secret`.

#### Scenario: A password on stdin
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` and the stdin `s3cret-pw` and a line end
- **THEN** `characters/alpha/aria.toml` holds `secret = "keychain:mu/alpha/aria"`, and the exit status is 0
- **AND** a read of `keychain:mu/alpha/aria` gives `s3cret-pw`

#### Scenario: Two answers on a terminal
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add on a terminal and types `s3cret-pw` twice
- **THEN** the terminal shows no `s3cret-pw`, and the exit status is 0

#### Scenario: Two answers that differ
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add on a terminal and types `s3cret-pw`, then `s3cret-px`
- **THEN** the exit status is 1, and `characters/alpha/aria.toml` does not exist

#### Scenario: Empty stdin
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs the same add with an empty stdin
- **THEN** stderr names `--secret`, the exit status is 2, and `characters/alpha/aria.toml` does not exist

### Requirement: An add asks only a server that can store
BEFORE `mu world add` asks for a password, it SHALL ask the server whether it has a store for passwords. IF it has none, THEN the command SHALL ask nothing, write an error that names `--secret` and `[secrets].store`, and exit with status 1.

#### Scenario: A server with no store
- **GIVEN** a server on Linux with no `MU_KEYCHAIN` and no `[secrets]` serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` on a terminal, and types nothing
- **THEN** the terminal shows no prompt for a password, and stderr names `--secret` and `[secrets].store`
- **AND** the exit status is 1, and `characters/alpha/aria.toml` does not exist

### Requirement: The server stores the password of an add
WHEN an add gives a password, the server SHALL check the world first, as for each add. Then it SHALL store the password in the store of `[secrets].store`, and write the reference that the store gives to `login.secret`. IF the store fails, THEN the server SHALL write no file, and the error SHALL name the store and the cause. IF a file write fails after the store, THEN the server SHALL delete the item that it stored.

#### Scenario: A world that does not resolve stores nothing
- **GIVEN** a server with the Keychain in memory serves `<dir>/conf`, which holds no world
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --login-name Aria`, with no `--type`, and the stdin `s3cret-pw`
- **THEN** the exit status is 1, and the Keychain in memory holds no item `mu` / `alpha/aria`

#### Scenario: A refused write keeps no password
- **GIVEN** the test runs as a user that is not root, `<dir>/conf/characters/alpha` has mode 0500, and a server with the Keychain in memory serves `<dir>/conf`
- **WHEN** the user runs `mu world add alpha/aria` with `--host mux.example.org --port 4201 --type tinymux --login-name Aria` and the stdin `s3cret-pw`
- **THEN** the exit status is 1, and the Keychain in memory holds no item `mu` / `alpha/aria`

### Requirement: mu world password stores a new password
`mu world password <game>/<character>` SHALL ask for a password as an add asks. The server SHALL store it in place of the old one and print `<id>: password changed`. It SHALL work only for a world whose secret is an item that the server made. For another world, the command SHALL name the reference on stderr and exit with status 1, and ask nothing.

#### Scenario: A new password
- **GIVEN** a server with the Keychain in memory, and the world `alpha/aria` that an add gave the password `old-pw`
- **WHEN** the user runs `mu world password alpha/aria` with the stdin `new-pw`
- **THEN** stdout is `alpha/aria: password changed` and a line end
- **AND** a read of `keychain:mu/alpha/aria` gives `new-pw`

#### Scenario: A password in a variable
- **GIVEN** the world `alpha/aria` has `login.secret = "env:ARIA_PW"`
- **WHEN** the user runs `mu world password alpha/aria`
- **THEN** stderr names `env:ARIA_PW`, and the exit status is 1

#### Scenario: A world with no login
- **GIVEN** the world `alpha/aria` has no login
- **WHEN** the user runs `mu world password alpha/aria`
- **THEN** stderr names `alpha/aria` and says that it has no login, and the exit status is 1

### Requirement: The server knows the items that it made
The server SHALL count these items as made by the server for a world. The first is the Keychain item of the reference `keychain:mu/<game>/<character>` of that world. The second is a 1Password item with the tag `mu`, whose field `mu.world` holds the id of that world.

#### Scenario: A Keychain item of another world
- **GIVEN** the world `alpha/aria` has `login.secret = "keychain:mu/alpha/ann"`
- **WHEN** the user runs `mu world password alpha/aria`
- **THEN** stderr names `keychain:mu/alpha/ann`, and the exit status is 1

### Requirement: A remove deletes the item that the server made
WHEN `mu world remove` deletes the character file of a world whose secret is an item that the server made, the server SHALL also delete that item. It SHALL NOT delete an item that the server did not make. IF the delete of the item fails, THEN the command SHALL print the line of the remove and write the error to stderr. The exit status SHALL be 1.

#### Scenario: Remove a world with a stored password
- **GIVEN** a server with the Keychain in memory, and the world `alpha/aria` that an add gave a password
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the Keychain in memory holds no item `mu` / `alpha/aria`

#### Scenario: Keep an item of the user
- **GIVEN** a server with the Keychain in memory that holds the item `games` / `aria`, and the world `alpha/aria` with `login.secret = "keychain:games/aria"`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the Keychain in memory holds the item `games` / `aria`

#### Scenario: Keep a 1Password item of the user
- **GIVEN** a service account, a fake `op` that records its arguments, and the world `alpha/aria` with `login.secret = "op://MUSH/aria/password"`
- **AND** the fake `op` shows the item `aria` with no tag `mu`
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** the fake `op` got no `item delete`
