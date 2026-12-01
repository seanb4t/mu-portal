---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-01T19:27:38+00:00
head: cecda50f218134e6a54084e3d0492525869232e2
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| a leader key and key sequences in `[keys]`, such as `"ctrl+k w n" = "focus-next"` | goal | The entry leader starts a leader sequence; A key of the keys table can be a key sequence; A sequence waits for its next key |
| the spec `client-config` states the grammar of a sequence | goal | A key of the keys table can be a key sequence; A bad key sequence makes its layer bad |
| a key cannot be both a full binding and the start of a sequence | goal | A key is not both a binding and the start of a sequence |
| After the leader, the client waits for the next key or Esc; there is no timeout | goal | A sequence waits for its next key; A key that is not a next key ends the sequence; Other input ends a waiting sequence |
| Esc cancels a pending sequence before it dismisses an alert | goal | A key that is not a next key ends the sequence |
| While a sequence is pending, the statusline shows the next keys; the hint reads the groups and the keys of the entries from the registry | goal | The statusline shows the next keys of a waiting sequence |
| The default leader avoids the prefixes of tmux and screen (Ctrl+B and Ctrl+A) | goal | The entry leader starts a leader sequence |
| Every binding, the leader too, stays configurable | goal | The entry leader starts a leader sequence; A key of the keys table can be a key sequence; A key is not both a binding and the start of a sequence |
| Owner: leader entry + word | goal | The entry leader starts a leader sequence; A key of the keys table can be a key sequence |
| default leader Ctrl+G | goal | The entry leader starts a leader sequence |
| defaults under the leader for the keyless entries and duplicates of some existing ones | goal | The default sequences of the panes; The guide lists the default keys of each context |
| a key that is not a next key cancels the sequence and is dropped | goal | A key that is not a next key ends the sequence |
| A key of `[keys]` can be a key sequence: two to four steps, with one space between them, such as `"ctrl+k w n" = "focus-next"`. Each step is a key name. The first step can also be the word `leader`. | what-changes | A key of the keys table can be a key sequence; A bad key sequence makes its layer bad |
| A new entry, `leader`, in the group `Client`. A key that runs it starts a sequence whose first step is `leader`. So `"leader f n"` follows each key that a layer binds to `leader`, and one binding moves every leader sequence. | what-changes | The entry leader starts a leader sequence |
| The default key of `leader` is Ctrl+G. It is not a prefix of tmux (Ctrl+B) or screen (Ctrl+A), and the editor and the panes do not use it. | what-changes | The entry leader starts a leader sequence |
| New default sequences, under the leader. They give a key to the entries that have none, and a second key to some entries that have one. The second step names a group, and the third step names the entry. | what-changes | The default sequences of the panes |
| After the first step, the client waits for the next key. There is no timeout. A next key of the sequence goes on with it. Any other key, Esc too, ends the sequence and does nothing else. So Esc ends a pending sequence before it can dismiss an alert. | what-changes | A sequence waits for its next key; A key that is not a next key ends the sequence; Other input ends a waiting sequence |
| While a sequence waits, the statusline shows the keys so far and each next key. A next key that ends the sequence shows the name of its entry. A next key that goes on shows the group of the entries under it, from the registry. | what-changes | The statusline shows the next keys of a waiting sequence |
| A key cannot be both a whole binding and the first steps of a sequence. Two such bindings in one layer make the layer bad. Across layers and the defaults, the later binding wins, and the earlier one that clashes with it goes. | what-changes | A key is not both a binding and the start of a sequence |
| The help and the detail area show a sequence by its key names, with the leader as its first key, such as `ctrl+g l n`. | what-changes | The keys of an entry show its key sequences |
| `mu config show` prints a sequence under its canonical name, such as `keys."leader l n"`. | what-changes | A key of the keys table can be a key sequence |
| The part "Default keys" of the client guide lists `ctrl+g` and each default sequence. The test that compares the guide with the default keymaps covers them. | what-changes | The guide lists the default keys of each context |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The requirement says that `none` removes a default sequence. D1 and D3 of its row do not say what `none` does on a sequence, and neither does D4. Today with_bindings binds `none` to `ignore` in the panes. If a sequence follows that pattern, `leader f n` stays bound to `ignore`, and the hint and the help list it. | specs/client-config/spec.md > Requirement: A key of the keys table can be a key sequence — "and `"none"` SHALL remove the default sequence of that name" | In D4, state that a sequence of two or more steps bound to `none` is removed from `sequences` and does not bind `ignore`. Add D4 to that row of the Requirement map, and make `none_removes_a_sequence` check that the hint after `leader f` holds no `n`. |  | severity? should-fix 0.69 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | D6, the one decision of the statusline row, shows a group name for a step that goes on. It does not give the word `more` for entries of more than one group, which the requirement asks for. So the scenario A group of more than one kind has no decision that produces it. | design.md > D6: The hint in the statusline — "then each next step with its entry name or group name, two spaces between them." | Add to D6: a step that goes on shows the group of its entries if they share one group, and `more` if not. |  | severity? should-fix 0.75 | unmet-requirement |
| R-3 | plan-approach,plan-edges | should-fix | in-change | pap-1: D5 clears the wait at the top of on_mouse, and the client asks the terminal for each mouse move with no button. So a move of the mouse ends a waiting sequence, and the next key then goes to the editor. The ask ends a wait only on a key, a click, a wheel step or a paste.; ped-1: D5 clears the wait at the top of on_mouse, and the client reports each mouse move, so moving the mouse ends a waiting sequence. No task tests a move, a click or a wheel step during a wait. | design.md > D5: The wait in the model and in update — "`on_mouse`, `on_paste` and `apply_config` clear `waiting` first." | pap-1: In D5, clear waiting in on_mouse only for a button press or a wheel step. State that a move with no button keeps the wait, and add a test that moves the mouse during a wait.; ped-1: In D5 and task 3.2, clear `waiting` in `on_mouse` only for a button press and a scroll step, not for a move or a release. Add `a_click_ends_the_sequence`, `a_wheel_step_ends_the_sequence` and `a_mouse_move_keeps_the_sequence` (Ctrl+G, F, a Moved event, N gives `[beta/bryn]`) to `crates/mu-tui/tests/app.rs`, verified by `cargo nextest run -p mu-tui --test app --locked -E 'test(/ends_the_sequence\|keeps_the_sequence/)'`. |  |  | wrong-behaviour |
| R-4 | plan-approach | should-fix | in-change | The proposal says config_verb quotes a key with a space, so `mu config show` prints `keys."leader l n"`. But render writes each binding under a `[keys]` header as a TOML string, such as `"leader l n" = "layout-next"`. The quoting through toml_edit (key_part) serves only world-layouts. So the literal THEN `keys."ctrl+shift+o w"` never shows on stdout. Task 1.1 also reads toml_edit for the wrong path. | proposal.md > Impact — "It quotes a key with a space, so `mu config show` prints `keys."leader l n"`." | Correct the Impact line: config_verb needs no edit, because it writes each key as a quoted TOML string under `[keys]`, and the source path is `keys.leader l n`. Then make the scenarios and the config_store tests look for the line `"leader x n" = "layout-next" # clients/devices/laptop.toml`, and drop toml_edit from task 1.1. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The keymap binds a `none` chord to `ignore`. If a `none` sequence follows that pattern, it stays in the sequences, the hint and the help. The planned tests pass either way, because they only check that the entry does not run. | crates/mu-tui/src/keymap.rs:396 — "Binding::None => keymap.bind(chord, EntryId::of("ignore"))," | State in D4 that a sequence bound to `none` removes the sequence from `sequences`, and does not bind `ignore`. In task 3.1, make `none_removes_a_sequence` assert that `Keymap::sequences()` does not hold `leader f n` and that `hint` after `leader f` does not list `n`. Also add a case where `leader w c` and `leader w d` are both `none`, and the hint after the leader does not list `w`. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The clash notice must name both bindings. `one_notice` checks each text with `contains`, and `ctrl+o` is a substring of `ctrl+o w`, so a notice that names only `ctrl+o w` passes `a_clash_in_one_layer`. | specs/client-config/spec.md > Requirement: A key is not both a binding and the start of a sequence — "The notice SHALL name the file and both bindings." | In task 2.1, make `a_clash_in_one_layer` assert that the line holds the reason of D1, `ctrl+o and ctrl+o w clash`. In task 1.3, assert the key and the whole reason with `assert_eq!`, as `two_names_of_one_key_in_one_layer` does. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | Two texts of one sequence in one layer, such as `shift+ctrl+o w` and `ctrl+shift+o w`, must make the layer bad. No task tests this. Without the check, `canonical_keys` collects both into one map key and one binding is lost with no notice. | specs/client-config/spec.md > Requirement: A bad key sequence makes its layer bad — "A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps." | In task 1.3, add `two_names_of_one_sequence_in_one_layer` to `crates/mu-config/tests/keys.rs`, with `ctrl+shift+o w` and `shift+ctrl+o w`. Assert the reason `ctrl+shift+o w and shift+ctrl+o w name the same key`. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The limit is four steps. The plan tests five steps as bad, but no task asserts that four steps are good. The strategy of the property test is not stated, so an off-by-one limit that refuses four steps would pass every named test. | specs/client-config/spec.md > Requirement: A key of the keys table can be a key sequence — "A sequence SHALL be two to four steps with one space between them." | In task 1.2, state that the strategy of `key_sequences_read_back` makes 1 to 4 steps (`1..=4`). Add `four_steps_are_a_sequence`, which parses `ctrl+o a b c` with four steps and checks `[keys]` with it. Include it in the `-E` filter of the Verify line. |  |  | wrong-behaviour |
| R-9 | plan-fit | should-fix | in-change | The clash rule (steps of one key are a prefix of another key) is planned in check_keys, in drop_shadowed and in Keymap::with_bindings, with no shared predicate named. | design.md > D1: A `KeySequence` type in mu-config — "If the steps of one key are the first steps of another key, the two keys clash." | Name one method on KeySequence in mu-config (for example clashes_with) and call it from check_keys, drop_shadowed and with_bindings. Note it in D1 and Reuse. The client converts Step to the keymap step type only after the clash test. |  | severity? suggestion 0.69 | drift |
| R-10 | plan-fit | should-fix | in-change | Two types named Step are planned: mu-config Step (Leader or Key(KeyName)) and the keymap Step (Chord or Leader). They hold one idea and differ in the key type. | design.md > D1: A `KeySequence` type in mu-config — "A `Step` is `Leader` or `Key(KeyName)`." | Reuse the mu-config Step in Keymap and convert its KeyName with Chord::of_name when matching, or give the keymap type a distinct name and say why in D4. |  |  | drift |
| R-11 | plan-approach | suggestion | in-change | Clarify Q3 asks for a sequence for each entry with no default key that needs no argument. `layout-here` has no key, and its argument is optional, but the default sequences leave it out, and no artifact gives a reason. | clarify.md > Q3: Which default bindings go under the leader in this change? — "The entries that have no default key and need no argument, and also second keys for some entries that already have a key" | Record in the part "Choices the owner will notice" of proposal.md that `layout-here` has no sequence, because with no argument it removes the layout of the world. Or add a default sequence for it. |  | severity? should-fix 0.70 |  |
| R-12 | plan-approach | suggestion | in-change | Not covered says that the guide warns about a printable first step, as it does for `a = "undo"`. The part on `[keys]` of the client guide holds no such warning. Only the modal table and arrange mode warn about a bound letter. | design.md > Not covered — "The guide warns about it, as it does for `a = "undo"`." | Drop the clause that cites `a = "undo"`, or make task 4.2 add the warning for a bound printable key in `[keys]` as well. |  | severity? should-fix 0.79 |  |
| R-13 | plan-edges | suggestion | in-change | `apply_config` returns early on a reply with an unchanged revision. The client asks again after any change of the store hash. If the wait is cleared before that check, an unchanged reply ends a wait. No scenario or test covers a configuration reply during a wait. | crates/mu-tui/src/config.rs:60 — "&& last.revision == reply.revision" | Clear `waiting` after the revision check of `apply_config`. Add `a_new_configuration_ends_the_sequence` and `the_same_configuration_keeps_the_sequence` to `crates/mu-tui/tests/app.rs` in task 3.2. |  | scope? beyond-scope 0.60; severity? should-fix 0.76 |  |
| R-14 | plan-edges | suggestion | in-change | After `Keymap::with_bindings`, no two bindings of the panes may clash, or `next` has two answers. The domain is any set of reply bindings over the defaults, which is unbounded. Task 3.1 plans only example tests. | design.md > D3: The later layer wins a clash — "`Keymap::with_bindings` removes each default binding that clashes with a binding of the reply before it binds it." | Add a `proptest` test `no_clash_after_the_bindings` to `crates/mu-tui/tests/keymap.rs`. It generates a reply of chords and sequences with no clash among them, as `no_clash_survives_the_merge` does, and asserts that `with_bindings` holds no clash and keeps each reply binding. Follow the `proptest!` block of `crates/mu-config/tests/keys.rs`. |  |  |  |
| R-15 | plan-edges | suggestion | in-change | If a layer binds `leader` only to a wheel step, D7 shows the word as `leader`, because it looks for a chord. The spec shows the first key that runs `leader`, and a wheel name is a key name. No scenario covers this, and Not covered does not list it. | design.md > D7: The help shows a sequence — "The word `leader` shows as the first chord bound to `leader` in the keymap of the panes, or as `leader` with no such cho" | Either list a leader on a wheel step under Not covered of design.md, or add `a_sequence_with_a_wheel_leader` to `crates/mu-tui/tests/app.rs` in task 3.4 and make D7 and the spec give the same text. |  | severity? should-fix 0.85 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cecda50f218134e6a54084e3d0492525869232e2 | 2ca4eac3e66d5b066231e9cd4e9765cadc84633941979a44671ab6b0c98504e5 | 90762b0ef210 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: Each other row of the Requirement map holds: the groups Focus, Worlds, Panes, Layouts and Scroll of the registry give the hint of the scenario, palette runs close the modal before the entry runs, and a bad layer drops all its fields, as the rejected alternative of D3 says.
- plan-approach: D7 puts a sequence after the chords and before the wheel steps, and the entry-view requirement puts it after the single keys. Whether a wheel step counts as a single key is not clear, so this is no finding. No default entry has both a wheel step and a sequence.
- plan-approach: The client guide already uses the word leader for the emoji leader of a line (client.md lines 294 and 350). So the verify command of task 4.2, rg -n 'leader', matches before any edit. This is for plan-fit or plan-edges to weigh.
- plan-approach: D5 clears waiting before the revision check of apply_config. So a reply with an unchanged revision, after a change to another device's file, also ends a wait. The requirement names only a new configuration. This is an edge for plan-edges.
- plan-approach: Other input ends a waiting sequence is mapped to the goal part on the wait and to the What Changes item on the wait. Neither one names a click, a wheel step or a paste.
- plan-edges: I1: Each good key text reads back from its canonical text, for sequences too \| enforced at crates/mu-config/src/key.rs (KeySequence Display/parse, planned) \| boundary test key_sequences_read_back (property; step range not stated, see ped-5)
- plan-edges: I2: No checked table of one layer holds two keys that clash \| enforced at check_keys in crates/mu-config/src/layer.rs (planned) \| boundary test a_clash_in_one_layer (chord, leader word, three-step prefix; notice assertion weak, see ped-3)
- plan-edges: I3: After drop_shadowed, no merged table holds two keys that clash \| enforced at drop_shadowed in crates/mu-config/src/layer.rs, called from crates/mu-server/src/store.rs (planned) \| boundary test no_clash_survives_the_merge (property) and the_later_layer_wins_a_clash
- plan-edges: I4: The default keymap of the panes holds no clash \| enforced at Keymap::default in crates/mu-tui/src/keymap.rs \| boundary test the_default_keymap_has_no_clash (bounded set, an example test is right)
- plan-edges: I5: While a sequence waits, no key reaches the editor or a world \| enforced at on_input_key in crates/mu-tui/src/update.rs \| boundary test a_wrong_key_does_nothing and esc_ends_the_sequence_and_keeps_the_alert
- plan-edges: I6: The guide lists each default key, sequence and wheel step, and no other \| enforced at crates/mu-tui/tests/keymap.rs \| boundary test the_guide_lists_every_default_key (fails with leader l n removed)
- plan-edges: I7: Only [keys] takes a sequence of two or more steps \| enforced at check_keys \| boundary test a_sequence_in_another_table (modal, completion, arrange)
- plan-edges: I8: A sequence has at most four steps \| enforced at KeySequence::parse \| boundary test too_many_steps (five) only; four is untested (ped-5)
- plan-edges: I9: Two texts of one sequence in one layer make it bad \| enforced at check_keys (existing equality check, carried over implicitly) \| boundary test none (ped-4)
- plan-edges: I10: The wait ends only on a key, a click, a wheel step, a paste or a new configuration \| enforced at on_mouse/on_paste/apply_config per D5 \| boundary test a_paste_ends_the_sequence, output_does_not_end_the_sequence; none for a mouse move, a click, a wheel step or a configuration (ped-1, ped-6)
- plan-edges: I11: A sequence bound to none is removed \| enforced at Keymap::with_bindings (planned) \| boundary test none_removes_a_sequence with no named assertion (ped-2)
- plan-edges: I12: The client check_keys on the reply refuses a clash, so a clash that drop_shadowed misses drops every binding of the reply table with a notice; I3's property test carries this.
- plan-edges: No enforcement point exists as a script yet: the parsers are Rust code planned by this change, so no probe was run.
- plan-edges: Every scenario that a Covers line reaches has a named test whose step can prove its THEN, apart from the weak assertion of ped-3.
- plan-fit: The Reuse rows hold: KeyName/check_keys, merge_layers places, the wheel table and Keymap::get fallback are the closest patterns. No library row applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"and `\\"none\\"` SHALL remove the default sequence of that name"] |  |  |  |  | severity? should-fix 0.69 | The requirement says that `none` removes a default sequence. D1 and D3 of its row do not say what `none` does on a sequence, and neither does D4. Today with_bindings binds `none` to `ignore` in the panes. If a sequence follows that pattern, `leader f n` stays bound to `ignore`, and the hint and the help list it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D6: The hint in the statusline"],"then each next step with its entry name or group name, two spaces between them."] |  |  |  |  | severity? should-fix 0.75 | D6, the one decision of the statusline row, shows a group name for a step that goes on. It does not give the word `more` for entries of more than one group, which the requirement asks for. So the scenario A group of more than one kind has no decision that produces it. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The wait in the model and in update"],"`on_mouse`, `on_paste` and `apply_config` clear `waiting` first."] |  |  |  |  |  | pap-1: D5 clears the wait at the top of on_mouse, and the client asks the terminal for each mouse move with no button. So a move of the mouse ends a waiting sequence, and the next key then goes to the editor. The ask ends a wait only on a key, a click, a wheel step or a paste.; ped-1: D5 clears the wait at the top of on_mouse, and the client reports each mouse move, so moving the mouse ends a waiting sequence. No task tests a move, a click or a wheel step during a wait. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","Impact"],"It quotes a key with a space, so `mu config show` prints `keys.\\"leader l n\\"`."] |  |  |  |  |  | The proposal says config_verb quotes a key with a space, so `mu config show` prints `keys."leader l n"`. But render writes each binding under a `[keys]` header as a TOML string, such as `"leader l n" = "layout-next"`. The quoting through toml_edit (key_part) serves only world-layouts. So the literal THEN `keys."ctrl+shift+o w"` never shows on stdout. Task 1.1 also reads toml_edit for the wrong path. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/keymap.rs",396] |  |  |  |  |  | The keymap binds a `none` chord to `ignore`. If a `none` sequence follows that pattern, it stays in the sequences, the hint and the help. The planned tests pass either way, because they only check that the entry does not run. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A key is not both a binding and the start of a sequence"],"The notice SHALL name the file and both bindings."] |  |  |  |  |  | The clash notice must name both bindings. `one_notice` checks each text with `contains`, and `ctrl+o` is a substring of `ctrl+o w`, so a notice that names only `ctrl+o w` passes `a_clash_in_one_layer`. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A bad key sequence makes its layer bad"],"A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps."] |  |  |  |  |  | Two texts of one sequence in one layer, such as `shift+ctrl+o w` and `ctrl+shift+o w`, must make the layer bad. No task tests this. Without the check, `canonical_keys` collects both into one map key and one binding is lost with no notice. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"A sequence SHALL be two to four steps with one space between them."] |  |  |  |  |  | The limit is four steps. The plan tests five steps as bad, but no task asserts that four steps are good. The strategy of the property test is not stated, so an off-by-one limit that refuses four steps would pass every named test. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"If the steps of one key are the first steps of another key, the two keys clash."] |  |  |  |  | severity? suggestion 0.69 | The clash rule (steps of one key are a prefix of another key) is planned in check_keys, in drop_shadowed and in Keymap::with_bindings, with no shared predicate named. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"A `Step` is `Leader` or `Key(KeyName)`."] |  |  |  |  |  | Two types named Step are planned: mu-config Step (Leader or Key(KeyName)) and the keymap Step (Chord or Leader). They hold one idea and differ in the key type. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["clarify.md","Q3: Which default bindings go under the leader in this change?"],"The entries that have no default key and need no argument, and also second keys for some entries that already have a key"] |  |  |  |  | severity? should-fix 0.70 | Clarify Q3 asks for a sequence for each entry with no default key that needs no argument. `layout-here` has no key, and its argument is optional, but the default sequences leave it out, and no artifact gives a reason. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"The guide warns about it, as it does for `a = \\"undo\\"`."] |  |  |  |  | severity? should-fix 0.79 | Not covered says that the guide warns about a printable first step, as it does for `a = "undo"`. The part on `[keys]` of the client guide holds no such warning. Only the modal table and arrange mode warn about a bound letter. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/config.rs",60] |  |  |  |  | scope? beyond-scope 0.60; severity? should-fix 0.76 | `apply_config` returns early on a reply with an unchanged revision. The client asks again after any change of the store hash. If the wait is cleared before that check, an unchanged reply ends a wait. No scenario or test covers a configuration reply during a wait. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The later layer wins a clash"],"`Keymap::with_bindings` removes each default binding that clashes with a binding of the reply before it binds it."] |  |  |  |  |  | After `Keymap::with_bindings`, no two bindings of the panes may clash, or `next` has two answers. The domain is any set of reply bindings over the defaults, which is unbounded. Task 3.1 plans only example tests. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The help shows a sequence"],"The word `leader` shows as the first chord bound to `leader` in the keymap of the panes, or as `leader` with no such chord."] |  |  |  |  | severity? should-fix 0.85 | If a layer binds `leader` only to a wheel step, D7 shows the word as `leader`, because it looks for a chord. The spec shows the first key that runs `leader`, and a wheel name is a key name. No scenario covers this, and Not covered does not list it. |
