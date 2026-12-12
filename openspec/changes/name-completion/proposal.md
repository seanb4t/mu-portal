# Proposal

## Why

Completion works only in a client command, after `/`. A page or a whisper needs the name of a character, and the user types each name in full. The Phase 1 acceptance night (#340) found this. This change closes #409.

## What Changes

- Tab, Shift+Tab, the ghost text and the completion menu work in the list of names of a page or a whisper. `page bo` and Tab give `page Bob`.
- The names come from two sources. The first is the senders of the pages and the whispers that the character gets. The second is the names that the user types in a page or a whisper.
- The newest name comes first. Each client builds the list from the journal, so the names survive a restart of the client and of the server, and each device has them.
- The server finds the sender of a line with patterns, and gives the names of an event to each client. It stores nothing new, so a journal of today gives its names at once.
- A world gets a table `[names]` with two lists: `commands`, the commands that take names, and `patterns`, the patterns that find a sender. Each built-in type sets both.
- `mu world match --names` shows the name that the patterns find in each line of stdin.
- On TinyMUX, a page or a whisper to a list with commas now works with a name that holds a space. New scripts write `p Jo Ann,Bob=hi` as `p "Jo Ann" Bob=hi`. PennMUSH uses both new scripts, and its own page script goes away. RhostMUSH gets the new whisper script.

Not in this change:

- The names of a `WHO` list. The change `who-names` (#447) adds them, with its hidden command and its own stream.
- Names from a say, a pose or a channel line in the room output.
- Completion after the `=`, or in text that is not a page or a whisper.
- A Lua function that adds a name.
- Line rules that act on a name (#410).
- A command that shows or clears the names.

## Capabilities

### New Capabilities

- `player-names`: how the server finds the names of players in the events of a world, and how the client keeps them.

### Modified Capabilities

- `command-completion`: completion also works in the list of names of a page or a whisper.
- `world-config`: the table `names`, its checks, and its values for each built-in type.
- `world-sessions`: `ListWorlds` gives the name commands, and the fake world has the names of `tinymux` and the line `@line`.
- `live-games`: the games workflow also runs for a change of the code that finds names.
- `mux-commands`: TinyMUX gets scripts for a page and a whisper with a comma in the list, and PennMUSH uses them. RhostMUSH quotes a name with a space. A page with a double quote in its list passes as typed on each of the three.

## Choices the owner will notice

- No new key. Tab completes, Shift+Tab shows the next name, and Ctrl+Space opens the menu, as in a client command.
- Completion acts only between the command word and the `=`. Everywhere else in text for the game, Tab still adds spaces.
- In a list of names with no match, Tab does nothing. It does not add spaces.
- A name matches if it starts with the typed word, in any case. There is no loose match, because `p hello` is also a page to the last person.
- The ghost text needs 2 characters and a pause of 250 ms, as in a client command. Tab, Shift+Tab and the menu also work with no character: they give the newest name first.
- A name that the list already holds is not offered again.
- Tab on a name with a space adds a comma: `page jo` gives `page Jo Ann,`. The comma tells every built-in type that `Jo Ann` is one name. Completion does not offer such a name after `page Bob `, because a list with spaces cannot hold it. Type `page Bob, jo` instead. For the same reason, it does not offer one before two or more names with no comma.
- The commands are `p`, `page`, `w` and `whisper` on TinyMUX, PennMUSH, RhostMUSH and Evennia. Evennia also reads `tell`, but `tell` with a comma after the last name fails there, so it gets no completion. AresMUSH has `p`, `page`, `pm` and `tell`.
- A list in a later layer replaces the list of the type, and does not add to it. `names.commands = []` turns the completion of names off for a world.
- A list holds at most 32 items. The client keeps at most 1000 names for each world.
- A name has 1 to 64 characters and holds no comma, no `=`, no double quote and no control character. It also holds none of `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`, because a game can run a text with them as code.
- The character of the world itself is not in the list. The server knows it by its login name and by its id.
- On TinyMUX, `p Bob Ann, Carol=hi` went to three characters. It now goes to `Bob Ann` and `Carol`, as on each other type.
- On PennMUSH, mu no longer changes a page with no comma in its list, or with a double quote in it.
- A typing error in a name stays in the list until 1000 newer names push it out.
- The patterns fit a game with the default page format. If a game has its own format, the user sets `names.patterns`.
- A pose in a page gives only the first word of a name: `From afar, Jo Ann waves.` gives `Jo`.
- A pattern that is too slow goes off until the world connects again, and the log of the server says so once.
- A change of `[names]` applies at the next connect of the world, as each other field does.
- Untested on a live game: the patterns and the whisper script on PennMUSH and RhostMUSH. They come from the source of each server. A quoted name on RhostMUSH needs a server of June 2026 or later.

## Where this differs from the convention of the field

Many MUD clients complete any word that the output showed before. That gives many wrong words in a game of long poses. This change completes only names, only where a command takes them, and takes them only from pages and whispers.

## Impact

- `mu-config`: the type of a player name and the parser of a list of names, which the server and the client share.
- `mu-core`: the table `names`, the patterns, their guards, and the settings that a session gives out.
- `mu-proto`: a new field of `Event` and a new field of `World`. Both are additions.
- `mu-server`: the event stream and `ListWorlds`.
- `mu-tui`: the list of names of each world, and completion in text for the game.
- `mu-cli` and `mu-fake-server`: `mu world match --names`, `mu world show` and the fake world.
- The client guide, the configuration guide and the decision page on world type profiles.
- The journal file does not change.
- The code waits until the change for #441 and #445 merges, because both changes edit `crates/mu-tui/src/update.rs`. #410 also edits the files of the types, so the two changes do not run at the same time.
