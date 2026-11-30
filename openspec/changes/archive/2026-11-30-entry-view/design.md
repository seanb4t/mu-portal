# Design

## Context

The modal of `client-overlay` is in place (`crates/mu-tui/src/modal.rs`). A `Modal` holds a kind, a title, styled lines and an offset. `help` in `crates/mu-tui/src/update.rs` fills it with one line for each entry. While a modal is open, `on_input_key` reads `model.modal_keymap`, and an unbound key does nothing. `on_paste` drops a paste. `draw_modal` in `crates/mu-tui/src/view.rs` draws the frame, the title, the range and the lines in view.

The registry (`crates/mu-tui/src/registry.rs`) holds each entry with its name, its description, its argument and its action. `candidates` already gives the values of an argument of each kind. The key context of an entry comes from `crates/mu-config/src/entries.rs`. A `Keymap` holds a list of `(Chord, EntryId)`, and `Chord::of_name` turns a key name of the configuration into a chord.

The matcher is `nucleo-matcher`. Task 1.2 read its documentation for release 0.3.1 with Context7. Task 1.3 read the ratatui documentation for `Frame::set_cursor_position` and `Span::patch_style`.

See proposal.md for the reasons, and clarify.md for the choices of the owner.

## Goals / Non-Goals

**Goals:**

- One state and one draw path for the help layout, the palette layout and the argument step.
- One matcher that the completion of #229 can call with no copy.
- The keys of an entry as a list of chords, so the key sequences of #230 show with no change to the view.

**Non-Goals:**

- A second modal kind. The view is the only content of the modal in this change.
- A general text input widget. The filter is a string that grows at its end and loses its last character.

## Decisions

### D1: The view state replaces the lines of the help modal

`ModalKind::Help` becomes `ModalKind::Entries`. The `Modal` gets a view state, `EntryView`, in a new file `crates/mu-tui/src/entry_view.rs`. It holds the layout (help or palette), the filter text, the rows, the selected row and the argument step. A row is a heading, an entry with the places of its matched characters, a value of an argument, or `no match`. The rows are built again after each change of the filter, the layout or the step. The draw turns the rows into styled lines, so the frame, the range and the clamp of `modal.rs` stay as they are.

The argument step is a field `step: Option<ArgStep>` of the view. It holds the entry, its own filter, its values and its selection. When the step opens, its values come from `candidates`, once. `modal-close` with a step sets the field to `None`, so the list comes back with its filter and its selection. From no selection in the step, `modal-down`, `modal-page-down` and `modal-top` select the first value, and `modal-up`, `modal-page-up` and `modal-bottom` the last (clarify.md, Q7). The palette layout leaves out the modal entries when it builds its rows (clarify.md, Q4).

Other choice: a second modal kind for the step. That needs a stack of modals to return to the list, and the overlay spec allows one modal.

### D2: The matcher

`crates/mu-tui/src/entry_view.rs` holds one function, `rank`. It takes a pattern and a list of texts. It returns the indices that match, with their scores and the places of their matched characters. It builds one `Matcher::new(Config::DEFAULT)` and one `Pattern::parse(filter, CaseMatching::Smart, Normalization::Smart)`. For each text it calls `Pattern::indices` with `Utf32Str::new(text, &mut buf)`, which gives the score and the places of the matched characters. Those places are not sorted, so `rank` sorts them and removes repeats. `Pattern::parse` reads each word of the filter as its own atom, and all atoms must match. It also gives `^`, `$`, `!` and `'` at the edge of a word the meaning that fzf gives them. The entry view ranks in four tiers, as the owner chose. First come the names that hold the filter as a substring, with the prefixes first. Then come the names that are a fuzzy match. Then come the descriptions that hold the filter as a substring, and last the descriptions that are a fuzzy match. An entry is in its first tier only. The substring tiers use `Pattern::new` with `AtomKind::Substring`. Inside a tier, the score orders the entries. One pass over the full text put the marks on a later word, such as the second `quit` in the description of `quit`. It also let a fuzzy match outrank an exact one. The test `the_tiers_of_the_ranking` in `crates/mu-tui/tests/update.rs` pins the order of the tiers. Rows with the same score keep the order of the registry, because the sort is stable over the registry order. The argument step calls the same function over its values. The completion of #229 calls it too.

`nucleo-matcher` comes in through `[workspace.dependencies]` of `Cargo.toml`. Its license, MPL-2.0, is allowed in `deny.toml`, as the owner chose (clarify.md, Q1), as an exception for this crate only, after the security review of the branch. The crate also goes on the list of mu-tui in `ALLOWED_CRATES` of `crates/mu-cli/tests/workspace_boundary.rs`. MPL-2.0 is copyleft per file, and mu does not change a file of the crate.

