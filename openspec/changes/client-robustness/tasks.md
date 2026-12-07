# Tasks

## 1. A call that panics ends the client

- [ ] 1.1 Read the current documentation of tokio for `JoinHandle`, `JoinError::is_panic` and the panic of a spawned task. If D1 of design.md differs from what it states, correct D1. Make sure that D1 matches the documentation. Verify with `openspec validate client-robustness --strict`. Covers: none
- [ ] 1.2 Add the enum `Call` to `crates/mu-tui/src/run.rs`. Its `Display` gives `send`, `list`, `connect`, `disconnect`, `config`, `layout` and `timer`. Make `spawn_reply` take a `Call`. If the task of the call panics, `spawn_reply` sends the `Call` on a channel of panics, as design D1 says. Give each caller of `spawn_reply` its kind. Make sure that `cargo build -p mu-tui` passes. Verify with `cargo build -p mu-tui --locked`. Covers: none
- [ ] 1.3 Make the event loop select on the channel of panics, and end at once with the error `the <call> call panicked`. Add the tests `a_send_whose_task_panics` and `a_list_whose_task_panics` to `crates/mu-tui/tests/send.rs`. Each gives the call path a task that panics on purpose. With the watch of the join removed, make sure that both tests fail. Verify with `cargo nextest run -p mu-tui --test send --locked -E 'test(/whose_task_panics/)'`. Covers: A call that panics ends the client
- [ ] 1.4 Edit `docs/src/content/docs/guides/client.md`. Say that a panic of a call ends `mu client` with a line that names the call. Say that the server keeps each session. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 2. One alert notice for each world

- [ ] 2.1 Replace `Model::alert` with the map of design D2 in `crates/mu-tui/src/model.rs`, and change `place_notice`, `alert`, `dismiss_alert` and `needs_tick`. Make sure that the existing alert tests of `crates/mu-tui/tests/app.rs` pass. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/alert/)'`. Covers: A warning or an error shows in the alert bar
- [ ] 2.2 Add the tests `a_warning_of_another_world_keeps_an_error`, `a_newer_notice_of_no_world` and `a_newer_notice_of_the_world` to `crates/mu-tui/tests/app.rs`. With the one slot of `main` back, make sure that `a_warning_of_another_world_keeps_an_error` fails. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/keeps_an_error|newer_notice_of/)'`. Covers: The alert bar keeps one notice for each world
- [ ] 2.3 Add the test `esc_removes_the_notice_of_no_world_too` to `crates/mu-tui/tests/app.rs`. If `dismiss_alert` removes only the notice of the world, make sure that the test fails. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_removes_the_notice_of_no_world_too)'`. Covers: The alert bar goes after its time or a dismiss
- [ ] 2.4 Edit the part on the alert bar in `docs/src/content/docs/guides/client.md`. Say that each world keeps its own warning or error. Say that Esc removes the notice of the world in focus and the notice of no world. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 3. The completion menu above or below the editor

- [ ] 3.1 Change the anchor of the menu and `menu_area` as design D3 says, in `crates/mu-tui/src/view.rs`, `crates/mu-tui/src/modal.rs` and `crates/mu-tui/src/completion.rs`. Make sure that `the_menu_sits_above_the_editor`, `the_menu_on_a_short_screen` and `the_menu_on_a_narrow_screen` still pass. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/^the_menu_(sits|on_a)/)'`. Covers: The completion menu sits on the editor
- [ ] 3.2 If `menu_area` gives no box, make `open_menu` in `crates/mu-tui/src/update.rs` do nothing. Remove its check of 3 rows. Make sure that `no_menu_without_room_above_the_editor` still passes. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=no_menu_without_room_above_the_editor)'`. Covers: The completion menu needs room above the editor
- [ ] 3.3 Add the test `the_menu_below_an_editor_at_the_top` to `crates/mu-tui/tests/app.rs`, with a layout whose first block is the editor. With the box below removed, make sure that the test fails. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_menu_below_an_editor_at_the_top)'`. Covers: The completion menu goes below the editor
- [ ] 3.4 If `menu_area` gives no box, make `view` close the completion modal, as design D4 says. Add the test `a_resize_to_a_short_screen` to `crates/mu-tui/tests/app.rs`. With the close removed, make sure that the test fails. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_resize_to_a_short_screen)'`. Covers: A resize closes a completion menu with no room
- [ ] 3.5 Edit the part "The completion menu" in `docs/src/content/docs/guides/client.md`. Say that the menu goes below the editor if it does not fit above. Say that a resize with no room closes the menu. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 4. Reviews and the whole check

- [ ] 4.1 Run `/sb:openspec-review client-robustness implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/client-robustness/review.md`. Covers: none
- [ ] 4.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 4.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #351`, `Closes #161`, `Closes #227` and `Closes #254` in its body.
- After the merge, archive the change and run the tracking-audit skill.
