# Proposal

## Why

A binding of the client is one chord. Each printable key goes to the editor, so only Ctrl, Alt and the function keys are free, and the defaults use much of that space. Several entries have no key at all, and the entries of Lua scripts (#228) will need more keys. A key sequence (a binding of two to four keys pressed one after the other) opens a large key space with no new chord. GitHub issue #230 tracks this change. It builds on the key contexts of `client-overlay` (#231) and `arrange-keys` (#232).

## What Changes

- A key of `[keys]` can be a key sequence: two to four steps, with one space between them, such as `"ctrl+k w n" = "focus-next"`. Each step is a key name. The first step can also be the word `leader`.
- A new entry, `leader`, in the group `Client`. A key that runs it starts a sequence whose first step is `leader`. So `"leader f n"` follows each key that a layer binds to `leader`, and one binding moves every leader sequence.
- The default key of `leader` is Ctrl+G. It is not a prefix of tmux (Ctrl+B) or screen (Ctrl+A), and the editor and the panes do not use it.
- New default sequences, under the leader. They give a key to the entries that have none, and a second key to some entries that have one. The second step names a group, and the third step names the entry:
  - `leader f n` `focus-next`, `leader f p` `focus-prev`, `leader f e` `editor-next`
  - `leader w c` `connect`, `leader w d` `disconnect`
  - `leader p n` `pane-next`
  - `leader l n` `layout-next`, `leader l l` `layout-list`, `leader l p` `layout-plan`, `leader l a` `arrange`
  - `leader s t` `scroll-top`, `leader s b` `scroll-bottom`
  - `leader h` `help`, `leader c` `commands`
- After the first step, the client waits for the next key. There is no timeout. A next key of the sequence goes on with it. Any other key, Esc too, ends the sequence and does nothing else. So Esc ends a pending sequence before it can dismiss an alert.
- While a sequence waits, the statusline shows the keys so far and each next key. A next key that ends the sequence shows the name of its entry. A next key that goes on shows the group of the entries under it, from the registry.
- A key cannot be both a whole binding and the first steps of a sequence. Two such bindings in one layer make the layer bad. Across layers and the defaults, the later binding wins, and the earlier one that clashes with it goes.
- The help and the detail area show a sequence by its key names, with the leader as its first key, such as `ctrl+g l n`.
- `mu config show` prints a sequence under its canonical name in `[keys]`, such as `"leader l n" = "layout-next"`.
- The part "Default keys" of the client guide lists `ctrl+g` and each default sequence. The test that compares the guide with the default keymaps covers them.

## Capabilities

### New Capabilities

- `key-sequences`: the leader entry, the wait for the next key, the end of a sequence, and the default sequences.

### Modified Capabilities

- `client-config`: the grammar of a key sequence in `[keys]` and its bad forms. A later binding replaces a binding that clashes with it. The guide lists the default sequences.
- `client-statusline`: the statusline shows the next keys while a sequence waits.
- `entry-view`: the keys of an entry include its sequences, with the leader key in place of the word `leader`. The requirement on the keys of an entry stays, and a new requirement adds the sequences.

## Choices the owner will notice

- Keys: Ctrl+G runs `leader`. The fourteen default sequences of the list above. Ctrl+G reached the editor before and did nothing there.
- The second step of a default sequence is a group letter: `f` Focus, `w` Worlds, `p` Panes, `l` Layouts and `s` Scroll. `h` and `c` end at once for `help` and `commands`. `quit` has no sequence. `layout-here` has none either, because with no argument it removes the layout of the world.
- Limit: a sequence has at most four steps.
- Only `[keys]` takes a sequence. `[keys.modal]`, `[keys.completion]` and `[keys.arrange]` refuse one, and their keys stay single chords.
- These keys make a layer bad:
  - `leader` alone, or `leader` after the first step.
  - `esc` or a wheel name after the first step, or a wheel name as the first step of a sequence.
  - Two spaces, a space at an end, or more than four steps.
  - A sequence bound to `leader`.
  - A whole binding that is also the start of a sequence in the same layer.
- `esc` can never be a later step. So Esc always ends a pending sequence.
- A key that is not a next key ends the sequence and does nothing else, with no notice. That includes Ctrl+C: a first Ctrl+C after the leader ends the sequence and does not quit.
- A later step matches as a single chord does: the exact chord first, then the same key with no modifier. So Ctrl+G Ctrl+F N runs `focus-next`.
- A click, a wheel step or a paste ends a pending sequence, then acts as usual. A mouse move, output from a world and a configuration reply with no new revision do not end it.
- The hint replaces the whole statusline row while a sequence waits, in the style of the statusline. If the layout holds no statusline, no hint shows, and the sequence still works.
- `"none"` on a sequence removes that sequence, so it leaves the help and the hint. `"none"` on a single key binds `ignore`, as today. A `"none"` binding clashes as any binding does.
- A layer that binds a sequence on the leader key itself, such as `"ctrl+g x"`, removes the default `ctrl+g = leader`. Then the leader sequences have no key until a layer binds `leader` again. The help then shows them as `leader f n`.
- `leader` also runs from the palette and as `/leader`. Both start a wait for the next key, so the statusline acts as a menu of the leader keys.
- Untested: the key reports of each terminal for Ctrl+G. Termina reads it as the chord Ctrl+G in the tests, and no real terminal is in the tests.

## Not in this change

- A timeout for a pending sequence.
- Sequences in `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`.
- Sequences of wheel steps or mouse buttons.
- A popup menu of the next keys, as in which-key. The statusline row is the only hint.
- A second leader, such as a local leader per world.
- The arrange-keys follow-ups #272 to #276. None of them blocks this change.

## Where this differs from the convention of the field

- Vim and Neovim write the leader as `<leader>` and set it with one option. Here the leader is an entry with keys, so the same rules of `[keys]` bind it, and the help lists its key.
- Vim, Emacs and tmux end a pending prefix after a timeout or on any key. Vim then sends the keys on. Here there is no timeout, and the keys of a broken sequence do nothing, as in tmux and Emacs.
- Emacs keeps the modifiers of each step apart, so `C-x C-f` and `C-x f` are two bindings. Here a later step falls back to the key with no modifier, as a single chord does.
- Most tools refuse a prefix clash only within one file. Here a later layer replaces a clashing binding of an earlier layer or of the defaults, with no notice. A layer replaces the default of its key in the same way today.

## Impact

- `crates/mu-config`, with these files:
  - `key.rs`: a new type `KeySequence` beside `KeyName`.
  - `layer.rs`: sequences in `check_keys`, and a function that drops the bindings that a later layer shadows.
  - `entries.rs`: the entry `leader`.
- `crates/mu-server/src/store.rs`: the merge drops each binding that a later layer shadows, and the canonical name of a sequence. The change `world-reload` (#246) also edits this file. The hunks here are small and only in the key code.
- `crates/mu-tui`:
  - `keymap.rs`: sequences in the keymap, the default leader and the default sequences, and the lookup of a next key.
  - `model.rs`: the pending steps. `update.rs`: the wait for a next key and its end, in the key handling only. `statusline.rs`: the hint. `view.rs` already draws the row of `statusline::cells`, so it needs no edit.
  - `registry.rs`: the entry `leader`. `entry_view.rs`: the keys of a sequence. `config.rs`: the sequences of the reply.
  - The change `world-reload` (#246) edits `update.rs`, `model.rs` and `view.rs`. The edits here stay in the key handling and do not touch the world list or the focus.
- `crates/mu-cli/src/config_verb.rs` needs no edit. It writes each key as a quoted TOML string under `[keys]`, such as `"leader l n" = "layout-next"`.
- A binding already carries its key as text. The reply gets one new field, `shadowed_keys`, in `crates/mu-proto/proto/mu/v1/portal.proto`, filled in `crates/mu-server/src/service.rs`, so that the client can drop the defaults of a replaced key (design D3).
- `docs/src/content/docs/guides/client.md`: the part on key sequences and the default rows. `world-reload` also edits this file, in another part.
