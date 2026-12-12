## MODIFIED Requirements

### Requirement: No ghost text outside a command
IF the text is not a command and the cursor is in no name list, THEN the editor SHALL show no ghost text. The same SHALL hold with the cursor before the end of the text, or with no match. It SHALL also hold for a word typed as an argument of text, or as an argument of an entry with no argument.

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

### Requirement: Tab outside a command keeps its old effect
IF the text is not a command and the cursor is in no name list, THEN `complete` SHALL give its key to the editor, as if no entry bound the key. The same SHALL hold for a command with no name, such as `/` alone or `/ x`.

#### Scenario: Tab on a slash alone
- **GIVEN** the client runs with the fake world `alpha/aria`
- **WHEN** the user types `/` and presses Tab
- **THEN** the editor holds the same text as after `/` and a Tab with no binding

#### Scenario: Tab in text for the game
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `a`, presses Tab and types `b`
- **THEN** the editor holds the same text as with no binding of Tab

#### Scenario: Tab after the equals sign
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Ann=bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

### Requirement: The completion menu lists the matches
WHEN `complete-menu` runs in a name list, or in a command with a name of at least 1 character, the client SHALL open a modal of the kind `completion`. The modal SHALL list at most 8 matches of the word under the cursor, in rank order, with the first selected. Its title SHALL be `command`, the word of the argument kind, or `name` in a name list. With no match, it SHALL show `no match`. Otherwise `complete-menu` SHALL do nothing.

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

#### Scenario: The menu of the names of players
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ` and presses Ctrl+Space
- **THEN** a modal shows with the title `name`, and its rows are `Ann` and `Bob`

#### Scenario: Text for the game with no name list
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `look` and presses Ctrl+Space
- **THEN** no modal shows

### Requirement: Typing in the menu edits the command
WHILE the completion menu is open, a printable character SHALL go to the editor, and the menu SHALL list the new matches. `modal-erase` SHALL delete the character before the cursor of the editor. `modal-run` SHALL put the selected match in place of the word, as `complete` does, and close the menu. `modal-close` SHALL close the menu and keep the text. The menu SHALL close if an edit leaves no command and no name list, or if the focus moves. No key in it SHALL send a text.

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

#### Scenario: The world of the menu leaves the list
- **GIVEN** the world in focus is `alpha/aria`, the client holds its player name `Bob`, and the user typed `page ` and pressed Ctrl+Space
- **WHEN** a new list of the worlds holds `beta/bryn` and not `alpha/aria`
- **THEN** `beta/bryn` has the focus, and no modal shows

#### Scenario: A send key in the menu sends nothing
- **GIVEN** the world in focus is the fake world `alpha/aria`, the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the client gets the key event of Ctrl+M
- **THEN** no modal shows, and the editor holds `/disc`
- **AND** the server records no player event, and `alpha/aria` is still connected

#### Scenario: Backspace edits the command
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Backspace
- **THEN** the editor holds `/dis`, and the menu is still open

#### Scenario: Enter accepts a name and sends nothing
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`, the user typed `page b` and pressed Ctrl+Space
- **WHEN** the user presses Enter
- **THEN** no modal shows, and the editor holds `page Bob`
- **AND** the server records no new player event

#### Scenario: An equals sign closes the menu
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`, the user typed `page Bob` and pressed Ctrl+Space
- **WHEN** the user types `=`
- **THEN** no modal shows, and the editor holds `page Bob=`

## ADDED Requirements

### Requirement: A name list is the part of a line that takes names
A name list SHALL be the text of the editor after a name command and one or more spaces, up to the first `=` or the end. The text SHALL be one line for the world in focus. The name commands SHALL be those that `ListWorlds` gives for that world, in any case. The word SHALL start after the last comma before the cursor, or after the last space if the list holds no comma. The cursor is in no name list if it is after the `=` or in the command, or if the list holds a double quote.

#### Scenario: Each name command of the fake world
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `p bo`, `PAGE bo`, `w bo` or `whisper  bo` and presses Tab
- **THEN** the editor holds `p Bob`, `PAGE Bob`, `w Bob` or `whisper  Bob`

#### Scenario: The word inside a list
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Ann, b=hi`, moves the cursor to the place after the `b` and presses Tab
- **THEN** the editor holds `page Ann, Bob=hi`

