# Tasks

## 1. The page script of Evennia

- [x] 1.1 Read the page command of Evennia 6.1.0, the release that `crates/mu-server/tests/games/evennia/Dockerfile` pins, in `evennia/commands/default/comms.py`, and the whisper command in `evennia/commands/default/general.py`. Find how the page command reads `:` at the start of the text, and how it shows a page that the sender sends to the sender. Find whether a whisper to the sender reaches the sender. If D1 or D2 of design.md differs from the source, correct the design. Make sure that design.md matches the source. Verify with `openspec validate evennia-page-pose --strict`. Covers: none
- [x] 1.2 In `crates/mu-core/src/world/types/evennia/mux-page.lua`, drop the refusal, and write `:` in place of the mark `;`, as design D1 says. Correct the comment at the top of the script. Change the test `a_pose_with_no_space_in_a_page_on_evennia` in `crates/mu-cli/tests/world_input.rs` to the scenario "A pose with no space in a page on Evennia": the lines `p Bob=;'s hat`, `p Bob= ;'s hat`, `p Bob=;s hat` and `p Bob=;`, the four pages on stdout, and an empty stderr. Add `p Bob=hi; bye` and `p Bob=:a;b` to `pages_on_evennia`, as the scenario "Pages on Evennia" says. If the script still refuses the mark `;`, or sends it as `;`, make sure that `a_pose_with_no_space_in_a_page_on_evennia` fails. If the script rewrites each `;` of the text, make sure that `pages_on_evennia` fails. Make sure that `pages_on_evennia`, `a_pose_in_a_whisper_on_evennia` and `a_long_line_on_each_type` still pass. Verify with `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/evennia|each_type/)'`. Covers: Evennia gets the page command it reads
- [x] 1.3 Edit the table of the built-in scripts in `docs/src/content/docs/guides/configuration.md`, as design D3 says. The row of `mux-page` of `evennia` says that it changes the mark `;` to `:`. Make sure that the docs build. Verify with `mise run docs:check`. Covers: Evennia gets the page command it reads

## 2. The live test of Evennia

- [x] 2.1 Edit `EVENNIA` in `crates/mu-server/tests/live_games.rs`, as design D2 says. Add the commands `p admin=;'s mux-page-5` and `w admin=mux-whisper-6` to its commands. Make the refused line the whisper `w admin=:mux-refused-7`, with the reason `Evennia has no pose in a whisper.`. The pose `:mux-pose-8` comes after it. Run the live test of Evennia, and set `shows` of the new command to the form that the game shows. If the script sends `;` as `;`, make sure that the assert of the new command fails. Verify with `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`. Covers: The commands in their TinyMUX form reach each live game; A line that a script refuses reaches no live game
- [ ] 2.2 The live tests of TinyMUX and AresMUSH share the code of the commands and the refused line. Make sure that they still pass. Verify with `mise run test:games`. Covers: The commands in their TinyMUX form reach each live game

## 3. Reviews and the whole check

- [ ] 3.1 Run `/sb:openspec-review evennia-page-pose implementation`, and fix each row that asks for changes. Make sure that the verdict is not changes-requested. Verify with `rg -n '^verdict:' openspec/changes/evennia-page-pose/review.md`. Covers: none
- [ ] 3.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding. Make sure that the report holds no open blocker. Verify with `mise run check`. Covers: none
- [ ] 3.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`. Covers: none

## Workflow follow-up

- Open the pull request with `Closes #417` in its body.
- After the merge, archive the change and run the tracking-audit skill.
