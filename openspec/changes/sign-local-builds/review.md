---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-12T17:02:03+00:00
head: bd9d1200b000c4489ab20f132039782147447d43
round: 3
next_id: 12
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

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
| 3 | implementation | pass | bd9d1200b000c4489ab20f132039782147447d43 | 01a0f44f9cab1ef2ea75c21162edcc879203d3050ac206fde0f436c04b127c3a | a31642ba075d | approve-with-notes | 0 | 0 | 0 | 11 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One task builds mu for use | MET | mise.toml:27 — "cargo build -p mu-cli --locked --target-dir "${CARGO_TARGET_DIR:-target}""; mise.toml:50 — "mv -f "$new/mu" target/local/mu"; .github/workflows/ci.yml:30 — "- run: mise run build"; crates/mu-cli/tests/build_task.rs:124 — "assert_eq!(workspace.placed(), "new signed");"; crates/mu-cli/tests/build_task.rs:179 — "assert_eq!(workspace.placed(), "old", "{tool} {script}");"; crates/mu-cli/tests/build_task.rs:216 — "assert_eq!(workspace.placed(), "new signed", "{variable}");"; crates/mu-cli/tests/repo_config.rs:887 — "assert_eq!(build_job_gaps(&repo_file(".github/workflows/ci.yml")), none);" |  | 3 |
| The build task signs mu on macOS | MET | mise.toml:47 — "--identifier io.github.mu-portal.mu-portal --options runtime --timestamp=none "$new/mu""; crates/mu-cli/tests/build_task.rs:137 — "assert_eq!(calls.len(), 1, "one signature: {calls:?}");"; crates/mu-cli/tests/build_task.rs:146 — "SIGNING_IDENTIFIER,"; crates/mu-cli/tests/build_task.rs:152 — "assert_ne!(file, "target/local/mu", "the task signs a copy");" |  | 3 |
| The signing identity stays out of the repository | MET | mise.toml:35 — "identity="${MU_SIGN_IDENTITY:-}""; mise.toml:39 — "identity="Developer ID Application" ;;"; mise.toml:44 — "mu is not signed, because there is no signing identity."; crates/mu-cli/tests/build_task.rs:163 — "assert_eq!(calls[0][1..3], ["--sign", identity], "{value:?}");"; crates/mu-cli/tests/build_task.rs:198 — "assert_eq!(workspace.calls("codesign"), Vec::<Vec<String>>::new());"; crates/mu-cli/tests/build_task.rs:201 — "assert!(message.contains(reason), "{message}");"; crates/mu-cli/tests/repo_config.rs:834 — "assert_eq!(identity_names(&mise), Vec::<&str>::new());"; crates/mu-cli/tests/repo_config.rs:843 — "assert_eq!(identity_names(&text), [name], "{text}");" |  | 3 |
| The checks sign nothing | MET | mise.toml:96 — "depends = ["fmt", "lint", "test", "doc", "deny"]"; mise.toml:77 — ""cargo nextest run --workspace --locked","; crates/mu-cli/tests/repo_config.rs:860 — "assert_eq!(signing_checks(&repo_file("mise.toml")), BTreeSet::new());"; crates/mu-cli/tests/repo_config.rs:880 — "assert_eq!(found("\\"test\\"", signs), [hit], "{signs}");" |  | 3 |
| The documentation covers the signed build | MET | docs/src/content/docs/contributing/build.md:46 — "This task builds `mu` and puts a copy at `target/local/mu`."; docs/src/content/docs/contributing/build.md:60 — "To use another identity, set `MU_SIGN_IDENTITY` to its name or to its hash"; docs/src/content/docs/contributing/build.md:62 — "each program of your account can then sign with your key through `codesign`"; docs/src/content/docs/contributing/build.md:66 — "With no identity, the task says on stderr that `mu` is not signed, and puts the copy in place."; docs/src/content/docs/contributing/build.md:68 — "Each build that you sign can read all Keychain items of mu"; docs/src/content/docs/guides/secrets.md:131 — "Delete the item first. The server cannot replace an item that it cannot read"; docs/src/content/docs/decisions/code-signature.md:10 — "This holds for a build on the machine of a contributor and for a released build."; docs/src/content/docs/decisions/code-signature.md:12 — "The signing identifier is `io.github.mu-portal.mu-portal`."; design.md > D7: The pages — "Review alone decides its scenarios, because no test of the project reads the prose of a page." | No test asserts it. The rules of the project leave the prose of a page to review alone, and a read of the three pages at head finds each item of the three scenarios. | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The build task builds and places the binary | crates/mu-cli/tests/build_task.rs: build_task_builds_signs_and_places_mu, build_task_places_the_mu_that_cargo_built | covered | pass | 3 |
| A failed step keeps the older file | crates/mu-cli/tests/build_task.rs: build_task_keeps_the_older_mu_after_a_failure | covered | pass | 3 |
| CI runs the build task | crates/mu-cli/tests/repo_config.rs: ci_runs_the_build_task | covered | pass | 3 |
| The signing command | crates/mu-cli/tests/build_task.rs: build_task_signs_with_the_identifier | covered | pass | 3 |
| The source of the identity | crates/mu-cli/tests/build_task.rs: build_task_takes_the_identity_from_outside | covered | pass | 3 |
| The task reports an unsigned build | crates/mu-cli/tests/build_task.rs: build_task_reports_an_unsigned_build | covered | pass | 3 |
| No name of an identity | crates/mu-cli/tests/repo_config.rs: mise_names_no_identity | covered | pass | 3 |
| A file with a name fails | crates/mu-cli/tests/repo_config.rs: mise_names_no_identity | covered | pass | 3 |
| The check tasks hold no signature | crates/mu-cli/tests/repo_config.rs: checks_sign_nothing | covered | pass | 3 |
| A contributor sets up the signature | none: review alone | missing | not-run | 3 |
| A user has an item of an unsigned build | none: review alone | missing | not-run | 3 |
| A reader looks for the decision | none: review alone | missing | not-run | 3 |

