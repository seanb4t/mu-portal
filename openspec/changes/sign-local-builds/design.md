# Design

## Context

See proposal.md for the motivation.

`mise.toml` holds each command of the project, and no task builds `mu` for a person today. The guide `first-run.md` uses `cargo build -p mu-cli` and `target/debug/mu`. The test file `crates/mu-cli/tests/repo_config.rs` reads `mise.toml`, the workflows and `hk.pkl`. Each of its rules is a function over the text of a file, so a test can also pass it a text that breaks the rule.

The Keychain store is `AppleKeychain` in `crates/mu-server/src/secrets/keychain.rs`. It uses the SecItem API with no data protection attribute, so its items are in the file-based login keychain (TN3137 of Apple). A replace reads the old item first. So a replace of an item that another build made fails with `NeedsPerson`, and the user must delete that item by hand.

The facts about the tools come from these reads on 2026-12-12:

- The current build: `codesign -d -r- target/debug/mu` shows `flags=0x20002(adhoc,linker-signed)` and the requirement `cdhash H"…"`. The requirement names one exact file.
- The manual page of `codesign`: the identity is a part of the common name of a certificate, and the case matters. Two matches make it fail. A word of 40 hexadecimal digits names one certificate by its hash. `--timestamp=none` turns off the timestamp server.
- TN3127 of Apple, "Inside Code Signing: Requirements": an ad hoc signature has a designated requirement for that one version. The default requirement of a certificate from Apple names the identifier and the signer, so "a privilege acquired by an existing version of your app is still available to a new version".
- The published source of the Security framework (`apple-oss-distributions/Security`, branch `main`): `securityd/src/codesigdb.cpp` checks the program against the requirement in the access list of the item. `partitionIdForProcess` in `securityd/src/clientid.cpp` adds a second check, the partition: `teamid:<team>` for a Developer ID or an Apple Development certificate, and `cdhash:<hash>` for an ad hoc signature.
- A trial with an empty crate in a scratch directory, with no signature: a script put a changed file at `target/debug/<name>`, as `codesign` does with its rename. A `cargo build` with nothing to compile then put the original file back.

## Goals / Non-Goals

**Goals:**

- One path that always holds the build of `mu` that a person made on purpose.
- The same code identity for each signed local build and for the released builds of #257.
- A task that works with no identity, with no network and with no file that names the owner.

**Non-Goals:**

- A signature that a user of another machine can check. #257 covers it.
- The data protection keychain. It needs a provisioning profile in an app bundle, as TN3137 says.

## Decisions

### D1: A task builds, signs a copy and puts it at its own path

The task `build` in `mise.toml` is an inline script, as `lint:pr-title` is. It runs in the root of the repository under the default shell of mise, `sh -o errexit -c`, so the first failed command ends it. Its steps are:

1. Run `cargo build -p mu-cli --locked --target-dir "${CARGO_TARGET_DIR:-target}"`. The option puts the output at a known place, also if a Cargo configuration names another one.
2. Make a new directory under `target/local` with `mktemp -d`, and remove it at the exit with a `trap`.
3. Copy `${CARGO_TARGET_DIR:-target}/debug/mu` into it.
4. On macOS with an identity, sign the copy, as D2 and D4 say.
5. Rename the copy to `target/local/mu` with `mv -f`.

The rename comes last, so a failure keeps the older file. The rename also gives the path a new file, so a server that runs from the old file runs on. `mu server restart` then runs the new file at the same path, as the guide for the server says. `.gitignore` already ignores `target/`.

Alternative: sign `target/debug/mu` in place. Rejected by the owner (clarify.md Q1): each later cargo command puts the unsigned file back, with no message.

Alternative: a linker wrapper in `.cargo/config.toml`. Rejected by the owner (clarify.md Q1): each build and test run uses the signing key, also in the workspaces of agents. The unit test program of `mu-cli` gets the identifier of `mu` too. `rustc` can also strip a release build after the link, and a strip breaks the signature.

Alternative: a cargo `runner`. Rejected: cargo calls it only for `cargo run` and for the test programs, and not for a `mu` that a person starts by its path.

### D2: One signing command with a fixed identifier

The command is `codesign --force --sign "$identity" --identifier io.github.mu-portal.mu-portal --options runtime --timestamp=none <copy>`. `--force` replaces the ad hoc signature of the linker. The explicit identifier keeps the file name out of the code identity, so #20 can rename the binary. The task sets no requirement, because the default one of `codesign` is what D3 needs.

