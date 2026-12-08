# Tasks

## 1. The minimum and the notice

- [x] 1.1 Load the `rust-best-practices` skill. Add `MIN_COLUMNS`, `MIN_ROWS` and `Model::too_small()` in `crates/mu-tui/src/model.rs`, false before the first frame (D1). In `view`, draw only the notice `need 40x8, have <columns>x<rows>` on row 1 below the minimum, cut at the right edge, with no cursor position (D2). Read the ratatui documentation of `Frame::set_cursor_position` first, through Context7. Add a test in `crates/mu-tui/tests/app.rs` for each scenario of the requirement, the test of I1, and a test that a 0x0 frame after the first frame keeps the gate. Add a test in `crates/mu-cli/tests/client.rs` that starts the client with `PtyClient::start_sized` at 39 by 24 and checks that the cursor is hidden. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The client needs a screen of 40 columns and 8 rows
- [x] 1.2 Name the minimum, the notice and the lost paste in `docs/src/content/docs/guides/client.md`, and point to it from `docs/src/content/docs/guides/layouts.md`. Verify with `mise run check`. Covers: none

## 2. The shrink at the first small frame

- [x] 2.1 Do the shrink of D2 in `view` at the first frame under the minimum. It closes the modal, ends arrange mode and a drag through `take_edits(true)` and `say_ended`, ends a selection under way, and clears `Model::waiting`. The first frame that is big enough again says what ended. Add tests for "The help closes", "Output arrives on a small screen" and "A small screen ends arrange mode", and the test of I2. Add a test in `crates/mu-tui/tests/app.rs` that ends a selection, and one that holds a moved drag at 80x24, draws 30x24 and 80x24, and releases: the client asks for no save. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A resize below the minimum closes a modal; A new configuration ends an edit of the layout

## 3. The gate of input

- [x] 3.1 Put the gate at the start of `on_input_key`, `on_paste` and `on_mouse` in `crates/mu-tui/src/update.rs` (D3). Add tests for "Typing does nothing", "A paste does nothing" and "A key sequence ends", and the property test of I3 in `crates/mu-tui/tests/update.rs`. Add the test of "Quit works" in `crates/mu-cli/tests/client.rs`, on the exit status of the built binary. Add the tests of "A quit warning on a small screen" and "Another key cancels a /quit" in `crates/mu-tui/tests/app.rs`. Verify with `cargo nextest run -p mu-tui --test update --locked` and `cargo nextest run -p mu-cli --test client --locked`. Covers: Below the minimum only quit acts; Quit by command

## 4. The scenarios that change their screen

- [x] 4.1 Change the tests of "A pane of one row" and "A pane of no rows" to the new outcomes. Test a scenario that resizes in `crates/mu-tui/tests/app.rs`, with a test backend that changes its size between frames, because the pty harness cannot resize. Verify with `cargo nextest run -p mu-cli --test client --locked` and `cargo nextest run -p mu-tui --test app --locked`. Covers: Keys and the mouse scroll the pane
- [x] 4.2 Change the tests of the five scenarios of `input-editor` that change their screen. Test "A terminal of 3 rows" in `crates/mu-tui/tests/editor.rs`, with a test backend that changes its size between frames. Add a test for "A terminal of 8 rows". If the output pane does not get 2 rows at 80 by 8, stop and report it. The scenario then needs the owner. Verify with `cargo nextest run -p mu-cli --test client --locked` and `cargo nextest run -p mu-tui --test app --locked`. Covers: The editor wraps a long line; The editor grows with its text; The terminal cursor is at the insertion point
- [x] 4.3 Change the test of "A narrow terminal" of the statusline to 40 columns with a world id of 40 characters. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_narrow_statusline)'`. Covers: The statusline shows two lists of segments
- [x] 4.4 Change the test of "A narrow screen" of the completion menu to 40 columns. Give it a world whose id is 50 characters long. Change `the_hint_stops_at_the_edge` in `crates/mu-tui/tests/app.rs` to 40 columns. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The completion menu sits on the editor; A whole name shows its argument and description
- [x] 4.5 Keep the refusal of a resize with no room (D6). Move `a_larger_block_in_a_small_split_keeps_its_size` and `a_border_that_cannot_move_says_why` in `crates/mu-tui/tests/arrange.rs` to the layout of D6 at 40 columns. Move `no_menu_without_room_above_the_editor` and `no_menu_on_a_screen_of_2_columns` in `crates/mu-tui/tests/app.rs` to type at 80 by 24 first. Verify with `cargo nextest run -p mu-config -p mu-tui --locked`. Covers: A resize with no room is refused; The completion menu needs room above the editor
- [x] 4.6 Find each other test that uses a screen under 40 columns or under 8 rows, with `rg` over `crates/mu-tui/tests` and `crates/mu-cli/tests`. A test whose scenario still holds as written stays. List each other one in the pull request. Verify with `mise run check`. Covers: none

## 5. Integration

- [x] 5.1 Run every check of the workspace. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Run the implementation review of `sb:openspec-review` before the pull request.
- Archive the change after it merges, then run the project skill `tracking-audit`.
