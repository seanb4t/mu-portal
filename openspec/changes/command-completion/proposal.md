# Proposal

## Why

A command starts with `/`, but the editor gives no help to type it. The player must know the name of each entry and the exact id of each world, block and layout. GitHub issue #229 tracks this change. The entry view (#221) built the matcher and the argument values that completion needs, so completion can now reuse them.

## What Changes

- A ghost text is a dim suggestion after the cursor that is not part of the text of the editor. The editor shows one while a command is typed. The suggestion is the best match of the word under the cursor: the name of an entry, or a value of its argument. It shows after the word has at least 2 characters and no key came for 250 ms. Each edit hides it until the next pause.
- Tab accepts the suggestion. It puts the full name or value in place of the word. After a name whose entry takes an argument, it adds one space. In a command, Tab completes at once, also before the ghost text shows. Outside a command, Tab does what it does today.
- Shift+Tab shows the next match as the ghost text, in rank order, and wraps at the end.
- Ctrl+Space opens a completion menu: a small framed list on the top edge of the editor. It lists the matches of the word under the cursor. If the text is `/` and at least 1 more character, Ctrl+Space opens it. Typed characters still go to the editor, and the menu filters again after each one. Up, Down, Tab and Shift+Tab move the selection. Enter puts the selected match in the editor and closes the menu. Esc and Ctrl+Space close it.
- Completion ranks with the function `rank` of the entry view, with prefixes first. It builds no second matcher. Names come from the entries that run as a command. Values come from `registry::candidates`: the worlds, the block ids of the layout in use, and the names of the layouts. A text argument has no values.
- Three new entries in the group `Editor`: `complete` (Tab), `complete-next` (Shift+Tab) and `complete-menu` (Ctrl+Space). `[keys]` can rebind each one.
- The modal context gets default keys for the menu: Tab runs `modal-down`, Shift+Tab runs `modal-up`, and Ctrl+Space runs `modal-close`. These keys act the same way in the help and the palette.
- A new theme part, `completion-ghost`, sets the style of the ghost text.
- The modal gets a second kind. A modal of the kind `completion` sits on the top edge of the editor and not in the center of the screen. It adds no backdrop. A printable character that its context does not bind goes to the editor, and not to a filter.
- The fields of `Modal` become private, and the unused `ModalKind` gets its second value. This is the type-design item of #239 that this change touches.

## Capabilities

### New Capabilities

- `command-completion`: the ghost text, the entries `complete`, `complete-next` and `complete-menu`, the completion menu, the ranking and the values that completion offers.

### Modified Capabilities

- `client-overlay`: a modal of the kind `completion`. Its place is the top edge of the editor, it has no backdrop, and its printable characters go to the editor. The default modal keys add Tab, Shift+Tab and Ctrl+Space.
- `client-theme`: the part `completion-ghost` and its built-in style.

## Choices the owner will notice

- Keys: Tab runs `complete`, Shift+Tab runs `complete-next` and Ctrl+Space runs `complete-menu`, in `[keys]`. In `[keys.modal]`, Tab runs `modal-down`, Shift+Tab runs `modal-up` and Ctrl+Space runs `modal-close`. So Tab and Shift+Tab also move the selection in the help and the palette.
- The delay before the ghost text shows is 250 ms. No layer field changes it.
- The ghost text needs at least 2 characters in the word under the cursor. The menu needs only the `/` and 1 more character, so `/c` opens it, and so does `/connect ` with no argument yet.
- If the cursor is not at the end of the text, no ghost text shows.
- The best match can fail to start with the typed word, such as `focus-next` for `/fn`. Then the ghost text shows ` → focus-next` after the cursor.
- Enter in the menu does not run the command. It puts the match in the editor, and a second Enter runs it.
- In the menu, Home and End move the selection, as in the palette. They do not move the cursor of the editor. Backspace runs `modal-erase`, which deletes the character before the cursor of the editor.
- A key that the modal context does not bind and that is not a printable character closes the menu. The key then goes to the keymap of the panes.
- The menu shows at most 8 matches. It covers the last rows of `main` above the editor while it is open. Issue #229 says that completion must not hide `main`. The ghost text never covers `main`, and the menu covers only those rows, only after Ctrl+Space, and Esc closes it.
- The menu frame title is `command` for names, and the word of the argument kind for values, such as `world`.
- With no match, Tab does nothing in a command. The menu shows `no match` and stays open.
- The ghost text is client-side only. No world gets a key or a line from it.
- Untested: the key event of Ctrl+Space in Terminal.app, Ghostty and Rex. Some terminals send it as Ctrl+@ (NUL). The design names a task to check what the terminal library reports.

## Not in this change

- Completion of a text argument, such as a placement sentence.
- Completion of text for the game, such as player names or game commands.
- A layer field for the delay or to turn off the ghost text.
- Lua entries (#228). The completion reads the same entry data, so they need no change here.
- The other items of #239, #237 and #236.
- The key-sequence hint (#230).

## Where this differs from the convention of the field

- fish shows a ghost text with no delay, and only for a prefix match. This change waits 250 ms, because the owner asked for an idle delay, and it shows ` → <match>` for a match that is not a prefix.
- zsh and bash cycle the text in place on each Tab. Here Tab accepts once, and Shift+Tab cycles the ghost text.
- Most completion menus take Enter to accept and then run. Here Enter in the menu only accepts.

## Impact

- `crates/mu-tui`, with these files:
  - `command.rs`: the word under the cursor.
  - `registry.rs`: three entries.
  - `keymap.rs`: the default keys.
  - `modal.rs`: the second kind and the private fields.
  - `update.rs`: the entries, the timer and the menu keys.
  - `view.rs`: the ghost text and the place of the menu.
  - `entry_view.rs`: `rank` and the row text, reused.
- `crates/mu-config`: `entries.rs` (three entry names) and `theme.rs` (the part `completion-ghost`).
- `docs/src/content/docs/guides/client.md`: the keys and completion. The test `the_guide_lists_every_default_key` holds the guide and the keymaps in step.
- No change to the API, the server or the world configuration.
