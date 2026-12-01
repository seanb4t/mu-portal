# Design

## Context

See proposal.md for the reason and the scope. The client already has these parts:

- `KeyName::parse` in `crates/mu-config/src/key.rs` reads one key name. `check_keys` in `crates/mu-config/src/layer.rs` checks each binding of one table and gives `(KeyName, Binding)` pairs.
- A binding travels from the server to the client as two strings, `key` and `entry`, in `Binding` of `crates/mu-proto/proto/mu/v1/portal.proto`. So a sequence needs no new field of its own. D3 adds the field `shadowed_keys` for the clash rule across layers.
- The server store, `crates/mu-server/src/store.rs`, checks each layer with `canonical_keys`, then merges the layers by path. `merge_layers` gives the place of the layer that set each path.
- `Keymap` in `crates/mu-tui/src/keymap.rs` maps a `Chord` or a `Wheel` step to an `EntryId`. `with_bindings` puts the bindings of the reply over the defaults.
- `on_input_key` in `crates/mu-tui/src/update.rs` sends a key to arrange mode, the completion menu, the modal keymap or the keymap of the panes.
- `statusline::cells` in `crates/mu-tui/src/statusline.rs` builds the text of the statusline row, and `view.rs` draws it.

## Goals / Non-Goals

**Goals:**

- One parser for a sequence, used by the server, the client and the guide test.
- One keymap that holds chords, wheel steps and sequences, so that the help, the hint and the lookup read one table.
- A wait for the next key that lives only in the panes context.

**Non-Goals:**

- Sequences in the other key contexts.
- A general input type for keys, wheel steps and mouse buttons.

## Decisions

### D1: A `KeySequence` type in mu-config

`crates/mu-config/src/key.rs` gets `Step` and `KeySequence`. A `Step` is `Leader` or `Key(KeyName)`. A `KeySequence` holds one to four steps. `KeySequence::parse` splits the text on single spaces. One step with no space is a plain key name, so each key of today reads as a sequence of one step. These texts are bad:

- an empty step, or more than four steps
- `leader` alone, or `leader` after the first step
- `esc` after the first step
- a wheel name in a sequence of two or more steps

A bad step gives the reason of `KeyName::parse` and names that step. `Display` writes each step by its canonical name, joined by one space, and `parse` reads it back.

`check_keys` returns `(KeySequence, Binding)` pairs. It refuses a sequence of two or more steps in each table other than `[keys]`: "`<key>` is a key sequence, and only keys takes one". It refuses a sequence that binds `leader`: "a sequence cannot run leader: bind leader to one key". It refuses a clash within the table: "`<a>` and `<b>` clash: a key cannot run an entry and start a sequence". If the steps of one key are the first steps of another key, the two keys clash. `leader` matches only `leader`. One method, `KeySequence::clashes_with`, holds this rule. `check_keys`, `drop_shadowed` and `Keymap::with_bindings` each call it, and none of them has its own copy. A binding to `none` clashes as any binding does.

Alternative: a sequence as a list of strings in TOML, such as `["ctrl+k", "w", "n"]`. It was refused, because a key of a TOML table is a string, and the issue writes a sequence as one string.

### D2: The entry `leader`

`ENTRY_NAMES` in `crates/mu-config/src/entries.rs` gets `leader` with `Contexts::PANES` and no argument. The registry, `crates/mu-tui/src/registry.rs`, gets `leader` in the group `Client`, before `help`. It builds `Action::Leader`. `act` sets the waiting steps of the model to `[Leader]`. So a key, the palette and `/leader` all start the same wait.

### D3: The later layer wins a clash

`crates/mu-config/src/layer.rs` gets `drop_shadowed(table, place_of) -> Vec<String>`. For each pair of keys of one merged table that clash, it drops the key whose layer comes earlier, and it gives the dropped keys. `store.rs` calls it on `[keys]` after `merge_layers`, with the places that `merge_layers` gives, because only `[keys]` holds sequences. It removes the source of each dropped path, and the reply carries the dropped keys in the new field `shadowed_keys` of `GetClientConfigResponse`. Within one layer, `check_keys` already refused a clash, so two keys of a pair always come from two layers.

In the client, `Keymap::with_bindings` first removes each default binding that clashes with a key of `shadowed_keys`. It then removes each default binding that clashes with a binding of the reply before it binds it. So a layer replaces a clashing default, as it replaces the default of its key today. A default also stays out when a later layer replaced the binding that replaced it: with `"leader f"` in `clients/global.toml` and `"leader f n"` in a device layer, the default `leader f p` does not apply.

