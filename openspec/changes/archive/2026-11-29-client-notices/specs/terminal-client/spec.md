## MODIFIED Requirements

### Requirement: Lines show their source
The client SHALL show a line from the game with the styles of its SGR sequences, and drop each other escape sequence. It SHALL show a line from the player with the prefix `> `. It SHALL show an event of the system or a credential as a system line. After that, the client SHALL show a tab as a space and each other control character as U+FFFD. Thus no text sends a sequence to the terminal.

#### Scenario: Prefixes
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the screen shows `> hello`
- **AND** the next row shows `You say, "hello"`
- **AND** the screen shows the system line `connect aria ****`

#### Scenario: Control characters
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line that holds BEL, DEL, a tab and the C1 character U+009B
- **THEN** the screen shows U+FFFD for each of BEL, DEL and U+009B, and a space for the tab

#### Scenario: Colors
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[1;31mred` ESC `[0m plain`
- **THEN** the screen shows `red plain`
- **AND** the cells of `red` are bold and red, and the cells of `plain` have the default style

#### Scenario: Other escape sequences
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` BEL `b` ESC `[2Jc`
- **THEN** the screen shows `abc`
- **AND** the rows of the screen above that line do not change

### Requirement: Enter sends the input to the world in focus
If the user presses Enter, the client SHALL send the whole text of the editor to the world in focus and clear the editor. Ctrl+M SHALL do the same as Enter. A line break of the text SHALL go to the server as LF. An empty editor SHALL send an empty line. If the server refuses the text, the client SHALL put the text back in the editor of that world. The requirement "A refused text stops the sends after it" gives the rule. It SHALL show the reason as a warning line.

#### Scenario: A line goes to the world in focus
- **GIVEN** the world in focus is `beta/bryn`
- **WHEN** the user types `hi` and presses Enter
- **THEN** the server records a player event `hi` for `beta/bryn`
- **AND** the input line is empty

#### Scenario: An empty line
- **GIVEN** the world in focus is `alpha/aria`, and the input line is empty
- **WHEN** the user presses Enter
- **THEN** the server records a player event with an empty text for `alpha/aria`

#### Scenario: Enter with no world
- **GIVEN** a server with no world
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no world`
- **AND** the input line still holds `hi`

#### Scenario: A refused line
- **GIVEN** the world in focus is `alpha/aria`, and it is disconnected
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `not connected`
- **AND** the input line still holds `hi`

#### Scenario: A refused line after more text
- **GIVEN** the user typed `hi` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `next`, and the server refuses `hi`
- **THEN** the editor holds `hi` alone
- **AND** after Up the editor holds `next`

#### Scenario: Ctrl+M sends
- **GIVEN** the world in focus is `beta/bryn`
- **WHEN** the user types `hi`, and the client gets the key event of Ctrl+M
- **THEN** the server records a player event `hi` for `beta/bryn`
- **AND** the editor is empty

#### Scenario: A pose of two lines
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the screen shows `You say, "one%rtwo"`
- **AND** the editor is empty and takes one row

#### Scenario: A line break that the world refuses
- **GIVEN** the world in focus is a configured world with no `line_break`, on a scripted game
- **WHEN** the user types `one`, presses Ctrl+J, types `two` and presses Enter
- **THEN** the screen shows a warning line that contains `line break`
- **AND** the editor still holds `one` and `two` on 2 rows

### Requirement: Ctrl+C quits the client only
If the user presses Ctrl+C, the client SHALL leave the alternate screen, restore the terminal and exit with status 0. The server and its worlds SHALL keep running. If a text of a world waits for the server, the first Ctrl+C SHALL NOT quit. It SHALL show a warning line that holds the count of those texts. A second Ctrl+C SHALL then quit. Any other key between the two SHALL cancel the second one.

#### Scenario: Quit
- **GIVEN** the client is attached to a server
- **WHEN** the user presses Ctrl+C
- **THEN** the client exits with status 0
- **AND** `ListWorlds` on the server still returns each world in the state `connected`

#### Scenario: Quit while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a warning line that contains `3 lines not sent yet`
- **WHEN** the user presses Ctrl+C again
- **THEN** the client quits

#### Scenario: Quit while only the line with the server waits
- **GIVEN** the user typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user presses Ctrl+C
- **THEN** the client does not quit, and the screen shows a line that contains `1 line not sent yet`

#### Scenario: Another key between the two
- **GIVEN** the user pressed Ctrl+C while lines wait, and the client did not quit
- **WHEN** the user types `x` and presses Ctrl+C
- **THEN** the client does not quit

### Requirement: A refused text stops the sends after it
If the server refuses a text, the client SHALL send none of the texts that wait for the same world. A send with no reply in time counts as a refusal. The requirement "A send with no reply is refused" gives the time. The client SHALL put the refused text alone in the editor of the refused world, with the cursor at its start. It SHALL put each text that waited behind it, and then the text that this editor held, into the input history of that world. Up in that world SHALL then give them in that order. The client SHALL NOT change the editor or the history of another world. It SHALL show the reason as a warning line in the pane of the refused world. If texts went into the history, the line SHALL also hold their count, as `(<n> in history)`. A key that sends after that SHALL send at once. If the event stream ends, or the server resets, the client SHALL take back each text that waits behind the text with the server. For each world, the first of them SHALL go alone in the editor of that world, with the cursor at its start, and the others and the text that this editor held SHALL go into the input history of that world. During a walk of the history, the text that an editor held is the draft that the walk saved, not the entry on screen. The client SHALL show an error line that holds their count and the count of each world. The text with the server SHALL stay, and its reply SHALL act on it alone.

#### Scenario: A line that the server refuses
- **GIVEN** the editor holds the lines `one`, `two` and `three`, and a test server that accepts `one` and refuses `two`
- **WHEN** the user presses Alt+Enter
- **THEN** the server gets `one` and `two`, and it does not get `three`
- **AND** the screen shows a warning line
- **AND** the editor holds `two` alone
- **AND** after Up the editor holds `three`

#### Scenario: The last line is refused
- **GIVEN** the user pressed Alt+Enter on the lines `one` and `two`, and the server accepted `one`
- **WHEN** the user types `later`, and the server refuses `two`
- **THEN** the editor holds `two` alone
- **AND** after Up the editor holds `later`

#### Scenario: A refused send of Enter with a send after it
- **GIVEN** the user typed `one` and pressed Enter, typed `two` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `later`, and the server refuses `one`
- **THEN** the server does not get `two`
- **AND** the editor holds `one` alone
- **AND** after Up the editor holds `two`, and after a second Up it holds `later`

#### Scenario: The sends stay apart
- **GIVEN** the user typed `a`, Ctrl+J and `b` and pressed Enter, then typed `c` and pressed Enter, and the server did not answer yet
- **WHEN** the server refuses the first text
- **THEN** the editor holds the lines `a` and `b`
- **AND** after Up the editor holds `c` alone

#### Scenario: The stream ends while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the user types `later`, and the event stream ends
- **THEN** the editor holds `two` alone
- **AND** the screen shows an error line that contains `2 lines that waited`
- **AND** after Up the editor holds `three`, and after a second Up it holds `later`
- **WHEN** the server answers `one`
- **THEN** the server records no player event after `one`

#### Scenario: Lines of two worlds wait
- **GIVEN** the line `b2` waits behind the send `b1` in `beta/bryn`, and after that the line `a2` waits behind the send `a1` in `alpha/aria`
- **WHEN** the event stream ends
- **THEN** the editor holds `a2`
- **AND** the screen shows `1 line of alpha/aria, 1 line of beta/bryn`
- **AND** after Ctrl+N to `beta/bryn`, the editor holds `b2`

#### Scenario: A refusal out of focus
- **GIVEN** the world in focus is `alpha/aria`, and the line `b2` waits behind the send `b1` in `beta/bryn`
- **WHEN** the user types `typed`, and the server refuses `b1`
- **THEN** the editor holds `typed`
- **AND** after Ctrl+N to `beta/bryn`, the editor holds `b1` alone
- **AND** after Up the editor holds `b2`

#### Scenario: The server resets while lines wait
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, and the server did not answer `one` yet
- **WHEN** the server resets
- **THEN** the editor holds `two` alone
- **AND** after Up the editor holds `three`

#### Scenario: A refusal during a walk of the history
- **GIVEN** the user sent `old` to `alpha/aria`, then typed `one` and pressed Enter, and the server did not answer yet
- **WHEN** the user types `draft`, presses Up, and the server refuses `one`
- **THEN** the editor holds `one` alone
- **AND** the screen shows a warning line that contains `(1 in history)`
- **AND** after Up the editor holds `draft`

#### Scenario: A refusal after the stream ended
- **GIVEN** the user pressed Alt+Enter on the lines `one`, `two` and `three`, the server did not answer `one` yet, and the event stream ended
- **WHEN** the server refuses `one`
- **THEN** the editor holds `one` alone
- **AND** after Up the editor holds `two`, and after a second Up it holds `three`

### Requirement: Alt+R joins the lines in place
If the user presses Alt+R, the client SHALL replace each line break of the editor with the `line_break` of the world in focus. It SHALL send nothing. If that world has no `line_break`, or no world is in focus, the client SHALL NOT change the editor. A `line_break` from the server that is empty or holds a control character SHALL count as no `line_break`. It SHALL then show a warning line that contains `line break`. If no list of the worlds held the world in focus yet, the client SHALL NOT change the editor. It SHALL show a warning line that contains `does not know the line break`, and ask the server for the list of the worlds. The client SHALL also ask for that list after the first event of a world that it did not hold, and after the server resets. It SHALL ask for one list at a time. A list with no reply within 30 seconds SHALL count as failed. A list SHALL set the `line_break` of each world in it, and SHALL add each world in it that the client does not hold. If the last list failed, the line about the unknown line break SHALL also hold the reason of that failure. With no world in focus, the client SHALL ask for no list.

#### Scenario: The lines become one line
- **GIVEN** the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor holds the one line `one%rtwo`
- **AND** the server records no event

#### Scenario: A world with no line break
- **GIVEN** the world in focus is a configured world with no `line_break`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two` on 2 rows
- **AND** the screen shows a warning line that contains `line break`

#### Scenario: A line break that the editor cannot hold
- **GIVEN** the list of the worlds gives `alpha/aria` an empty `line_break`, or one with ESC or LF
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`

#### Scenario: A world that the first list did not hold
- **GIVEN** the first list of the worlds failed, and the first event of `alpha/aria` came
- **WHEN** the list of the worlds that the client asks for gives `alpha/aria` the `line_break` `%r`, and the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor holds the one line `one%rtwo`

#### Scenario: The server resets while a list is with it
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server resets, and the reply of that list comes after the reset
- **THEN** the client asks for the list one more time

#### Scenario: A list that failed
- **GIVEN** the last list of the worlds failed with the reason `unavailable: no server`, and no list held the world in focus
- **WHEN** the user presses Alt+R
- **THEN** the screen shows `the last list of the worlds failed (unavailable: no server)`
- **AND** the client asks the server for the list of the worlds

#### Scenario: A list with a new world
- **GIVEN** the client holds no world
- **WHEN** a list of the worlds holds `beta/bryn`
- **THEN** the top row shows `beta/bryn`

#### Scenario: No world in focus
- **GIVEN** the first list of the worlds failed, and no world sent an event
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`
- **AND** the screen shows a warning line that contains `line break`
- **AND** the client asks the server for no list

#### Scenario: A line break that the client does not know
- **GIVEN** the first list of the worlds failed, the first event of `alpha/aria` came, and the list after it failed too
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Alt+R
- **THEN** the editor still holds `one` and `two`
- **AND** the screen shows a warning line that contains `does not know the line break`
- **AND** the client asks the server for the list of the worlds

### Requirement: The top row shows the first list
The client SHALL open the screen before its first list of the worlds for the screen. `mu client` can list the worlds once before, within the time of `connect_wait` of the server URL, to decide whether to start a server. It also gets its client configuration from the server before it opens the screen. Until that list ends, the top row SHALL show `listing worlds`, and no world SHALL have the focus, also if events of a world arrive. Keys typed in that time SHALL edit an editor of no world, and a key that sends SHALL show that no world is in focus.

#### Scenario: Before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the client draws the screen
- **THEN** the top row shows `listing worlds`
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A send before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no world`
- **AND** the server records no player event, and the editor holds `hi`

#### Scenario: Text typed before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the user types `hi`, and the list ends with the world `alpha/aria`
- **THEN** the editor holds `hi`
- **WHEN** the user presses Enter
- **THEN** the server records a player event `hi` for `alpha/aria`

#### Scenario: An event before the first list
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** an event of `alpha/aria` arrives, and the user types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no world`
- **AND** the server records no player event for `alpha/aria`

#### Scenario: A focus key before the first list
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the user presses Alt+1, types `hi` and presses Enter
- **THEN** the screen shows a warning line that contains `no world`

#### Scenario: A failed first list after an event
- **GIVEN** the client opened the screen, its first list of the worlds did not end yet, and an event of `alpha/aria` arrived
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `[alpha/aria]`

#### Scenario: A notice before the first list
- **GIVEN** the terminal does not answer the probe of its width, and the first list of the worlds did not end yet
- **WHEN** the list ends with the world `alpha/aria`
- **THEN** the pane of `alpha/aria` shows a warning line that contains `the terminal gave no character widths`

#### Scenario: The first list fails
- **GIVEN** the client opened the screen, and its first list of the worlds did not end yet
- **WHEN** the reply to the list is the error `boom`
- **THEN** the top row shows `no worlds`, not `listing worlds`
- **AND** the screen shows an error line that contains `boom`
