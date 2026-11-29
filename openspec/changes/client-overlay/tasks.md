# Tasks: client-overlay

Test files: `crates/mu-config/tests/keys.rs` and `crates/mu-config/tests/theme.rs` hold the tests of the configuration module. `crates/mu-cli/tests/config_store.rs` holds the tests of `mu config show`. `crates/mu-cli/tests/client.rs` holds the tests of `mu client` on the built binary. `crates/mu-tui/tests/app.rs`, `crates/mu-tui/tests/update.rs` and `crates/mu-tui/tests/keymap.rs` hold the unit tests of the client. A new test has the name of its scenario in snake case. The one-test command is in `openspec/config.yaml`.

Each group lands its own tests and documentation before the next group starts.

## 1. Facts to check first

- [x] 1.1 Set the Project status of #231 to In progress, and keep its milestone "Phase 1: Daily driver". Make sure that the output shows both. Verify with `gh issue view 231 --json milestone,projectItems`. Covers: none
- [x] 1.2 Read the current ratatui documentation with Context7. Read the parts on `Block` with `BorderType::Rounded`, a title on the bottom border, `Clear`, and a style patch on a buffer area. Make sure that design.md D6 names only calls that the documentation shows, and write the version that you read under Context in design.md. Verify with `rg -n 'ratatui' openspec/changes/client-overlay/design.md`. Covers: none
- [x] 1.3 Read the current serde and toml documentation with Context7 for a table that holds string values and one named subtable. Make sure that design.md D3 holds with what you read, and name the shape that you choose in D3. Verify with `rg -n 'keys.modal' openspec/changes/client-overlay/design.md`. Covers: none

## 2. The configuration of the modal context

- [ ] 2.1 Load the `rust-best-practices` skill. Add the seven modal entries with their context to `crates/mu-config/src/entries.rs`. Read `[keys.modal]` in `crates/mu-config/src/layer.rs`, and give `check_keys` the context of its table (design.md D3). Add the unit tests `an_entry_of_the_panes_in_the_modal_table`, `a_modal_entry_in_the_keys_table` and `an_unknown_key_context` in `crates/mu-config/tests/keys.rs`. Make sure that they pass. Verify with `cargo nextest run -p mu-config --test keys --locked`. Covers: The table keys.modal binds the keys of a modal; A bad binding of a modal key makes its layer bad
- [ ] 2.2 Add the field `modal_bindings` to `GetClientConfigResponse` in `crates/mu-proto/proto/mu/v1/portal.proto`. Read and merge `[keys.modal]` in `crates/mu-server/src/store.rs`, and print each modal key with its source in `crates/mu-cli/src/config_verb.rs`. Add `the_source_of_a_modal_key`, `an_entry_of_the_panes_in_the_modal_table`, `a_modal_entry_in_the_keys_table` and `an_unknown_key_context` in `crates/mu-cli/tests/config_store.rs`. Make sure that they and every other test of that file pass. Verify with `cargo nextest run -p mu-proto -p mu-server -p mu-cli --test config_store --locked`. Covers: The table keys.modal binds the keys of a modal; A bad binding of a modal key makes its layer bad
- [ ] 2.3 Describe `[keys.modal]` in the part "The keys table" of `docs/src/content/docs/guides/client.md`. Name the modal entries and the bindings that make a layer bad. Add `[keys.modal]` to the table of the fields of a client layer in the same guide. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 3. Theme parts

- [ ] 3.1 Add four parts to `Part` in `crates/mu-config/src/theme.rs`: `Modal`, `ModalFrame`, `ModalTitle` and `ModalBackdrop` (design.md D8). Give them their names and the built-in values of the client-theme spec. Make sure that `the_built_in_values` in `crates/mu-config/tests/theme.rs` covers the four parts and passes. Verify with `cargo nextest run -p mu-config --test theme --locked`. Covers: Each part of the chrome has a style; The built-in styles of the modal parts
- [ ] 3.2 Add the four parts to the part "The theme" of `docs/src/content/docs/guides/client.md`. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 4. The modal, its key context and the input gate

- [ ] 4.1 Add `Modal` with its kind, title, lines and offset, and the field `modal: Option<Modal>` of `Model` (design.md D1). Give each entry of `crates/mu-tui/src/registry.rs` its context, and add the keymap of the modal context with its defaults to `crates/mu-tui/src/keymap.rs` (design.md D2). Build it from `modal_bindings` in `crates/mu-tui/src/config.rs`. Make sure that the tests of the client still pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: The default keys of the modal context
- [ ] 4.2 Route keys and pastes to the modal context while a modal is open (design.md D2). Refuse a modal entry as a command. Add `typed_text_does_not_reach_the_editor`, `an_entry_of_the_panes_does_nothing`, `a_modal_entry_is_no_command`, `esc_closes_the_modal_and_keeps_the_alert_bar` and the property test `no_input_reaches_a_pane_while_a_modal_is_open` (I1) in `crates/mu-tui/tests/update.rs`. Make sure that each test fails with the gate removed and passes with it. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A modal has its own key context; The default keys of the modal context; The modal closes before the alert bar
- [ ] 4.3 Put the modal check first in `on_mouse`, before the write of the hover (design.md D4). Add `a_click_under_the_modal` and `the_wheel_scrolls_the_modal` in `crates/mu-tui/tests/update.rs`, and `a_move_over_a_rule` in `crates/mu-tui/tests/app.rs`. Make sure that the three pass. Verify with `cargo nextest run -p mu-tui --test update --test app --locked`. Covers: A modal takes the mouse while it is open

