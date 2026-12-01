# Design

## Context

See proposal.md for the reason and the scope. The client already has these parts:

- `KeyContext` and `Contexts` in `crates/mu-config/src/entries.rs` name the key contexts and the contexts of each entry. `Contexts` is an enum of five fixed sets.
- `key_tables` and `check_keys` in `crates/mu-config/src/layer.rs` split `[keys]` into its tables and check each binding against its context.
- The server store, `crates/mu-server/src/store.rs`, already merges and checks each table of `KeyContext::ALL`. Only the build of `ClientConfig` names each table.
- `Keymap` in `crates/mu-tui/src/keymap.rs` maps a `Chord` or a `Wheel` step to an `EntryId`. It has a default keymap for each context, and `with_bindings` puts the bindings of a reply over it.
- `arrange_key` in `crates/mu-tui/src/arrange.rs` matches `KeyCode` values. Only `undo` comes from a keymap, the keymap of the panes.
- `on_mouse` in `crates/mu-tui/src/update.rs` sends a wheel step to the modal keymap while any modal is open, also the completion menu. Arrange mode ignores the wheel.

## Goals / Non-Goals

**Goals:**

- One path for every key context: the table, the check, the reply field, the keymap and the guide table.
- A wheel step that a key table binds as a key, with no second table.
- Arrange mode that runs entries, so the help lists its keys as it lists the others.

**Non-Goals:**

