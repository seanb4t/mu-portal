# Tasks

## 1. The documentation that the work depends on

- [ ] 1.1 Load the `rust-best-practices` skill. Read the documentation of `notify` 9 and `notify-debouncer-mini` 0.8 with `ctx7`, and their README parts on known problems. Answer four questions. Does the mini debouncer wait until no event came for the timeout, or does it send a batch at each tick? What is the default of `Config::with_follow_symlinks`, and does FSEvents follow a link in a recursive watch? What does the watcher do on a network disk and on a container mount? Which error does a watch of a missing path give? If an answer differs from D1, D2, D5 or the risks of design.md, change design.md and the delta spec before the work goes on. Make sure that design.md matches the documentation. Verify with `openspec validate lua-script-watcher --strict`. Covers: none

## 2. The system line of a swap

- [ ] 2.1 Add the flag `applied` to `Portal::set_hooks` in `crates/mu-core/src/portal.rs`, and pass it to the session. In `Session::on_hooks` of `crates/mu-core/src/session.rs`, record one event with the kind `Echo`, the origin `System` and the text `scripts changed, applied`, as D4 says. Set the flag in `Served::swap` of `crates/mu-server/src/store.rs` for a load that succeeded, and not for the add of a world. Add the tests `a_reload_that_swaps_the_scripts_records_a_system_line` and `a_reload_with_no_change_of_a_script_records_no_system_line` to `crates/mu-cli/tests/world_reload.rs`. If the add of a world sets the flag, make sure that `a_reload_with_no_change_of_a_script_records_no_system_line` fails. Make sure that the earlier tests of the reload of scripts still pass. Verify with `cargo nextest run -p mu-cli --test world_reload --locked`. Covers: A reload applies changed scripts to the open session

## 3. The pass and the watcher

- [ ] 3.1 Add `notify` and `notify-debouncer-mini` to `[workspace.dependencies]` of `Cargo.toml`, and name them in `crates/mu-server/Cargo.toml`. Add them to `ALLOWED_CRATES` for `mu-server` in `crates/mu-cli/tests/workspace_boundary.rs`. Add the exception of D6 to `deny.toml`. Make sure that the boundary test and the dependency policy pass. Verify with `cargo nextest run -p mu-cli --test workspace_boundary --locked` and `mise run deny`. Covers: none
- [ ] 3.2 Write the path rule of D2 in `crates/mu-server/src/watch.rs`. Add the unit test `the_paths_that_start_a_pass` with the paths of the scenario. Add a property test for invariant I3 over paths made of random parts, inside and outside the directory. If the rule looks at the name of the file, make sure that the path `scripts/global/.a.lua.swp` fails the unit test. Make sure that the tests pass. Verify with `cargo nextest run -p mu-server --lib --locked -E 'test(/watch::/)'`. Covers: A change of a TOML file starts no pass
- [ ] 3.3 Add `Store::apply_scripts` to `crates/mu-server/src/store.rs`, as D3 says. Start the watcher in `serve::serve` of `crates/mu-server/src/serve.rs`, as D1 and D5 say. Write the log line of D4 for each swapped world. Add the file `crates/mu-cli/tests/script_watch.rs`, with one test for each scenario of the requirements below, named after the scenario. Each test writes a script through a rename and waits for an event, as D7 says. If a pass writes the applied set, make sure that `a_changed_field_waits_for_the_reload` fails. If a pass calls `reload_from`, make sure that `a_new_world_waits_for_the_reload` fails. If the pass skips the worlds of a bad file only, and not the bad world, make sure that `a_bad_character_file_beside_a_saved_global_script` fails. Make sure that the tests pass on Linux and on macOS. Verify with `cargo nextest run -p mu-cli --test script_watch --locked`. Covers: A saved script applies with no reload; A saved script that does not load keeps the old scripts; A pass changes only the scripts; A world that does not resolve at a pass keeps its scripts; A pass leaves a fake world alone; A server whose watcher cannot start runs on
- [ ] 3.4 Edit the part "Lua scripts" of `docs/src/content/docs/guides/configuration.md`, as D8 says. Edit the part "A reload" and the source of `docs/src/content/docs/decisions/lua-scripting.md`. Make sure that the pages say what a pass does not change, and what to do on a network disk or behind a link. Make sure that no page names a GitHub issue. Verify with `mise run docs:check`. Covers: none

## 4. Reviews and the whole check

- [ ] 4.1 Run `/sb:openspec-review lua-script-watcher implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/lua-script-watcher/review.md`. Covers: none
- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #380` in its body.
- After the merge, archive the change and run the tracking-audit skill.