## 5. Scroll

- [ ] 5.1 Add `page_step` to `crates/mu-tui/src/pane.rs` and call it from `PaneState::scroll_pages`. Make the seven modal entries move the offset with the clamp of design.md D5. Add `page_down_in_the_help`, `down_moves_one_line`, `the_scroll_stops_at_the_end`, `up_at_the_first_line` and `a_modal_that_fits_does_not_scroll` in `crates/mu-tui/tests/update.rs`. Make sure that they pass and that the scroll tests of the panes still pass. Verify with `cargo nextest run -p mu-tui --locked`. Covers: A modal scrolls its lines; A scroll stays inside the lines of a modal

## 6. The help modal and the draw

- [ ] 6.1 Make `help` open and close the help modal with no reply line, and bind F1 to `help` in each context (design.md D7). Change `help_lists_the_entries` and `a_command_with_no_world_in_focus` in `crates/mu-tui/tests/app.rs` to read the help modal. Add `slash_help_opens_the_modal`, `f1_closes_the_help` and `no_help_in_arrange_mode` in `crates/mu-tui/tests/update.rs`. Make sure that these tests and `the_list_of_the_layouts` pass. Verify with `cargo nextest run -p mu-tui --test app --test update --locked`. Covers: Help opens the help modal; A reply shows only in the notices output; One registry names each entry; Quit by command
- [ ] 6.2 Add `draw_modal` to `crates/mu-tui/src/view.rs`, called last from `view`, with the clamp of the offset at the draw (design.md D5, D6). Add these tests in `crates/mu-tui/tests/app.rs`: `the_panes_keep_their_place` (I2), `a_modal_in_the_center`, `a_screen_too_small_for_the_help`, `the_size_follows_a_resize`, `a_resize_after_the_end` (I4), `the_frame_of_the_help` (I5), `the_built_in_backdrop_changes_no_cell`, `a_backdrop_that_dims` and the property test `the_frame_stays_inside_the_margin` (I3). Make sure that each passes. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: A modal draws over the panes and moves none; The content of a modal gives its size; A modal has a frame and a title; A scroll stays inside the lines of a modal; The built-in styles of the modal parts
- [ ] 6.3 Add the `insta` snapshots `the_look_of_the_help_modal` at 80 by 24 and `the_look_of_a_small_help_modal` at 40 by 12 in `crates/mu-tui/tests/app.rs`. Make sure that the owner accepts both with `cargo insta review`. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/the_look_of_.*help_modal/)'`. Covers: A modal has a frame and a title

## 7. The built binary and the docs

- [ ] 7.1 Add `the_panes_keep_their_place`, `events_still_show_under_the_modal`, `typed_text_does_not_reach_the_editor`, `ctrl_c_still_quits`, `a_rebound_key_closes_the_modal` and `a_removed_modal_key` in `crates/mu-cli/tests/client.rs`, through the terminal emulator of the tests. Make sure that each passes with the fake worlds. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: A modal draws over the panes and moves none; A modal has its own key context; The default keys of the modal context; The table keys.modal binds the keys of a modal; Help opens the help modal
- [ ] 7.2 Add the part "Default keys" to `docs/src/content/docs/guides/client.md`, with one table for the panes and one for the modal (design.md D9). Add `the_guide_lists_every_default_key` (I6) in `crates/mu-tui/tests/keymap.rs`. Make sure that the test passes, and that it fails when a row of either table is removed. Verify with `cargo nextest run -p mu-tui --test keymap --locked && mise run docs:check`. Covers: The default keys of the modal context
- [ ] 7.3 Rewrite the part "Overlays" of `docs/src/content/docs/contributing/tui-style.md` for the modal: client chrome drawn over the layout, one at a time, with its own key context. Add F1 and the help modal to `docs/src/content/docs/guides/client.md`. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 8. Review and checks

- [ ] 8.1 Run `/sb:openspec-review client-overlay implementation`, and fix each finding that is changes-requested. Make sure that the review.md of the change has a verdict that is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/client-overlay/review.md`. Covers: none
- [ ] 8.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #231` in its body.
- After the archive, run the `tracking-audit` skill.