The command turns on the hardened runtime and gives no entitlement. Without it, another program of the same user can start the signed `mu` with a library of its own (`DYLD_INSERT_LIBRARIES`) and read the Keychain items of mu with no dialog. The released builds of #257 have the same code identity, so a local build without the protection also opens their items. The owner approved this on 2026-12-12, after a security review of the first version of the task, which left the option to #257.

The hardened runtime does not change the default requirement. `mu` links only system libraries, and its Luau engine is built without the JIT, so it needs no entitlement. A debugger cannot attach to `target/local/mu`. `target/debug/mu` stays open to one.

### D3: The certificate is Developer ID Application

`OSX/libsecurity_codesigning/lib/drmaker.cpp` of the Security source and TN3127 give the default requirement of each kind:

| Certificate | The default requirement, beside the identifier | A rebuild | The switch to a released build |
|---|---|---|---|
| None (ad hoc) | The hash of the one file | Loses the access | Loses the access |
| Apple Development | The common name of the certificate, so the person | Keeps the access | Loses the access |
| Developer ID Application | The kind of the certificate and the team | Keeps the access | Keeps the access |

The released builds of #257 use Developer ID Application, because notarization needs it. So the local builds use it too. The requirement names the team and not the one certificate, so a renewed certificate of the team keeps the access.

### D4: The identity comes from the environment or the Keychain

The task uses `MU_SIGN_IDENTITY` if it is not empty. It gives the value to `codesign` as it is, so a common name, a part of one or a hash works. If that value matches nothing, `codesign` fails and the task fails. A person who names an identity wants a signature.

Without the variable, the task runs `security find-identity -v -p codesigning`. That command only reads certificates and opens no dialog. If its output holds `"Developer ID Application: `, the identity is the text `Developer ID Application`, and `codesign` finds the certificate by that part of the name. So the repository needs no name of a person. The task sends the output only to `grep -q`, so no name reaches the terminal. Two such certificates make `codesign` fail, and the contributing page tells to set the variable to a hash.

With no identity, the task writes one line to stderr. The line says that `mu` is not signed and that a later build cannot read its Keychain items. On Linux, the line says only that the task signs on macOS alone.

### D5: The checks stay as they are, and CI runs the task

No test needs a signature (clarify.md Q3). So `test` and `check` do not change. The job `rust` of `ci.yml` runs `mise run build` after `mise run check`, on both systems. The runners have no identity, so this step runs the build, the copy, the skip and the rename. Nothing on CI runs the signing command.

### D6: The tests read the files, and the owner proves the signature once

New rules in `crates/mu-cli/tests/repo_config.rs` decide the scenarios of the delta spec. Each rule takes the text of `mise.toml` or of the workflow. Each test also gives the rule a text that breaks it, as the tests of the file do today. The rules use `commands_of` and `jobs` of that file where a list of commands is enough. `commands_of` drops each shell assignment, splits at `|` and `&`, and drops a `run` entry that is a table. So the rules for a name, for `||`, for stderr and for a run of `build` read the raw text or the raw TOML value.

Task 1.1 adds these tests:

| Test | Scenarios | Breaking texts |
|---|---|---|
| `build_task_builds_and_places_mu` | The build task builds and places the binary | a rename before the signature, and a copy straight to `target/local/mu` |
| `build_task_ends_at_a_failed_step` | A failed step ends the build task | `codesign ... \|\| true`, `set +e` and a `shell` key |
| `build_task_signs_with_the_identifier` | The signing command | another identifier, a longer identifier with the same start, no `--timestamp=none`, no `--options runtime`, a `--requirements` option and an `--entitlements` option |
| `build_task_takes_the_identity_from_outside` | The source of the identity | no test for an empty value, and the assigned identity `Apple Development` |
| `build_task_reports_an_unsigned_build` | The task reports an unsigned build | one of the two messages is absent, and a message goes to stdout |
| `mise_names_no_identity` | No name of an identity and A file with a name fails | the name in a command, in a shell assignment and in `[env]`, and a hash of 40 digits in uppercase and in lowercase |
| `checks_sign_nothing` | The check tasks hold no signature | In the task `test`: a `codesign` command, `mise run build`, `run = [{ task = "build" }]`, and `build` in `depends` and in `depends_post`. One more text has `build` in the `depends` of `check` |

No test proves that macOS keeps the access, because that is the behavior of macOS and needs an identity. The owner proves it once with a real signature and one throwaway item, as task 3.1 says. That run uses its own server on its own socket with an empty configuration directory. The shell of the run exports that socket and that directory, because a verb with neither reaches the default socket. The server of the owner is not part of it.

### D7: The pages