### Not run

- A contributor sets up the signature: No test reads the page, by the test rule of openspec/config.yaml and by design.md D7. A read of contributing/build.md lines 40 to 70 finds each item of the THEN.
- A user has an item of an unsigned build: No test reads the page, by the test rule of openspec/config.yaml and by design.md D7. A read of guides/secrets.md lines 126 to 131 finds the delete first, then the set, and the access of the next signed build.
- A reader looks for the decision: No test reads the page, by the test rule of openspec/config.yaml and by design.md D7. A read of decisions/code-signature.md lines 10 to 30 finds the three properties, a reason for each, and that they hold for a released build.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test build_task --test repo_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_builds_signs_and_places_mu)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_places_the_mu_that_cargo_built)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_keeps_the_older_mu_after_a_failure)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_signs_with_the_identifier)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_takes_the_identity_from_outside)'`
- exit 0: `cargo nextest run -p mu-cli --test build_task --locked -E 'test(=build_task_reports_an_unsigned_build)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=mise_names_no_identity)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=checks_sign_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test repo_config --locked -E 'test(=ci_runs_the_build_task)'`
- exit 0: `mise run lint:actions`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate sign-local-builds --strict`
- exit 0: `codesign -d -vvv -r- target/local/mu`
- exit 0: `mise run check`
- exit 0: `target/local/mu secret check keychain:mu-server/sign-check --server unix://<dir>/s.sock`

## Dropped

None.

## Lens notes

