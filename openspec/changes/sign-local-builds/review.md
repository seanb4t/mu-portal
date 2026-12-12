---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-12T15:56:20+00:00
head: 98a4685b30fcb1389547213fdc31f382911422b0
round: 1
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
| R-1 | plan-approach | blocker | in-change | The pages item of What Changes has no requirement in the delta spec. Only design D7 and task 2.1, which covers none, carry it. | proposal.md > What Changes — "The guide "Secrets and passwords" tells what a signed build keeps and what to do with the items of an unsigned build." | Add one short requirement to the delta spec for what the four pages tell, with a scenario that review alone decides. Map it to D7 and name it in the Covers of task 2.1. |  | severity? should-fix 0.80 | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | The name rule built on `commands_of` cannot see a certificate name or a hash in a shell assignment. The helper drops each leading word with `=`, so `identity="Developer ID Application: Example Person (...)"` becomes `ID Application: ...`, and an assigned hash becomes nothing. A probe of the copied helper showed both. | design.md > D6: The tests read the files, and the owner proves the signature once — "The rules use `commands_of` and `jobs` of that file." | In task 1.1 and D6, let the rule of `build_task_names_no_identity` read the raw `run` text of the task, not `commands_of`. Add two texts that must fail: `identity="Developer ID Application: Example Person (ABCDE12345)"` and `identity=` with a hash of 40 digits. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | The requirement and the enforcement table cover all of `mise.toml`, but the scenario, I3 and the planned test read only the `build` task. `MU_SIGN_IDENTITY = "Developer ID Application: <name>"` in a top-level `[env]` table of `mise.toml` passes every planned test. | specs/developer-workflow/spec.md > Requirement: The signing identity stays out of the repository — "`mise.toml` SHALL hold no name of a person, no team id and no certificate hash." | Let the rule search the whole text of `mise.toml`, and change the scenario "No name of an identity" and I3 to say so. Add a text with the name in `[env]` to `build_task_names_no_identity`. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | No planned case fixes the letter case of the certificate hash. `security find-identity` prints the hash in uppercase, and the one 40-digit check in the test file takes lowercase only, so a rule that follows it passes a pasted hash. | tasks.md > 1. The task and its tests — "a certificate name, a hash, and a `check` that depends on `build`" | In task 1.1, name two hash texts for `build_task_names_no_identity`: 40 uppercase digits in quotes, and 40 lowercase digits. Use `is_ascii_hexdigit`, not `is_commit`. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | No scenario or task passes the empty or the unset `MU_SIGN_IDENTITY`, or checks the fallback value. The scenario asserts only that the task reads the variable and signs with a shell variable, so a task that gives an empty value to `codesign`, or falls back to another certificate kind or a part of a name, passes. | specs/developer-workflow/spec.md > Requirement: The signing identity stays out of the repository — "WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain." | Extend the scenario "The source of the identity" and `build_task_names_no_identity`: the only literal identity of the task is exactly `Developer ID Application`, and the task tests the variable for an empty value. In task 3.2, also run `MU_SIGN_IDENTITY= mise run build` and make sure that the requirement names the team. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | The no-identity case has no scenario and no check of its message. The CI step proves only the exit status 0. A task that skips the signature with no message passes each test and CI, and only an untracked bullet after the tasks looks for the line once, on macOS and not for stderr. | specs/developer-workflow/spec.md > Requirement: The signing identity stays out of the repository — "WHERE no identity is at hand, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0." | Add a scenario for the skip, and a rule in `crates/mu-cli/tests/repo_config.rs`, such as `build_task_reports_an_unsigned_build`: the task has a line for no identity and one for Linux, and each ends with `>&2`. Read the raw `run` text, because `commands_of` splits at `&`. Name it in task 1.1. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | I1 names an order test, but the order alone does not hold it. `codesign ... \|\| true` before the rename keeps the order and puts a copy with a failed signature in place. `commands_of` splits at `\|`, so a rule on it sees two clean commands. Task 3.2 proves the failure once and guards no later edit. | design.md > Invariants — "I1: `target/local/mu` is never a half-written file or a file whose signature failed." | In task 1.1, let `build_task_builds_and_places_mu` refuse a `\|\|` after the build, the copy or the signature, a `set +e`, and a `shell` key of the task. Read the raw `run` text. Add `codesign ... \|\| true` as a text that must fail. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | The scenario needs the CI job on Linux and on macOS, and task 1.3 names only a workflow text with no such step. A job `rust` with the step and no macOS runner is not a planned case, so the skip on macOS can lose its only check with no red test. | tasks.md > 1. The task and its tests — "with a workflow text that has no such step" | In task 1.3, let `ci_runs_the_build_task` also check that `strategy.matrix.os` of the job `rust` holds an `ubuntu-` and a `macos-` runner and that `runs-on` uses it. Add a text with the step and no macOS runner that must fail. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | Task 1.1 names one breaking text for the checks, a `check` that depends on `build`. The THEN also forbids `codesign` in a command and a run of `build`, in each task that `check` depends on. `task_commands` drops each entry of `run` that is no string, so the mise form `run = [{ task = "build" }]` in `test` is invisible to a rule on `commands_of`. | specs/developer-workflow/spec.md > Requirement: The checks sign nothing — "none of them depends on the `build` task or runs it" | In task 1.1, name these texts for `checks_sign_nothing`, each in the `test` task that `check` depends on: a `codesign` command, `mise run build`, `run = [{ task = "build" }]`, and `depends` or `depends_post` with `build`. Each must fail. |  |  | false-test |
| R-10 | plan-edges | suggestion | in-change | `CARGO_BUILD_TARGET` and `CARGO_BUILD_TARGET_DIR` in the environment move the output of `cargo build`. The task then copies an older `target/debug/mu`, if one exists, and exits with 0. `## Not covered` lists only a Cargo configuration file. | design.md > D1: A task builds, signs a copy and puts it at its own path — "Copy `${CARGO_TARGET_DIR:-target}/debug/mu` into it." | Give `--target-dir "${CARGO_TARGET_DIR:-target}"` to `cargo build` and unset `CARGO_BUILD_TARGET` in the task, or add both variables to `## Not covered`. |  | severity? should-fix 0.65 |  |
| R-11 | plan-edges | suggestion | in-change | `MU_SIGN_IDENTITY=-` is not listed. `codesign` reads the identity `-` as an ad hoc signature, so the task exits with 0 and no message, and the copy has the `cdhash` requirement that this change wants to avoid. | design.md > D4: The identity comes from the environment or the Keychain — "The task uses `MU_SIGN_IDENTITY` if it is not empty. It gives the value to `codesign` as it is" | Refuse the value `-` in the task with an error, or add it to `## Not covered` with the reason. |  | severity? should-fix 0.67 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 98a4685b30fcb1389547213fdc31f382911422b0 | 145a97cd59f177850d8340c0bd9b5cb40080d20b9b42c6d5d2c3e3516fd60014 | 731a9a56829d | changes-requested | 11 | 0 | 0 | 0 |  |