Other choices: `frizbee` and `fuzzy-matcher`, both MIT. The owner chose the matcher of Helix.

### D3: The group of an entry

`crates/mu-tui/src/registry.rs` gets the enum `Group`, with its values in the order of the headings, and a field `group` on `Entry`. The constructors `plain`, `with_arg`, `on_world` and the macro `focus_place` take the group. The help layout puts each entry under its group, in the order of the enum, and keeps the order of the registry inside a group. The group belongs to the client only, so `crates/mu-config/src/entries.rs` does not hold it.

| Group | Entries |
|---|---|
| Editor | `send`, `send-lines`, `newline`, `join-lines`, `delete-to-line-start`, `undo`, `redo`, `ignore` |
| History | `history-prev`, `history-next` |
| Scroll | the six `scroll-*` entries |
| Focus | `focus-1` to `focus-9`, `focus-next`, `focus-prev`, `focus`, `editor-next` |
| Worlds | `connect`, `disconnect` |
| Panes | `place`, `pane-hide`, `pane-size`, `pane-next` |
| Layouts | the `layout-*` entries and `arrange` |
| Modal | the modal entries |
| Client | `alert-dismiss`, `help`, `commands`, `quit` |

### D4: The keys of an entry

`Keymap` gets `keys_of(entry) -> Vec<Chord>`, the chords bound to an entry in the order of the table. `Chord` gets `name() -> KeyName`, the inverse of `Chord::of_name`. The row text joins the names with `, `, through the `Display` of `KeyName` in `crates/mu-config/src/key.rs`. A modal entry reads `model.modal_keymap`, and every other entry reads `model.keymap`. Each time the view builds its rows, it reads the keymaps. So a new layer shows on the next open.

A binding to `"none"` is a binding to the entry `ignore` in `Keymap::with_bindings`. So the row of `ignore` lists the keys that a layer removed. The design accepts that: it is what the keymap does with those keys.

### D5: Input to the view

`on_input_key` keeps its order. Arrange mode takes a key first, then the modal keymap. Some keys are not bound in the modal keymap. If such a key is a printable character with no modifier or with only Shift, it goes to `EntryView::type_char`. Every other unbound key does nothing. `on_paste` passes the paste through `clean_paste` of `crates/mu-tui/src/text.rs`. It cuts the result at the first carriage return or line feed and drops each tab and control character. Then it gives that line to the view. `modal-erase` removes the last grapheme of the filter. A change of the filter builds the rows again. In the list, it selects the first row of an entry. In the argument step with an empty input, it selects no value.

### D6: The selection and the scroll

The six move entries move the selection over the rows of an entry. They skip a heading and stop at the first and the last row of an entry. A page is `page_step` of the rows in view, as for a pane. After a move, the offset of the modal changes by the fewest lines that bring the selected row into view. The rows in view of the entry view are the inner rows of the frame less the filter row and the detail area. `rows_in_view`, `clamp` and the range on the bottom of the frame all use that count, so End shows the last entry. `clamp` still runs at the draw, so a resize keeps the rules of the overlay spec.

### D7: Running the selected entry

In the help layout, `modal-run` does nothing, because the help is for reference and navigation. In the palette layout, `modal-run` reads the selected row.

- An entry with an argument opens the argument step.
- The palette lists no modal entry, so `modal-run` never runs a modal entry, itself included.
- Every entry closes the modal, then calls `run_entry` with no argument, as a key does. An editing entry acts on the editor. `help` and `commands` open the view again in their layout, so they replace it.
- In the argument step, `modal-run` closes the modal and calls `run_entry` with the selected value, or with the text. With an empty input and no selection, it calls `run_entry` with no argument for an optional argument. For a required argument it does nothing.

`run_entry` already checks the argument and shows its warning in the alert bar, so the view adds no second check.

### D8: Help and palette

The registry gets the entry `commands` in the group Client, before `quit`. It also gets `modal-run` and `modal-erase` in the group Modal, after `modal-bottom`, with the actions `ModalRun` and `ModalErase`. `crates/mu-config/src/entries.rs` gets the same three entries at the same places: `commands` in both contexts, and `modal-run` and `modal-erase` in the modal context. The test `the_entry_table_matches_the_registry` of `crates/mu-tui/tests/keymap.rs` holds the two lists in step. `help` and `commands` share one function, `open_view(layout)`. With the view open in that layout, it closes the view. With the view open in the other layout, it switches the layout and keeps the filter. In the argument step, `help` drops the step and switches to the help with the filter of the list. There, `commands` closes the view (clarify.md, Q6). Arrange mode makes it do nothing. The default keymap of each context binds Ctrl+Shift+P to `commands`. The modal keymap binds Enter to `modal-run` and Backspace to `modal-erase`.