Alternative: a clash across layers makes the later layer bad. It was refused, because one new binding then drops each other field of that layer.

### D4: Sequences in the keymap

`Keymap` gets `sequences: Vec<(KeySequence, EntryId)>` beside `entries` and `wheel`. It reuses `Step` and `KeySequence` of mu-config, and turns a `KeyName` step into a `Chord` with `Chord::of_name` when it matches a key. So one step type exists. A sequence of one step goes to `entries`, as today.

In `with_bindings`, a sequence of two or more steps bound to `Binding::None` removes the sequence of that name from `sequences`. It does not bind `ignore`, so the help and the hint no longer list it. A single key bound to `none` still binds `ignore`, as today. `Keymap::default()` binds Ctrl+G to `leader` and the fourteen sequences of the spec `key-sequences`.

`Keymap::next(&self, waiting: &[Step], key: &KeyEvent) -> Next` gives one of three values:

- `Next::Run(EntryId)`: the key ends a sequence.
- `Next::Wait(Step)`: the key goes on with a sequence.
- `Next::Stop`: no sequence goes on with the key.

With no waiting steps, a key whose chord starts a sequence gives `Wait`. A later step tries the exact chord, then the chord with no modifier, as `Keymap::get` does.

`Keymap::keys_of` keeps its chords, and `Keymap::sequences_of` gives the sequences of an entry for the help. `Keymap::hint(waiting)` gives each next step with its entry, or with the entries under it. The statusline reads the group of each entry from the registry. `Keymap::sequences()` gives each sequence and its entry, for the guide test.

Alternative: a trie of chords. It was refused, because the table is small, and a list keeps the order of the binds for the hint and the guide.

### D5: The wait in the model and in update

`Model` gets `waiting: Vec<Step>`. In `on_input_key`, the arrange, menu and modal branches run as today. In the branch of the panes, a non-empty `waiting` goes first, through `Keymap::next`:

- `Wait` pushes the step and returns.
- `Run` clears `waiting` and runs the entry, as a chord runs it today, between `snapshot` and `edited_since`.
- `Stop` clears `waiting` and drops the key.

With an empty `waiting`, a key whose chord starts a sequence pushes its first step. Else the key acts as today. `run_entry` of `leader` sets `waiting` to `[Leader]`.

