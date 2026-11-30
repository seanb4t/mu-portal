# Design

## Context

See proposal.md for the reason and the scope. The client already has these parts:

- `command::parse` in `crates/mu-tui/src/command.rs` splits a command into its name and its argument, and it says where the cursor is (`CursorAt`).
- `entry_view.rs` has `rank`, the fuzzy matcher of nucleo-matcher, and `rank_entries`, the four tiers of the palette.
- `registry::candidates` in `crates/mu-tui/src/registry.rs` gives the values of an argument kind.
- `Effect::Wait` and `Timer` in `crates/mu-tui/src/update.rs` give a message back after a wait. The tests send that message by hand, so no test waits on a clock.
- `Modal` in `crates/mu-tui/src/modal.rs` holds one `EntryView`. Its `ModalKind` has one value, and no code reads it.

## Goals / Non-Goals

**Goals:**

- One ranking function for the palette names, the completion names and the completion values.
- A ghost text that the tests drive with a message, not with a clock.
- A modal of a second kind, with no second copy of the frame, the scroll or the key context.

**Non-Goals:**

- A general popup anchored to any pane. The completion menu has one place, on the editor.
- A change to the argument step of the palette. It keeps `rank`.

## Decisions

### D1: The word under the cursor comes from `command::parse`

`Parse` gets the byte range of the name and of the argument. A new function `command::word` gives the word under the cursor: its kind (`Name` or `Arg`), its range and its text. With `CursorAt::Past`, the word is the argument. With an empty argument, the range is empty and sits at the end of the text. The completion replaces that range.

Alternative: a second parser for completion. It was refused, because two parsers can disagree on where the name ends.

### D2: One tiered ranking for names and values

`rank_entries` splits. A new function `rank_words(filter, texts)` holds its first two tiers: substring matches with the prefixes first, then fuzzy matches. `rank_entries` calls `rank_words` for the names, then adds the two description tiers as today. Completion calls `rank_words` for the names of the entries that run as a command, and for the values of `registry::candidates`. Completion does not use the description tiers, because a ghost text that comes from a description cannot be the rest of the typed word.

The test `the_tiers_of_the_ranking` keeps the palette order. A new test pins the completion order.

Alternative: `rank` alone. It orders by score only, so `/foc` can rank `focus-next` over `focus`, and a prefix does not come first. The owner chose the ranking of the palette.

### D3: The ghost text is model state that a timer message shows

`Model` gets a `Completion` value: a generation number, the matches of the last pause, and the index of the shown match. Each key in the panes context adds 1 to the generation and clears the shown match. If the text is a command with a word of 2 or more characters and the cursor at the end, `update` returns `Effect::Wait { after: GHOST_DELAY, then: Timer::Ghost(generation) }`. `GHOST_DELAY` is 250 ms. If the generation did not change, `Msg::Ghost(generation)` shows the best match. An old message does nothing.

`run.rs` maps `Timer::Ghost` to `Msg::Ghost` in `ended`, as it maps the other timers.

Alternative: draw time checks the time of the last key. It was refused, because then the view reads a clock and a test must wait.

### D4: `complete` and `complete-next` are entries with a fallback

The registry adds three plain entries in `Group::Editor`. They act on the text of the editor, so they carry the mark of an editing entry and do not run as a command. `complete` builds `Action::Complete`, `complete-next` builds `Action::CompleteNext`, and `complete-menu` builds `Action::CompleteMenu`.

`Action::Complete` reads `command::word`. It can find no command, or only the text `/`. Then it gives the key event to the editor. The panes context does the same with a key that it does not bind. So the key event goes with the action into its handler. With a command, it ranks at once and does not wait for the ghost text. If a ghost text shows, it takes the shown match, so a `complete-next` before it counts.

If the entry of a name has an argument, it adds one space after the name. The edit goes through the editor as one edit, so one undo removes it.

### D5: The modal holds an enum of its content

`Modal` gets private fields and a content enum: `Entries(EntryView)` or `Completion(Menu)`. `ModalKind` gets the value `Completion`, and `Modal::kind` reads the content. `Menu` (new, in `crates/mu-tui/src/completion.rs`) holds the word kind, the ranked matches, the selection and the offset. Its selection moves with `ModalMove`, as the entry view moves.

`Modal::area` takes the editor rectangle. For `Entries`, it centers the box as today. For `Completion`, the bottom row of the frame is the row above the editor block. The top stops at row 0. The box starts at the column of the `/`. If the box passes the right edge, it moves left.

The view does not lay the backdrop for a `Completion` modal.

### D6: The keys of an open completion menu

The modal context stays one keymap, `[keys.modal]`. `update` looks up the key there first, for both kinds. For a key that the context does not bind, the kind decides:

| Key | `Entries` | `Completion` |
|---|---|---|
| Printable character | To the filter | To the editor, then rank again |
| Paste | To the filter | Close, then to the editor |
| Other key | Nothing | Close, then the keymap of the panes |

For `Completion`, `modal-erase` deletes the grapheme before the cursor of the editor and ranks again. `modal-run` replaces the word as `complete` does, then closes. `modal-close` closes and keeps the text. If the word has no match after an edit, the menu shows `no match` and stays open.

