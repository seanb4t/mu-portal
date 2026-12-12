# command-completion Specification

## Purpose

Defines the completion of a client command and of the name of a player in the editor: the ghost text, the entries that accept and cycle it, the completion menu, and the names and values that completion offers.

## Requirements

### Requirement: Completion offers names and then values
IF the cursor is in the name of a command, THEN the word under the cursor SHALL be the name. Otherwise it SHALL be the argument. A name SHALL match the entries that run as a command. An argument SHALL match the values of the argument of the named entry: the worlds, the block ids of the layout in use, or the layout names. The client SHALL rank them as the palette ranks names: a name equal to the word, then the other matches that hold the word with the prefixes first, then the fuzzy matches.

#### Scenario: Names that run as a command
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/und` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`, because `undo` does not run as a command

#### Scenario: The values of a world argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus be` and presses Tab
- **THEN** the editor holds `/focus beta/bryn`

#### Scenario: The values of a block argument
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the user types `/pane-hide scr` and presses Tab
- **THEN** the editor holds `/pane-hide scratch`

#### Scenario: A whole name ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/focus` and presses Tab
- **THEN** the editor holds `/focus ` with one trailing space, and not `/focus-1`

#### Scenario: A prefix ranks first
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and presses Ctrl+Space
- **THEN** the first row of the completion menu holds `disconnect`

### Requirement: The ghost text shows the best match
WHEN no key came for 250 ms in a command, the editor SHALL show the best match after the cursor in the style of `completion-ghost`. This needs the cursor at the end of the text and at least 2 characters in the word. If the match starts with the word, the ghost text SHALL be the rest of the match. Otherwise it SHALL be ` → ` and the match. The ghost text SHALL NOT be part of the text of the editor.

#### Scenario: The rest of a name
- **GIVEN** the client runs with the fake world `alpha/aria`, on a screen of 80 columns and 24 rows
- **WHEN** the user types `/disc` and no key comes for 250 ms
- **THEN** the editor row shows `/disc` and then `onnect`, and the cells of `onnect` have the style of `completion-ghost`
- **AND** the editor holds `/disc`
- **AND** the terminal cursor is on the cell after `/disc`

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/fon` and no key comes for 250 ms
- **THEN** the editor row shows `/fon → focus-next`

#### Scenario: The rest of a value
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus be` and no key comes for 250 ms
- **THEN** the editor row shows `/focus be` and then `ta/bryn`

### Requirement: The ghost text waits for a pause
IF the word under the cursor has fewer than 2 characters, THEN the editor SHALL show no match as ghost text. It SHALL also show none until 250 ms passed since the last key. Each change of the text or of the cursor SHALL hide the ghost text until the next pause. This holds for a key, a paste and an edit in the completion menu.

#### Scenario: Before the pause
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc`, and less than 250 ms passed since the `c`
- **THEN** the editor row shows `/disc` and no more

#### Scenario: One character
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/d` and no key comes for 250 ms
- **THEN** the editor row shows `/d` and no more

#### Scenario: A paste hides the ghost text
- **GIVEN** the editor shows `/disc` with the ghost text `onnect`
- **WHEN** the terminal sends a bracketed paste of `o`
- **THEN** the editor row shows `/disco` and no more, until the next pause

#### Scenario: A key hides the ghost text
- **GIVEN** the editor shows `/disc` with the ghost text `onnect`
- **WHEN** the user types `o`
- **THEN** the editor row shows `/disco` and no more, until the next pause

### Requirement: No ghost text outside a command
IF the text is not a command, THEN the editor SHALL show no ghost text. The same SHALL hold with the cursor before the end of the text, or with no match. It SHALL also hold for a word typed as an argument of text, or as an argument of an entry with no argument.

#### Scenario: Text for the game
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `look` and no key comes for 250 ms
- **THEN** the editor row shows `look` and no more

#### Scenario: The cursor inside the text
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc`, presses Left and no key comes for 250 ms
- **THEN** the editor row shows `/disc` and no more

#### Scenario: An entry with no argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/quit no` and no key comes for 250 ms
- **THEN** the editor row shows `/quit no` and no more

