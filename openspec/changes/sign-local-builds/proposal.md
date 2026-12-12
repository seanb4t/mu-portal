# Proposal

## Why

The GitHub issue #420 tracks this change, and the change closes it. macOS ties a Keychain item to the code signature of the program that made it. A `mu` that Cargo builds has only an ad hoc signature, which changes with each build. So after each rebuild, the server cannot read the passwords of the worlds or the token of 1Password. The Phase 1 acceptance night (#340) found it, and it breaks the server in daily use.

## What Changes

- A new `mise` task, `build`, builds `mu` and puts a copy at `target/local/mu`. A person runs the server and the client from that path.
- On macOS, the task signs the copy with a certificate from the Keychain of the user. The signing identifier is always `io.github.mu-portal.mu-portal`. Each signed build then has the same code identity, so it can read the Keychain items of an older signed build.
- The task takes the signing identity from the variable `MU_SIGN_IDENTITY`. Without the variable, it takes the one `Developer ID Application` identity of the Keychain. No file of the repository holds the name of an identity or a team id.
- If macOS has no such identity, and on Linux, the task does not sign. It says so on stderr, puts the copy at the same path and exits with status 0.
- `mise run check` and `mise run test` do not change and sign nothing. The CI job of the Rust checks gets one more step, `mise run build`, on Linux and on macOS.
- The signature turns on the hardened runtime, so that another program cannot load its own code into the signed `mu`. The owner approved this after the plan.
- The documentation tells how to make a signed build, how to set up the signing identity, and what to do with the items of an unsigned build. The guides "Secrets and passwords" and "First run" and the contributing page "Build and test" change. A new decision page records the identifier and the kind of the certificate. A requirement asks for this text, and review alone decides it, because no test reads a page.

Not in this change:

- The signature, the notarization and the cosign signature of released builds (#257), and the release process (#19).
- The name of the binary (#20).
- A change of the Rust code of the Keychain store. `secret-stores` keeps each requirement.
- A move of the items that an unsigned build made. The user deletes each old item once and sets its value again.
- A signature of a build that a plain `cargo build` or `cargo run` makes.

## Decided by the owner

- On 2026-12-12: the signing identifier is `io.github.mu-portal.mu-portal`. It does not depend on the name of the binary, which #20 still holds open. The released builds of #257 use the same identifier.
- On 2026-12-12: one task signs, and the signed binary has its own path, as clarify.md Q1 records. This replaces the proposal of #420 that the build, the tests and `mise run check` all sign.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: new requirements for the task that builds `mu` for use, for its signature on macOS, for the source of the signing identity, for the checks that sign nothing, and for the documentation of the signed build.

## Impact

- Files: `mise.toml`, `.github/workflows/ci.yml`, `crates/mu-cli/tests/repo_config.rs`, and the pages `guides/secrets.md`, `guides/first-run.md`, `contributing/build.md` and the new `decisions/code-signature.md`.
- No change of a dependency, the API, the configuration files or the Rust code of the product.
- The changes of #418 and #459 are in progress at the same time. This change edits none of the files that they own: `crates/mu-tui`, `crates/mu-core`, `guides/client.md`, `guides/configuration.md` and `guides/layouts.md`.

## Choices the owner will notice

- A debugger cannot attach to `target/local/mu`, because of the hardened runtime. `target/debug/mu` stays open to one.
- `MU_SIGN_IDENTITY=-` gives an unsigned build, for a branch that the owner did not read.
- The path of daily use moves from `target/debug/mu` to `target/local/mu`. A `mu` at `target/debug/mu` stays unsigned, and it cannot read the Keychain items of the signed one.
- The first signed server cannot read the items of the older builds. Each password of a world and the token of 1Password need one more delete and one more set.
- At the first signature, macOS can ask for the use of the signing key. With "Always Allow", it does not ask again, and then each program of the user can sign with that key.
- The task makes a debug build, as `cargo build` does today. It has no release mode.
- The signature has no timestamp from Apple, so the task works with no network. After the certificate expires, a rebuild with a new certificate of the same team keeps the access.
- If `MU_SIGN_IDENTITY` names no identity, or the Keychain holds two `Developer ID Application` identities, then `codesign` fails. The task then fails too and leaves the old `target/local/mu` in place.
- A certificate of the kind Apple Development also works through `MU_SIGN_IDENTITY`. But its builds and the released builds do not share Keychain items.
- A build through the task of any branch, also the branch of another person, gets access to the Keychain items of mu.
- Untested on CI: a real signature, because the runners have no identity. The owner proves it once on a Mac, as the tasks say.

## Where this differs from the convention of the field

- Xcode signs each local build with an Apple Development certificate. mu uses Developer ID Application for local builds too, because the two kinds do not share Keychain items.
- Cargo projects that sign often do it in a runner or a linker wrapper. mu signs in a task, and design.md D1 gives the reason.