`on_mouse` clears `waiting` only for a press of a button and for a wheel step. A move and a release keep it, because the client asks the terminal for each move. `on_paste` clears `waiting` first. `apply_config` clears it after its check of the revision, so a reply with an unchanged revision keeps the wait. A server event does not touch it. The edits in `update.rs` and `model.rs` stay in these functions and in the field. So they do not touch the world list or the focus code of `world-reload` (#246).

### D6: The hint in the statusline

`statusline::cells` returns the hint while `waiting` is not empty. The text is the steps so far, then `: `, then each next step, two spaces between them. A step that ends a binding shows the name of its entry. A step that goes on shows the group of the entries under it if they all share one group, and `more` if they do not. A step shows `leader` for the word, and its key name for a chord. `profile.cut` cuts it at the width of the row. No notice range applies. The style of the row stays the style of the statusline.

### D7: The help shows a sequence

`EntryView::new` in `crates/mu-tui/src/entry_view.rs` joins the chords of `keys_of`, the sequences of `sequences_of` and the wheel steps of `wheel_of`. A chord shows as today. A sequence shows its steps, joined by one space, after the chords and before the wheel steps. The word `leader` shows as the first chord bound to `leader` in the keymap of the panes. With no such chord, it shows as the first wheel step bound to `leader`, such as `wheel-up`. With neither, it shows as `leader`.

### D8: The guide

The part "Default keys" of `docs/src/content/docs/guides/client.md` gets the row `ctrl+g` `leader` and one row for each default sequence in the first table. A new part, "Key sequences", states the grammar, the leader, the wait, the end of a wait and the clash rule. `guide_tables` in `crates/mu-tui/tests/keymap.rs` reads the key cell with `KeySequence::parse`, and `the_guide_lists_every_default_key` compares the sequences too.

## Requirement map

| Requirement | Decision |
|---|---|
| The entry leader starts a leader sequence | D2, D4, D5 |
| A sequence waits for its next key | D4, D5 |
| A key that is not a next key ends the sequence | D4, D5 |
| Other input ends a waiting sequence | D5 |
| The default sequences of the panes | D4, D8 |
| A key of the keys table can be a key sequence | D1, D3, D4 |
| A bad key sequence makes its layer bad | D1 |
| A key is not both a binding and the start of a sequence | D1, D3 |
| The guide lists the default keys of each context | D8 |
| The statusline shows the next keys of a waiting sequence | D6 |
| The keys of an entry show its key sequences | D7 |

## Reuse

- `KeySequence` follows `KeyName` and its tests in `crates/mu-config/src/key.rs` and `crates/mu-config/tests/keys.rs`. Its `clashes_with` is the one home of the clash rule, for `crates/mu-config/src/layer.rs` and `crates/mu-tui/src/keymap.rs`.
- `drop_shadowed` uses the places of `merge_layers` in `crates/mu-core/src/world/merge.rs`, as `crates/mu-server/src/store.rs` uses them for the sources.
- The sequences of `Keymap` follow the wheel table of `crates/mu-tui/src/keymap.rs`.
- `Action::Leader` follows `Action::AlertDismiss` in `crates/mu-tui/src/update.rs` and `crates/mu-tui/src/registry.rs`.
- The hint follows the `no world` row of `crates/mu-tui/src/statusline.rs`.
- The client tests follow `crates/mu-tui/tests/app.rs` and `crates/mu-cli/tests/client.rs`, and the layer tests follow `crates/mu-cli/tests/config_store.rs`.
- No new dependency. Each parser here is a split on one space over the existing key name parser.

## Invariants

- I1: Each good key text reads back from its canonical text, for sequences too. Enforced: `crates/mu-config/src/key.rs`. Test: `key_sequences_read_back`.
- I2: No checked table of one layer holds two keys that clash. Enforced: `crates/mu-config/src/layer.rs`. Test: `a_clash_in_one_layer`.
- I3: After `drop_shadowed`, no merged table holds two keys that clash. Enforced: `crates/mu-config/src/layer.rs`. Test: `no_clash_survives_the_merge`.
- I4: The default keymap of the panes holds no clash, and `with_bindings` leaves no clash for any reply with no clash of its own. Enforced: `crates/mu-tui/src/keymap.rs`. Test: `the_default_keymap_has_no_clash` and `no_clash_after_the_bindings`.
- I5: While a sequence waits, no key reaches the editor or a world. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_wrong_key_does_nothing`.
- I6: The guide lists each default key, sequence and wheel step of each context, and no other. Enforced: `crates/mu-tui/tests/keymap.rs`. Test: `the_guide_lists_every_default_key`.
- I7: Only `[keys]` takes a sequence of two or more steps. Enforced: `crates/mu-config/src/layer.rs`. Test: `a_sequence_in_another_table`.

## Not covered

- The key report of each real terminal for Ctrl+G. The tests feed termina events, and no real terminal runs in the tests. Read in termina 0.4.0, `src/parse.rs`: a legacy terminal sends Ctrl+G as the byte 0x07, and the arm `b'\x01'..=b'\x1A'` reads it as `Char('g')` with Ctrl. With the kitty keyboard protocol, the report `CSI 103;5u` gives the same chord.
- A layout with no statusline shows no hint. The sequence still works.
- A long hint is cut at the end of the row. No scenario covers a hint wider than the row.
- A sequence whose first step is a plain printable key, such as `"g x"`. A layer can bind it, and the key then no longer types its character. Task 4.2 adds a warning about a bound printable key to the part on `[keys]` of the guide.
- The quit that waits for a second press. A dropped key in a wait cancels it, as any key with no binding does today. No scenario covers it.

## Risks / Trade-offs

- [`world-reload` (#246) edits five of the same files.] → These are `update.rs`, `model.rs`, `view.rs`, `store.rs` and the client guide. The hunks here stay in the key handling, the statusline and the merge of keys. The branch rebases onto `origin/main` after #246 merges, before the pull request.
- [Ctrl+G now runs `leader`.] → A user who needs Ctrl+G for another use writes `"ctrl+g" = "none"`. Another key can then run `leader`.
- [A dropped key surprises a user who forgot the wait.] → The statusline shows the hint for the whole wait.

## Migration Plan

None. No release is published, so no layer needs a migration.

## Open Questions

None.
