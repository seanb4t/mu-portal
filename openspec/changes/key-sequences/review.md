---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-01T20:01:58+00:00
head: a12532d65a38b311868d890a118591e5ac7f321c
round: 3
next_id: 19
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
| R-16 | verify | blocker | in-change | A default that an earlier layer shadowed comes back when a later layer shadows that layer's binding. Example: global.toml binds "leader f" = "help", and laptop.toml binds "leader f n" = "quit". The server drops "leader f" (it clashes with the later "leader f n"), so the reply holds only "leader f n". with_bindings then removes only the defaults that clash with "leader f n". The defaults "leader f p" and "leader f e" stay bound, so Ctrl+G F P still runs focus-prev. The requirement says the default "leader f p" must not apply, because the later binding "leader f" of global.toml clashes with it. No scenario covers this, and Not covered of design.md does not list it. | specs/client-config/spec.md > Requirement: A key is not both a binding and the start of a sequence — "IF a binding of a later layer clashes in this way with an earlier binding, THEN only the later binding SHALL apply." | Make the client also remove the defaults that clash with each binding the server dropped. For example, the reply could carry the dropped keys, and with_bindings would call unbind_clashes on them before it binds the reply. Then add a client test with the two layers above that checks that Ctrl+G F P does nothing. If the change keeps the present behaviour, list the case in Not covered of design.md and narrow the requirement to match. |  | severity? should-fix 0.82 | wrong-behaviour |
| R-18 | verify | blocker | in-change | the requirement 'A sequence waits for its next key' is PARTIAL: The code produces each THEN, but the only test of the scenario A sequence of a layer binds two steps where the scenario binds three, and does not assert the empty editor (ver-1). No test runs a middle step of a sequence that starts with a chord. | review > requirement — "A sequence waits for its next key" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-17 | verify | should-fix | in-change | The scenario A sequence of a layer binds the three-step `ctrl+o w n` and asserts that the editor is empty. Its only test binds the two-step `ctrl+o w` and checks only the focus. So no test runs a middle step of a sequence that starts with a chord, and no test of such a sequence checks that its keys stay out of the editor. A fault in the Wait path after a chord first step passes every test. | specs/key-sequences/spec.md > Scenario: A sequence of a layer — "**GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o w n" = "focus-next"`" | Bind `"ctrl+o w n" = "focus-next"` in a_sequence_of_a_layer, send `\\x0fwn`, and after the focus moves assert that the editor of alpha/aria is empty (the editor_holds helper or the rows of the editor). |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cecda50f218134e6a54084e3d0492525869232e2 | 2ca4eac3e66d5b066231e9cd4e9765cadc84633941979a44671ab6b0c98504e5 | 90762b0ef210 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e6936d694dc548d3a4f49645d539cf31638f94a8 | cae947d7f09a0f0d04215687d8885e1ed3959dedf5b6811cfbf06b81c2a7758f | 034962739ab8 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | a12532d65a38b311868d890a118591e5ac7f321c | fee46e977346af9122bee2edec178c53720c4c363f549135cbb44f0013d83e1d | 034962739ab8 | changes-requested | 3 | 0 | 0 | 15 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A key of the keys table can be a key sequence | MET | crates/mu-config/src/key.rs:283 — "pub fn parse(text: &str) -> Result<Self, KeyNameError> {"; crates/mu-server/src/store.rs:401 — ".map(\|((name, _), value)\| (name.to_string(), value.clone()))"; crates/mu-tui/src/keymap.rs:519 — "Binding::None => keymap.sequences.retain(\|(each, _)\| each != sequence),"; crates/mu-cli/tests/config_store.rs:1680 — ""\\"ctrl+shift+o w\\" = \\"focus-next\\" # clients/global.toml""; crates/mu-cli/tests/client.rs:4368 — "keys_type("\\"leader f n\\" = \\"none\\"", b"\\x07fnx", "x").await;"; crates/mu-tui/tests/keymap.rs:579 — "&& !after_f.contains(&step("n"))" |  | 3 |
| A bad key sequence makes its layer bad | MET | crates/mu-config/src/key.rs:303 — "if words.len() > SEQUENCE_MAX {"; crates/mu-config/src/layer.rs:392 — "if is_sequence && context != KeyContext::Panes {"; crates/mu-config/src/layer.rs:422 — "if is_sequence && entry.name == LEADER_ENTRY {"; crates/mu-config/tests/keys.rs:594 — ""ctrl+shift+o w and shift+ctrl+o w name the same key".to_owned()"; crates/mu-cli/tests/config_store.rs:1691 — "has_line(&output, "\\"ctrl+o a b c\\" = \\"quit\\" # clients/global.toml")"; crates/mu-cli/tests/config_store.rs:1703 — "&["clients/global.toml", "ctrl+o a b c d"]," |  | 3 |
| A key is not both a binding and the start of a sequence | MET | crates/mu-config/src/key.rs:360 — "short.0.len() < long.0.len() && long.0.starts_with(&short.0)"; crates/mu-config/src/layer.rs:408 — ""{} and {key} clash: a key cannot run an entry and start a sequence","; crates/mu-server/src/store.rs:666 — "drop_clashes(&mut keys, &places, &mut sources);"; crates/mu-tui/src/keymap.rs:516 — "keymap.unbind_clashes(sequence);"; crates/mu-cli/tests/config_store.rs:1760 — "&["clients/global.toml", "ctrl+o and ctrl+o w clash"],"; crates/mu-cli/tests/config_store.rs:1789 — ") && !text.contains("ctrl+o w")"; crates/mu-cli/tests/client.rs:4377 — ".wait_top("the focus", \|top\| top.contains("[gamma/gil]"))"; crates/mu-tui/tests/keymap.rs:489 — "(texts, keymap.keys_of(named("leader")))," |  | 3 |
| The guide lists the default keys of each context | MET | docs/src/content/docs/guides/client.md:479 — "\| `ctrl+g` \| `leader` \|"; docs/src/content/docs/guides/client.md:486 — "\| `leader l n` \| `layout-next` \|"; crates/mu-tui/tests/keymap.rs:341 — "let sequence = KeySequence::parse(cells[0]).unwrap_or_else(\|error\| panic!("{error}"));"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");" |  | 3 |
| The statusline shows the next keys of a waiting sequence | MET | crates/mu-tui/src/statusline.rs:81 — "if !model.waiting.is_empty() {"; crates/mu-tui/src/statusline.rs:83 — "let cut = profile.cut(&text, width, false).0.len();"; crates/mu-tui/src/statusline.rs:136 — "Some(group) if entries.iter().all(\|entry\| entry.entry().group == group) => {"; crates/mu-tui/src/statusline.rs:145 — "format!("{}: {}", words.join(" "), next.join("  "))"; crates/mu-tui/src/keymap.rs:300 — "let ends = steps.len() == place + 1;"; crates/mu-tui/tests/app.rs:6342 — ""leader: f Focus  w Worlds  p Panes  l Layouts  s Scroll  h help  c commands""; crates/mu-tui/tests/app.rs:6352 — ""leader l: n layout-next  l layout-list  p layout-plan  a arrange""; crates/mu-tui/tests/app.rs:6368 — "mu_tui::statusline::row(&app, 200).ends_with("  x more"),"; crates/mu-tui/tests/app.rs:6381 — "assert!(waiting != before && statusline(&app) == before, "{waiting}");" |  | 3 |
| The keys of an entry show its key sequences | MET | crates/mu-tui/src/entry_view.rs:163 — "chords"; crates/mu-tui/src/entry_view.rs:158 — ".map(\|sequence\| Some(sequence_text(sequence, &leader)));"; crates/mu-tui/src/entry_view.rs:856 — ".unwrap_or_else(\|\| LEADER.to_owned())"; crates/mu-tui/src/entry_view.rs:870 — ".join(" ")"; crates/mu-tui/tests/app.rs:6388 — "assert!(help_has(&app, "ctrl+n, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:6403 — ""ctrl+o l n""; crates/mu-tui/tests/app.rs:6417 — "assert!(help_after(&[("ctrl+g", "none")], "leader l n"));" |  | 3 |
| The entry leader starts a leader sequence | MET | crates/mu-tui/src/registry.rs:727 — "\|_\| Action::Leader,"; crates/mu-tui/src/update.rs:1449 — "model.waiting = vec![mu_config::Step::Leader];"; crates/mu-tui/src/keymap.rs:694 — "keymap.bind(Self::leader_chord(), EntryId::of("leader"));"; crates/mu-config/src/entries.rs:254 — "plain("leader"),"; crates/mu-cli/tests/client.rs:4310 — "key_gives_focus(TWO_WORLDS, "", b"\\x07fn", "beta/bryn").await;"; crates/mu-cli/tests/client.rs:4361 — "async fn a_removed_leader_starts_no_sequence() {"; crates/mu-tui/tests/app.rs:6178 — "let waits = app.modal().is_none() && app.waiting() == [mu_config::Step::Leader];" |  | 3 |
| A sequence waits for its next key | PARTIAL | crates/mu-tui/src/keymap.rs:258 — "let found = self.next_step(waiting, exact).or_else(\|\| {"; crates/mu-tui/src/update.rs:665 — "model.waiting.push(step);"; crates/mu-tui/tests/app.rs:6187 — "press_all(&mut app, &[ctrl_g(), shift_f, letter('n')]);"; crates/mu-tui/tests/app.rs:6196 — "update(&mut app, Msg::Clock(3_600_000));"; crates/mu-cli/tests/client.rs:4328 — ""\\"ctrl+o w\\" = \\"focus-next\\""," | The code produces each THEN, but the only test of the scenario A sequence of a layer binds two steps where the scenario binds three, and does not assert the empty editor (ver-1). No test runs a middle step of a sequence that starts with a chord. | 3 |
| A key that is not a next key ends the sequence | MET | crates/mu-tui/src/update.rs:673 — "Next::Stop if !model.waiting.is_empty() => {"; crates/mu-tui/tests/app.rs:6209 — "(alert, waiting, aria_input(&app)),"; crates/mu-tui/tests/app.rs:6227 — "(String::new(), true, "[alpha/aria] beta/bryn".to_owned()),"; crates/mu-tui/tests/app.rs:6236 — "press_all(&mut app, &[ctrl_g(), ctrl('c')]);" |  | 3 |
| Other input ends a waiting sequence | MET | crates/mu-tui/src/update.rs:614 — "model.waiting.clear();"; crates/mu-tui/src/update.rs:915 — "if step.is_some() \|\| matches!(mouse.kind, MouseEventKind::Down(_)) {"; crates/mu-tui/src/config.rs:65 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6251 — "(true, "n".to_owned(), "[alpha/aria] beta/bryn".to_owned())"; crates/mu-tui/tests/app.rs:6269 — "left(&mut app, MouseEventKind::Moved, 10, 10);"; crates/mu-tui/tests/app.rs:6285 — "("n".to_owned(), "[alpha/aria] beta/bryn".to_owned())"; crates/mu-tui/tests/app.rs:6261 — "assert_eq!(top(&mut app).replace('*', ""), "alpha/aria [beta/bryn]");" |  | 3 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:571 — "pub const DEFAULT_SEQUENCES: [(&'static str, &'static str); 14] = ["; docs/src/content/docs/guides/client.md:480 — "\| `leader f n` \| `focus-next` \|"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");"; crates/mu-tui/tests/app.rs:6324 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/arrange.rs:815 — "assert!(app.arranges());"; crates/mu-tui/tests/app.rs:6331 — "let moved = top(&mut app) == "alpha/aria [beta/bryn]";" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A sequence in a layer | crates/mu-cli/tests/config_store.rs: the_source_of_a_sequence | covered | pass | 3 |
| The canonical name of a sequence | crates/mu-cli/tests/config_store.rs: the_canonical_name_of_a_sequence | covered | pass | 3 |
| None removes a default sequence | crates/mu-cli/tests/client.rs: none_removes_a_default_sequence | covered | pass | 3 |
| Too many steps | crates/mu-cli/tests/config_store.rs: too_many_steps | covered | pass | 3 |
| Two names of one sequence | crates/mu-cli/tests/config_store.rs: two_names_of_one_sequence | covered | pass | 3 |
| Four steps are a sequence | crates/mu-cli/tests/config_store.rs: four_steps_are_a_sequence | covered | pass | 3 |
| The leader after the first step | crates/mu-cli/tests/config_store.rs: the_leader_after_the_first_step | covered | pass | 3 |
| Esc as a later step | crates/mu-cli/tests/config_store.rs: esc_as_a_later_step | covered | pass | 3 |
| A wheel step in a sequence | crates/mu-cli/tests/config_store.rs: a_wheel_step_in_a_sequence | covered | pass | 3 |
| A sequence that binds the leader | crates/mu-cli/tests/config_store.rs: a_sequence_that_binds_the_leader | covered | pass | 3 |
| A sequence in the modal table | crates/mu-cli/tests/config_store.rs: a_sequence_in_the_modal_table | covered | pass | 3 |
| A bad step | crates/mu-cli/tests/config_store.rs: a_bad_step_in_a_sequence | covered | pass | 3 |
| A clash in one layer | crates/mu-cli/tests/config_store.rs: a_clash_in_one_layer | covered | pass | 3 |
| A later layer replaces a clashing sequence | crates/mu-cli/tests/config_store.rs: a_later_layer_replaces_a_clashing_sequence | covered | pass | 3 |
| A layer replaces a clashing default | crates/mu-cli/tests/client.rs: a_layer_replaces_a_clashing_default | covered | pass | 3 |
| A sequence on the leader key replaces the default leader | crates/mu-cli/tests/client.rs: a_sequence_on_the_leader_key; crates/mu-tui/tests/keymap.rs: a_layer_drops_a_clashing_default | covered | pass | 3 |
| The arrange table of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The wheel rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The sequence rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 3 |
| The hint after the leader | crates/mu-tui/tests/app.rs: the_hint_after_the_leader | covered | pass | 3 |
| The hint after a group | crates/mu-tui/tests/app.rs: the_hint_after_a_group | covered | pass | 3 |
| A group of more than one kind | crates/mu-tui/tests/app.rs: a_group_of_more_than_one_kind | covered | pass | 3 |
| The segments come back | crates/mu-tui/tests/app.rs: the_segments_come_back | covered | pass | 3 |
| A default sequence | crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 3 |
| A sequence follows the leader key | crates/mu-tui/tests/app.rs: a_sequence_follows_the_leader_key | covered | pass | 3 |
| A sequence with no leader key | crates/mu-tui/tests/app.rs: a_sequence_with_no_leader_key | covered | pass | 3 |
| The default leader | crates/mu-cli/tests/client.rs: the_default_leader_focuses_the_next_world | covered | pass | 3 |
| A layer moves the leader | crates/mu-cli/tests/client.rs: a_layer_moves_the_leader | covered | pass | 3 |
| A removed leader starts no sequence | crates/mu-cli/tests/client.rs: a_removed_leader_starts_no_sequence | covered | pass | 3 |
| The leader from the palette | crates/mu-tui/tests/app.rs: the_leader_from_the_palette | covered | pass | 3 |
| A sequence of a layer | crates/mu-cli/tests/client.rs: a_sequence_of_a_layer | partial | pass | 3 |
| A later step with a modifier | crates/mu-tui/tests/app.rs: a_later_step_with_a_modifier | covered | pass | 3 |
| No timeout | crates/mu-tui/tests/app.rs: a_sequence_has_no_timeout | covered | pass | 3 |
| Esc ends the sequence and keeps the alert | crates/mu-tui/tests/app.rs: esc_ends_the_sequence_and_keeps_the_alert | covered | pass | 3 |
| A wrong key does nothing | crates/mu-tui/tests/app.rs: a_wrong_key_does_nothing | covered | pass | 3 |
| Ctrl+C ends the sequence and does not quit | crates/mu-tui/tests/app.rs: ctrl_c_ends_the_sequence | covered | pass | 3 |
| A paste ends the sequence | crates/mu-tui/tests/app.rs: a_paste_ends_the_sequence | covered | pass | 3 |
| A mouse move does not end the sequence | crates/mu-tui/tests/app.rs: a_mouse_move_keeps_the_sequence | covered | pass | 3 |
| A click ends the sequence | crates/mu-tui/tests/app.rs: a_click_ends_the_sequence | covered | pass | 3 |
| Output does not end the sequence | crates/mu-tui/tests/app.rs: output_does_not_end_the_sequence | covered | pass | 3 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 3 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 3 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `rg -n 'termina' openspec/changes/key-sequences/design.md`
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(/read_back|bad_key_sequences|four_steps/)'`
- exit 0: `cargo nextest run -p mu-config --test keys --locked`
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(/clash/)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/sequence|steps|leader|esc_as|clash/)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/hint|more_than_one_kind|segments_come_back/)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(/sequence|the_keys_of/)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_guide_lists_every_default_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(/leader|sequence|clashing/)'`
- exit 0: `rg -n 'leader' docs/src/content/docs/guides/client.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_moves_the_leader)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layer_replaces_a_clashing_default)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_removed_leader_starts_no_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_sequence_of_a_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_sequence_on_the_leader_key)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=none_removes_a_default_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_default_leader_focuses_the_next_world)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_bad_step_in_a_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_clash_in_one_layer)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_later_layer_replaces_a_clashing_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_sequence_in_the_modal_table)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_sequence_that_binds_the_leader)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_wheel_step_in_a_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=esc_as_a_later_step)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=four_steps_are_a_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_canonical_name_of_a_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_leader_after_the_first_step)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_source_of_a_sequence)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=too_many_steps)'`
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=two_names_of_one_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_click_ends_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_group_of_more_than_one_kind)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_later_step_with_a_modifier)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_mouse_move_keeps_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_paste_ends_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_follows_the_leader_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_has_no_timeout)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_with_no_leader_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_wrong_key_does_nothing)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=ctrl_c_ends_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=each_default_chord_still_works)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=esc_ends_the_sequence_and_keeps_the_alert)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=output_does_not_end_the_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_help_lists_a_default_sequence)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_after_a_group)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_after_the_leader)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_from_the_palette)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_leader_opens_the_help)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_segments_come_back)'`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=the_leader_starts_arrange_mode)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=a_layer_drops_a_clashing_default)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=the_guide_lists_every_default_key)'`

## Dropped

None.

## Lens notes

- verify: Task 13 (4.3) is open. Its only step is this review, so it is not an open-task finding.
- verify: verification-runs.txt records 13 runs and 0 failures, and covers each verify command of tasks 1.1 to 4.2.
- verify: Prior rows R-1, R-5 (none on a sequence), R-6 (clash notice names both keys), R-7 (two names of one sequence), R-8 (four steps) and R-9/R-10 (one clashes_with, one Step) are fixed at head. none_removes_a_sequence, a_clash_in_one_layer, two_names_of_one_sequence_in_one_layer, four_steps_are_a_sequence and the code back this.
- verify: crates/mu-cli/tests/client.rs: a_sequence_on_the_leader_key would also pass if the default ctrl+g = leader stayed, because a chord that starts a sequence of the layer waits first. The unit test a_layer_drops_a_clashing_default in crates/mu-tui/tests/keymap.rs checks that keys_of(leader) is empty, so the requirement still has a test that can fail.
- verify: crates/mu-server/src/store.rs lines 372-373: the doc comment of canonical_keys now sits above drop_clashes. So drop_clashes has two doc paragraphs, and canonical_keys has none.
- verify: The reason for a sequence outside [keys] reads 'only the table keys takes one', while D1 of design.md writes 'only keys takes one'. The tests and the spec ask only for the key and the file, so this note asks for no change.
- verify: Task 4.3 (the implementation review) is open; it is the review itself, so it is no open-task finding.
- verify: The rule that the hint is cut at the end of the row is done by profile.cut in statusline::cells; Not covered of design.md lists the long hint, so it has no test and no finding.
- verify: help_has (crates/mu-tui/tests/app.rs:1675) passes when any help row holds the text, not only the row that the scenario names. The row of focus-next is pinned by the join with ctrl+n in the_help_lists_a_default_sequence, and the mapping of leader l n to layout-next by the_hint_after_a_group, so a wrong row would fail one of them.
- verify: The scenarios A sequence follows the leader key and A sequence with no leader key name mu client and a server. Their tests run the model in process and feed the layer through apply_config (crates/mu-tui/tests/support/mod.rs:40), the same path as a server reply. The built client reads a help row of focus-next in crates/mu-cli/tests/client.rs:4393.
- verify: Task 4.3 is open. Its only step is this review, so it gets no open-task finding.
- verify: Verification runs 7 and 9 (cargo nextest run -p mu-tui --locked, and the sequence and the_keys_of filter of app.rs) exited 0.
- verify: Task 4.3 is open, and its only step is this review, so it is no open-task finding.
- verify: The default sequences of Keymap::default match the list of the requirement and the rows of the guide, which the_guide_lists_every_default_key compares in both directions.
- verify: The Not covered item on the quit that waits for a second press holds: run_entry clears the quit arm for each action other than quit, so the leader key already cancels it before a key is dropped.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"and `\\"none\\"` SHALL remove the default sequence of that name"] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.69 | The requirement says that `none` removes a default sequence. D1 and D3 of its row do not say what `none` does on a sequence, and neither does D4. Today with_bindings binds `none` to `ignore` in the panes. If a sequence follows that pattern, `leader f n` stays bound to `ignore`, and the hint and the help list it. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D6: The hint in the statusline"],"then each next step with its entry name or group name, two spaces between them."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.75 | D6, the one decision of the statusline row, shows a group name for a step that goes on. It does not give the word `more` for entries of more than one group, which the requirement asks for. So the scenario A group of more than one kind has no decision that produces it. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The wait in the model and in update"],"`on_mouse`, `on_paste` and `apply_config` clear `waiting` first."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | pap-1: D5 clears the wait at the top of on_mouse, and the client asks the terminal for each mouse move with no button. So a move of the mouse ends a waiting sequence, and the next key then goes to the editor. The ask ends a wait only on a key, a click, a wheel step or a paste.; ped-1: D5 clears the wait at the top of on_mouse, and the client reports each mouse move, so moving the mouse ends a waiting sequence. No task tests a move, a click or a wheel step during a wait. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","Impact"],"It quotes a key with a space, so `mu config show` prints `keys.\\"leader l n\\"`."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The proposal says config_verb quotes a key with a space, so `mu config show` prints `keys."leader l n"`. But render writes each binding under a `[keys]` header as a TOML string, such as `"leader l n" = "layout-next"`. The quoting through toml_edit (key_part) serves only world-layouts. So the literal THEN `keys."ctrl+shift+o w"` never shows on stdout. Task 1.1 also reads toml_edit for the wrong path. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/keymap.rs",396] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The keymap binds a `none` chord to `ignore`. If a `none` sequence follows that pattern, it stays in the sequences, the hint and the help. The planned tests pass either way, because they only check that the entry does not run. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A key is not both a binding and the start of a sequence"],"The notice SHALL name the file and both bindings."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The clash notice must name both bindings. `one_notice` checks each text with `contains`, and `ctrl+o` is a substring of `ctrl+o w`, so a notice that names only `ctrl+o w` passes `a_clash_in_one_layer`. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A bad key sequence makes its layer bad"],"A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | Two texts of one sequence in one layer, such as `shift+ctrl+o w` and `ctrl+shift+o w`, must make the layer bad. No task tests this. Without the check, `canonical_keys` collects both into one map key and one binding is lost with no notice. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"A sequence SHALL be two to four steps with one space between them."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The limit is four steps. The plan tests five steps as bad, but no task asserts that four steps are good. The strategy of the property test is not stated, so an off-by-one limit that refuses four steps would pass every named test. |
| R-9 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"If the steps of one key are the first steps of another key, the two keys clash."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? suggestion 0.69 | The clash rule (steps of one key are a prefix of another key) is planned in check_keys, in drop_shadowed and in Keymap::with_bindings, with no shared predicate named. |
| R-10 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"A `Step` is `Leader` or `Key(KeyName)`."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | Two types named Step are planned: mu-config Step (Leader or Key(KeyName)) and the keymap Step (Chord or Leader). They hold one idea and differ in the key type. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["clarify.md","Q3: Which default bindings go under the leader in this change?"],"The entries that have no default key and need no argument, and also second keys for some entries that already have a key"] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.70 | Clarify Q3 asks for a sequence for each entry with no default key that needs no argument. `layout-here` has no key, and its argument is optional, but the default sequences leave it out, and no artifact gives a reason. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"The guide warns about it, as it does for `a = \\"undo\\"`."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.79 | Not covered says that the guide warns about a printable first step, as it does for `a = "undo"`. The part on `[keys]` of the client guide holds no such warning. Only the modal table and arrange mode warn about a bound letter. |
| R-13 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-tui/src/config.rs",60] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | scope? beyond-scope 0.60; severity? should-fix 0.76 | `apply_config` returns early on a reply with an unchanged revision. The client asks again after any change of the store hash. If the wait is cleared before that check, an unchanged reply ends a wait. No scenario or test covers a configuration reply during a wait. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D3: The later layer wins a clash"],"`Keymap::with_bindings` removes each default binding that clashes with a binding of the reply before it binds it."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | After `Keymap::with_bindings`, no two bindings of the panes may clash, or `next` has two answers. The domain is any set of reply bindings over the defaults, which is unbounded. Task 3.1 plans only example tests. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The help shows a sequence"],"The word `leader` shows as the first chord bound to `leader` in the keymap of the panes, or as `leader` with no such chord."] | resolved | resolved in round 3 from fixed e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.85 | If a layer binds `leader` only to a wheel step, D7 shows the word as `leader`, because it looks for a chord. The spec shows the first key that runs `leader`, and a wheel name is a key name. No scenario covers this, and Not covered does not list it. |
| R-16 | 3 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A key is not both a binding and the start of a sequence"],"IF a binding of a later layer clashes in this way with an earlier binding, THEN only the later binding SHALL apply."] | fixed | 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  | severity? should-fix 0.82 | A default that an earlier layer shadowed comes back when a later layer shadows that layer's binding. Example: global.toml binds "leader f" = "help", and laptop.toml binds "leader f n" = "quit". The server drops "leader f" (it clashes with the later "leader f n"), so the reply holds only "leader f n". with_bindings then removes only the defaults that clash with "leader f n". The defaults "leader f p" and "leader f e" stay bound, so Ctrl+G F P still runs focus-prev. The requirement says the default "leader f p" must not apply, because the later binding "leader f" of global.toml clashes with it. No scenario covers this, and Not covered of design.md does not list it. |
| R-17 | 3 | 3 | should-fix | in-change | false-test | ["artifact",["specs/key-sequences/spec.md","Scenario: A sequence of a layer"],"**GIVEN** `clients/global.toml` holds `[keys]` with `\\"ctrl+o w n\\" = \\"focus-next\\"`"] | fixed | 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  |  | The scenario A sequence of a layer binds the three-step `ctrl+o w n` and asserts that the editor is empty. Its only test binds the two-step `ctrl+o w` and checks only the focus. So no test runs a middle step of a sequence that starts with a chord, and no test of such a sequence checks that its keys stay out of the editor. A fault in the Wait path after a chord first step passes every test. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A sequence waits for its next key"] | fixed | 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  |  | the requirement 'A sequence waits for its next key' is PARTIAL: The code produces each THEN, but the only test of the scenario A sequence of a layer binds two steps where the scenario binds three, and does not assert the empty editor (ver-1). No test runs a middle step of a sequence that starts with a chord. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | aea64982f12fe8025059c289edb764e45c844e64 |
| crates/mu-cli/tests/config_store.rs | 25ca08c26d788c033cb4773aab1d550a169a2b97 |
| crates/mu-config/src/entries.rs | 4057a7872870f9a2860087998572312e7260fd75 |
| crates/mu-config/src/key.rs | 7fa58dd0406f5c807644638ccf192c5cd5801684 |
| crates/mu-config/src/layer.rs | f1f3195e0c142e5dd0c77e902b8e477caadb78dc |
| crates/mu-config/src/lib.rs | 8ea2c511b4c6cbe4f9f0c86b7fad6febf05e7572 |
| crates/mu-config/tests/keys.proptest-regressions | 688801a68321f4405e93e05216340e83a965f95d |
| crates/mu-config/tests/keys.rs | 9a0f109ad8c5bcb1edd92852f11c816a07b05459 |
| crates/mu-server/src/store.rs | bbe5cc0578bf0448bf3cb3b0866148565a5ff20f |
| crates/mu-tui/src/config.rs | b39884a6500c2b520b58de9e6c16dd5af2cfa2fa |
| crates/mu-tui/src/entry_view.rs | 1529450baac5ef05b93cc6a5d8b9a14ea7110721 |
| crates/mu-tui/src/keymap.rs | 35ab05858082c564b8d87baf237d11f0dbb6895f |
| crates/mu-tui/src/lib.rs | 71a138f890335facff8de95d95cefedc79e3fca4 |
| crates/mu-tui/src/model.rs | 683f1e81685674ca8738c56e49e5f90492220cdb |
| crates/mu-tui/src/registry.rs | 7ca5fbee1f2bc125c367861edd1d010ebe4251ae |
| crates/mu-tui/src/statusline.rs | d14bcf0e57101302c5e9e2440a760803f7f818ba |
| crates/mu-tui/src/update.rs | 497352fce6c2407401023eb9390ddd1a6b1e1641 |
| crates/mu-tui/tests/app.rs | 8693d9a8839efb3d81933b12a85b38e6f14554a5 |
| crates/mu-tui/tests/arrange.rs | e241e8e1076a2b9844d16bf18c56758d27fc79b1 |
| crates/mu-tui/tests/keymap.rs | fa0cb370c0d9200bb0ee9d31965ddca6e3196e4a |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | e38299b2cdb764cd332f43e9c7eaff4b400d242d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | d2d10b2618d568ef45208c02f0710da825a6a6e4 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_page.snap | 58e01a0fe3351a89ec54f1c305bfa51e77e7cb3d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | d0493c1c5bdecb989425037329d4d4700a3928d1 |
| crates/mu-tui/tests/update.rs | 41e291321e935ea129a1d918d3048c06d88d03f0 |
| docs/src/content/docs/guides/client.md | 78474eb63d6a8820818e099cff441ca8f2464340 |
| openspec/changes/key-sequences/.openspec.yaml | 08d6635f321ebdfff7d5e612a0e1ccf6c1b50e77 |
| openspec/changes/key-sequences/clarify.md | aa23ffd67d760ddc58bdf5fde839d6a0719d7b1c |
| openspec/changes/key-sequences/design.md | 4aa27addd3ca0f4d71675eb165343685adeb7e7b |
| openspec/changes/key-sequences/proposal.md | 9b3ea0fcd5fecddd227cc096660cbc8d7dc70290 |
| openspec/changes/key-sequences/specs/client-config/spec.md | 8e44637014b91ce22afd7322e430c06f729579fb |
| openspec/changes/key-sequences/specs/client-statusline/spec.md | 5669562ab86c4cc828c07e46dffd74b383e7d0df |
| openspec/changes/key-sequences/specs/entry-view/spec.md | 7d0e33e92064cecbaef4bbeb6fb97cf7bbcd4b56 |
| openspec/changes/key-sequences/specs/key-sequences/spec.md | 7d981fc1800aff7c47cf1f442d809523621a0735 |
| openspec/changes/key-sequences/tasks.md | sha256:80f9bb617c39e5b3180067970bc550079c83360777938623eb5540069978a2b1 |
| openspec/review.json | absent |

## Plan review (2026-12-01)

Verdict approve at head e6936d694dc548d3a4f49645d539cf31638f94a8.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
