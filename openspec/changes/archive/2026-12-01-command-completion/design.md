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

- One ranking function for the palette names, the palette values, the completion names and the completion values.
- A ghost text that the tests drive with a message, not with a clock.
- A modal of a second kind, with no second copy of the frame or the scroll.

**Non-Goals:**

- A general popup anchored to any pane. The completion menu has one place, on the editor.

## Decisions

### D1: The word under the cursor comes from `command::parse`

`Parse` gets the byte range of the name and of the argument. A new function `command::word` gives the word under the cursor: its kind (`Name` or `Arg`), its range and its text. With `CursorAt::Past`, the word is the argument. With an empty argument, the range is empty and sits at the end of the text. The completion replaces that range.

Alternative: a second parser for completion. It was refused, because two parsers can disagree on where the name ends.

### D2: One tiered ranking for names and values

`rank_entries` splits. A new function `rank_words(filter, texts)` holds its first two tiers: substring matches with the prefixes first, then fuzzy matches. `rank_entries` calls `rank_words` for the names, then adds the two description tiers as today. Completion calls `rank_words` for the names of the entries that run as a command, and for the values of `registry::candidates`. The argument step of the palette calls `rank_words` in place of `rank`, as the owner chose, so one value list has one order. Its requirement says that the text filters the values as the filter does, and the filter ranks names this way, so its spec does not change. Completion does not use the description tiers, because a ghost text that comes from a description cannot be the rest of the typed word.

The test `the_tiers_of_the_ranking` keeps the palette order. A new test pins the completion order.

Alternative: `rank` alone. It orders by score only, so `/foc` can rank `focus-next` over `focus`, and a prefix does not come first. The owner chose the ranking of the palette.

### D3: The ghost text is model state that a timer message shows

`Model` gets a `Completion` value: a generation number, the held matches, the index of the shown match, and the undo and redo step counts of the last completion. The held matches are the cycle. One function, `update::edited`, forgets the step counts and calls `forget_ghost`, which adds 1 to the generation and clears the held matches and the shown index. Each path that changes the text or the cursor of the editor calls it: a key of the panes, a paste, and each edit of the completion menu. `complete` and `complete-next` are the two exceptions, because they keep the cycle (D4).

After `edited`, if the text is a command with a word of 2 or more characters and the cursor at the end, `update` returns `Effect::Wait { after: GHOST_DELAY, then: Timer::Ghost(generation) }`. `GHOST_DELAY` is 250 ms. If the generation did not change, `Msg::Ghost(generation)` ranks the word and shows the best match. An old message does nothing.

`run.rs` maps `Timer::Ghost` to `Msg::Ghost` in `ended`, as it maps the other timers.

Alternative: draw time checks the time of the last key. It was refused, because then the view reads a clock and a test must wait.

### D4: `complete` and `complete-next` are entries with a fallback

The registry adds three plain entries in `Group::Editor`. They act on the text of the editor, so they carry the mark of an editing entry and do not run as a command. `complete` builds `Action::Complete`, `complete-next` builds `Action::CompleteNext`, and `complete-menu` builds `Action::CompleteMenu`.

`completion::complete` reads `command::word` and returns `false` when it finds no command, or a name of 0 characters, such as the text `/` alone. A key bound to `complete` does not go through `Action::Complete`: `update::on_input_key` finds the entry by its name, calls `completion::complete`, and gives the key event to the editor when it returns `false`. The panes context does the same with a key that it does not bind. `Action::Complete` has no key event, so the palette and other callers only complete and never type a key. With a command, it ranks at once and does not wait for the ghost text. If a ghost text shows, it takes the shown match, so a `complete-next` before it counts. If the entry of a name has an argument, it adds one space after the name, also for an optional argument.

`Action::CompleteNext` ranks the word at once if no matches are held, with no 2-character limit. It moves the shown index by one, wraps after the last match, and shows the ghost text with no wait. It does not call `edited`, so the cycle stays until another key. It adds 1 to the generation, so a pause that started before it shows nothing.

A Tab with no binding goes to `TextArea::input` of the fork, which calls `insert_tab`. With the defaults of the fork (a tab length of 4 and no hard tab), Tab inserts spaces up to the next column that is a multiple of 4. The two tests of the old effect compare the text with that effect.

The fork has no edit that replaces a range. `insert_str` after a selection records two history steps: one that deletes the selection and one that inserts the text. So a completion records the count of its steps. A match that starts with the word inserts only its rest, which is one step. Another match deletes the word and inserts the match, which is two steps. `Model` keeps that count until the next change of the editor. While it is set, `undo` and `redo` step that many times, so one undo removes a completion. The test `one_undo_removes_a_completion` holds it.

