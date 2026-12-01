# Proposal

## Why

A change to a world applies only when the server restarts, and a restart drops every live session (#174). You cannot add, edit or remove one world while other worlds play. GitHub issue #246 tracks this change.

## What Changes

- **BREAKING** `mu config reload` also reads the worlds again and applies the result, with no restart of the server. Before this change, a changed world waited for the restart.
- A new world joins the list. It connects if it sets `autoconnect`.
- A changed world keeps its open session. The new settings apply at its next connect, which can be an automatic reconnect.
- A disconnected world whose `autoconnect` turns on connects.
- A removed world leaves the list. A connected one stays until it disconnects, and it does not reconnect.
- A world with a bad file keeps its last good configuration. The server writes the line to stderr and sends a notice to each client.
- The command prints one line for each world that the reload added, changed or removed.
- Each attached terminal client follows the new list of the worlds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config-store`: what `mu config reload` applies and prints, the bad world files, and the writes that must not apply worlds.
- `world-sessions`: a world that a reload adds, changes, connects or removes.
- `terminal-client`: the client follows the list of the worlds after a reload.

## Impact

- `crates/mu-core`: the engine can add, change and remove a world while it runs. The world loader gives a result for each world.
- `crates/mu-server`: the store applies the worlds at a reload, and the reply lists each change.
- `crates/mu-proto`: the reload reply lists the world changes. The configuration watch tells when the list of the worlds changed.
- `crates/mu-client` and `crates/mu-tui`: the client asks for the list again, and hides a world that left it.
- `crates/mu-cli`: the output of `mu config reload`, and the world setup that the server uses at a reload.
- `docs` and `architecture`: the guides, the decision page "Configuration ownership" and the reload view.
- #232 (`arrange-keys`) changes `store.rs`, `service.rs`, `portal.proto`, `config_verb.rs`, `update.rs` and the client guide. The work on this change starts after #232 merges.

## Choices the owner will notice

- Output lines: `<id>: added`, `<id>: changed, applies at the next connect`, `<id>: removed` and `<id>: removed, stays until it disconnects`. A world with no change gets no line.
- A change is listed once. The next reload does not list it again.
- Only a change of a value counts. A new comment or a value that moves to another layer file gives no line.
- `server.toml` stays restart-only, and its line stays. #269 holds the live reload of it.
- Only a connected world stays after its removal. A world that is connecting or waits to reconnect leaves at once, and its attempt stops.
- A removed world that still waits to leave takes sends as before. If a reload brings it back, it stays.
- `autoconnect` acts only on a new world, or when it changes from off to on and the world is disconnected. A world that you disconnected by hand stays down at later reloads.
- A bad `global.toml` keeps every world as it was, and adds no new world. A bad game or type file keeps its worlds.
- A removed game file does not remove its worlds. Their character files are then bad. A world leaves only when its character file is gone.
- A file or directory that the server cannot read removes no world.
- Exit status: 1 if a file is bad, or a new world has the id of a fake world. 0 in each other case.
- A client hides a world that left the list, with its tab. If the world comes back, the client shows its old lines again. If the focus was on it, the focus moves to the next world.
- Saving a layout does not apply a changed world. Only `mu config reload` does.
- Fake worlds never change at a reload.
- Untested: a caller that goes away in the middle of a reload.

## Not in this change

- A live reload of `server.toml` (#269).
- `mu world add`, `edit` and `remove` (#247).
- A file watcher. A reload stays a command.
- A forced reconnect of a changed world. Use `mu server restart`, or disconnect and connect it.
- New rules or scripts on an open session. They apply at the next connect.

## Where this differs from the convention of the field

- Many daemons apply a reload whole or not at all. Here each world applies alone, so one bad file does not hold back the others.
- Many daemons restart a changed connection at a reload. Here an open game session is never closed by a reload.