- verify: The requirement 'The documentation covers the signed build' has no test. The test rule of openspec/config.yaml forbids a test of the prose of a page, and design.md D7 leaves the scenarios to review alone. Its grade MET rests on a read of the pages at head, and its three matrix rows are 'missing' because the table has no word for this case.
- verify: The last line of verification-runs.txt, the secret check, holds the literal placeholder '<dir>', so it is not the command that ran. No grade rests on it. That macOS keeps the access after a rebuild rests on the owner's run of task 3.1 alone, as design.md D6 says.
- verify: Each fixed row of prior.json, R-1 to R-11, was read against head. None of the defects is still there.
- verify: Task 4.1 is the one open task. Its step is this review, so it is no finding.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The guide \\"Secrets and passwords\\" tells what a signed build keeps and what to do with the items of an unsigned build."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.80 | The pages item of What Changes has no requirement in the delta spec. Only design D7 and task 2.1, which covers none, carry it. |
| R-2 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D6: The tests read the files, and the owner proves the signature once"],"The rules use `commands_of` and `jobs` of that file."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The name rule built on `commands_of` cannot see a certificate name or a hash in a shell assignment. The helper drops each leading word with `=`, so `identity="Developer ID Application: Example Person (...)"` becomes `ID Application: ...`, and an assigned hash becomes nothing. A probe of the copied helper showed both. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"`mise.toml` SHALL hold no name of a person, no team id and no certificate hash."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The requirement and the enforcement table cover all of `mise.toml`, but the scenario, I3 and the planned test read only the `build` task. `MU_SIGN_IDENTITY = "Developer ID Application: <name>"` in a top-level `[env]` table of `mise.toml` passes every planned test. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"a certificate name, a hash, and a `check` that depends on `build`"] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | No planned case fixes the letter case of the certificate hash. `security find-identity` prints the hash in uppercase, and the one 40-digit check in the test file takes lowercase only, so a rule that follows it passes a pasted hash. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | No scenario or task passes the empty or the unset `MU_SIGN_IDENTITY`, or checks the fallback value. The scenario asserts only that the task reads the variable and signs with a shell variable, so a task that gives an empty value to `codesign`, or falls back to another certificate kind or a part of a name, passes. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The signing identity stays out of the repository"],"WHERE no identity is at hand, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The no-identity case has no scenario and no check of its message. The CI step proves only the exit status 0. A task that skips the signature with no message passes each test and CI, and only an untracked bullet after the tasks looks for the line once, on macOS and not for stderr. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: `target/local/mu` is never a half-written file or a file whose signature failed."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | I1 names an order test, but the order alone does not hold it. `codesign ... \|\| true` before the rename keeps the order and puts a copy with a failed signature in place. `commands_of` splits at `\|`, so a rule on it sees two clean commands. Task 3.2 proves the failure once and guards no later edit. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The task and its tests"],"with a workflow text that has no such step"] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | The scenario needs the CI job on Linux and on macOS, and task 1.3 names only a workflow text with no such step. A job `rust` with the step and no macOS runner is not a planned case, so the skip on macOS can lose its only check with no red test. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The checks sign nothing"],"none of them depends on the `build` task or runs it"] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  |  | Task 1.1 names one breaking text for the checks, a `check` that depends on `build`. The THEN also forbids `codesign` in a command and a run of `build`, in each task that `check` depends on. `task_commands` drops each entry of `run` that is no string, so the mise form `run = [{ task = "build" }]` in `test` is invisible to a rule on `commands_of`. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D1: A task builds, signs a copy and puts it at its own path"],"Copy `${CARGO_TARGET_DIR:-target}/debug/mu` into it."] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.65 | `CARGO_BUILD_TARGET` and `CARGO_BUILD_TARGET_DIR` in the environment move the output of `cargo build`. The task then copies an older `target/debug/mu`, if one exists, and exits with 0. `## Not covered` lists only a Cargo configuration file. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The identity comes from the environment or the Keychain"],"The task uses `MU_SIGN_IDENTITY` if it is not empty. It gives the value to `codesign` as it is"] | resolved | resolved in round 3 from fixed ccb6a1ca8db863649fc4567af3288a1b3d5bedf5 | 1 |  | severity? should-fix 0.67 | `MU_SIGN_IDENTITY=-` is not listed. `codesign` reads the identity `-` as an ad hoc signature, so the task exits with 0 and no message, and the copy has the `cdhash` requirement that this change wants to avoid. |

## Reviewed files

| path | content |
|---|---|
| .github/workflows/ci.yml | 306930bfcc0fa84d16c5a89e2cacf788aa130144 |
| crates/mu-cli/tests/build_task.rs | 4c3a96618a80408d13cad0256fbd61d7c5382c1f |
| crates/mu-cli/tests/repo_config.rs | a7ab215f2a85b33f39c7cafffec88b749da98f09 |
| docs/src/content/docs/contributing/build.md | 64a836905f394d2b53927d2711c202d4148cbe3c |
| docs/src/content/docs/decisions/code-signature.md | 1bffb008c238ff94807678b8f7efd2ef3fc4c35c |
| docs/src/content/docs/guides/first-run.md | 5f7e40f2129dece4caee9e952249da6d5474412b |
| docs/src/content/docs/guides/secrets.md | b5e80d4266c5b7be206c13dbaf2c528d7cf62059 |
| mise.toml | 7d22410624ebe5c8ce35cad64af91e6735e1dd2e |
| openspec/changes/sign-local-builds/.openspec.yaml | 1abf7499a9ec0f0b97007045bef97ba94aa1c142 |
| openspec/changes/sign-local-builds/clarify.md | bf1a2397a6096709d805776a92e009ce0f8dc7a5 |
| openspec/changes/sign-local-builds/design.md | 0fc4e31140b7c44e82bc4fb0b0b4098d2cc5dfb5 |
| openspec/changes/sign-local-builds/proposal.md | 0d2de150fd11d884f8b68c32261a516d40061831 |
| openspec/changes/sign-local-builds/specs/developer-workflow/spec.md | 379490de4bbbbcb268bacb546a8a4a9bbf26c416 |
| openspec/changes/sign-local-builds/tasks.md | sha256:1d6e018a3efe0bfa95df4696794b7878afd7b484677d5d2678169a7e1542f0da |
| openspec/review.json | absent |

## Plan review (2026-12-12)

Verdict approve at head ccb6a1ca8db863649fc4567af3288a1b3d5bedf5.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