### D5: The modal holds an enum of its content

`Modal` gets private fields and a content enum: `Entries(EntryView)` or `Completion(Menu)`. `ModalKind` gets the value `Completion`, and `Modal::kind` reads the content. `Menu` (new, in `crates/mu-tui/src/completion.rs`) holds the word kind, the ranked matches, the selection and the offset. Its selection moves with `ModalMove`, as the entry view moves.

`Modal::area` takes the screen, as today. `Menu` holds an anchor: the column of the `/` and the row above the rule over the editor pane, or above the editor pane with no rule. The view writes the anchor at each draw, before it reads the area, because only the solve of that draw knows the editor rectangle. The update code also sets the anchor when it opens the menu, so the menu has a place before the next draw. For `Entries`, it centers the box as today. For `Completion`, the width is first cut to the width of the screen. The bottom row of the frame is on the row of the anchor. The top stops at row 0. The box starts at the column of the anchor. If the box passes the right edge, it moves left.

The view does not lay the backdrop for a `Completion` modal.

### D6: The completion menu has its own key context

The owner chose that only Tab, Shift+Tab, Enter, Esc and Ctrl+Space act on the menu. The modal context binds Up and Shift+Tab to the same entry, so one context cannot tell them apart. So `mu-config` adds `KeyContext::Completion` with the table `[keys.completion]`, and `keymap.rs` builds a third keymap. Its entries are `modal-up`, `modal-down`, `modal-run`, `modal-close`, `modal-erase` and `quit`. Their `Contexts` value gains the completion context. The other modal entries do not.

For a key that the completion context does not bind:

| Key | Result |
|---|---|
| Printable character | To the editor, then rank again |
| Paste | Close, then to the editor |
| Key that the panes bind to `send` or `send-lines` | Close only |
| Other key | Close, then the keymap of the panes |

`modal-erase` deletes the grapheme before the cursor of the editor and ranks again. `modal-run` replaces the word as `complete` does, then closes. `modal-close` closes and keeps the text. If an edit leaves no command, the menu closes. If the word has no match after an edit, the menu shows `no match` and stays open. Each edit calls `edited` (D3).

Alternative: reuse `[keys.modal]`. It was refused, because Up would then move the menu, against the owner's choice.

### D7: The ghost text is drawn after the editor

`draw_editor` in `crates/mu-tui/src/view.rs` draws the editor as today. If a ghost text shows, it then writes it into the cells after the cursor. It uses the cursor row and the style of `completion-ghost`. It cuts the ghost text at the right edge of the editor and does not wrap it. It uses the widths of `width.rs`, as the editor does. The terminal cursor stays on the insertion point.

### D10: The argument hint is drawn from the model, with no timer

The hint depends only on the text and the cursor, so `draw_editor` computes it at each frame and no timer is needed. If `command::word` gives an empty argument and the name is the name of an entry that runs as a command, the view draws the hint. `arg_text` in `crates/mu-tui/src/entry_view.rs` becomes `pub(crate)` and gives the argument part, so the hint and the help show the argument the same way. While the hint shows, no match shows as ghost text. The hint uses the same cells and cut as the ghost text (D7).

`rank_words` puts a text equal to the filter before every other match. Without it, `/focus` ranks `focus-1` first, because the prefix tier keeps the order of the registry.

### D8: The default keys

`keymap.rs` binds Tab to `complete`, Shift+Tab (`BackTab`) to `complete-next` and Ctrl+Space to `complete-menu` in the panes keymap. The completion keymap binds Tab to `modal-down`, Shift+Tab to `modal-up`, Enter to `modal-run`, Esc and Ctrl+Space to `modal-close`, Backspace to `modal-erase` and Ctrl+C to `quit`. The modal keymap does not change. The key name `ctrl+space` already parses in `crates/mu-config/src/key.rs`.

A terminal can send Ctrl+Space as the NUL byte. The parser of termina (`parse_event` in `src/parse.rs`) turns NUL into `KeyCode::Char(' ')` with `Modifiers::CONTROL`. With the kitty keyboard protocol, the terminal sends code point 32 with the Ctrl modifier, and termina gives the same `KeyCode` and `Modifiers`. So `keymap.rs` binds `KeyCode::Char(' ')` with `Modifiers::CONTROL`, which is the key `ctrl+space`, and one binding covers both terminals.

### D9: The theme part

`crates/mu-config/src/theme.rs` adds `Part::CompletionGhost` with the name `completion-ghost` and the built-in style `fg = "#5c6370"`, the gray of `modal-argument`. A first version used `dim = true`, but some terminals, such as Rex, draw dim text almost as bright as normal text.