#### Scenario: Several lines
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `x`, presses Ctrl+J, types `/disc` and no key comes for 250 ms
- **THEN** the editor shows no ghost text

### Requirement: A whole name shows its argument and description
WHEN the name of a command is the name of an entry that runs as a command, no argument is typed, and the cursor is at the end, the editor SHALL show an argument hint at once, with no pause. The hint SHALL be the argument as `<word>` or `[word]`, two spaces and the description. For an entry with no argument, it SHALL be the description. It SHALL start one column after the name, use the style `completion-ghost`, and stop at the right edge of the editor.

#### Scenario: A required argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/focus `
- **THEN** with no pause the editor row shows `/focus <world>  give the focus to a world`
- **AND** the cells after `/focus ` have the style of `completion-ghost`
- **AND** the editor holds `/focus `

#### Scenario: An optional argument with no space yet
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/connect`
- **THEN** the editor row shows `/connect [world]  connect a world, the world in focus by default`

#### Scenario: No argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/quit`
- **THEN** the editor row shows `/quit  leave the client; a second quit drops the lines not sent yet`

#### Scenario: A typed argument hides the hint
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus b`
- **THEN** with no pause the editor row shows `/focus b` and no more

#### Scenario: The hint stops at the edge
- **GIVEN** the client runs on a screen of 40 columns with the fake world `alpha/aria`
- **WHEN** the user types `/connect`
- **THEN** the editor row shows `/connect [world]  connect a world, the w`, cut at the last column of the editor

#### Scenario: A hint is not part of the text
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `/quit` and the editor shows its hint
- **THEN** the editor holds `/quit`

### Requirement: Complete accepts the best match
WHEN `complete` runs in a command, the client SHALL put the best match in place of the word under the cursor. It SHALL do so at once, with or without a ghost text. The name SHALL have at least 1 character. After a name whose entry takes an argument, it SHALL add one space. For an empty argument, it SHALL take the first value. IF nothing matches, THEN `complete` SHALL leave the text as it is.

#### Scenario: Tab before the pause
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/disc` and presses Tab at once
- **THEN** the editor holds `/disconnect ` with one trailing space

#### Scenario: A space after a name with an argument
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/conn` and presses Tab
- **THEN** the editor holds `/connect ` with one trailing space

#### Scenario: A match that is not a prefix
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/fon` and presses Tab
- **THEN** the editor holds `/focus-next`
- **AND** one Ctrl+Z gives back `/fon`

#### Scenario: An empty argument
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus ` and presses Tab
- **THEN** the editor holds `/focus alpha/aria`

#### Scenario: No match
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/zzz` and presses Tab
- **THEN** the editor holds `/zzz`
- **AND** the server records no player event

### Requirement: Tab outside a command keeps its old effect
IF the text is not a command, THEN `complete` SHALL give its key to the editor, as if no entry bound the key. The same SHALL hold for a command with no name, such as `/` alone or `/ x`.

#### Scenario: Tab on a slash alone
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/` and presses Tab
- **THEN** the editor holds the same text as after `/` and a Tab with no binding

#### Scenario: Tab in text for the game
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `a`, presses Tab and types `b`
- **THEN** the editor holds the same text as with no binding of Tab

### Requirement: Complete-next cycles the ghost text
WHEN `complete-next` runs in a command with a match, the ghost text SHALL show the next match in rank order, at once and with no pause. It SHALL do so for a word of any length, also an empty argument. After the last match, it SHALL show the first again. `complete` and `complete-next` SHALL keep the cycle. `complete` SHALL then accept the match that the ghost text shows. Each other key SHALL end the cycle.

#### Scenario: The next match
- **GIVEN** the client runs with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus a`, presses Shift+Tab once and presses Tab
- **THEN** after the Shift+Tab the editor row shows `/focus a → beta/bryn`
- **AND** after the Tab the editor holds `/focus beta/bryn`