### D9: The draw of the view

`draw_modal` keeps the backdrop, the frame, the title and the range. The first row inside the frame is the filter row. It shows `> ` and the filter, or `type to filter` in `modal-filter`. The cursor of the terminal is at its end, through `frame.set_cursor_position`. The rows of the list fill the rows below it. In the help, a row of an entry has three columns: the name and the argument, the keys in `modal-key`, and the description. In the palette, a row has no keys column, as the owner chose, so the descriptions get the room. Each column is as wide as its widest cell in the full help layout, plus two spaces. Under the list, the detail area takes three rows: a rule in `modal-frame`, then the keys of the selected entry, or `no key`, ` · ` and its full description, wrapped to two rows. The longest description has 80 characters, so one row would cut it. A box with fewer than 2 rows for the list has no detail area. The matched characters take `modal-match` on top of their style through `Span::patch_style`, and the selected row takes `modal-selected` across the width inside the padding. The title is `Help`, `Commands`, or the name of the entry in the argument step.

When the view opens, and after each resize, its size comes from the full help layout, the filter row and the detail area. `Modal::area` reads that size and not the rows in view, so the filter does not change the box.

### D10: Theme parts

`Part` in `crates/mu-config/src/theme.rs` gets `ModalHeading`, `ModalKey`, `ModalMatch`, `ModalSelected` and `ModalFilter`, with the built-in values of the client-theme spec.

### D11: Configuration and docs

`check_keys` of `crates/mu-config/src/layer.rs` already refuses a modal entry in `[keys]`, a pane entry in `[keys.modal]` and an unknown table. It reads the contexts from `crates/mu-config/src/entries.rs`, so `commands` with the context of both is allowed in both tables with no new check. Its refusal text for `[keys.modal]` names `commands` with the modal entries, `help` and `quit`. The guide `docs/src/content/docs/guides/client.md` gets the part "Help and the palette" in the place of its part "The help". It also gets the new rows of both tables of "Default keys". It also gets the new parts and the limit of Ctrl+Shift+P. The test `the_guide_lists_every_default_key` holds the tables and the keymaps in step.

## Requirement map

| Requirement | Decision |
|---|---|
| Help opens the entry view in the help layout | D1, D3, D8 |
| Palette opens the entry view in the palette layout | D1, D8 |
| Help and palette close or switch the view | D8 |
| A row shows the entry, its keys and its description | D9 |
| The keys of an entry come from the keymaps in use | D4 |
| The filter takes the typed text | D5, D9 |
| Backspace and a paste edit the filter | D5 |
| The filter ranks the entries that match | D2 |
| The view marks the match | D2, D9 |
| The view has a selection | D6, D9 |
| The move entries move the selection | D6 |
| Enter runs the selected entry | D7 |
| The argument step asks for the argument | D1, D2 |
| Enter in the argument step runs the entry | D7 |
| A move selects a value in the argument step | D1, D6 |
| The view keeps its size while the filter changes | D9 |
| The content of a modal gives its size | D9 |
| A modal scrolls its lines | D6 |
| A modal has its own key context | D5 |
| The default keys of the modal context | D8, D11 |
| The modal closes before the alert bar | D1, D7 |
| A modal takes the mouse while it is open | D6 |
| The keys table binds a key to an entry | D8, D11 |
| The keys table holds the panes context | D11 |
| The table keys.modal binds the keys of a modal | D8, D11 |
| A bad binding of a modal key makes its layer bad | D11 |
| Each entry has one group | D3 |
| Each front end runs an entry the same way | D7 |
| The entry view parts have a style | D10 |
| The built-in styles of the entry view parts | D9, D10 |

## Reuse

