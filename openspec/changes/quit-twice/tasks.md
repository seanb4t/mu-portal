# Tasks

## 1. The documentation that the work depends on

- [ ] 1.1 Load the `rust-best-practices` skill. Read the key parser of `termina` in the Cargo registry, at the version of `Cargo.lock`. Find how it decodes the byte 0x04 in raw mode. If it does not give Ctrl+D as `KeyCode::Char('d')` with `Modifiers::CONTROL`, change D4 to the event that it gives. Make sure that design.md matches the parser. Verify with `openspec validate quit-twice`. Covers: none

## 2. The two presses in mu-tui

- [ ] 2.1 In `crates/mu-tui/src/model.rs`, give `QuitArm::Key` the fields `since_ms` and `key`, as D1 says. Add `QUIT_WINDOW_MS`, `Model::quit_armed`, `Model::flash` and `Model::disarm_quit`, as D1 and D3 say. Make `place_notice` take the time of the notice. Make sure that `cargo build -p mu-tui --locked` passes. Verify with `cargo build -p mu-tui --locked`. Covers: none
- [ ] 2.2 In `crates/mu-tui/src/update.rs`, add the field `press`, as D2 says. Set it in `on_input_key` and in the wheel paths of `on_mouse`. Make `run_entry` take it. Split `Action::Quit` into `quit_key` and `quit_command`, as D2, D3 and D6 say. Route each `model.quit_arm = None` of a key through `Model::disarm_quit`. Change `run_command` as D6 says. Make sure that the build passes. Verify with `cargo build -p mu-tui --locked`. Covers: none
- [ ] 2.3 In `crates/mu-tui/tests/app.rs`, add the tests `one_press_does_not_quit`, `the_second_press_just_in_time`, `the_second_press_too_late`, `the_hint_names_the_key`, `the_hint_names_a_key_sequence`, `the_hint_with_a_text_that_waits`, `the_hint_goes_after_2_seconds`, `another_key_removes_the_hint`, `the_hint_adds_no_line` and `a_key_quits_after_a_quit_command`. Set the time of each press with `update_at`. Change `ctrl_c_quits`, `quit_with_no_waiting_send_leaves_at_once` and `ctrl_c_ends_the_sequence` to press two times. Keep `quit_with_waiting_sends_asks_again`, `quit_with_only_the_line_with_the_server_asks_again`, `another_key_cancels_the_second_quit` and `a_sequence_cancels_the_second_quit`. Change `ctrl_c_returns_quit_and_keeps_the_model` in `crates/mu-tui/tests/update.rs` to press two times, and keep `quit_from_the_palette`. If `quit_armed` uses `<=` in place of `<`, make sure that `the_second_press_too_late` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test app --test update --locked`. Covers: Ctrl+C quits the client only; The first press of a quit shows a hint; Quit by command; The alert bar goes after its time or a dismiss; A key that is not a next key ends the sequence
- [ ] 2.4 Add the property test `presses_apart_never_quit` to `crates/mu-tui/tests/update.rs`: up to 8 presses of Ctrl+C or Ctrl+D, each at least 2000 milliseconds after the one before, never give `Effect::Quit`. If `quit_key` quits with no armed quit, make sure that the test fails. Make sure that it passes. Verify with `cargo nextest run -p mu-tui --test update --locked -E 'test(=presses_apart_never_quit)'`. Covers: Ctrl+C quits the client only

## 3. Ctrl+D in the default keymaps

- [ ] 3.1 Bind Ctrl+D to `quit` in the four default keymaps of `crates/mu-tui/src/keymap.rs`, as D4 says. Change their doc comments. Add the tests `ctrl_d_quits_from_a_modal` and `ctrl_d_quits_from_the_menu` to `crates/mu-tui/tests/app.rs`, and `ctrl_d_quits_in_arrange_mode` to `crates/mu-tui/tests/arrange.rs`. Change `ctrl_c_quits_in_arrange_mode` to press two times. Change `the_detail_of_the_selected_entry` in `crates/mu-tui/tests/app.rs` to `ctrl+c, ctrl+d · leave the client`, and `the_keys_of_an_entry` in `crates/mu-tui/tests/update.rs` to `ctrl+c, ctrl+d`. Leave Ctrl+D out of `input_that_is_not_quit` in `crates/mu-tui/tests/update.rs`, as I2 says. If a keymap misses Ctrl+D, make sure that its test fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: Ctrl+C quits the client only; The default keys of the modal context; The default keys of the completion context; The default keys of arrange mode; The detail area shows the selected entry

## 4. The screen under the minimum

- [ ] 4.1 Change `draw_too_small` in `crates/mu-tui/src/view.rs`, as D5 says. Add the tests `a_quit_hint_on_a_small_screen` and `a_quit_command_warning_on_a_small_screen` to `crates/mu-tui/tests/app.rs`. Change `a_quit_warning_on_a_small_screen` to `1 unsent; ctrl+c again quits`, `the_line_is_sent_while_a_quit_waits` to `press ctrl+c again to quit`, and `quit_acts_on_a_small_screen` to press two times. Keep `another_key_cancels_a_quit` and `another_key_cancels_a_quit_command`. If the row keeps the hint after 2000 milliseconds, make sure that `a_quit_hint_on_a_small_screen` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The client needs a screen of 40 columns and 8 rows; A small screen shows the hint of a quit; Below the minimum only quit acts

## 5. The tests on the built binary

- [ ] 5.1 In `crates/mu-cli/tests/client.rs`, change `ctrl_c_quits_client_only` and `quit_works_on_a_small_screen` to send `\x03\x03` in one write. Change `ctrl_c_still_quits` to send `\x03`, wait for the row with `press ctrl+c again to quit`, and send `\x03` again. Add `ctrl_d_quits_with_text_in_the_editor`: type `hi`, send `\x04`, wait for the hint and check that the editor holds `hi`, then send `\x04`. Keep `quit_by_command`, `quit_twice_while_a_text_waits` and `another_command_cancels_the_quit`. If the client quits on one press, make sure that `ctrl_d_quits_with_text_in_the_editor` fails. Make sure that the tests pass. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: Ctrl+C quits the client only; Quit by command; The default keys of the modal context; Below the minimum only quit acts

## 6. Documentation

- [ ] 6.1 In `docs/src/content/docs/guides/client.md`, add the row `ctrl+d` with `quit` to the four tables of the part "Default keys". Change the row of Ctrl+C in the key table, and the text about the screen under the minimum, to say that a quit needs two presses within 2 seconds and shows a hint. Change the row of Ctrl+C in the key table of `docs/src/content/docs/guides/first-run.md` the same way. Make sure that no page names a GitHub issue. Review alone covers the pages. Verify with `mise run docs:check`. Covers: none

## 7. Reviews and the whole check

- [ ] 7.1 Run `/sb:openspec-review quit-twice implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/quit-twice/review.md`. Covers: none
- [ ] 7.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 7.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #422`, after the owner agrees to the push.
- After the merge, archive the change in its own pull request with `Part of #422`, and run the `tracking-audit` skill.
