# Design

## Context

See proposal.md for the reason. The terminal client follows the Elm shape: one `update` changes the `Model`, and one `view` draws it. These facts of the current code shape this design.

- `view` in `crates/mu-tui/src/view.rs` draws the panes, then the alert bar, then the marks of arrange mode. The alert bar is the one element that draws over a pane. It clears its row with ratatui's `Clear` and moves no pane.
- `on_input_key` in `crates/mu-tui/src/update.rs` gives a key to arrange mode first. Otherwise it looks the key up in the keymap and runs the entry, or it gives the key to the editor. A paste and the mouse have their own paths in the same file. `on_mouse` writes `model.hover` before any other check, and the view lights the rule under the hover.
- The keymap of `crates/mu-tui/src/keymap.rs` has one table. Up and Down run `history-prev` and `history-next`. `scroll-up` and `scroll-down` build `ScrollRows(-3)` and `ScrollRows(3)`, and only the wheel runs them by default.
- The client gets its bindings from the server, in the field `bindings` of `GetClientConfigResponse` in `crates/mu-proto/proto/mu/v1/portal.proto`. The server checks each layer with `check_keys` of `crates/mu-config/src/layer.rs`, in `crates/mu-server/src/store.rs`, and merges `[keys]` key by key.
- `help` in `crates/mu-tui/src/update.rs` writes one reply line for each entry of `ENTRIES` in `crates/mu-tui/src/registry.rs`.
- The documentation read for this design is ratatui 0.30.2, the release of the pinned fork, and serde 1.0.229. In ratatui, `Block::bordered().border_type(BorderType::Rounded)` draws the corners `╭`, `╮`, `╰` and `╯`. `Block::title_bottom` puts a `Line` on the bottom border. `Clear` resets the cells of its area before a popup draws. `Buffer::set_style` sets a style on each cell of an area, and a cell adds the fields of that style to its own style. In serde, an untagged enum tries each variant in order, and `flatten` does not work with `deny_unknown_fields`.

## Goals / Non-Goals

**Goals:**