- The view state lives in `crates/mu-tui/src/entry_view.rs` (new). It follows the arrange-mode state of `crates/mu-tui/src/arrange.rs`: a state in the model that takes keys while it is set.
- The modal frame, size, range and clamp stay in `crates/mu-tui/src/modal.rs`, and the draw stays in `draw_modal` of `crates/mu-tui/src/view.rs`.
- The values of an argument come from `candidates` in `crates/mu-tui/src/registry.rs`.
- Running an entry reuses `run_entry` and `act_modal` of `crates/mu-tui/src/update.rs`.
- The keys of an entry come from `Keymap` in `crates/mu-tui/src/keymap.rs`, and their names from `KeyName` in `crates/mu-config/src/key.rs`.
- The page of a move is `page_step` of `crates/mu-tui/src/pane.rs`.
- The cursor of the filter follows the cursor of the editor in `crates/mu-tui/src/view.rs`.
- The entry names and contexts are `crates/mu-config/src/entries.rs`. The bad bindings stay in `check_keys` of `crates/mu-config/src/layer.rs`.
- The new parts follow the modal parts in `crates/mu-config/src/theme.rs`.
- The matcher is `nucleo-matcher`, through `Cargo.toml` and `deny.toml`.
- Tests follow the modal tests of `crates/mu-tui/tests/update.rs` and `crates/mu-tui/tests/app.rs`, and the helpers of `crates/mu-tui/tests/support/mod.rs`. They also follow the key tests of `crates/mu-tui/tests/keymap.rs` and the binary tests of `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: While the view is open, no key, paste or mouse event changes the text of an editor or sends a text to a world. The keys of `modal-run`, `modal-close`, `help`, `commands` and `quit` are outside this rule, because those entries close the modal before they act. Enforced: `crates/mu-tui/src/update.rs`. Test: the property test `no_input_reaches_a_pane_while_a_modal_is_open` in `crates/mu-tui/tests/update.rs`. Its generator leaves out the keys of those five entries and keeps every typed character.
- I2: The selection is always on a row of an entry or of a value, and that row is in view. In the argument step with an empty input, it can also be on no row. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: the property test `the_selection_stays_on_an_entry_in_view` in `crates/mu-tui/tests/update.rs`, over filters, moves and screen sizes.
- I3: The frame of the view keeps its size while the filter, the layout or the step changes. Enforced: `crates/mu-tui/src/modal.rs`. Test: `a_filter_does_not_shrink_the_view` in `crates/mu-tui/tests/app.rs`, and the property test `the_frame_stays_inside_the_margin` over filters too.
- I4: The keys in the row of an entry are the chords that the keymap of its context binds to it, and no other. Enforced: `crates/mu-tui/src/keymap.rs`. Test: `the_keys_of_an_entry` in `crates/mu-tui/tests/update.rs`, and `the_keys_of_a_layer` and `a_removed_key_does_not_show` in `crates/mu-cli/tests/client.rs`.
- I5: Each entry has one group, and each group holds an entry. Enforced: `crates/mu-tui/src/registry.rs`. Test: `each_group_holds_an_entry` in `crates/mu-tui/tests/app.rs`.
- I6: Each default key of each context is a row of the guide, and each row of the guide is a default key. Enforced: `crates/mu-tui/src/keymap.rs` and `docs/src/content/docs/guides/client.md`. Test: `the_guide_lists_every_default_key` in `crates/mu-tui/tests/keymap.rs`.

## Not covered

- The fzf signs `^`, `$`, `!` and `'` in the filter. `Pattern::parse` gives them their meaning, and no test pins them.
- The feel of the ranking on long filters. The matcher owns the score. The tests pin only the first row for a few filters.
- The values of an argument that change while the argument step is open, such as a world that the server adds. The step reads the values one time, as it opens.
- A terminal without the kitty keyboard protocol sends Ctrl+Shift+P as Ctrl+P. The guide names the limit, and `/commands` still opens the view.
- The row of `ignore` lists the keys that a layer bound to `"none"`, because the keymap binds them to `ignore` (D4).
- A character that is wider than one column in the filter. The width comes from `crates/mu-tui/src/width.rs`, as for the editor, and no test pins it here.

## Risks / Trade-offs

- [Enter after Ctrl+Shift+P sends the text of the editor, because `send` is the first entry] → The proposal names it. The text is the text that Enter sends with no view. In the help, Enter does nothing.
- [MPL-2.0 enters the license policy] → The owner chose it (clarify.md, Q1). The exception names `nucleo-matcher` only, so `cargo deny check` still refuses MPL-2.0 for any other crate.
- [nucleo-matcher 0.3.1 takes a slice past its allocation for a long text] → The view matches no text longer than 256 bytes. Every entry and every name of mu is shorter.
- [Typed characters and bound letters share the keys] → A layer that binds a plain letter in `[keys.modal]` loses that letter in the filter. The guide says so.

## Migration Plan

None.

## Open Questions

None.