- A general input type for keys, wheel steps and mouse buttons. Key sequences (#230) can add one later.
- A change to the drag of arrange mode.

## Decisions

### D1: `Contexts` becomes a set

`Contexts` becomes a small set of `KeyContext` values with `const` constructors, such as `Contexts::PANES`, `Contexts::ARRANGE` and `Contexts::ALL`, and a `const fn union`. `has` keeps its signature. With a fourth context, the enum needs a variant for each new mix, such as panes and arrange for `undo`.

`KeyContext` gets `Arrange`, with the table name `ARRANGE_TABLE = "arrange"`. `KeyContext::ALL` gets it as its fourth value. `KeyTables` gets the field `arrange`. `key_tables` reads it, and `to_keys` writes it. The reason of a bad table lists `modal`, `completion` and `arrange`.

`check_keys` gives the reason for a bad context from the context of the table and the contexts of the entry. A new arm covers `KeyContext::Arrange`: "`<entry>` does not run in arrange mode: keys.arrange binds the arrange entries, undo and quit". The arm for the panes names the right table for an arrange entry: "`<entry>` runs only in arrange mode, so bind it in keys.arrange".

Alternative: two more enum variants. It was refused, because each later context adds variants again.

### D2: The arrange entries

`ENTRY_NAMES` gets the arrange entries of the proposal, each with `Contexts::ARRANGE`. `undo` gets `PANES | ARRANGE`. `quit` keeps `ALL`, which now holds the arrange context.

The registry gets the same entries in a new group `Arrange`, after `Layouts`. A macro builds the 26 pick entries, as `focus_place!` builds `focus-1` to `focus-9`. Each entry builds `Action::ArrangeStep(ArrangeAct)`. `Action::Arrange` already names the action that starts the mode, so the new variant has its own name. Both live in the `Action` enum of `crates/mu-tui/src/update.rs`. `ArrangeAct` has one value for each kind of entry, `Pick(u8)` for a slot, and `Undo`. `run_entry` sends it to `Model::arrange_act`.

An arrange entry is no command. The completion and the command path already refuse an entry that does not run in the panes. But the reason of `check_command` in `crates/mu-tui/src/update.rs` says that the entry acts only on an open modal. It gets a second reason for an entry that runs in arrange mode: "`/<name>` is not a command, because it acts only in arrange mode".

### D3: The arrange keymap

`Keymap::arrange()` holds the default keys of the spec. `Keymap::default_of(KeyContext::Arrange)` gives it, and `with_bindings` handles the context as it handles the modal context: `none` binds `ignore`, so the key does not fall back to the key with no modifier. `Model` gets `arrange_keymap`, and `apply_config` fills it from `reply.arrange_bindings`.

`arrange_key` looks the key up with `Keymap::get`. So a key with modifiers and no binding takes the binding of the plain key, as in the modal context. `undo` does not go to `run_entry`, because `Action::Undo` undoes the text of the editor. In arrange mode, `undo` runs `ArrangeAct::Undo`, which pops the undo list of the mode, as the last arm of `arrange_key` does today. Each other entry goes to `run_entry`. So `quit` keeps its own code, and the quit that waits for a second press works. `ignore` and an unbound key do nothing. No key reaches the editor.

`arrange_act` holds the bodies that `arrange_key` holds today, one for each `ArrangeAct`. `arrange_letter(char)` becomes `arrange_pick(slot)`, so the slot comes from the entry and not from the character. The text of a refused pick names the key of the slot.

Alternative: a match on the key codes, with a table of key codes from the configuration. It was refused, because the help cannot list those keys, and undo and quit then need a second path.

### D4: The marks and the last row come from the arrange keymap

`arrange::marks` takes the arrange keymap. The mark of slot N is the first chord of `arrange-pick-N`, by its key name in uppercase. A slot with no chord gives no mark. `view.rs` passes `model.arrange_keymap`.

The last row lists each part by the first key name of its entry: `enter save  esc cancel  a-z pick  up/down/left/right place  = stack  </> size  - hide  plus add`. If slots 1 to 26 are `a` to `z`, the pick part shows `a-z`. Else it shows `marks`. A part whose entries have no key is left out. The row of a pick and the list of `arrange-add` use the same key names. The text of a refused move does not change.

### D5: Wheel steps are key names

`Key` in `crates/mu-config/src/key.rs` gets `WheelUp` and `WheelDown`, with the names `wheel-up` and `wheel-down`. `KeyName::parse` refuses a modifier with them: "the wheel takes no modifier". `Display` writes them back.

In `mu-tui`, `Chord::of_name` returns `Option<Chord>`, with no chord for a wheel name. `Wheel::of_key` gives the step of a wheel key. `with_bindings` sends a wheel name to `bind_wheel`, and `none` to `unbind_wheel`, so the step finds no entry and does nothing. `Keymap::wheels()` gives each step and its entry, for the guide test.

`wheel` in `crates/mu-tui/src/update.rs` runs the entry of a step of the panes between `snapshot` and `edited_since`, as `on_input_key` does for a key. So a step bound to an editing entry, such as `newline`, keeps the ghost text and the undo steps of completion right.

`Keymap::completion()` binds both steps to `modal-up` and `modal-down`. `on_mouse` takes the step from `completion_keymap` while the menu is open, from `modal_keymap` while the entry view is open, and from `arrange_keymap` in arrange mode. The arrange keymap binds no step, so the wheel does nothing there, as today. The modifiers of a mouse report are not read, as today.

Alternative: a table `[wheel]` beside `[keys]`. It was refused, because each context then needs two tables, and that breaks the rule of one table for each context.

### D6: The reply carries the arrange table

`GetClientConfigResponse` gets `repeated Binding arrange_bindings = 16`. `ClientConfig` in `store.rs` gets `arrange_bindings` from `keys.arrange`, and `service.rs` copies it into the reply. `config_verb.rs` adds `(KeyContext::Arrange, &reply.arrange_bindings)` to its list, so `mu config show` prints `[keys.arrange]` with the source of each key. The merge, the checks and the source paths of the store loop over `KeyContext::ALL`, so they need no edit.

These four files are also edited by the change `server-verbs` (#212). Each hunk here only adds a field or one row.

### D7: The help shows the keys of an arrange entry

`EntryView::new` takes the arrange keymap too. An entry that runs in the panes shows the keys of the panes. An arrange entry shows the keys of the arrange keymap. Each other entry shows the keys of the modal keymap. The wheel steps show by their key names, `wheel-up` and `wheel-down`.

### D8: The guide holds four tables, with the wheel rows

The part "Default keys" of `docs/src/content/docs/guides/client.md` gets a fourth table, "The keys of arrange mode, which `[keys.arrange]` changes". Each table gets a row for each wheel step that its context binds: `wheel-up` and `wheel-down`. The sentence "No table binds the wheel or the keys of arrange mode" goes. The guide also gets a part "The keys of arrange mode", as the modal and the completion menu have. The list of bad layers names `[keys.arrange]`. `docs/src/content/docs/guides/layouts.md` says that `[keys.arrange]` changes the keys of its table.

`guide_tables` in `crates/mu-tui/tests/keymap.rs` reads a wheel row as a wheel pair. `the_guide_lists_every_default_key` compares four tables: chords and wheel steps, for each context.

`docs/src/content/docs/contributing/tui-style.md` names the key contexts of a modal. It gets one sentence on the arrange context.

## Requirement map

| Requirement | Decision |
|---|---|
| A bad binding of a modal key makes its layer bad | D1 |
| The keys table holds the panes context | D1, D2 |
| The table keys.arrange binds the keys of arrange mode | D1, D3, D6 |
| A bad binding of an arrange key makes its layer bad | D1, D2 |
| A wheel name binds a step of the mouse wheel | D5, D6 |
| A wheel name takes no modifier | D5 |
| Arrange mode marks each block | D4 |
| Arrange mode moves a block with three keys | D3 |
| Arrange mode adds, hides and resizes | D3, D4 |
| Enter saves and Esc restores | D3 |
| Arrange mode has its own key context | D2, D3, D5 |
| The default keys of arrange mode | D3, D8 |
| The marks and the last row show the keys of the arrange keymap | D4 |
| A modal takes the mouse while it is open | D5 |
| The guide lists the default keys of each context | D8 |

## Reuse

- The arrange context follows the completion context: `crates/mu-config/src/entries.rs`, `crates/mu-config/src/layer.rs`, `crates/mu-tui/src/keymap.rs` and `crates/mu-tui/src/config.rs`.
- The pick entries follow `focus_place!` in `crates/mu-tui/src/registry.rs`.
- `ArrangeAct` follows `ModalMove` and `Action::ModalScroll` in `crates/mu-tui/src/modal.rs` and `crates/mu-tui/src/registry.rs`.
- The reply field follows `completion_bindings` in `crates/mu-proto/proto/mu/v1/portal.proto`, `crates/mu-server/src/store.rs`, `crates/mu-server/src/service.rs` and `crates/mu-cli/src/config_verb.rs`.
- The guide test extends `guide_tables` in `crates/mu-tui/tests/keymap.rs`.
- The arrange tests extend `crates/mu-tui/tests/arrange.rs`, and the key name tests extend `crates/mu-config/tests/keys.rs`.

## Invariants

- I1: The guide lists each default key and each default wheel step of each of the four contexts, and no other. Enforced: `crates/mu-tui/tests/keymap.rs`. Test: `the_guide_lists_every_default_key`.
- I2: Each arrange entry has a default key in the arrange keymap. Enforced: `crates/mu-tui/src/keymap.rs`. Test: `each_arrange_entry_has_a_default_key`.
- I3: A wheel name with a modifier is no key name, and each good key name reads back from its canonical text. Enforced: `crates/mu-config/src/key.rs`. Test: `key_names_read_back` and `a_wheel_name_takes_no_modifier`.
- I4: An arrange entry binds only in `[keys.arrange]`, and `[keys.arrange]` binds only arrange entries, `undo` and `quit`. Enforced: `crates/mu-config/src/layer.rs`. Test: `an_arrange_entry_in_the_other_tables` and `an_entry_of_the_panes_in_the_arrange_table`.
- I5: In arrange mode, no key reaches the editor or a world, and `undo` changes the layout and not the editor text. Enforced: `crates/mu-tui/src/arrange.rs`. Test: `typing_in_arrange_mode` and `undo_keeps_the_editor_text`.
- I6: The tables of `KeyContext::ALL` are the only tables that `[keys]` takes. Enforced: `crates/mu-config/src/layer.rs`. Test: `an_unknown_key_context`.

## Not covered

- More than 26 blocks. A block past slot 26 has no mark and moves only with a drag, as today.
- A layer that removes every key of `arrange-save` and `arrange-cancel`. Then only `quit` or a new configuration ends the mode. The guide says so, as it does for `modal-close`.
- Horizontal wheel steps. The terminal can report them, and they stay unbound.
- Shift with a letter, and a letter with Caps Lock, in arrange mode. The terminal reports an uppercase letter, which `Keymap::get` looks up as Shift and the letter, then as the uppercase letter alone. No default binds either, so nothing picks, as today. A layer can bind `shift+a`.
- A wheel step with a modifier. It runs the binding of the plain step. No key name can bind it apart.
- The key reports of each terminal for `=`, `<`, `>` and `+` with Shift. The fallback to the plain key covers a report with Shift. No terminal test checks it.

## Risks / Trade-offs

- [The four server and CLI files also change in `server-verbs` (#212).] → Each hunk only adds lines. The branch that merges second rebases and keeps both.
- [26 entries make the help long.] → They sit in their own group, `Arrange`, at the end of the layout entries. The filter of the help finds them.
- [`Chord::of_name` now returns an option.] → Each caller is in `mu-tui` and its tests. A caller with a wheel name handles it through `Wheel::of_key`.

## Migration Plan

None. No release is published, so no layer needs a migration.

## Open Questions

None.