- One place in the model holds the open modal.
- Every key, paste and mouse event passes one gate before it reaches a pane.
- Each key of the modal comes from the configuration, and the guide lists each default key.
- A modal that the next changes (#221, #229, #230) can fill with other content and keys, with no second draw path.

**Non-Goals:**

- A text input inside a modal. #221 adds it.
- An anchor other than the center. #229 adds the place next to a pane.
- A stack of modals.
- Key contexts for arrange mode and for the wheel. The proposal lists them under Not in the change.

## Decisions

### D1: The model holds `Option<Modal>`

`Model` gets the field `modal: Option<Modal>`. A `Modal` holds its kind, its title, its lines and its scroll offset. The kind is an enum with one value, `Help`, so `help` can tell whether the open modal is the help modal. The lines are styled text, the same type that a pane draws. So #221 can add the keys and the groups to a line with no new type.

Other choice: a modal as a block of the layout. Each cell of the layout belongs to one pane, and the proposal keeps floating windows out of this change. So the modal stays in the model, next to `arrange`.

### D2: A key context is a second keymap

The model holds two keymaps: the keymap of the panes, as now, and the keymap of the modal context. Both are the type `Keymap` of `crates/mu-tui/src/keymap.rs`. Each entry of the registry gets a context: panes, modal, or both. The seven modal entries have the context modal. `help` and `quit` have both. Every other entry has panes.

`on_input_key` checks arrange mode first, then `model.modal`. With a modal open, it looks the key up in the keymap of the modal context. A bound key runs its entry through `run_entry`, as any key does. An unbound key returns no effect, so it never reaches the editor or the keymap of the panes. The paste path returns no effect while a modal is open.

The command parser refuses an entry whose context is modal, the same way it refuses an entry that edits the text. So `/modal-close` is a bad command.

Other choice: one keymap, with the history entries scrolling the modal while it is open. That keeps one table, but a key named for the history then scrolls. #221 then needs more such exceptions for Enter and for typed text. Helix and Zellij bind keys per mode for this reason.

### D3: The configuration of the modal context

`[keys]` in `crates/mu-config/src/layer.rs` becomes a table of bindings plus one optional table, `modal`. Each value of `[keys]` is the untagged enum `KeyValue`: a binding, which is a string, or a table of bindings. So a check can name a table other than `modal`, such as `[keys.arrange]`. A field `modal` beside a flattened map of the bindings cannot do that, because the error of a table in the map names no key. `check_keys` takes the context of the table that it checks. In `[keys]`, an entry of the context modal is bad. In `[keys.modal]`, an entry of the context panes is bad. Any table in `[keys]` other than `modal` is a value of the wrong type, so the layer is bad, and the notice names the table.

The server merges `[keys.modal]` key by key, in the same pass as `[keys]`, in `crates/mu-server/src/store.rs`. `GetClientConfigResponse` gets the field `modal_bindings`, with the type `Binding`, after the last field. The path of a modal key in `sources` is `keys.modal.<key>`, and `mu config show` prints it with its source. The project keeps no old field and no alias before its first release, so the field needs no fallback.

The client builds the keymap of the modal context from its defaults and `modal_bindings`. It does this as `crates/mu-tui/src/config.rs` builds the keymap of the panes.

### D4: The mouse gate comes first

`on_mouse` checks `model.modal` before it writes `model.hover` and before arrange mode. With a modal open, a step of the wheel runs `modal-up` or `modal-down` once, and every other event returns no effect. So a move lights no rule.

### D5: Scroll in the modal

The modal entries move the offset: one line for `modal-up` and `modal-down`, one page for the page entries, and the first or the last line for `modal-top` and `modal-bottom`. A page step comes from one helper, `page_step(rows)`, which gives the rows less one and at least 1. `PaneState::scroll_pages` in `crates/mu-tui/src/pane.rs` calls the same helper, so the two steps cannot drift.

The rows in view come from the screen of the last frame, at least 1. Before the first frame the screen is 0 by 0, so the rows in view are 1. The offset is clamped on each move to the range from 0 to the line count less the rows in view, with saturating arithmetic. A modal that fits has the range 0 to 0. `draw_modal` clamps the offset again with the rows of the frame that it draws, and writes the clamped offset back to the model. So a resize that grows the modal never leaves an empty row after the last line.

### D6: The view draws the modal last, inside a margin

`view` calls `draw_modal` after the alert bar and after the marks of arrange mode. `draw_modal`:

1. Patches the style of `modal-backdrop` onto each cell of the frame, so a style with no field changes no cell.
2. Computes the size. The width is the longest line plus 4, and the height is the lines plus 2. It clamps the size to the screen less 2 columns on each side and 1 row above and below, and it centers the box. On a screen of 40 columns and 12 rows, that gives the columns 3 to 38 and the rows 2 to 11.
3. Draws `Clear` on the box. Then it draws a `Block` with rounded borders in `modal-frame` and the title in `modal-title`. When the lines do not fit, it draws the range `<first>-<last>/<count>` on the bottom border.
4. Draws the lines in view in `modal`, with one column of padding on each side.

The size comes from the screen of each frame, so a resize needs no event of its own.

Other choice: the area of `main` as the bounds of the modal. A modal over the whole screen is the convention of lazygit and Zellij, and it does not depend on where `main` is in the layout.

### D7: Help fills a modal

`help` builds the lines as it does now: the name, the text of the argument, `: ` and the description. It opens a `Modal` of the kind `Help` with the title `Help`, and it no longer calls `model.reply`. If the help modal is open, `help` closes it. F1 binds to `help` in the default keymap of each context. `/help` from the editor runs the same entry, so the command clears the editor and opens the modal.

### D8: Four new parts of the theme

`Part` in `crates/mu-config/src/theme.rs` gets `Modal`, `ModalFrame`, `ModalTitle` and `ModalBackdrop`, with the names `modal`, `modal-frame`, `modal-title` and `modal-backdrop`. `ALL` grows to 17, and the built-in values follow the client-theme spec. `modal-backdrop` has no built-in field, as clarify.md Q3 decided.

### D9: The guide lists every default key, and a test holds it

The guide `docs/src/content/docs/guides/client.md` gets the part "Default keys", with one table for each context: the panes and the modal. Each row is a key name and its entry. The test `the_guide_lists_every_default_key` in `crates/mu-tui/tests/keymap.rs` reads both tables from the guide. It compares each table, as a set of pairs, with the default keymap of its context. A default key that the guide does not list fails the test, and so does a row of the guide that no default holds. The wheel and the keys of arrange mode are not in the tables, because no table of the configuration binds them.

### D10: Proof of the look

The tests read cells, as the TUI style page asks. New `insta` snapshots in `crates/mu-tui/tests/app.rs` keep the help modal on a screen of 80 by 24 and on a screen of 40 by 12. Cell tests read the frame glyph, the style of the title and the backdrop. The tests of the built binary in `crates/mu-cli/tests/client.rs` cover F1, `/help`, typed text, Ctrl+C and the modal keys of a layer with a server. Those scenarios need the record of player events or the configuration of a server.

## Risks / Trade-offs

- [Typed text is lost while a modal is open] → The modal opens only on a key or a command of the user. The editor keeps its text.
- [A layer removes every key of `modal-close`] → The modal then has no key that closes it. Ctrl+C still quits unless the layer removes it too. The client allows this, as `[keys]` allows a layer to remove Ctrl+C.
- [The box-drawing corners draw badly in some fonts] → The frame uses the same box-drawing set that the rules between panes use. The tests read the characters, not their look.
- [`[keys]` holds a table and bindings in one TOML table] → A key is one character or a special key name, so no key name is the word `modal`. The table name and a key name cannot meet.

## Requirement map

| Requirement | Decision |
|---|---|
| A modal draws over the panes and moves none | D1, D6 |
| The content of a modal gives its size | D6 |
| A modal has a frame and a title | D6, D8 |
| A modal scrolls its lines | D5, D6 |
| A scroll stays inside the lines of a modal | D5 |
| A modal has its own key context | D2 |
| The default keys of the modal context | D2, D9 |
| The modal closes before the alert bar | D2 |
| A modal takes the mouse while it is open | D4 |
| Help opens the help modal | D7 |
| A reply shows only in the notices output | D7 |
| One registry names each entry | D7 |
| Quit by command | D7 |
| Each part of the chrome has a style | D8 |
| The built-in styles of the modal parts | D6, D8 |
| The table keys.modal binds the keys of a modal | D3 |
| A bad binding of a modal key makes its layer bad | D3 |

## Reuse

- The modal state follows the arrange-mode state in `crates/mu-tui/src/arrange.rs`: an `Option` in the model that takes the keys while it is set.
- The keymap of the modal context is the type `Keymap` of `crates/mu-tui/src/keymap.rs`, and it is built as `crates/mu-tui/src/config.rs` builds the keymap of the panes.
- The check of `[keys.modal]` extends `check_keys` of `crates/mu-config/src/layer.rs`, and the merge extends the merge of `[keys]` in `crates/mu-server/src/store.rs`. `mu config show` in `crates/mu-cli/src/config_verb.rs` prints the modal keys with `keyed_path`.
- The field `modal_bindings` reuses the message `Binding` of `crates/mu-proto/proto/mu/v1/portal.proto`.
- `draw_modal` follows `draw_alert_bar` in `crates/mu-tui/src/view.rs`: it clears its cells with `Clear` and draws over a pane.
- `page_step` comes out of `PaneState::scroll_pages` in `crates/mu-tui/src/pane.rs`.
- The lines of help come from `help` in `crates/mu-tui/src/update.rs`.
- The new parts follow the notice parts in `crates/mu-config/src/theme.rs` and their use in `crates/mu-tui/src/theme.rs`.
- The entry name list is `crates/mu-config/src/entries.rs`.
- Tests follow the alert-bar snapshots in `crates/mu-tui/tests/app.rs`, the helpers in `crates/mu-tui/tests/support/mod.rs`, and the key tests in `crates/mu-tui/tests/keymap.rs`. The test of the guide follows the rule-over-text tests of `crates/mu-cli/tests/repo_config.rs`.
- The frame is ratatui's `Block` with `BorderType::Rounded`, and the clear is ratatui's `Clear`. Both are in the pinned ratatui fork that `Cargo.toml` names.

## Invariants

- I1: While a modal is open, no key, paste or mouse event changes the text of an editor or sends a text to a world. Enforced: `crates/mu-tui/src/update.rs`. Test: the property test `no_input_reaches_a_pane_while_a_modal_is_open` in `crates/mu-tui/tests/update.rs`. Its generator draws keys from every key name with every set of modifiers, plain characters and pastes. It leaves out only the keys that the modal context binds to `modal-close`, `help` and `quit`. So Up, Enter, Ctrl+N and Ctrl+U stay in. It checks the editor text, the history position and the effects after each input.
- I2: A modal never changes the rectangle of a pane. Enforced: `crates/mu-tui/src/view.rs`, because `solved_now` does not read `model.modal`. Test: `the_panes_keep_their_place` in `crates/mu-tui/tests/app.rs` compares the rectangles of each block before and after F1.
- I3: The frame of a modal stays inside the screen less its margin, for every screen size and every count of lines. Enforced: `crates/mu-tui/src/view.rs`. Test: the property test `the_frame_stays_inside_the_margin` in `crates/mu-tui/tests/app.rs` over screen sizes from 1 by 1 to 300 by 100.
- I4: The offset of a modal stays from 0 to the line count less the rows in view, after each move and each draw. Enforced: `crates/mu-tui/src/update.rs` and `crates/mu-tui/src/view.rs`. Test: `the_scroll_stops_at_the_end`, `up_at_the_first_line` and `a_modal_that_fits_does_not_scroll` in `crates/mu-tui/tests/update.rs`, and `a_resize_after_the_end` in `crates/mu-tui/tests/app.rs`.
- I5: With the built-in theme, a modal sets no background color. Enforced: `crates/mu-config/src/theme.rs`. Test: `the_frame_of_the_help` in `crates/mu-tui/tests/app.rs`.
- I6: Each default key of each context is a row of the guide, and each row of the guide is a default key. Enforced: `crates/mu-tui/src/keymap.rs` and `docs/src/content/docs/guides/client.md`. Test: `the_guide_lists_every_default_key` in `crates/mu-tui/tests/keymap.rs`.

## Not covered

- A screen narrower than 9 columns or lower than 5 rows. The margin, the frame and the padding leave no cell for a line, so the modal draws nothing there. It still takes the keys, and Esc closes it. No terminal of real use is that small.
- A line of a modal wider than the box. It is cut at the right padding, as a statusline segment is cut. #221 decides how long descriptions wrap.
- A modal that opens while a mouse drag is under way. The release of the drag reaches no pane, so the drag ends with no copy.
