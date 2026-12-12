# Spec Delta

## ADDED Requirements

### Requirement: One task builds mu for use
The repository SHALL provide one task, `build`, that builds the `mu` binary and puts a copy at `target/local/mu`, on Linux and on macOS. IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path.

#### Scenario: The build task builds and places the binary
- **WHEN** a reader reads the `build` task in `mise.toml`
- **THEN** the task holds a `cargo build` command for the package `mu-cli` with `--locked`
- **AND** one command writes `target/local/mu`: a rename, which comes after the build and the signature

#### Scenario: A failed step ends the build task
- **WHEN** a reader reads the `build` task in `mise.toml`
- **THEN** no `||` follows the build, the copy, the signature or the rename
- **AND** the task has no `set +e` and no `shell` key, so the default shell of mise ends it at the first failed command

#### Scenario: CI runs the build task
- **WHEN** a reader reads the job `rust` in `.github/workflows/ci.yml`
- **THEN** one step runs `mise run build`, and the job runs on Linux and on macOS

### Requirement: The build task signs mu on macOS
WHERE the host is macOS and a signing identity is at hand, the `build` task SHALL sign the copy before it puts it in place. The signing identifier SHALL be `io.github.mu-portal.mu-portal`, whatever the name of the binary is. The designated requirement SHALL be the default of `codesign`. The signature SHALL turn on the hardened runtime with no entitlement, so that another program cannot load its own code into the signed `mu`. The signature SHALL need no network.

#### Scenario: The signing command
- **WHEN** a reader reads the `codesign` commands of the `build` task in `mise.toml`
- **THEN** exactly one command signs, and it has `--identifier io.github.mu-portal.mu-portal`, `--force`, `--options runtime` and `--timestamp=none`
- **AND** it has no option for a requirement, neither `-r` nor `--requirements`, and no `--entitlements`

### Requirement: The signing identity stays out of the repository
The `build` task SHALL take the signing identity from the variable `MU_SIGN_IDENTITY`. WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain. WHERE no identity is at hand, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0. `mise.toml` SHALL hold no name of a person, no team id and no certificate hash.

#### Scenario: The source of the identity
- **WHEN** a reader reads the `build` task in `mise.toml`
- **THEN** the task reads `MU_SIGN_IDENTITY` and tests it for an empty value
- **AND** the signing command takes its identity from a shell variable
- **AND** the one identity that the task itself assigns is exactly `Developer ID Application`

#### Scenario: The task reports an unsigned build
- **WHEN** a reader reads the `build` task in `mise.toml`
- **THEN** one command for macOS with no identity and one command for another system each write a message to stderr

#### Scenario: No name of an identity
- **WHEN** a reader searches the whole text of `mise.toml` for a certificate name and for a certificate hash
- **THEN** no text follows `Developer ID Application:` or `Apple Development:` before the closing quote
- **AND** the file holds no word of 40 hexadecimal digits, in uppercase or in lowercase

#### Scenario: A file with a name fails
- **GIVEN** a `mise.toml` that holds `"Developer ID Application: Example Person (ABCDE12345)"`, in a command, in a shell assignment or in the table `[env]`
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the name of an identity

### Requirement: The checks sign nothing
The tasks `check` and `test` SHALL run no signing command and SHALL NOT depend on the `build` task. So a check never uses the signing key of a person.

#### Scenario: The check tasks hold no signature
- **WHEN** a reader reads the `check` task and each task that it depends on in `mise.toml`
- **THEN** no command of them runs `codesign`
- **AND** none of them depends on the `build` task or runs it

### Requirement: The documentation covers the signed build
The documentation SHALL tell how to make a signed build and where it is, how to set up the signing identity, and which builds share their Keychain items. It SHALL tell what to do with an item that an unsigned build made. A decision page SHALL record the signing identifier, the kind of the certificate and the hardened runtime, with the reason for each.

#### Scenario: A contributor sets up the signature
- **WHEN** a contributor with a certificate reads the contributing page "Build and test"
- **THEN** the page names `mise run build`, `target/local/mu` and `MU_SIGN_IDENTITY`
- **AND** it tells what the task does with no identity, and that each signed build can read the Keychain items of mu

#### Scenario: A user has an item of an unsigned build
- **WHEN** a user whose new build cannot read an old item reads the guide "Secrets and passwords"
- **THEN** the guide tells the user to delete the old item first, and then to set the value again
- **AND** it tells that the next signed build can read the new item

#### Scenario: A reader looks for the decision
- **WHEN** a reader opens the decision page on the code signature
- **THEN** the page names `io.github.mu-portal.mu-portal`, Developer ID Application and the hardened runtime, and gives the reason for each
- **AND** it says that the released builds use the same three
