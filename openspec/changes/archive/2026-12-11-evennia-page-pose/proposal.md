# Proposal

## Why

On Evennia, the script `mux-page` refuses a page with the mark `;`, so the page never reaches the player. The same page with `:` works on Evennia, with a space after the name of the sender. A page that arrives with one extra space is better than no page. The Phase 1 acceptance night found this. The GitHub issue #417 tracks this change, and the change closes it.

## What Changes

- The Evennia script `mux-page` sends the mark `;` as `:`, and refuses no page. The game gets `page`, a space, the names with commas, ` = `, `:` and the text.
- This holds for each text after `;`, not only for a text that starts with `'`, `,` or `:`. Evennia reads no `;` in a page, so the mark `;` has no other meaning there.
- The live test of Evennia sends a page with `;` as one of its commands, and checks that the game shows it. The refusal that the live test checks becomes a pose in a whisper, which Evennia still refuses.
- **BREAKING** The `live-games` requirement "The commands in their TinyMUX form work on each live game" goes. Two new requirements replace it, as the part "Capabilities" says. No user of `mu` sees this, because the requirement is about the live tests.
- The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the mark `;` to `:`.

## Choices the owner will notice

- On Evennia, a page with `;` shows a space between the name of the sender and the text, as `Ledger 's eyes wander`. The game puts that space, and no script can remove it.
- The text `Evennia has no pose with no space in a page.` goes away. No line gets it.
- The mark `;` also becomes `:` before other text, as in `p Bob=;s here`. The pose of Evennia rewrites `;` only before those three characters, because a pose with `;` before other text is a command of the game. A page has no such command.
- A pose in a whisper on Evennia stays refused, with the text `Evennia has no pose in a whisper.`

## Where this differs from the convention of the field

- A MUSH of the TinyMUX family shows a page with `;` with no space after the name. Evennia has no such form, so `mu` sends the nearest form that Evennia has. The page then shows one space that the player did not type.

## What is not in this change

- A pose in a whisper on Evennia. It stays refused.
- The pose of Evennia, `mux-pose`. It does not change.
- The text of a refusal in `mu-tui`, which #425 tracks.
- The scripts of the other built-in types, and their type files, such as the type file of `tinymux` that #413 tracks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mux-commands`: the requirement "Evennia gets the page command it reads" sends the mark `;` as `:` and refuses nothing. Its scenario "A pose with no space in a page on Evennia" expects the page, not a refusal.
- `live-games`: the requirement "The commands in their TinyMUX form work on each live game" goes. OpenSpec cannot drop one scenario of a modified requirement, so two new requirements replace it. "The commands in their TinyMUX form reach each live game" keeps the scenarios of the commands. Its scenario of Evennia adds a page with `;`. "A line that a script refuses reaches no live game" holds a refused whisper on Evennia, in place of the refused page.

## Impact

- `crates/mu-core/src/world/types/evennia/mux-page.lua`: the script.
- `crates/mu-cli/tests/world_input.rs`: the test of the scenario "A pose with no space in a page on Evennia".
- `crates/mu-server/tests/live_games.rs`: the commands and the refused line of Evennia.
- `docs/src/content/docs/guides/configuration.md`: one row of the table of the built-in scripts.
- No change to the API, the journal, the configuration or the client.
