# Spec Delta

## ADDED Requirements

### Requirement: One task builds mu for use
The repository SHALL provide one task, `build`, that builds the `mu` binary and puts a copy at `target/local/mu`, on Linux and on macOS. IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path.

#### Scenario: The build task builds and places the binary
- **GIVEN** the script of the `build` task in `mise.toml`, with stand-ins for `cargo`, `uname`, `security` and `codesign`
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it calls `cargo build` for the package `mu-cli` with `--locked`
- **AND** `target/local/mu` is the file that `cargo` built and `codesign` signed, also with `CARGO_TARGET_DIR` or `CARGO_BUILD_TARGET` in the environment

#### Scenario: A failed step keeps the older file
- **GIVEN** the same script and stand-ins, and an older file at `target/local/mu`
- **WHEN** `cargo`, the copy, `security` or `codesign` fails, in a shell with no `errexit`
- **THEN** the script fails, the older file stays at `target/local/mu`, and no other file is left beside it

#### Scenario: CI runs the build task
- **WHEN** a reader reads the job `rust` in `.github/workflows/ci.yml`
- **THEN** one step runs `mise run build`, and the job runs on Linux and on macOS
- **AND** neither the step nor the job has `if` or `continue-on-error`

### Requirement: The build task signs mu on macOS
WHERE the host is macOS and a signing identity is at hand, the `build` task SHALL sign the copy before it puts it in place. The signing identifier SHALL be `io.github.mu-portal.mu-portal`, whatever the name of the binary is. The designated requirement SHALL be the default of `codesign`. The signature SHALL turn on the hardened runtime with no entitlement, so that another program cannot load its own code into the signed `mu`. The signature SHALL need no network.

#### Scenario: The signing command
- **GIVEN** the script of the `build` task in `mise.toml`, with the stand-ins
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it calls `codesign` one time, for the copy, with `--force`, `--sign`, `--identifier io.github.mu-portal.mu-portal`, `--options runtime` and `--timestamp=none`
- **AND** the call has no other option, so it has no requirement and no entitlement

### Requirement: The signing identity stays out of the repository
The `build` task SHALL take the signing identity from the variable `MU_SIGN_IDENTITY`. WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain. WHERE no identity is at hand, or the variable is `-`, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0. `mise.toml` SHALL hold no name of a person, no team id and no certificate hash.

#### Scenario: The source of the identity
- **GIVEN** the script of the `build` task in `mise.toml`, with the stand-ins
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it signs with the value of `MU_SIGN_IDENTITY`
- **AND** with an empty value, it signs with exactly `Developer ID Application`

#### Scenario: The task reports an unsigned build
- **GIVEN** the same script and stand-ins
- **WHEN** the script runs as on Linux, on a Mac with no identity, or with `MU_SIGN_IDENTITY=-`
- **THEN** it does not call `codesign`, puts the copy in place and exits with status 0
- **AND** it says on stderr that `mu` is not signed, and why

#### Scenario: No name of an identity
- **WHEN** a reader searches the whole text of `mise.toml` for a certificate name and for a certificate hash
- **THEN** no text follows `Developer ID Application:` or `Apple Development:` before the closing quote
- **AND** the file holds no word of 40 hexadecimal digits, in uppercase or in lowercase, and sets no `MU_SIGN_IDENTITY`

#### Scenario: A file with a name fails
- **GIVEN** a `mise.toml` that holds `"Developer ID Application: Example Person (ABCDE12345)"`, in a command, in a shell assignment or in the table `[env]`
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the name of an identity

### Requirement: The checks sign nothing
The tasks `check` and `test` SHALL run no signing command and SHALL NOT depend on the `build` task. So a check never uses the signing key of a person.

#### Scenario: The check tasks hold no signature
- **WHEN** a reader reads the `check` task and each task that it depends on in `mise.toml`
- **THEN** no command of them runs `codesign` or `mise`
- **AND** none of them depends on the `build` task or runs it

### Requirement: The documentation covers the signed build
The documentation SHALL tell how to make a signed build and where it is, how to set up the signing identity, and which builds share their Keychain items. It SHALL tell what to do with an item that an unsigned build made. A decision page SHALL record the signing identifier, the kind of the certificate and the hardened runtime, with the reason for each.

#### Scenario: A contributor sets up the signature
- **WHEN** a contributor with a certificate reads the contributing page "Build and test"
- **THEN** the page names `mise run build`, `target/local/mu` and `MU_SIGN_IDENTITY`
- **AND** it tells what the task does with no identity, that each signed build can read the Keychain items of mu, and what "Always Allow" permits

#### Scenario: A user has an item of an unsigned build
- **WHEN** a user whose new build cannot read an old item reads the guide "Secrets and passwords"
- **THEN** the guide tells the user to delete the old item first, and then to set the value again
- **AND** it tells that the next signed build can read the new item

#### Scenario: A reader looks for the decision
- **WHEN** a reader opens the decision page on the code signature
- **THEN** the page names `io.github.mu-portal.mu-portal`, Developer ID Application and the hardened runtime, and gives the reason for each
- **AND** it says that the released builds use the same three
