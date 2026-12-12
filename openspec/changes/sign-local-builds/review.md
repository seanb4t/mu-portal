---
verdict: approve
phase: plan
reviewed_at: 2026-12-12T16:03:05+00:00
head: ccb6a1ca8db863649fc4567af3288a1b3d5bedf5
round: 2
next_id: 12
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Plan the change for issue #420 of this repository (sign local builds of mu on macOS). | goal | One task builds mu for use; The build task signs mu on macOS; The signing identity stays out of the repository; The checks sign nothing |
| A new `mise` task, `build`, builds `mu` and puts a copy at `target/local/mu`. A person runs the server and the client from that path. | what-changes | One task builds mu for use |
| On macOS, the task signs the copy with a certificate from the Keychain of the user. The signing identifier is always `io.github.mu-portal.mu-portal`. Each signed build then has the same code identity, so it can read the Keychain items of an older signed build. | what-changes | The build task signs mu on macOS |
| The task takes the signing identity from the variable `MU_SIGN_IDENTITY`. Without the variable, it takes the one `Developer ID Application` identity of the Keychain. No file of the repository holds the name of an identity or a team id. | what-changes | The signing identity stays out of the repository |
| If macOS has no such identity, and on Linux, the task does not sign. It says so on stderr, puts the copy at the same path and exits with status 0. | what-changes | The signing identity stays out of the repository; One task builds mu for use |
| `mise run check` and `mise run test` do not change and sign nothing. The CI job of the Rust checks gets one more step, `mise run build`, on Linux and on macOS. | what-changes | The checks sign nothing; One task builds mu for use |
| The guide "Secrets and passwords" tells what a signed build keeps and what to do with the items of an unsigned build. The contributing page "Build and test" tells how to set up the signing identity. The guide "First run" uses the new task and the new path. A new decision page records the identifier and the kind of the certificate. Review alone checks the pages. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 98a4685b30fcb1389547213fdc31f382911422b0 | 145a97cd59f177850d8340c0bd9b5cb40080d20b9b42c6d5d2c3e3516fd60014 | 731a9a56829d | changes-requested | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 4cdfcb94ef02fe6c092a2a3c5fc6d8a008ffb1056835aa9cb74ca12d0978f0c5 | 19b26fbbaf66 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guide \\"Secrets and passwords\\" tells what a signed build keeps and what to do with the items of an unsigned build."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.80 | The pages item of What Changes has no requirement in the delta spec. Only design D7 and task 2.1, which covers none, carry it. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The tests read the files, and the owner proves the signature once"],"The rules use `commands_of` and `jobs` of that file."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The name rule built on `commands_of` cannot see a certificate name or a hash in a shell assignment. The helper drops each leading word with `=`, so `identity="Developer ID Application: Example Person (...)"` becomes `ID Application: ...`, and an assigned hash becomes nothing. A probe of the copied helper showed both. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"`mise.toml` SHALL hold no name of a person, no team id and no certificate hash."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The requirement and the enforcement table cover all of `mise.toml`, but the scenario, I3 and the planned test read only the `build` task. `MU_SIGN_IDENTITY = "Developer ID Application: <name>"` in a top-level `[env]` table of `mise.toml` passes every planned test. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"a certificate name, a hash, and a `check` that depends on `build`"] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | No planned case fixes the letter case of the certificate hash. `security find-identity` prints the hash in uppercase, and the one 40-digit check in the test file takes lowercase only, so a rule that follows it passes a pasted hash. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | No scenario or task passes the empty or the unset `MU_SIGN_IDENTITY`, or checks the fallback value. The scenario asserts only that the task reads the variable and signs with a shell variable, so a task that gives an empty value to `codesign`, or falls back to another certificate kind or a part of a name, passes. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE no identity is at hand, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The no-identity case has no scenario and no check of its message. The CI step proves only the exit status 0. A task that skips the signature with no message passes each test and CI, and only an untracked bullet after the tasks looks for the line once, on macOS and not for stderr. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: `target/local/mu` is never a half-written file or a file whose signature failed."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | I1 names an order test, but the order alone does not hold it. `codesign ... \|\| true` before the rename keeps the order and puts a copy with a failed signature in place. `commands_of` splits at `\|`, so a rule on it sees two clean commands. Task 3.2 proves the failure once and guards no later edit. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"with a workflow text that has no such step"] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The scenario needs the CI job on Linux and on macOS, and task 1.3 names only a workflow text with no such step. A job `rust` with the step and no macOS runner is not a planned case, so the skip on macOS can lose its only check with no red test. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The checks sign nothing"],"none of them depends on the `build` task or runs it"] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | Task 1.1 names one breaking text for the checks, a `check` that depends on `build`. The THEN also forbids `codesign` in a command and a run of `build`, in each task that `check` depends on. `task_commands` drops each entry of `run` that is no string, so the mise form `run = [{ task = "build" }]` in `test` is invisible to a rule on `commands_of`. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: A task builds, signs a copy and puts it at its own path"],"Copy `${CARGO_TARGET_DIR:-target}/debug/mu` into it."] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.65 | `CARGO_BUILD_TARGET` and `CARGO_BUILD_TARGET_DIR` in the environment move the output of `cargo build`. The task then copies an older `target/debug/mu`, if one exists, and exits with 0. `## Not covered` lists only a Cargo configuration file. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The identity comes from the environment or the Keychain"],"The task uses `MU_SIGN_IDENTITY` if it is not empty. It gives the value to `codesign` as it is"] | fixed | ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.67 | `MU_SIGN_IDENTITY=-` is not listed. `codesign` reads the identity `-` as an ad hoc signature, so the task exits with 0 and no message, and the copy has the `cdhash` requirement that this change wants to avoid. |
