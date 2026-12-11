# Design

## Context

`mux.page` in `crates/mu-core/src/lua/mux.lua` reads a page in the TinyMUX form. It drops the spaces after `=`. It gives the first `:` or `;` of the text as `mark`, and the rest as `text`. The Evennia script `mux-page` writes `page`, the names with commas, ` = `, the mark and the text, and it refuses the mark `;` today. The Evennia script `mux-pose` already sends `;` as `:` before `'`, `,` or `:`. The Evennia script `mux-whisper` refuses each mark, and this change keeps it.

The pinned release of Evennia is 6.1.0. Its `CmdPage` in `evennia/commands/default/comms.py` reads a message that starts with `:` as a pose. It shows `f"{caller.key} {message.strip(':').strip()}"`, so `:'s hat` shows as `admin 's hat`. Its `CmdWhisper` in `evennia/commands/default/general.py` sends the whisper to each receiver, and the sender is a receiver when the sender names itself.

The live test in `crates/mu-server/tests/live_games.rs` gives each family a list of `Command` values and at most one `Refused` value. Only Evennia has a `Refused` value today, the page with `;`.

## Goals / Non-Goals

**Goals:**

- A page with `;` on Evennia reaches the game as a page with `:`.
- The live test still proves that a refused line reaches no game, with a line that Evennia still refuses.

**Non-Goals:**

- Remove the space that Evennia puts after the name of the sender. Evennia writes it, and no script sees the output of a page.

## Decisions

### D1: `mux-page` of Evennia sends `;` as `:` before each text

The script drops its branch of the refusal. When `page.mark` is `;`, it writes `:` in its place. When the mark is `:` or there is no mark, the output does not change.

The rewrite holds whatever text follows `;`. Evennia reads `:` at the start of a page as a pose, and it reads no `;` in a page. So `;` before any text means a pose with no space, and `:` is the nearest form that Evennia has.

Rejected: rewrite `;` only before `'`, `,` or `:`, as `mux-pose` does. On a pose, `;` before other text can be a command of the game, so `mux-pose` passes it as typed. In a page, the text after `=` is never a command, so the limit has no reason there. With that limit, the page `p Bob=;s hat` reaches Evennia as the text `;s hat`, and the player sees the mark.

Rejected: keep the refusal and change only its text. The issue asks for the page to reach the player.

### D2: The live test of Evennia sends a page with `;`, and refuses a whisper

`EVENNIA.commands` gets a fifth `Command`: `p admin=;'s mux-page-5`. It shows `admin 's mux-page-5`, so the check proves that Evennia got `:` and not `;`. The live run makes sure that this is the exact text that Evennia shows, as task 2.1 says.

`EVENNIA.commands` also gets a sixth `Command`: the plain whisper `w admin=mux-whisper-6`, which shows `mux-whisper-6`. It proves that Evennia shows a whisper to its sender. Without it, the check that no line holds the refused text passes even if the game got the whisper.

`EVENNIA.refused` becomes the whisper `w admin=:mux-refused-7`, with the reason `Evennia has no pose in a whisper.`, and then the pose `:mux-pose-8`. The `Refused` struct and the code that checks it do not change.

Rejected: drop `Refused` now that no page is refused. The whisper is still refused. The live test is the only test that proves on a real game that a refused line never reaches the game.

### D3: The guide states the new rewrite

The row of `mux-page` of `evennia` in the table of `docs/src/content/docs/guides/configuration.md` says that it changes the mark `;` to `:`. The requirement "Evennia gets the page command it reads" states it, in the scenario "The guide names the page of Evennia". Review alone enforces that scenario, because no test reads the prose of a page.

## Risks / Trade-offs

- [A later release of Evennia shows a page with `:` in another form] → The Context records the form of the pinned release, from its source. The live test checks the form on the pinned release, and Renovate moves the pin.
- [The live test needs a Docker engine, so CI does not run it] → `mise run test:games` runs it. The task of the live test runs it on this machine, and the report says whether it ran.

## Requirement map

| Requirement | Decision |
|---|---|
| Evennia gets the page command it reads | D1, D3 |
| The commands in their TinyMUX form reach each live game | D2 |
| A line that a script refuses reaches no live game | D2 |

## Reuse

- The rewrite of `;` to `:` follows `crates/mu-core/src/world/types/evennia/mux-pose.lua`.
- The page script stays in `crates/mu-core/src/world/types/evennia/mux-page.lua`, and it keeps `mux.page` and `mux.join` of `crates/mu-core/src/lua/mux.lua`.
- The refused whisper follows the text of `crates/mu-core/src/world/types/evennia/mux-whisper.lua`.
- The new command and the refused line follow the `Command` and `Refused` values of `crates/mu-server/tests/live_games.rs`.
- The test of the scenario follows `pages_on_evennia` in `crates/mu-cli/tests/world_input.rs`.

## Invariants

- I1: The scripts of `evennia` refuse no page. Enforced: `crates/mu-core/src/world/types/evennia/mux-page.lua`. Test: `a_pose_with_no_space_in_a_page_on_evennia` in `crates/mu-cli/tests/world_input.rs`.
- I2: The scripts of `evennia` refuse each whisper with a mark. Enforced: `crates/mu-core/src/world/types/evennia/mux-whisper.lua`. Test: `a_pose_in_a_whisper_on_evennia` in `crates/mu-cli/tests/world_input.rs`.
- I3: A page with no mark or with `:` reaches Evennia as before. Enforced: `crates/mu-core/src/world/types/evennia/mux-page.lua`. Test: `pages_on_evennia`, with `;` inside the text of `p Bob=hi; bye` and `p Bob=:a;b`, and `a_long_line_on_each_type`, in `crates/mu-cli/tests/world_input.rs`.

## Not covered

- The space that Evennia shows after the name of the sender. The game writes it, so `mu` cannot remove it.
- The form in which a release of Evennia other than the pinned one shows a page. The live test runs only the pinned release.
- A page text that ends with `:`. Evennia strips each `:` at the start and the end of a pose in a page, so the last `:` does not show. The game does this, not `mu`.
