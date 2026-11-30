# Tasks: entry-view-look

Test files: `crates/mu-config/tests/theme.rs` holds the tests of the theme. `crates/mu-cli/tests/config_store.rs` holds the tests of `mu config show`. `crates/mu-cli/tests/client.rs` holds the tests of `mu client` on the built binary. `crates/mu-tui/tests/app.rs` and `crates/mu-tui/tests/update.rs` hold the unit tests of the client. A new test has the name of its scenario in snake case. A test that exists keeps its name and changes to the new scenario. The one-test command is in `openspec/config.yaml`.

Each group lands its own tests and documentation before the next group starts.

## 1. Tracking

- [x] 1.1 Set the Project status of #243 to In progress. Keep its milestone "Phase 1: Daily driver". Make sure that the output shows both. Verify with `gh issue view 243 --json milestone,projectItems`. Covers: none

## 2. The theme parts

- [x] 2.1 Load the `rust-best-practices` skill. Add `ModalName`, `ModalArgument` and `ModalDescription` to `Part` in `crates/mu-config/src/theme.rs`, with the built-in values of the client-theme spec (design.md D4). Make sure that `the_built_in_values` in `crates/mu-config/tests/theme.rs` covers the three parts and passes (I4). Verify with `cargo nextest run -p mu-config --test theme --locked`. Covers: The entry view parts have a style; The built-in styles of the row parts
- [x] 2.2 Change `the_parts_show_with_their_source` in `crates/mu-cli/tests/config_store.rs` to the new scenario. Make sure that it passes. Verify with `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_parts_show_with_their_source)'`. Covers: The entry view parts have a style
- [x] 2.3 Add the three parts to the part "The theme" of `docs/src/content/docs/guides/client.md`. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 3. The rows: rules, gaps and styles

- [ ] 3.1 Add `Row::Gap` before each heading but the first. Make the heading a rule as wide as the list, through `line(row, styles, width)` (design.md D2, D3). Add the helper `rule` of design.md D3, and use it in `draw_detail`. Add `a_heading_is_a_rule_with_the_name_of_its_group`, `a_filter_has_no_rule` and the property test `the_rule_fills_the_list` (I5) in `crates/mu-tui/tests/app.rs`. Change `slash_help_opens_the_help_layout`, `ctrl_shift_p_opens_the_palette` and `a_filter_in_the_help` in `crates/mu-tui/tests/update.rs`, which compare a row with `Worlds`, so they read the rule. Change `down_skips_a_heading` in `crates/mu-tui/tests/update.rs` to `down_skips_the_empty_row_and_the_heading`. Add a walk of every move over the help that asserts the selected row is an entry (I2). Make sure that `the_groups_are_in_order` and `end_selects_the_last_entry` still pass. Verify with `cargo nextest run -p mu-tui --test app --test update --locked`. Covers: Help opens the entry view in the help layout; A heading is a rule across the list; The view has a selection
- [ ] 3.2 Give the name, the argument, the description and the values their base styles, with the match on top (design.md D4). Add `the_columns_of_the_help_have_their_styles`, `the_columns_of_the_palette_have_their_styles`, `the_description_of_the_detail_has_its_style`, `a_value_has_the_style_of_a_name`, `a_match_on_a_name` and `a_layer_sets_the_argument_part` in `crates/mu-tui/tests/app.rs`. Change `a_heading_and_a_key` there to find `Editor` inside its rule. Make sure that `the_selected_row` and `the_matched_characters` still pass. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The parts of a row have their styles; The built-in styles of the row parts
- [ ] 3.3 Update the `insta` snapshots `the_look_of_the_help_modal`, `the_look_of_a_small_help_modal` and `the_look_of_the_palette` in `crates/mu-tui/tests/app.rs`. Make sure that the owner accepts each with `cargo insta review`. Verify with `cargo nextest run -p mu-tui --test app --locked -E 'test(/the_look_of_/)'`. Covers: A heading is a rule across the list
- [ ] 3.4 Describe the rule of a heading and the styles of the columns in the part "Overlays" of `docs/src/content/docs/contributing/tui-style.md`. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 4. The page of an entry

- [ ] 4.1 Add the page state, `Run::Page`, `open_page` and `leave` to `crates/mu-tui/src/entry_view.rs`, and route `modal-run` and `modal-close` in `crates/mu-tui/src/update.rs` (design.md D1). Change `enter_in_the_help_runs_nothing` in `crates/mu-tui/tests/update.rs`. Add `esc_returns_to_the_help`, `enter_on_no_match`, `keys_do_nothing_on_the_page` (I1), `f1_on_the_page_closes_the_view` and `ctrl_shift_p_on_the_page` there. `keys_do_nothing_on_the_page` sends a paste, the wheel, PageDown and End as well as the keys of its scenario. If Down moves the selection on the page, make sure that `keys_do_nothing_on_the_page` fails. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: Enter runs the selected entry; The page leaves to the list; Help and commands on the page
- [ ] 4.2 Draw the page from `EntryView::page`, with no filter row, no detail area and no cursor. Add the helper `keys_text` and use it in `detail()` (design.md D5). Add `the_page_of_an_entry_with_keys`, `the_page_of_an_entry_with_an_argument_and_no_key`, `the_parts_of_the_page_have_their_styles`, `a_description_longer_than_the_detail_area`, `the_labels_of_the_page`, `the_hint_of_the_page` and `the_page_does_not_shrink_the_view` (I3) in `crates/mu-tui/tests/app.rs`. Add the snapshot `the_look_of_the_page` of `connect` at 80 by 24, and make sure that the owner accepts it. Make sure that `a_filter_does_not_shrink_the_view` still passes. Verify with `cargo nextest run -p mu-tui --test app --locked`. Covers: The page of an entry shows its full help; The labels and the hint of the page; The view keeps its size while the filter changes
- [ ] 4.3 Describe the page in the part "Help and the list of commands" of `docs/src/content/docs/guides/client.md`: Enter in the help, the rows of the page, and Esc back. Make sure that the docs build. Verify with `mise run docs:check`. Covers: none

## 5. The built binary

- [ ] 5.1 Add `a_layer_changes_the_key_of_the_hint` and `a_layer_sets_a_new_part` in `crates/mu-cli/tests/client.rs`, through the terminal emulator of the tests. Change `enter_in_the_help_runs_nothing` there if it reads the old behavior. Make sure that each passes, and that `a_theme_that_changes_the_selection` and `a_removed_modal_key` still pass. Verify with `cargo nextest run -p mu-cli --test client --locked`. Covers: The labels and the hint of the page; The entry view parts have a style; Enter runs the selected entry

## 6. Review and checks

- [ ] 6.1 Run `/sb:openspec-review entry-view-look implementation`, and fix each finding that is changes-requested. Make sure that the review.md of the change has a verdict that is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/entry-view-look/review.md`. Covers: none
- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that every check of the workspace passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #243` in its body.
- After the merge, archive the change and run the `tracking-audit` skill.