#### Scenario: Text that has no name list
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `pages bo`, `say bo` or `page "bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

#### Scenario: A world with no name commands
- **GIVEN** a configured world `alpha/aria` with `names.commands = []`, whose game sent `Bob pages: hi`, has the focus
- **WHEN** the user types `page bo` and presses Tab
- **THEN** the editor holds the same text as with no binding of Tab

### Requirement: Completion offers the names that start with the word
In a name list, the matches SHALL be the names of the world in focus that start with the word in any case, in the order of the list of the world. An empty word SHALL match each name. There SHALL be no fuzzy match. A name that the name list holds outside the word SHALL NOT be a match. IF the name list holds no comma, and a name before the word or two names after it, THEN a name with a space SHALL NOT be a match.

#### Scenario: No loose match
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page ob` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A name that the list holds
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ann ` and presses Ctrl+Space
- **THEN** the one row of the completion menu is `Bob`

#### Scenario: A name with a space after a name with no comma
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page Bob jo` and presses Ctrl+Space
- **THEN** the completion menu shows `no match`

#### Scenario: A name with a space before other names
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the editor holds `page jo Bob Carl=hi` with the cursor after `jo`, and the user presses Tab
- **THEN** the editor still holds `page jo Bob Carl=hi`
- **AND** with `page jo Bob=hi` in its place, the editor then holds `page Jo Ann, Bob=hi`

### Requirement: The ghost text shows a name
WHEN no key came for 250 ms in a name list, the editor SHALL show the first match after the cursor, in the style of `completion-ghost`. This needs the cursor at the end of the text and at least 2 characters in the word. If the name starts with the word in the same case, the ghost text SHALL be the rest of the name. Otherwise it SHALL be ` → ` and the name. The ghost text SHALL NOT be part of the text of the editor.

#### Scenario: The rest of a name
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page Bo` and no key comes for 250 ms
- **THEN** the editor row shows `page Bob`, and the cell of the last `b` has the style of `completion-ghost`
- **AND** the editor holds `page Bo`

#### Scenario: A name in another case
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page bo` and no key comes for 250 ms
- **THEN** the editor row shows `page bo → Bob`

#### Scenario: One character of a name
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page B` and no key comes for 250 ms
- **THEN** the editor row shows `page B` and no more

### Requirement: Complete puts a name in the list
WHEN `complete` runs in a name list, the client SHALL at once put the first match, or the match that the ghost text shows, in place of the word. For a name with a space in a list with no comma, it SHALL add a comma after the name. IF nothing matches, THEN the text SHALL stay as it is. One undo SHALL take the name back. `complete-next` SHALL cycle the matches as in a command. An accepted name SHALL NOT change the order of the names.

#### Scenario: Tab at once
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page bo` and presses Tab at once
- **THEN** the editor holds `page Bob`
- **AND** one Ctrl+Z gives back `page bo`

#### Scenario: Tab with no character
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page ` and presses Tab
- **THEN** the editor holds `page Ann`

#### Scenario: The next name
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: a` and then `Ann pages: b`
- **WHEN** the user types `page `, presses Shift+Tab once and presses Tab
- **THEN** after the Shift+Tab the ghost text holds `Bob`
- **AND** after the Tab the editor holds `page Bob`

#### Scenario: A name with a space
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page jo`, presses Tab and types `=hi`
- **THEN** the editor holds `page Jo Ann,=hi`

#### Scenario: A name with a space after a comma
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Jo Ann pages: a`
- **WHEN** the user types `page Bob, jo` and presses Tab
- **THEN** the editor holds `page Bob, Jo Ann`

#### Scenario: No name matches
- **GIVEN** the world in focus is the fake world `alpha/aria`, whose game sent `Bob pages: hi`
- **WHEN** the user types `page zz`, presses Tab and types `x`
- **THEN** the editor holds `page zzx`
