# Tasks

## 1. The guards

- [ ] 1.1 Set the Project status of #216 to In progress, and make sure that it has the milestone of Phase 1. Make sure that no open issue blocks #216. Verify with `gh issue view 216 --json milestone,projectItems`. Covers: none
- [ ] 1.2 Delete `OLD_CLIENT_FILE` and its arm in `key_of` of `crates/mu-core/src/world/dir.rs`, as design D1 says. Delete the test `a_leftover_client_toml` of `crates/mu-cli/tests/world_config.rs`. Run `mu world list --config <dir>` once by hand with a top `client.toml`, and make sure that it exits 1 and that stderr names `client.toml`. Make sure that the test `stray_file` still passes. Verify with `cargo nextest run -p mu-cli --test world_config --locked`. Covers: What the configuration directory holds
- [ ] 1.3 Delete the tests `the_socket_flag` and `the_client_takes_the_flag` of `crates/mu-cli/tests/client.rs`, as design D2 says. Make sure that the remaining tests of the scenarios of "Where the configuration directory is" still pass, and that `rg -n 'OLD_CLIENT_FILE|the_socket_flag|the_client_takes_the_flag|a_leftover_client_toml' crates` finds nothing. Verify with `cargo nextest run -p mu-cli --test client --test world_config --locked`. Covers: Where the configuration directory is
- [ ] 1.4 Delete the two sentences on `client.toml` from `docs/src/content/docs/guides/configuration.md`. Make sure that `rg -n 'client\.toml' docs/src` finds nothing, and that the docs build. Verify with `mise run docs:check`. Covers: none

## 2. Reviews and the whole check

- [ ] 2.1 Run `/sb:openspec-review remove-migration-guards implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/remove-migration-guards/review.md`. Covers: none
- [ ] 2.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 2.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #216` in its body.
- After the merge, archive the change and run the tracking-audit skill.
