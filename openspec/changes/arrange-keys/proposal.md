# Proposal

## Why

Two kinds of binding in the client are not configurable. Arrange mode reads its keys from its own code: the letters that pick a block, Enter, Esc, the arrow keys and `= < > - +`. The mouse wheel is bound only by default, and no table of a client layer can name a step of the wheel. The owner's rule is that the client layers configure every key binding. The guide, the default keymaps and the configuration stay in step. GitHub issue #232 tracks this change. It builds on the key context of `client-overlay` (#231).

## What Changes

- A new key context, `arrange`, with the table `[keys.arrange]`. It follows the rules of `[keys.modal]`. It has its own entries and the key names of `[keys]`, and it merges key by key. An entry that does not run in the context makes the layer bad. While arrange mode is on, each key goes to this context, and `[keys]` does not apply.
- New entries that run only in arrange mode, in a new help group `Arrange`:
  - `arrange-save` (Enter) and `arrange-cancel` (Esc).
  - `arrange-pick-1` to `arrange-pick-26` (the letters `a` to `z`). Each one picks the block of its slot, in the order of the screen, as `focus-1` to `focus-9` do for worlds.
  - `arrange-above`, `arrange-below`, `arrange-left` and `arrange-right` (the arrow keys) place the pick on that side of the second block.
  - `arrange-stack` (`=`), `arrange-grow` (`>`), `arrange-shrink` (`<`), `arrange-hide` (`-`) and `arrange-add` (`plus`).
- `[keys.arrange]` also binds `undo` (Ctrl+Z) and `quit` (Ctrl+C). Today Ctrl+C does nothing in arrange mode.
- The mark of a block and the last row of arrange mode show the keys of the arrange keymap. So a rebind changes what the screen shows.
- Two new key names, `wheel-up` and `wheel-down`, bind a step of the mouse wheel in `[keys]` and in each key context table. The defaults do not change: the panes scroll 3 rows, a modal and the completion menu move the selection one row, and arrange mode binds no wheel step.
- The completion menu takes its wheel steps from `[keys.completion]`. Today it takes them from the modal context.
- The part "Default keys" of the client guide lists the arrange table and the wheel step of each context. The test that compares the guide with the default keymaps covers both.
- The proto reply of the client configuration gets a field for the arrange bindings, and `mu config show` prints `[keys.arrange]` with the source of each binding.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-config`: the table `[keys.arrange]` and its bad bindings, the wheel key names, and the list of tables that `[keys]` holds.
- `layout-editing`: arrange mode gets its own key context, its default keys, and marks and a last row that come from the keymap. The rule that a plain letter always picks a block goes away, because `[keys]` no longer applies in the mode.
- `client-overlay`: a wheel step in an open modal or in the completion menu runs the wheel binding of its context.
- `client-commands`: the group `Arrange`, between `Layouts` and `Modal`.
- `entry-view`: ten headings in the help, the keys of an arrange entry from the arrange keymap, and no arrange entry in the palette.

## Choices the owner will notice

- Keys: the defaults of arrange mode stay as they are today. Enter saves, Esc cancels, `a` to `z` pick, the arrows place, `=` stacks, `>` and `<` resize, `-` hides and `+` adds. Ctrl+Z undoes. Ctrl+C now quits.
- 26 pick entries. They fill one group of the help. They are the cost of a pick key that you can move, as `focus-1` to `focus-9` are.
- No leader key or key sequence. Arrange mode is its own context, so a plain letter cannot clash with `[keys]`. Key sequences are #230.
- A pick slot with no key shows no mark. Its block can still move with a drag.
- Each mark shows the key name of its slot in uppercase, such as `A` as today, or `F2` or `CTRL+A`.
- The last row shows each key by its key name, as the help does: `enter save  esc cancel ...`. Today it shows `Enter save  Esc cancel ...`.
- A key with modifiers and no binding takes the binding of the plain key, as in `[keys]` and `[keys.modal]`. So Ctrl+A picks the block of `a`. Today a letter with a modifier does nothing.
- `[keys.arrange]` binds only the arrange entries, `undo` and `quit`. F1 and Ctrl+Shift+P do nothing in arrange mode, as today.
- `wheel-up` and `wheel-down` take no modifier. `ctrl+wheel-up` is a bad key name. A wheel step with a modifier held runs the binding of the plain step, as today.
- `none` on a wheel name makes that step do nothing.
- A plain letter bound in `[keys]`, such as `a = "undo"`, no longer matters in arrange mode. The scenario that tests it stays, because the letter still picks.
- `[keys.arrange]` is no longer an example of a bad table. The guide and the spec use `[keys.editor]` instead.
- Untested: horizontal wheel steps. No terminal test covers them, and they stay unbound.

## Not in this change

- Key sequences and a leader key (#230). The wheel names go in a key table as one key. A later sequence parser can refuse them inside a sequence.
- Configurable mouse buttons and drags. A drag in arrange mode and a drag of a rule stay as they are.
- Horizontal wheel steps.
- Help or the list of commands over arrange mode.
- Redo in arrange mode.

## Where this differs from the convention of the field

- Editors with a "jump" mode, such as ace-jump or vimium hints, often set the hint letters with one string option. Here each slot is an entry with its own key, so the same rules of `[keys]` apply, and the help lists each key.
- Most terminal programs treat the wheel as a mouse event apart from keys. Here a wheel step is a key name in the key tables, so one table holds every binding of a context.

## Impact

- `crates/mu-config`: `key.rs` (the wheel key names), `entries.rs` (the arrange context, its entries and a set of contexts per entry), `layer.rs` (the table `[keys.arrange]` and its errors).
- `crates/mu-tui`, with these files:
  - `keymap.rs`: the arrange keymap, and wheel bindings from key names.
  - `arrange.rs`: keys through the keymap, and the marks and the last row from the keymap.
  - `registry.rs`: the entries and the group `Arrange`.
  - `update.rs`: the wheel of the completion menu and of arrange mode.
  - `config.rs`, `entry_view.rs` and `view.rs`: the arrange keymap from the reply, in the help and in the marks.
- `crates/mu-proto/proto/mu/v1/portal.proto`: the field `arrange_bindings` in the reply of the client configuration.
- `crates/mu-server/src/store.rs` and `service.rs`: the arrange bindings in the reply. `crates/mu-cli/src/config_verb.rs`: the table in `mu config show`. The change `server-verbs` (#212) edits these files in parallel. These hunks only add lines.
- `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/guides/layouts.md`: the arrange table, the wheel names and the defaults. `docs/src/content/docs/architecture/terminal-client.mdx` and `docs/src/content/docs/contributing/tui-style.md`: the arrange context. The test `the_guide_lists_every_default_key` holds the guide and the keymaps in step.