The requirement "The documentation covers the signed build" holds what the pages must tell. Review alone decides its scenarios, because no test of the project reads the prose of a page. The pages are:

- `docs/src/content/docs/guides/secrets.md`, the part "A new build of mu and the Keychain": `mise run build` gives a build that keeps its access. The part tells that a plain cargo build does not, and that the signed `mu` cannot read an item of an unsigned one. The steps for an old item change: delete the item in Keychain Access first, then set the value again. Today the page says that the set works with no delete, but the store refuses it.
- `docs/src/content/docs/contributing/build.md`: a new section on the task, the path `target/local/mu`, the identity, `MU_SIGN_IDENTITY`, "Always Allow", the skip and the access that each signed build gets. The issue #420 names the page about the workspace layout for this. That page holds the crates and their rules, and `build.md` holds the build commands and the path of the binary, so the text goes there.
- `docs/src/content/docs/guides/first-run.md`: `mise run build` and `target/local/mu` in place of the cargo command and `target/debug/mu`.
- `docs/src/content/docs/decisions/code-signature.md`: the identifier, the kind of the certificate and the reason. `contributing/openspec.md` asks for a decision page, because the released builds must follow this decision.

### Enforcement

| Rule | What enforces it |
|---|---|
| The steps of the task, the signing command and the source of the identity | Tests in `crates/mu-cli/tests/repo_config.rs` |
| No name of an identity in `mise.toml` | A test in `crates/mu-cli/tests/repo_config.rs`, on the whole text of the file |
| No name of an identity in another file, an issue or a commit | Review alone |
| The task works with no identity, on Linux and on macOS | The CI step `mise run build` |
| A failed signature keeps the older file | Tests of the order of the steps and of the end at a failed command. Task 3.3 proves it once |
| A rebuild keeps the access | The run of the owner in task 3.1, once |
| The requirement for the documentation | Review alone. `mise run docs:check` only builds the pages |

## Risks / Trade-offs

- [A build of any branch gets the code identity of mu, and so the passwords] → Only a deliberate `mise run build` signs. The contributing page tells to read the code of another person before that.
- [A person still starts `target/debug/mu`, which cannot read the items] → The guides name only `target/local/mu`. The error of the server names the cause, as today.
- [Another program signed with the same identifier by the same team gets the access] → The identifier is for `mu` alone, and the decision page says so.
- [The published source can differ from the installed macOS] → Task 3.1 proves the result on the Mac of the owner.

## Requirement map

| Requirement | Decision |
|---|---|
| One task builds mu for use | D1, D5 |
| The build task signs mu on macOS | D2, D3 |
| The signing identity stays out of the repository | D4 |
| The checks sign nothing | D5 |
| The documentation covers the signed build | D7 |

## Reuse

- The task `build`: the inline script of `lint:pr-title` in `mise.toml`.
- The CI step: the step `mise run check` in `.github/workflows/ci.yml`.
- The rules and their tests: `commands_of`, `jobs` and the pairs of a good and a bad text in `crates/mu-cli/tests/repo_config.rs`.
- The decision page `docs/src/content/docs/decisions/code-signature.md` (new): the sections of `docs/src/content/docs/decisions/where-the-server-runs.md`.

## Invariants

- I1: `target/local/mu` is never a half-written file or a file whose signature failed. Enforced: `mise.toml`. Test: `build_task_builds_and_places_mu`, `build_task_ends_at_a_failed_step`.
- I2: Each signature has the identifier `io.github.mu-portal.mu-portal`. Enforced: `mise.toml`. Test: `build_task_signs_with_the_identifier`.
- I3: `mise.toml` holds no name of an identity and no certificate hash. Enforced: `mise.toml`. Test: `mise_names_no_identity`.
- I4: No check uses a signing key. Enforced: `mise.toml`. Test: `checks_sign_nothing`.

## Not covered

- A `mu` from a plain `cargo build`, `cargo run` or `cargo install`. The owner chose one signed path.
- A release build. The daily use is a debug build, and #19 covers the release builds.
- A `CARGO_BUILD_TARGET` in the environment, or a `build.target` in a Cargo configuration. Cargo then writes the binary under the name of that target, and the task does not look there. `mu` has no cross build today.
- The value `-` in `MU_SIGN_IDENTITY`. `codesign` reads it as an ad hoc signature, so the person who sets it gets one.
- A locked login keychain, or a refused use of the signing key. `codesign` fails, and the task fails with its error.
- The items of older unsigned builds. Nothing but the user can delete them, so the guide gives the steps.
- Two runs of the task at the same time in one workspace. Each run has its own directory, and the last rename wins.