## Risks / Trade-offs

- [Up in the menu walks the history and replaces the command] → The owner chose it. The guide says that Up closes the menu. So Up, then Enter, sends the last history line again. A layer can bind Up and Down in `[keys.completion]` to `modal-up` and `modal-down`.
- [The palette lists values in a new order] → The prefixes come first, which is the order of the names. The test of the argument step pins it.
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
| Typing in the menu edits the command | D3, D6 |
| The completion entries | D4, D8 |
| A modal draws over the panes and moves none | D5 |
| The content of a modal gives its size | D5 |
| The completion menu sits on the editor | D5 |
| The completion menu has its own key context | D6 |
| The default keys of the completion context | D6, D8 |
| A bad binding of a modal key makes its layer bad | D6 |
| The keys table holds the panes context | D6 |
| The table keys.completion binds the keys of the completion menu | D6 |
| A bad binding of a completion key makes its layer bad | D6 |
| A whole name shows its argument and description | D2, D7, D10 |
| The ghost text has a style | D7, D9 |

## Reuse

- `crates/mu-tui/src/completion.rs` (new): the word ranking calls and the `Menu` state. It follows `crates/mu-tui/src/entry_view.rs` for the selection and the row text.
- The ranking: `rank_words` splits out of `rank_entries` in `crates/mu-tui/src/entry_view.rs`.
- The values: `registry::candidates` in `crates/mu-tui/src/registry.rs`.
- The word under the cursor: `command::parse` in `crates/mu-tui/src/command.rs`.
- The timer: `Effect::Wait` and `Timer` in `crates/mu-tui/src/update.rs`, and `ended` in `crates/mu-tui/src/run.rs`.
- The modal frame, scroll and key context: `crates/mu-tui/src/modal.rs`.
- The theme part: the modal parts in `crates/mu-config/src/theme.rs`.
- The entry names and the completion context: `KeyContext::Modal` in `crates/mu-config/src/entries.rs`.
- The table `[keys.completion]`: the table `modal` of `KeyTables` in `crates/mu-config/src/layer.rs`.
- The default keys: `crates/mu-tui/src/keymap.rs`.
- The guide: `docs/src/content/docs/guides/client.md`.

## Invariants

- I1: The ghost text and the argument hint are never part of the text of the editor, so a send never holds them. Enforced: `crates/mu-tui/src/view.rs`. Test: `a_send_never_holds_the_ghost_text` (property test over typed texts and pauses).
- I2: An old timer message never shows a ghost text. Enforced: `crates/mu-tui/src/update.rs`. Test: `an_old_pause_shows_nothing`.
- I3: A completion edit changes only the word under the cursor and, after a name, adds at most one space. It first drops a selection, and it does nothing with matches of another text. Enforced: `crates/mu-tui/src/completion.rs`. Test: `a_completion_changes_only_the_word` (property test over commands and cursor places), `tab_over_a_selection_completes_the_whole_word` and `a_click_into_another_editor_forgets_the_completion`.
- I4: The completion menu never covers the editor and stays inside the screen. Enforced: `crates/mu-tui/src/modal.rs`. Test: `the_menu_never_covers_the_editor` (property test over screen sizes, also narrower than the menu, and layouts).
- I5: No key sends a text to a world while the completion menu is open, the key that closes it included. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_key_sends_while_the_menu_is_open` (property test that reads the effects of each key, also of the key that closes the menu).
- I7: Each change of the text or the cursor, apart from `complete` and `complete-next`, adds 1 to the generation. Enforced: `crates/mu-tui/src/update.rs`. Test: `a_paste_hides_the_ghost_text` and `an_edit_in_the_menu_hides_the_ghost_text`.
- I6: Completion and the palette rank names with the same function. Enforced: `crates/mu-tui/src/entry_view.rs`. Test: none: review alone checks that `completion.rs` builds no `Pattern`.

## Not covered

- A word with a space in it, such as a quoted world id. World ids, block ids and layout names hold no space, and a text argument has no completion.
- The ghost text of a match wider than the rest of the editor row. It is cut at the right edge, so the player sees only its start.
- The completion menu in an editor that is not at the bottom of the screen. The menu goes above the editor in every layout. In a layout with the editor on top, it has few rows, and a short screen gives it fewer still.
- The key event of Ctrl+Space in Terminal.app, Ghostty and Rex. A person checks it by hand. Task 1.1 reads the termina documentation first.
- A completion after a world list that the server changes while the menu is open. The menu ranks the values of the last list.
