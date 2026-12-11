# Proposal

## Why

The GitHub issue #408 tracks this change, and the change closes it. The owner found the problem in the Phase 1 acceptance night (#340). Today the client shows each sent line as a `> ` row in the output `main`. In play, this echo fills the pane between the lines of the game.

## What Changes

- The client puts the echo of each sent line in a new stream, `sent`. The output `main` does not show `sent`, so by default no pane shows the echo.
- A user gets the echo back with an output that shows `sent`, for example the layout line `output as sent right of main` or the command `/place output as sent right of main`.
- A layout can name its quiet streams: the streams that never give the notice of a stream with no output. The plan of a layout takes a new last line, `quiet <pattern>, <pattern>, ...`. Each pattern is a glob, as after `showing`, for example `quiet sent, chan-*`.
- The built-in layout `default` gets the last line `quiet sent`. So the echo gives no notice in the default layout. The code has no special case for the stream `sent`.
- The plan commands `/layout insert`, `/layout edit` and `/layout delete` take the `quiet` line as they take a line of a block. So do the verbs `mu layout insert`, `mu layout edit` and `mu layout delete`.
- `/place`, the pane commands, the mouse and arrange mode keep the `quiet` line as the last line of the plan.
- The guides of the client and of the layouts describe the stream `sent` and the `quiet` line.

## Not in this change

- No key shows or hides the pane of `sent`. A later change lets a key run a `/` command (#427), which gives such a toggle.
- No change to the server. The journal keeps the one stream `main` for a player event, as the line rules state. Only the client puts the echo in `sent`.
- No change to the field `echo`. `show`, `dim` and `hide` still set the style of the echo, in each pane that shows `sent`.
- No new glob crate. The `quiet` patterns use the same matcher as the `showing` patterns.
- No word to name the `quiet` line in a plan command. A command names it by its number.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: the echo of a send is in the stream `sent`. The scenarios of "Lines show their source" and "The echo line shows each line of a pose" place an output for `sent`.
- `client-layout`: the output `main` with no `showing` does not show `sent` ("An output shows the lines of its id"). A plan can end with a `quiet` line ("A layout is a plan of numbered lines", a new requirement for the `quiet` line). A quiet stream gives no notice ("A stream with no output gets one notice"). The built-in layout `default` ends with `quiet sent`. A plan that mu writes again keeps the `quiet` line. A new requirement says what the guide of the layouts holds about the `quiet` line.
- `layout-editing`: `/place` adds a new block before the `quiet` line. The plan commands take the `quiet` line. A change keeps the `quiet` line last.
- `client-config`: the scenarios of "The echo field sets the echo line" place an output for `sent` first, and a hidden echo gives no notice. A new requirement says what the guide of the client holds about the stream `sent`.
- `config-store`: the scenarios "A bad layer after a reload" and "A bad device layer at attach" place an output for `sent` first.
- `client-bootstrap`: the scenarios of "The client names itself to the server" place an output for `sent` first. Then a hidden echo still proves that the layer applies.

## Choices the owner will notice

- The stream of the echo is `sent`. The client gives the echo this one stream, whatever streams the player event carries.
- With the layout `default`, no pane shows the echo, and no notice says so.
- A layout of the user that has no `quiet` line and no output for `sent` gives one notice on the first send of each world: `no output of the layout of <world> shows the stream sent, so its lines do not show`. The 256 pairs of the notice memory hold it as any other stream.
- The `quiet` line is the last line of the plan. A `quiet` line on another line makes the layout bad, with the number of that line. So a plan holds at most one `quiet` line. A plan of only a `quiet` line is bad, because the first line is a block.
- The patterns of `quiet` follow the rules of the patterns of `showing`: commas between them, `*` and `?`, `!` to exclude, at least one pattern without `!`, and the same refusals. For example, `quiet chan-*, !chan-ooc` keeps the notice of `chan-ooc`.
- The `quiet` line counts in the limit of 32 lines and in the limit of 256 characters of a line.
- `/layout insert <number> quiet ...` takes only the number after the last line. `/layout edit` replaces any line with any line, and the new plan follows the same rules. So a `quiet` line can replace only the last line, and a block line can replace the `quiet` line. `/layout delete` removes the `quiet` line by its number.
- `/place quiet ...` is refused as an unknown block, as today.
- With `echo = "hide"`, the echo gives no notice, also in a layout with no output for `sent` and no `quiet` line.
- A pane of `sent` of all worlds, `output as sent of all worlds`, shows the echo of each world with the name of the world in front.
- Untested: the look of a pane of `sent` beside `main` in a real terminal. The tests read the cells of the screen.

## Where this differs from the convention of the field

- Most MUD clients, such as TinyFugue and Mudlet, show the echo of a sent line in the main window, often in a dim color. Here the echo has its own stream, and the default layout shows no pane for it.

## Impact

- `crates/mu-config`: the stream name `sent`, the `quiet` line of a plan, the plan edits and the built-in layout `default`.
- `crates/mu-tui`: the stream of the echo, the check of a quiet stream before the notice, and the plan commands.
- `crates/mu-server`: the layout edits of the API read a `quiet` line.
- `crates/mu-tui/tests` and `crates/mu-cli/tests`: the tests of the echo place an output for `sent`, and the tests of the default plan hold `quiet sent`.
- `docs/src/content/docs/guides/client.md` and `docs/src/content/docs/guides/layouts.md`.