### D7: The ghost text is drawn after the editor

`draw_editor` in `crates/mu-tui/src/view.rs` draws the editor as today. If a ghost text shows, it then writes it into the cells after the cursor. It uses the cursor row and the style of `completion-ghost`. It cuts the ghost text at the right edge of the editor and does not wrap it. It uses the widths of `width.rs`, as the editor does. The terminal cursor stays on the insertion point.

### D8: The default keys

`keymap.rs` binds Tab to `complete`, Shift+Tab (`BackTab`) to `complete-next` and Ctrl+Space to `complete-menu` in the panes keymap. In the modal keymap, it binds Tab to `modal-down`, Shift+Tab to `modal-up` and Ctrl+Space to `modal-close`. The key name `ctrl+space` already parses in `crates/mu-config/src/key.rs`.

A terminal can send Ctrl+Space as the NUL byte. Task 1.1 reads the termina documentation for the key event of NUL before the keymap depends on it.

### D9: The theme part

`crates/mu-config/src/theme.rs` adds `Part::CompletionGhost` with the name `completion-ghost` and the built-in style `dim = true`.

## Risks / Trade-offs

- [Tab moves the selection in the help and the palette too] → The keys are in `[keys.modal]`, so a layer can remove them. The guide says so.
- [The menu covers rows of `main`] → It opens only on Ctrl+Space and holds at most 8 rows. Esc, Ctrl+Space and each other key that is not printable close it.
- [A ghost text after a slow terminal round trip] → The delay counts from the key message, not from the frame. A late frame shows a correct ghost text, late.
- [Tab no longer types a tab in a command] → A tab in a command is never useful. Outside a command, Tab keeps its effect.

## Requirement map

| Requirement | Decision |
|---|---|
| Completion offers names and then values | D1, D2 |
| The ghost text shows the best match | D3, D7 |
| The ghost text waits for a pause | D3 |
| No ghost text outside a command | D1, D3 |
| Complete accepts the best match | D1, D2, D4 |
| Tab outside a command keeps its old effect | D4 |
| Complete-next cycles the ghost text | D3, D4 |
| The completion menu lists the matches | D2, D5 |
| Typing in the menu edits the command | D6 |
| The completion entries | D4, D8 |
| A modal draws over the panes and moves none | D5 |
| The content of a modal gives its size | D5 |
| The completion menu sits on the editor | D5 |
| The completion menu gives typing to the editor | D6 |
| Tab and Ctrl+Space in the modal context | D8 |
| The ghost text has a style | D7, D9 |

## Reuse

- `crates/mu-tui/src/completion.rs` (new): the word ranking calls and the `Menu` state. It follows `crates/mu-tui/src/entry_view.rs` for the selection and the row text.
- The ranking: `rank_words` splits out of `rank_entries` in `crates/mu-tui/src/entry_view.rs`.
- The values: `registry::candidates` in `crates/mu-tui/src/registry.rs`.
- The word under the cursor: `command::parse` in `crates/mu-tui/src/command.rs`.
- The timer: `Effect::Wait` and `Timer` in `crates/mu-tui/src/update.rs`, and `ended` in `crates/mu-tui/src/run.rs`.
- The modal frame, scroll and key context: `crates/mu-tui/src/modal.rs`.
- The theme part: the modal parts in `crates/mu-config/src/theme.rs`.
- The entry names: `crates/mu-config/src/entries.rs`.
- The default keys: `crates/mu-tui/src/keymap.rs`.
- The guide: `docs/src/content/docs/guides/client.md`.

## Invariants

- I1: The ghost text is never part of the text of the editor, so a send never holds it. Enforced: `crates/mu-tui/src/view.rs`. Test: `a_send_never_holds_the_ghost_text` (property test over typed texts and pauses).
- I2: An old timer message never shows a ghost text. Enforced: `crates/mu-tui/src/update.rs`. Test: `an_old_pause_shows_nothing`.
- I3: A completion edit changes only the word under the cursor and, after a name, adds at most one space. Enforced: `crates/mu-tui/src/completion.rs`. Test: `a_completion_changes_only_the_word` (property test over commands and cursor places).
- I4: The completion menu never covers the editor. Enforced: `crates/mu-tui/src/modal.rs`. Test: `the_menu_never_covers_the_editor` (property test over screen sizes and layouts).
- I5: No key sends a text to a world while the completion menu is open. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_key_sends_while_the_menu_is_open`.
- I6: Completion and the palette rank names with the same function. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: none: review alone checks that `completion.rs` builds no `Pattern`.

## Not covered

- A word with a space in it, such as a quoted world id. World ids, block ids and layout names hold no space, and a text argument has no completion.
- The ghost text of a match wider than the rest of the editor row. It is cut at the right edge, so the player sees only its start.
- The completion menu in an editor that is not at the bottom of the screen. The menu goes above the editor in every layout. In a layout with the editor on top, it has few rows, and a short screen gives it fewer still.
- The key event of Ctrl+Space in Terminal.app, Ghostty and Rex. A person checks it by hand. Task 1.1 reads the termina documentation first.
- A completion after a world list that the server changes while the menu is open. The menu ranks the values of the last list.
