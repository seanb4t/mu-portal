---
verdict: approve
phase: implementation
reviewed_at: 2026-12-01T20:47:23+00:00
head: ade3797d1fe8e7d0b9b824f2a08803e795907682
round: 6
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
| 4 | implementation | retry | 6dbf63872be1e47fda0b3b3c439551381d208903 | 8557219cbb2f088efc9ee0a0c0710750d40590b579ecf6b474b29301bea032cf | 034962739ab8 | approve | 0 | 0 | 0 | 3 |  |
| 5 | implementation | pass | 0efd4e6fe54383f05f376062649f14ac6338d99a | 84ca00609c23fdf39aa2acebf4544b9140ee60364d7f433f593a12d293769f96 | 034962739ab8 | approve | 0 | 0 | 0 | 0 |  |
| 6 | implementation | pass | ade3797d1fe8e7d0b9b824f2a08803e795907682 | 84ca00609c23fdf39aa2acebf4544b9140ee60364d7f433f593a12d293769f96 | 034962739ab8 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A key of the keys table can be a key sequence | MET | crates/mu-config/src/key.rs:303 — "if words.len() > SEQUENCE_MAX {"; crates/mu-config/src/key.rs:376 — "f.write_str(" ")?;"; crates/mu-server/src/store.rs:406 — ".map(\|((name, _), value)\| (name.to_string(), value.clone()))"; crates/mu-tui/src/keymap.rs:528 — "Binding::None => keymap.sequences.retain(\|(each, _)\| each != sequence),"; crates/mu-cli/tests/config_store.rs:1666 — ""\\"leader x n\\" = \\"layout-next\\" # clients/devices/laptop.toml""; crates/mu-cli/tests/config_store.rs:1680 — ""\\"ctrl+shift+o w\\" = \\"focus-next\\" # clients/global.toml""; crates/mu-cli/tests/client.rs:4368 — "keys_type("\\"leader f n\\" = \\"none\\"", b"\\x07fnx", "x").await;"; crates/mu-tui/tests/keymap.rs:579 — "&& !after_f.contains(&step("n"))"; crates/mu-config/tests/keys.rs:450 — "prop_assert_eq!(KeySequence::parse(&written).ok(), Some(parsed));" |  | 6 |
| A bad key sequence makes its layer bad | MET | crates/mu-config/src/key.rs:312 — ""leader can only be the first key of a sequence".to_owned(),"; crates/mu-config/src/key.rs:326 — "if place > 0 && name.key == Key::Esc {"; crates/mu-config/src/layer.rs:392 — "if is_sequence && context != KeyContext::Panes {"; crates/mu-config/src/layer.rs:422 — "if is_sequence && entry.name == LEADER_ENTRY {"; crates/mu-config/src/layer.rs:399 — ""{} and {key} name the same key","; crates/mu-config/tests/keys.rs:479 — "assert!(error.reason.starts_with(step), "{text}: {}", error.reason);"; crates/mu-config/tests/keys.rs:594 — ""ctrl+shift+o w and shift+ctrl+o w name the same key".to_owned()"; crates/mu-cli/tests/config_store.rs:1703 — "&["clients/global.toml", "ctrl+o a b c d"],"; crates/mu-cli/tests/config_store.rs:1691 — "has_line(&output, "\\"ctrl+o a b c\\" = \\"quit\\" # clients/global.toml")" |  | 6 |
| A key is not both a binding and the start of a sequence | MET | crates/mu-config/src/key.rs:360 — "short.0.len() < long.0.len() && long.0.starts_with(&short.0)"; crates/mu-config/src/layer.rs:408 — ""{} and {key} clash: a key cannot run an entry and start a sequence","; crates/mu-config/src/layer.rs:473 — "sequence.clashes_with(other_sequence) && place_of(other) > place_of(key)"; crates/mu-server/src/store.rs:671 — "let shadowed_keys = drop_clashes(&mut keys, &places, &mut sources);"; crates/mu-tui/src/keymap.rs:521 — "for sequence in shadowed {"; crates/mu-config/tests/keys.rs:558 — "format!("ctrl+o and ctrl+o w clash: {clash}")"; crates/mu-cli/tests/config_store.rs:1789 — ") && !text.contains("ctrl+o w")"; crates/mu-cli/tests/client.rs:4377 — ".wait_top("the focus", \|top\| top.contains("[gamma/gil]"))"; crates/mu-cli/tests/client.rs:4340 — "b"\\x07x","; crates/mu-cli/tests/client.rs:4409 — "client.send(b"\\x07fpx");" |  | 6 |
| The guide lists the default keys of each context | MET | docs/src/content/docs/guides/client.md:479 — "\| `ctrl+g` \| `leader` \|"; docs/src/content/docs/guides/client.md:486 — "\| `leader l n` \| `layout-next` \|"; docs/src/content/docs/guides/client.md:494 — "\| `wheel-up` \| `scroll-up` \|"; docs/src/content/docs/guides/client.md:536 — "\| `a` \| `arrange-pick-1` \|"; crates/mu-tui/tests/keymap.rs:341 — "let sequence = KeySequence::parse(cells[0]).unwrap_or_else(\|error\| panic!("{error}"));"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");" |  | 6 |
| The statusline shows the next keys of a waiting sequence | MET | crates/mu-tui/src/statusline.rs:81 — "if !model.waiting.is_empty() {"; crates/mu-tui/src/statusline.rs:83 — "let cut = profile.cut(&text, width, false).0.len();"; crates/mu-tui/src/statusline.rs:139 — "_ => "more","; crates/mu-tui/src/statusline.rs:145 — "format!("{}: {}", words.join(" "), next.join("  "))"; crates/mu-tui/src/keymap.rs:305 — "None if ends => hint.push((step, Hint::Entry(*entry))),"; crates/mu-tui/tests/app.rs:6343 — ""leader: f Focus  w Worlds  p Panes  l Layouts  s Scroll  h help  c commands""; crates/mu-tui/tests/app.rs:6353 — ""leader l: n layout-next  l layout-list  p layout-plan  a arrange""; crates/mu-tui/tests/app.rs:6369 — "mu_tui::statusline::row(&app, 200).ends_with("  x more"),"; crates/mu-tui/tests/app.rs:6382 — "assert!(waiting != before && statusline(&app) == before, "{waiting}");" |  | 6 |
| The keys of an entry show its key sequences | MET | crates/mu-tui/src/entry_view.rs:155 — "let sequences = keymap"; crates/mu-tui/src/entry_view.rs:164 — ".chain(sequences)"; crates/mu-tui/src/entry_view.rs:856 — ".unwrap_or_else(\|\| LEADER.to_owned())"; crates/mu-tui/src/entry_view.rs:866 — "Step::Leader => leader.to_owned(),"; crates/mu-tui/src/keymap.rs:547 — "Binding::None => keymap.bind(chord, EntryId::of("ignore")),"; crates/mu-tui/tests/app.rs:6389 — "assert!(help_has(&app, "ctrl+n, ctrl+g f n"));"; crates/mu-tui/tests/app.rs:6403 — "&[("ctrl+o", "leader"), ("ctrl+g", "none")],"; crates/mu-tui/tests/app.rs:6418 — "assert!(help_after(&[("ctrl+g", "none")], "leader l n"));" |  | 6 |
| The entry leader starts a leader sequence | MET | crates/mu-tui/src/update.rs:1459 — "model.waiting = vec![mu_config::Step::Leader];"; crates/mu-tui/src/keymap.rs:704 — "keymap.bind(Self::leader_chord(), EntryId::of("leader"));"; crates/mu-config/src/entries.rs:254 — "plain("leader"),"; crates/mu-cli/tests/client.rs:4310 — "key_gives_focus(TWO_WORLDS, "", b"\\x07fn", "beta/bryn").await;"; crates/mu-cli/tests/client.rs:4362 — "keys_type("\\"ctrl+g\\" = \\"none\\"", b"\\x07fn", "fn").await;"; crates/mu-tui/tests/app.rs:6178 — "let waits = app.modal().is_none() && app.waiting() == [mu_config::Step::Leader];" |  | 6 |
| A sequence waits for its next key | MET | crates/mu-tui/src/keymap.rs:260 — "(!waiting.is_empty() && exact != Chord::ctrl('c'))"; crates/mu-tui/src/update.rs:664 — "Next::Wait(step) => {"; crates/mu-cli/tests/client.rs:4332 — "assert_eq!(editor_rows(&client.rows(), 1), [""]);"; crates/mu-tui/tests/app.rs:6196 — "update(&mut app, Msg::Clock(3_600_000));"; crates/mu-tui/tests/keymap.rs:527 — "[Next::Wait(step("f")), Next::Wait(step("f"))]" |  | 6 |
| A key that is not a next key ends the sequence | MET | crates/mu-tui/src/update.rs:674 — "Next::Stop if !model.waiting.is_empty() => {"; crates/mu-tui/tests/app.rs:6208 — "assert_eq!((alert, waiting, app.shows_an_alert()), (true, true, false));"; crates/mu-tui/tests/app.rs:6237 — "(true, true, vec![Effect::Quit])"; crates/mu-tui/tests/app.rs:6224 — "(String::new(), true, "[alpha/aria] beta/bryn".to_owned())," |  | 6 |
| Other input ends a waiting sequence | MET | crates/mu-tui/src/update.rs:925 — "if step.is_some() \|\| matches!(mouse.kind, MouseEventKind::Down(_)) {"; crates/mu-tui/src/update.rs:614 — "model.waiting.clear();"; crates/mu-tui/src/config.rs:66 — "self.waiting.clear();"; crates/mu-tui/tests/app.rs:6273 — "assert_eq!(top(&mut app).replace('*', ""), "alpha/aria [beta/bryn]");"; crates/mu-tui/tests/app.rs:6286 — "("n".to_owned(), "[alpha/aria] beta/bryn".to_owned())"; crates/mu-tui/tests/app.rs:6252 — "(true, "n".to_owned(), "[alpha/aria] beta/bryn".to_owned())" |  | 6 |
| The default sequences of the panes | MET | crates/mu-tui/src/keymap.rs:580 — "pub const DEFAULT_SEQUENCES: [(&'static str, &'static str); 14] = ["; docs/src/content/docs/guides/client.md:489 — "\| `leader l a` \| `arrange` \|"; crates/mu-tui/tests/keymap.rs:390 — "assert!(same_pairs(table, &pairs_of(keymap)), "{table:?}");"; crates/mu-tui/tests/arrange.rs:815 — "assert!(app.arranges());"; crates/mu-tui/tests/app.rs:6325 — "assert!(help_has(&app, "leader"));"; crates/mu-tui/tests/app.rs:6334 — "assert!(moved && help_has(&app, "focus-next"));" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A sequence in a layer | crates/mu-cli/tests/config_store.rs: the_source_of_a_sequence | covered | pass | 6 |
| The canonical name of a sequence | crates/mu-cli/tests/config_store.rs: the_canonical_name_of_a_sequence | covered | pass | 6 |
| None removes a default sequence | crates/mu-cli/tests/client.rs: none_removes_a_default_sequence | covered | pass | 6 |
| Too many steps | crates/mu-cli/tests/config_store.rs: too_many_steps | covered | pass | 6 |
| Two names of one sequence | crates/mu-cli/tests/config_store.rs: two_names_of_one_sequence | covered | pass | 6 |
| Four steps are a sequence | crates/mu-cli/tests/config_store.rs: four_steps_are_a_sequence | covered | pass | 6 |
| The leader after the first step | crates/mu-cli/tests/config_store.rs: the_leader_after_the_first_step | covered | pass | 6 |
| Esc as a later step | crates/mu-cli/tests/config_store.rs: esc_as_a_later_step | covered | pass | 6 |
| A wheel step in a sequence | crates/mu-cli/tests/config_store.rs: a_wheel_step_in_a_sequence | covered | pass | 6 |
| A sequence that binds the leader | crates/mu-cli/tests/config_store.rs: a_sequence_that_binds_the_leader | covered | pass | 6 |
| A sequence in the modal table | crates/mu-cli/tests/config_store.rs: a_sequence_in_the_modal_table | covered | pass | 6 |
| A bad step | crates/mu-cli/tests/config_store.rs: a_bad_step_in_a_sequence | covered | pass | 6 |
| A clash in one layer | crates/mu-cli/tests/config_store.rs: a_clash_in_one_layer | covered | pass | 6 |
| A later layer replaces a clashing sequence | crates/mu-cli/tests/config_store.rs: a_later_layer_replaces_a_clashing_sequence | covered | pass | 6 |
| A layer replaces a clashing default | crates/mu-cli/tests/client.rs: a_layer_replaces_a_clashing_default | covered | pass | 6 |
| A sequence on the leader key replaces the default leader | crates/mu-cli/tests/client.rs: a_sequence_on_the_leader_key | covered | pass | 6 |
| The arrange table of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 6 |
| The wheel rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 6 |
| The sequence rows of the guide | crates/mu-tui/tests/keymap.rs: the_guide_lists_every_default_key | covered | pass | 6 |
| The hint after the leader | crates/mu-tui/tests/app.rs: the_hint_after_the_leader | covered | pass | 6 |
| The hint after a group | crates/mu-tui/tests/app.rs: the_hint_after_a_group | covered | pass | 6 |
| A group of more than one kind | crates/mu-tui/tests/app.rs: a_group_of_more_than_one_kind | covered | pass | 6 |
| The segments come back | crates/mu-tui/tests/app.rs: the_segments_come_back | covered | pass | 6 |
| A default sequence | crates/mu-tui/tests/app.rs: the_help_lists_a_default_sequence | covered | pass | 6 |
| A sequence follows the leader key | crates/mu-tui/tests/app.rs: a_sequence_follows_the_leader_key | covered | pass | 6 |
| A sequence with no leader key | crates/mu-tui/tests/app.rs: a_sequence_with_no_leader_key | covered | pass | 6 |
| The default leader | crates/mu-cli/tests/client.rs: the_default_leader_focuses_the_next_world | covered | pass | 6 |
| A layer moves the leader | crates/mu-cli/tests/client.rs: a_layer_moves_the_leader | covered | pass | 6 |
| A removed leader starts no sequence | crates/mu-cli/tests/client.rs: a_removed_leader_starts_no_sequence | covered | pass | 6 |
| The leader from the palette | crates/mu-tui/tests/app.rs: the_leader_from_the_palette | covered | pass | 6 |
| A sequence of a layer | crates/mu-cli/tests/client.rs: a_sequence_of_a_layer | covered | pass | 6 |
| A later step with a modifier | crates/mu-tui/tests/app.rs: a_later_step_with_a_modifier; crates/mu-tui/tests/keymap.rs: next_falls_back_to_the_plain_key | covered | pass | 6 |
| No timeout | crates/mu-tui/tests/app.rs: a_sequence_has_no_timeout | covered | pass | 6 |
| Esc ends the sequence and keeps the alert | crates/mu-tui/tests/app.rs: esc_ends_the_sequence_and_keeps_the_alert | covered | pass | 6 |
| A wrong key does nothing | crates/mu-tui/tests/app.rs: a_wrong_key_does_nothing | covered | pass | 6 |
| Ctrl+C ends the sequence and does not quit | crates/mu-tui/tests/app.rs: ctrl_c_ends_the_sequence | covered | pass | 6 |
| A paste ends the sequence | crates/mu-tui/tests/app.rs: a_paste_ends_the_sequence | covered | pass | 6 |
| A mouse move does not end the sequence | crates/mu-tui/tests/app.rs: a_mouse_move_keeps_the_sequence | covered | pass | 6 |
| A click ends the sequence | crates/mu-tui/tests/app.rs: a_click_ends_the_sequence | covered | pass | 6 |
| Output does not end the sequence | crates/mu-tui/tests/app.rs: output_does_not_end_the_sequence | covered | pass | 6 |
| The leader opens the help | crates/mu-tui/tests/app.rs: the_leader_opens_the_help | covered | pass | 6 |
| The leader starts arrange mode | crates/mu-tui/tests/arrange.rs: the_leader_starts_arrange_mode | covered | pass | 6 |
| Each default key of an entry still works | crates/mu-tui/tests/app.rs: each_default_chord_still_works | covered | pass | 6 |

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
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=the_reply_names_each_shadowed_key)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=a_shadowed_key_drops_its_clashing_defaults)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_shadowed_binding_keeps_its_defaults_out)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=next_falls_back_to_the_plain_key)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_cancels_the_second_quit)'`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_sequence_that_completes_nothing_types_nothing)'`
- exit 0: `cargo nextest run -p mu-config --test keys --locked -E 'test(=a_clash_in_one_layer)'`
- exit 0: `cargo nextest run -p mu-tui --test keymap --locked -E 'test(=none_removes_a_sequence)'`

## Dropped

None.

## Lens notes

- verify: The refusal of a sequence outside [keys] reads 'only the table keys takes one', where D1 writes 'only keys takes one'. The meaning is the same, and the tests assert the text of the code.
- verify: Invariants I1, I2, I3, I4, I6 and I7 each have their Enforced path and their Test at head. I5 has its test a_wrong_key_does_nothing in crates/mu-tui/tests/app.rs.
- verify: All 63 verification runs passed. Every task of apply.json is done.
- verify: a_group_of_more_than_one_kind feeds the bindings through support::bind_keys (a config reply to apply_config) with leader x a = quit and leader x b = focus-next, where the scenario names a server, clients/global.toml, layout-next and focus-next. The entries still span two groups (Client and Focus), so the assertion ends_with('  x more') checks the THEN.
- verify: The cut of a hint wider than the row has no scenario; Not covered of design.md lists it, so it gets no finding.
- verify: The help tests use help_has, which checks that any row of the help holds the text, not the row of the named entry. The texts are tied to their rows anyway: ctrl+n is the only chord of focus-next, and l n is bound only to layout-next, so no finding.
- verify: The scenarios A sequence follows the leader key and A sequence with no leader key name a server and mu client. Their tests feed the same reply through Model::apply_config with support::bind_keys, the path that the client takes for a server reply. No mu-cli test opens the help.
- verify: a_sequence_with_a_wheel_leader covers the wheel-step fallback of the word leader in D7. It ran in the passed run with the filter test(/sequence\|the_keys_of/).
- verify: Order: the code puts sequences after the chords and before the wheel steps, as D7 says. The requirement separates a single key from a wheel step in its own leader sentence, so after its single keys reads as after the chords.
- verify: the_leader_starts_arrange_mode asserts app.arranges() rather than the `enter save` last row of its THEN. arrange.rs line 138 already ties arrange mode to that row, so the row is graded covered.
- verify: a_later_step_with_a_modifier presses Shift+F and a plain N, not Ctrl+F and Ctrl+N. next_falls_back_to_the_plain_key asserts that Ctrl+F after the leader gives Wait(f), and the last step takes the same fallback path in Keymap::next, so the row is graded covered.
- verify: the_default_sequences_follow_the_leader compares the keymap with Keymap::DEFAULT_SEQUENCES, the same constant that Keymap::default binds. So it cannot catch a wrong list. The list is graded on the_guide_lists_every_default_key, which compares the keymap with the 14 rows of the guide, as a set.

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
| R-16 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A key is not both a binding and the start of a sequence"],"IF a binding of a later layer clashes in this way with an earlier binding, THEN only the later binding SHALL apply."] | resolved | resolved in round 4 from fixed 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  | severity? should-fix 0.82 | A default that an earlier layer shadowed comes back when a later layer shadows that layer's binding. Example: global.toml binds "leader f" = "help", and laptop.toml binds "leader f n" = "quit". The server drops "leader f" (it clashes with the later "leader f n"), so the reply holds only "leader f n". with_bindings then removes only the defaults that clash with "leader f n". The defaults "leader f p" and "leader f e" stay bound, so Ctrl+G F P still runs focus-prev. The requirement says the default "leader f p" must not apply, because the later binding "leader f" of global.toml clashes with it. No scenario covers this, and Not covered of design.md does not list it. |
| R-17 | 3 | 4 | should-fix | in-change | false-test | ["artifact",["specs/key-sequences/spec.md","Scenario: A sequence of a layer"],"**GIVEN** `clients/global.toml` holds `[keys]` with `\\"ctrl+o w n\\" = \\"focus-next\\"`"] | resolved | resolved in round 4 from fixed 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  |  | The scenario A sequence of a layer binds the three-step `ctrl+o w n` and asserts that the editor is empty. Its only test binds the two-step `ctrl+o w` and checks only the focus. So no test runs a middle step of a sequence that starts with a chord, and no test of such a sequence checks that its keys stay out of the editor. A fault in the Wait path after a chord first step passes every test. |
| R-18 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A sequence waits for its next key"] | resolved | resolved in round 4 from fixed 27e8b8c1c91299a0f2a7fb949f43742a8f4429c0 | 3 |  |  | the requirement 'A sequence waits for its next key' is PARTIAL: The code produces each THEN, but the only test of the scenario A sequence of a layer binds two steps where the scenario binds three, and does not assert the empty editor (ver-1). No test runs a middle step of a sequence that starts with a chord. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 4b1d4eaaf8da5ea4a3256355ef4f55fc57ffcb63 |
| crates/mu-cli/tests/config_store.rs | 25ca08c26d788c033cb4773aab1d550a169a2b97 |
| crates/mu-config/src/entries.rs | 4057a7872870f9a2860087998572312e7260fd75 |
| crates/mu-config/src/key.rs | 7fa58dd0406f5c807644638ccf192c5cd5801684 |
| crates/mu-config/src/layer.rs | f1f3195e0c142e5dd0c77e902b8e477caadb78dc |
| crates/mu-config/src/lib.rs | 8ea2c511b4c6cbe4f9f0c86b7fad6febf05e7572 |
| crates/mu-config/tests/keys.proptest-regressions | 688801a68321f4405e93e05216340e83a965f95d |
| crates/mu-config/tests/keys.rs | 9a0f109ad8c5bcb1edd92852f11c816a07b05459 |
| crates/mu-proto/proto/mu/v1/portal.proto | 0152d26ac49271c42dd3d8dd5a3fbdd35394d315 |
| crates/mu-server/src/service.rs | 94b6070bc6dadc19f733ea8f7473ceee649e5f04 |
| crates/mu-server/src/store.rs | c117dc2f5c158e1a5243e66edad0abb7cdbb17ca |
| crates/mu-server/tests/store.rs | 66ece0598c9ffbfc950dcfbedda5d031f7d61ef4 |
| crates/mu-tui/src/config.rs | 344e5073ef5760c81394a60c9764da63f45210b7 |
| crates/mu-tui/src/entry_view.rs | 1529450baac5ef05b93cc6a5d8b9a14ea7110721 |
| crates/mu-tui/src/keymap.rs | 1b3e639b4b6fdb9af50e61e4e0ecacf7069ea423 |
| crates/mu-tui/src/lib.rs | 71a138f890335facff8de95d95cefedc79e3fca4 |
| crates/mu-tui/src/model.rs | 683f1e81685674ca8738c56e49e5f90492220cdb |
| crates/mu-tui/src/registry.rs | 7ca5fbee1f2bc125c367861edd1d010ebe4251ae |
| crates/mu-tui/src/statusline.rs | d14bcf0e57101302c5e9e2440a760803f7f818ba |
| crates/mu-tui/src/update.rs | 5d973f58ec01e15939591c1369a342c1840d3e4a |
| crates/mu-tui/tests/app.rs | 2a7764dbe08f8e33fd9eb537c0c3ec1357558730 |
| crates/mu-tui/tests/arrange.rs | e241e8e1076a2b9844d16bf18c56758d27fc79b1 |
| crates/mu-tui/tests/keymap.rs | e6ecf96622cd74980c59dd4d3a53b314c092b8e2 |
| crates/mu-tui/tests/snapshots/app__the_look_of_a_small_help_modal.snap | e38299b2cdb764cd332f43e9c7eaff4b400d242d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_help_modal.snap | d2d10b2618d568ef45208c02f0710da825a6a6e4 |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_page.snap | 58e01a0fe3351a89ec54f1c305bfa51e77e7cb3d |
| crates/mu-tui/tests/snapshots/app__the_look_of_the_palette.snap | d0493c1c5bdecb989425037329d4d4700a3928d1 |
| crates/mu-tui/tests/update.rs | 41e291321e935ea129a1d918d3048c06d88d03f0 |
| docs/src/content/docs/architecture/terminal-client.mdx | 47d778210a240afa74c3ab1a76224c161c27aa57 |
| docs/src/content/docs/guides/client.md | 81b898d0c9c6c67a02ea90e8af088ee9a42b88c0 |
| docs/src/content/docs/guides/layouts.md | 18ab8f65fd0f32ebc40cdc5b64cfe35193a7e85f |
| openspec/changes/key-sequences/.openspec.yaml | 08d6635f321ebdfff7d5e612a0e1ccf6c1b50e77 |
| openspec/changes/key-sequences/clarify.md | aa23ffd67d760ddc58bdf5fde839d6a0719d7b1c |
| openspec/changes/key-sequences/design.md | dfe9db22dda02b851811a46da2e58ce6c2b7c266 |
| openspec/changes/key-sequences/proposal.md | a809a5f05e6a2bd8c15208ec0f499020b568a5eb |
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
