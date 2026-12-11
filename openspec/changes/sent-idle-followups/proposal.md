# Proposal

## Why

The GitHub issues #441 and #445 track this change, and the change closes both. The suite reviews of the stream `sent` (#408) and of the anti-idle line (#412) found four gaps. Each gap is small, and each one lets a line show in the wrong place, hide, or look like activity that did not happen.

## What Changes

- The server refuses the stream `sent` for a line from the game, as it refuses `notices`. This holds for a fixed stream of a rule, for a stream template of a rule and for a hook. The guide of the rules says so. (#441)
- An anti-idle line does not mark a world out of focus with `*`. A reply of the game to it still does. (#445)
- `mu world input` and `mu world input --idle` write each control character but a tab as U+FFFD, if stdout is a terminal. In a pipe or a file, the output keeps the exact text of the line. (#445)
- A layer of a shared plugin cannot set `anti_idle.mode`, `anti_idle.command` or `anti_idle.seconds`. (#445)

## Not in this change

- No change to `echo = "hide"`. A hidden echo of a line of the player still marks a world out of focus.
- No change to the other system events. A connect, a disconnect and a script reload still mark a world out of focus.
- No filter on the stdout of the other verbs. `mu world match` still prints its stdin lines as they are, also on a terminal.
- No source of shared plugins. No layer in use has that trust now, so only a test reaches the new refusal.
- No check of `keepalive.mode` and `keepalive.seconds` of a shared plugin. A keepalive is a telnet NOP, and not a line of the character.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-rules`: a fixed stream and a name from a capture cannot be `sent`. A new requirement says what happens to a hook that names `notices` or `sent`.
- `terminal-client`: an anti-idle line gives no `*` mark ("Keys move the focus").
- `lua-scripts`: a new requirement for the dry run on a terminal, and one sentence of "`mu world input` shows what the game gets".
- `world-config`: a layer of a shared plugin cannot set `anti_idle.*` ("A shared plugin layer cannot set the connection").

## Choices the owner will notice

- A rule with `stream = "sent"` is now an error at the load, in any letter case. The error names the file, the id of the rule and the name. A configuration with such a rule does not load until the user changes the rule.
- If a template gives `sent`, for example `stream = "$1"` on the line `[sent] hi`, the line goes to `main`. The server records one script error for that rule until the world connects again.
- The server reports a hook that names `notices` or `sent` one time until the world connects again, for both names together.
- A name that only starts with `sent`, such as `sent-mail`, stays a good name.
- An anti-idle line never marks a world, also in a layout with a pane for `sent`. The owner chose this in clarify.md.
- An anti-idle line does not remove a mark that a world already has.
- On a terminal, the dry run shows U+FFFD in place of an escape character. The rest of the escape sequence shows as plain text.
- The dry run has no flag to turn the filter on or off. To see the exact text, send the output through a pipe, for example to `cat -v`.
- A layer of a shared plugin that sets one of the three `anti_idle` fields is an error. The owner chose this in clarify.md.
- Untested: the look of U+FFFD in a real terminal. The tests read the bytes that the verb writes to a pseudo-terminal.

## Where this differs from the convention of the field

- MUD clients such as TinyFugue count each line of a world out of focus as activity. Here an automatic line of the server does not count, because neither the player nor the game made it.
- The filter follows the convention of `ls`, which replaces control characters only if stdout is a terminal.

## Impact

- `crates/mu-core`: the stream names that a rule and a hook can give, and the trust check of a layer.
- `crates/mu-tui`: the `*` mark in `on_event`.
- `crates/mu-cli`: the stdout of `mu world input`.
- `docs`: the guides of the configuration and of the first run, and the two decision pages that list what a shared plugin cannot set.
- No change to the API schema, to the dependencies or to the journal.
