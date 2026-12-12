# Tasks

## 1. The task and its tests

- [x] 1.1 Load the `rust-best-practices` skill before the first change of Rust code. Add `crates/mu-cli/tests/build_task.rs` with the tests of the script, and the rules `mise_names_no_identity` and `checks_sign_nothing` in `crates/mu-cli/tests/repo_config.rs`, as D6 says. Use an invented name and team id. Make sure that each test of the script fails before task 1.2, because `mise.toml` has no such task. Verify with `cargo nextest run -p mu-cli --test build_task --test repo_config --locked`. Covers: The checks sign nothing
- [x] 1.2 Add the task `build` to `mise.toml`, as D1, D2 and D4 say. Make sure that the tests of task 1.1 pass. Verify with `cargo nextest run -p mu-cli --test build_task --test repo_config --locked`. Covers: One task builds mu for use; The build task signs mu on macOS; The signing identity stays out of the repository
- [x] 1.3 In `crates/mu-cli/tests/repo_config.rs`, add the test `ci_runs_the_build_task` for "CI runs the build task", with a workflow text that has no such step, and one whose job `rust` has the step and no macOS runner. Then add the step `mise run build` after `mise run check` to the job `rust` of `.github/workflows/ci.yml`. Make sure that the test fails before the step exists and passes after it. Verify with `cargo nextest run -p mu-cli --test repo_config --locked` and `mise run lint:actions`. Covers: One task builds mu for use

## 2. The pages

- [x] 2.1 Change `docs/src/content/docs/guides/secrets.md`, `docs/src/content/docs/guides/first-run.md` and `docs/src/content/docs/contributing/build.md`, and add `docs/src/content/docs/decisions/code-signature.md`, as D7 says. Make sure that no page names a GitHub issue, a version literal, a person or a team id. Make sure that a read of the pages finds each item of the three scenarios of the requirement. Review alone covers them. Verify with `mise run docs:check`. Covers: The documentation covers the signed build

## 3. The proof on a Mac

- [x] 3.1 Ask the owner before this task starts, because macOS can show a dialog for the signing key, and the task makes one Keychain item. Run `mise run build` in this workspace. Make sure that `codesign -d -r- target/local/mu` shows the identifier and a requirement with the team and no `cdhash`, and that `codesign -d -vvv` shows the flag `runtime`. Make a new directory `<dir>` with mode 0700 and an empty directory `<dir>/config` in it. In the shell of this task and the next one, export `MU_SERVER=unix://<dir>/s.sock`, `MU_CONFIG=<dir>/config` and `MU_JOURNAL_KIND=memory`. Then no verb reaches the server of the owner, and a server that a verb starts reads no world of the owner. Run `target/local/mu server start`, then `mu secret set sign-check` with an invented value. Then run `touch crates/mu-cli/build.rs` and `mise run build`, and make sure that the `CDHash` of `codesign -d -vvv target/local/mu` differs. Run `mu server restart`. Make sure that the check prints `readable` and that no dialog opens. Verify with `target/local/mu secret check keychain:mu-server/sign-check --server unix://<dir>/s.sock`. Covers: The build task signs mu on macOS
- [x] 3.2 Run `mu secret remove sign-check` on the server of task 3.1, then stop only that server. Make sure that `mu secret list` shows no `sign-check` before the stop. Write the result of task 3.1 into the pull request with no name and no team id. Verify with `target/local/mu server status --server unix://<dir>/s.sock`, which reports that no server runs. Covers: none
- [x] 3.3 Run the task with `MU_SIGN_IDENTITY=no-such-identity`. Make sure that the task fails and that `target/local/mu` keeps its `CDHash`. Then run it with `MU_SIGN_IDENTITY=` and make sure that the requirement names the team. Verify with `codesign -d -vvv -r- target/local/mu`. Covers: One task builds mu for use; The signing identity stays out of the repository

## 4. The whole change

- [ ] 4.1 Run `/sb:openspec-review sign-local-builds implementation`, and fix each finding that asks for a change. Make sure that the verdict is not changes-requested. Verify with `openspec validate sign-local-builds --strict`. Covers: none
- [x] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #420`.
- Make sure that the macOS job of CI printed the line that `mu` is not signed, and that the job passed.
- Write the identifier and the result of design.md D3 in a comment on #257, after the owner agrees to it.
- After the merge, the owner moves the daily server to `target/local/mu`. The owner deletes each old item of `mu` and `mu-server` and sets its value again.
- Archive the change with the review of task 4.1, and run the `tracking-audit` skill.