## Judge

judge: 22 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-1 follows the rule that each item of What Changes needs a requirement. The plan does produce the pages: D7 designs them and task 2.1 writes them. The specs rule of openspec/config.yaml allows a scenario that review alone enforces.
- plan-approach: Outside the classes of this lens: the Verify command of task 3.1 is `target/local/mu secret check keychain:mu-server/sign-check` with no `--server`. The steps before it remove the item and stop the test server. So the command reaches or starts the server on the default socket, against D6, and cannot print readable. Add `--server` and move the remove after it.
- plan-approach: D7 says that the guide secrets.md lets the set work with no delete. The guide also says to delete the old item in Keychain Access first if the server cannot. The planned new text is still right, because `AppleKeychain::set` fails on the read of the old item.
- plan-approach: Checked against the repository and true: the ad hoc replace that fails with NeedsPerson, the restart that runs the same command name, the new build time after a touch of crates/mu-cli/build.rs, the matrix of the job rust, `commands_of` and `jobs` in repo_config.rs, and MU_KEYCHAIN=memory in the test environment.
- plan-approach: Not opened, because they are outside the repository: the manual page of codesign, TN3127, TN3137, the source of the Security framework, the documentation of mise and the text of issue #420. The facts that design.md takes from them agree with what this reviewer knows. Task 3.1 proves the result on a Mac.
- plan-edges: I1: target/local/mu is never half-written and never holds a failed signature \| enforced at mise.toml (errexit, rename last) \| boundary test: order only, plus one manual run in task 3.2 (ped-6)
- plan-edges: I2: each signature has the identifier io.github.mu-portal.mu-portal \| enforced at mise.toml \| boundary test build_task_signs_with_the_identifier; compare the whole word, so that a longer identifier with the same start fails
- plan-edges: I3: no name of an identity and no certificate hash in mise.toml \| enforced at mise.toml \| boundary test build_task_names_no_identity, with gaps (ped-1, ped-2, ped-3)
- plan-edges: I4: no check uses a signing key \| enforced at mise.toml \| boundary test checks_sign_nothing, with gaps (ped-8)
- plan-edges: I5: an empty or unset MU_SIGN_IDENTITY takes the Developer ID Application identity \| enforced at mise.toml \| boundary test none (ped-4)
- plan-edges: I6: with no identity the task says so on stderr and exits with 0 \| enforced at mise.toml \| boundary test: the CI step for the status, none for the message (ped-5)
- plan-edges: I7: a rebuild keeps the Keychain access \| enforced by macOS \| boundary test: task 3.1, once. build.rs embeds the build time, so a touch of it gives another CDHash as the task expects
- plan-edges: Probe: a copy of the split and strip code of task_commands ran on five lines under the handoff directory. sh -o errexit -c went on after `false \|\| true`, and stopped after a failure inside `if ...; then` and after `true && false`.
- plan-edges: The forms of `run` and `depends_post` of mise, the uppercase output of security and the meaning of the identity `-` come from knowledge of the tools and were not run.
- plan-fit: Each Reuse row matches the closest pattern: inline mise task like lint:pr-title, ci.yml mise run steps (ci_steps_are_tasks accepts mise run build once the task exists), commands_of/jobs helpers, decision page sections of where-the-server-runs.md.
- plan-fit: No existing codesign, identity or signing script in the repository to reuse; the library-preference row in config.yaml covers crate versions only and does not apply.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guide \\"Secrets and passwords\\" tells what a signed build keeps and what to do with the items of an unsigned build."] |  |  |  |  | severity? should-fix 0.80 | The pages item of What Changes has no requirement in the delta spec. Only design D7 and task 2.1, which covers none, carry it. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The tests read the files, and the owner proves the signature once"],"The rules use `commands_of` and `jobs` of that file."] |  |  |  |  |  | The name rule built on `commands_of` cannot see a certificate name or a hash in a shell assignment. The helper drops each leading word with `=`, so `identity="Developer ID Application: Example Person (...)"` becomes `ID Application: ...`, and an assigned hash becomes nothing. A probe of the copied helper showed both. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"`mise.toml` SHALL hold no name of a person, no team id and no certificate hash."] |  |  |  |  |  | The requirement and the enforcement table cover all of `mise.toml`, but the scenario, I3 and the planned test read only the `build` task. `MU_SIGN_IDENTITY = "Developer ID Application: <name>"` in a top-level `[env]` table of `mise.toml` passes every planned test. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"a certificate name, a hash, and a `check` that depends on `build`"] |  |  |  |  |  | No planned case fixes the letter case of the certificate hash. `security find-identity` prints the hash in uppercase, and the one 40-digit check in the test file takes lowercase only, so a rule that follows it passes a pasted hash. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain."] |  |  |  |  |  | No scenario or task passes the empty or the unset `MU_SIGN_IDENTITY`, or checks the fallback value. The scenario asserts only that the task reads the variable and signs with a shell variable, so a task that gives an empty value to `codesign`, or falls back to another certificate kind or a part of a name, passes. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE no identity is at hand, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0."] |  |  |  |  |  | The no-identity case has no scenario and no check of its message. The CI step proves only the exit status 0. A task that skips the signature with no message passes each test and CI, and only an untracked bullet after the tasks looks for the line once, on macOS and not for stderr. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: `target/local/mu` is never a half-written file or a file whose signature failed."] |  |  |  |  |  | I1 names an order test, but the order alone does not hold it. `codesign ... \|\| true` before the rename keeps the order and puts a copy with a failed signature in place. `commands_of` splits at `\|`, so a rule on it sees two clean commands. Task 3.2 proves the failure once and guards no later edit. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"with a workflow text that has no such step"] |  |  |  |  |  | The scenario needs the CI job on Linux and on macOS, and task 1.3 names only a workflow text with no such step. A job `rust` with the step and no macOS runner is not a planned case, so the skip on macOS can lose its only check with no red test. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The checks sign nothing"],"none of them depends on the `build` task or runs it"] |  |  |  |  |  | Task 1.1 names one breaking text for the checks, a `check` that depends on `build`. The THEN also forbids `codesign` in a command and a run of `build`, in each task that `check` depends on. `task_commands` drops each entry of `run` that is no string, so the mise form `run = [{ task = "build" }]` in `test` is invisible to a rule on `commands_of`. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: A task builds, signs a copy and puts it at its own path"],"Copy `${CARGO_TARGET_DIR:-target}/debug/mu` into it."] |  |  |  |  | severity? should-fix 0.65 | `CARGO_BUILD_TARGET` and `CARGO_BUILD_TARGET_DIR` in the environment move the output of `cargo build`. The task then copies an older `target/debug/mu`, if one exists, and exits with 0. `## Not covered` lists only a Cargo configuration file. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The identity comes from the environment or the Keychain"],"The task uses `MU_SIGN_IDENTITY` if it is not empty. It gives the value to `codesign` as it is"] |  |  |  |  | severity? should-fix 0.67 | `MU_SIGN_IDENTITY=-` is not listed. `codesign` reads the identity `-` as an ad hoc signature, so the task exits with 0 and no message, and the copy has the `cdhash` requirement that this change wants to avoid. |