#### Scenario: Back to the first
- **GIVEN** the client runs with the fake worlds `alpha/aria`, `beta/bryn` and `gamma/gil`
- **WHEN** the user types `/focus ` and presses Shift+Tab four times
- **THEN** after the first, second and third Shift+Tab the ghost text holds `beta/bryn`, `gamma/gil` and `alpha/aria`
- **AND** after the fourth it holds `beta/bryn`

### Requirement: The completion menu lists the matches
WHEN `complete-menu` runs in a command with a name of at least 1 character, the client SHALL open a modal of the kind `completion`. The modal SHALL list at most 8 matches of the word under the cursor, in rank order, with the first selected. Its title SHALL be `command` for names and the word of the argument kind for values. With no match, it SHALL show `no match`. Otherwise `complete-menu` SHALL do nothing.

#### Scenario: The menu of the names
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/la` and presses Ctrl+Space
- **THEN** a modal shows with the title `command`, and each of its rows holds the name of an entry that starts with `layout-`

#### Scenario: The menu of the worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user types `/focus ` and presses Ctrl+Space
- **THEN** a modal shows with the title `world`, and its rows hold `alpha/aria` and `beta/bryn`

#### Scenario: Only a slash
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/` and presses Ctrl+Space
- **THEN** no modal shows

#### Scenario: No name
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/ x` and presses Ctrl+Space
- **THEN** no modal shows

#### Scenario: At most 8 rows
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/la` and presses Ctrl+Space
- **THEN** the modal shows 8 rows of names

### Requirement: Typing in the menu edits the command
WHILE the completion menu is open, a printable character SHALL go to the editor, and the menu SHALL list the matches of the new word. `modal-erase` SHALL delete the character before the cursor of the editor. `modal-run` SHALL put the selected match in place of the word, as `complete` does, and close the menu. `modal-close` SHALL close the menu and keep the text. IF an edit leaves no command, THEN the menu SHALL close. No key in the menu SHALL send a text to a world.

#### Scenario: Typing filters the menu
- **GIVEN** the client runs with the fake world `alpha/aria`, the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user types `you` and then `t-u`
- **THEN** the editor holds `/layout-u`
- **AND** the first row of the menu holds `layout-use`

#### Scenario: Enter accepts and does not run
- **GIVEN** the client runs with the fake world `alpha/aria`, the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Enter
- **THEN** no modal shows, and the editor holds `/disconnect ` with one trailing space
- **AND** `alpha/aria` is still connected

#### Scenario: Esc keeps the text
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Esc
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: Backspace over the slash closes the menu
- **GIVEN** the user typed `/d` and pressed Ctrl+Space
- **WHEN** the user presses Backspace twice
- **THEN** after the second Backspace no modal shows, and the editor is empty

#### Scenario: A send key in the menu sends nothing
- **GIVEN** the world in focus is the fake world `alpha/aria`, the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the client gets the key event of Ctrl+M
- **THEN** no modal shows, and the editor holds `/disc`
- **AND** the server records no player event, and `alpha/aria` is still connected

#### Scenario: Backspace edits the command
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Backspace
- **THEN** the editor holds `/dis`, and the menu is still open

### Requirement: The completion entries
The registry SHALL hold the entries `complete`, `complete-next` and `complete-menu` in the group `Editor`. They act on the text of the editor, so none of them SHALL run as a command. By default, `[keys]` SHALL bind Tab to `complete`, Shift+Tab to `complete-next` and Ctrl+Space to `complete-menu`. A layer SHALL be able to bind each one to another key.

#### Scenario: Not a command
- **WHEN** the user types `/complete` and presses Enter
- **THEN** the screen shows a warning line that contains `not a command`
- **AND** the editor holds `/complete`

#### Scenario: Another key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+/" = "complete"` and `tab = "none"`
- **WHEN** the user types `/disc` and presses Alt+/
- **THEN** the editor holds `/disconnect ` with one trailing space

#### Scenario: The help lists them
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `complete`, `complete-next` and `complete-menu` show under `Editor`
