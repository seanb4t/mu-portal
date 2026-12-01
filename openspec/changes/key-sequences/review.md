---
verdict: approve
phase: plan
reviewed_at: 2026-12-01T19:36:43+00:00
head: e6936d694dc548d3a4f49645d539cf31638f94a8
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | cecda50f218134e6a54084e3d0492525869232e2 | 2ca4eac3e66d5b066231e9cd4e9765cadc84633941979a44671ab6b0c98504e5 | 90762b0ef210 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | e6936d694dc548d3a4f49645d539cf31638f94a8 | cae947d7f09a0f0d04215687d8885e1ed3959dedf5b6811cfbf06b81c2a7758f | 034962739ab8 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"and `\\"none\\"` SHALL remove the default sequence of that name"] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.69 | The requirement says that `none` removes a default sequence. D1 and D3 of its row do not say what `none` does on a sequence, and neither does D4. Today with_bindings binds `none` to `ignore` in the panes. If a sequence follows that pattern, `leader f n` stays bound to `ignore`, and the hint and the help list it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D6: The hint in the statusline"],"then each next step with its entry name or group name, two spaces between them."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.75 | D6, the one decision of the statusline row, shows a group name for a step that goes on. It does not give the word `more` for entries of more than one group, which the requirement asks for. So the scenario A group of more than one kind has no decision that produces it. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The wait in the model and in update"],"`on_mouse`, `on_paste` and `apply_config` clear `waiting` first."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | pap-1: D5 clears the wait at the top of on_mouse, and the client asks the terminal for each mouse move with no button. So a move of the mouse ends a waiting sequence, and the next key then goes to the editor. The ask ends a wait only on a key, a click, a wheel step or a paste.; ped-1: D5 clears the wait at the top of on_mouse, and the client reports each mouse move, so moving the mouse ends a waiting sequence. No task tests a move, a click or a wheel step during a wait. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["proposal.md","Impact"],"It quotes a key with a space, so `mu config show` prints `keys.\\"leader l n\\"`."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The proposal says config_verb quotes a key with a space, so `mu config show` prints `keys."leader l n"`. But render writes each binding under a `[keys]` header as a TOML string, such as `"leader l n" = "layout-next"`. The quoting through toml_edit (key_part) serves only world-layouts. So the literal THEN `keys."ctrl+shift+o w"` never shows on stdout. Task 1.1 also reads toml_edit for the wrong path. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/keymap.rs",396] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The keymap binds a `none` chord to `ignore`. If a `none` sequence follows that pattern, it stays in the sequences, the hint and the help. The planned tests pass either way, because they only check that the entry does not run. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: A key is not both a binding and the start of a sequence"],"The notice SHALL name the file and both bindings."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The clash notice must name both bindings. `one_notice` checks each text with `contains`, and `ctrl+o` is a substring of `ctrl+o w`, so a notice that names only `ctrl+o w` passes `a_clash_in_one_layer`. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A bad key sequence makes its layer bad"],"A key sequence SHALL make its layer bad in each case that makes a key name bad, for any of its steps."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | Two texts of one sequence in one layer, such as `shift+ctrl+o w` and `ctrl+shift+o w`, must make the layer bad. No task tests this. Without the check, `canonical_keys` collects both into one map key and one binding is lost with no notice. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: A key of the keys table can be a key sequence"],"A sequence SHALL be two to four steps with one space between them."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | The limit is four steps. The plan tests five steps as bad, but no task asserts that four steps are good. The strategy of the property test is not stated, so an off-by-one limit that refuses four steps would pass every named test. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"If the steps of one key are the first steps of another key, the two keys clash."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? suggestion 0.69 | The clash rule (steps of one key are a prefix of another key) is planned in check_keys, in drop_shadowed and in Keymap::with_bindings, with no shared predicate named. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: A `KeySequence` type in mu-config"],"A `Step` is `Leader` or `Key(KeyName)`."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | Two types named Step are planned: mu-config Step (Leader or Key(KeyName)) and the keymap Step (Chord or Leader). They hold one idea and differ in the key type. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["clarify.md","Q3: Which default bindings go under the leader in this change?"],"The entries that have no default key and need no argument, and also second keys for some entries that already have a key"] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.70 | Clarify Q3 asks for a sequence for each entry with no default key that needs no argument. `layout-here` has no key, and its argument is optional, but the default sequences leave it out, and no artifact gives a reason. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Not covered"],"The guide warns about it, as it does for `a = \\"undo\\"`."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.79 | Not covered says that the guide warns about a printable first step, as it does for `a = "undo"`. The part on `[keys]` of the client guide holds no such warning. Only the modal table and arrange mode warn about a bound letter. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/config.rs",60] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | scope? beyond-scope 0.60; severity? should-fix 0.76 | `apply_config` returns early on a reply with an unchanged revision. The client asks again after any change of the store hash. If the wait is cleared before that check, an unchanged reply ends a wait. No scenario or test covers a configuration reply during a wait. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The later layer wins a clash"],"`Keymap::with_bindings` removes each default binding that clashes with a binding of the reply before it binds it."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  |  | After `Keymap::with_bindings`, no two bindings of the panes may clash, or `next` has two answers. The domain is any set of reply bindings over the defaults, which is unbounded. Task 3.1 plans only example tests. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The help shows a sequence"],"The word `leader` shows as the first chord bound to `leader` in the keymap of the panes, or as `leader` with no such chord."] | fixed | e6936d694dc548d3a4f49645d539cf31638f94a8 | 1 |  | severity? should-fix 0.85 | If a layer binds `leader` only to a wheel step, D7 shows the word as `leader`, because it looks for a chord. The spec shows the first key that runs `leader`, and a wheel name is a key name. No scenario covers this, and Not covered does not list it. |
