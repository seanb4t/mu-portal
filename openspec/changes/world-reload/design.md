# Design

## Context

See proposal.md. The state of the code at the start of this change:

- `Portal::start` builds fixed maps of the command channels, the states and the line breaks. No world can join or leave later.
- A session reads its transport, secret, rules and reconnect setting from its `SessionParts`.
- `Store::reload_from` checks the world files and drops the result. It lists each file that differs from the start.
- A write through the API ends with the same internal reload.
- `mu-cli` builds the setup of a configured world in `configured_setup`.
- The terminal client adds worlds from a list and from events. It never removes one.

## Goals / Non-Goals

**Goals:**

- One place decides what a reload changes.
- An open game session is never closed or changed by a reload.

**Non-Goals:**

- A live reload of `server.toml` (#269).
- A new way to write world files (#247).

## Decisions

### D1: The loader gives a result for each world
`world_errors` already resolves each character alone. A new function returns, from the same walk, the good worlds, the ids to keep as they are, and the errors. An id is removed only if its character file is gone and no unreadable entry hides it. A bad `global.toml` keeps each world. Alternative: apply nothing if one file is bad. Rejected, because the issue asks that a bad world does not hold back the others.

### D2: The store holds the applied set of worlds
The store keeps the resolved worlds as the files give them, before the restart record of `mu-cli` changes `autoconnect`. Under the lock of the reloads, it compares the new set with this set and gives a list of changes. Values are compared without `sources`. Only the reload call applies the list. The reload at the end of a write keeps the set and the world notices.

The `restart` list of the reply holds only `server.toml`. So `changed` compares only that file, and the comment of `ReloadConfigResponse.restart` in `portal.proto` changes with it. `mu-cli` gives the store the ids of the fake worlds. A reload drops a configured world with such an id from the set, and adds a notice that names the id. The dropped world never joins the applied set, so each later reload reports it again. A change of `autoconnect` from off to on in the file values marks the change. After the replace, the reload call connects that world if its state is `disconnected`.

### D3: The engine registry can change
The command channels, states and line breaks move into one map behind a `std::sync::RwLock`. No lock is held across an await. `Portal` gets three operations: add, replace and retire. `Portal::start` and add run one function for each world, which makes its channels, fills its registry entry and spawns its session. One `Portal` function connects a world as the server and logs a refusal. It comes out of `connect_at_start`. The start, an add of a world with `autoconnect` and a mark of D2 all use it. Alternative: restart the engine around the live sessions. Rejected, because the sessions, the journal and the router would all move.

### D4: A session swaps its settings at a connect
A replace sends the new `WorldSetup` to the session, which holds it. `connect` takes it before it reads the secret, so a call and an automatic attempt both use it. A session with no connection and no wait takes it at once. A retire ends a session that is not `connected`. A `connected` one gets a mark, skips the reconnect, and removes its own entry after the drop. A replace clears the mark. One function turns a `WorldSetup` into the settings that a replace can swap, with the fixed password. The start of a session and the swap both use it. The line break has one holder: the session publishes it in the registry entry next to its state, and nothing else writes it.

### D5: mu-cli gives the server the setup of a world
`serve` takes a function from a resolved world to a `WorldSetup`, as the store takes `ServerCheck`. So `mu-server` needs no new crate edge.

### D6: The configuration watch tells that the list changed
`WatchConfigResponse` gets a counter of the changes of the list: an add, a removal, a line break, and the late removal of a retired world. The client asks for the list again if the counter differs from the last one it saw. `Portal` holds the counter in a `tokio` watch channel. An add, a removal, the late removal by a session and a published line break each raise it. The watch stream sends a message when the client part or the counter changes. Alternative: a journal event. Rejected, because each event belongs to one world, and a client replays old events.

### D7: World notices join the client notices
The client part holds the notices of the bad world files of the last reload, and its store hash covers them. So an attached client fetches its configuration again, and a later client gets them at attach.

### D8: The client hides a world and deletes nothing
A world that a successful list does not hold gets a mark. The tabs, the focus moves and the world arguments skip it. Its panes, editor and history stay.

### D9: A reload runs in its own task
The reload call starts a task, as a write does, so a caller that goes away leaves no half-applied set.

## Risks / Trade-offs

- A change of the registry while `stop` runs. → A new session reads the shared `stopped` flag, so its connect fails.
- A list that is older than a change can hide a new world for a short time. → The counter makes the client ask again.
- #232 changes some of the same files. → Task 0.1 starts after its merge.

## Requirement map

| Requirement | Decision |
|---|---|
| mu config reload applies the directory | D1, D2 |
| A reload prints each change of a world | D2 |
| A bad file keeps the last good world | D1 |
| Only mu config reload applies the worlds | D2 |
| Each client gets the notice of a bad world | D7 |
| A reload adds a world | D3, D5 |
| A changed world takes its settings at the next connect | D4 |
| A reload connects a world that turns autoconnect on | D2, D4 |
| A removed world leaves when it is not connected | D3, D4 |
| A reload leaves a fake world alone | D2 |
| The client follows the list of the worlds after a reload | D6 |
| A world that leaves the list leaves the screen | D8 |

## Reuse

- The per-world walk follows `crates/mu-core/src/world/dir.rs`.
- The setup function follows the `ServerCheck` closure in `crates/mu-server/src/store.rs` and reuses `configured_setup` in `crates/mu-cli/src/server.rs`.
- The reload task follows the write task in `crates/mu-server/src/store.rs`.
- The counter follows the watch stream in `crates/mu-server/src/service.rs` and `crates/mu-client/src/lib.rs`.
- The second list follows `Listing::AskedBeforeReset` in `crates/mu-tui/src/update.rs`.
- The new binary tests are in `crates/mu-cli/tests/world_reload.rs` (new) and use `crates/mu-cli/tests/support/mod.rs`.
- The fake TCP game is `ScriptedGame` in `crates/mu-fake-server/src/scripted.rs`.
- The `reload` helper of `crates/mu-cli/tests/config_store.rs` and `crates/mu-cli/tests/client.rs` moves to `crates/mu-cli/tests/support/mod.rs`, so the new file makes no third copy.

## Invariants

- I1: A reload closes no connected session. Enforced: `crates/mu-core/src/session.rs`. Test: `a_changed_connected_world_stays`.
- I2: A bad or unreadable file removes no world. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `an_unreadable_directory_removes_no_world`, `an_unreadable_characters_directory_keeps_each_world`, `an_unreadable_character_file_keeps_its_world` and `a_prefix_sibling_does_not_keep_a_removed_world`.
- I3: One world id has at most one session. Enforced: `crates/mu-core/src/portal.rs`. Test: `a_world_that_comes_back_keeps_one_session`.
- I4: A retired world never connects again. Enforced: `crates/mu-core/src/session.rs`. Test: `a_removed_world_does_not_reconnect`, `a_removed_waiting_world_leaves` and `a_removed_connecting_world_leaves`.
- I5: A reload applies its whole list of changes. Enforced: `crates/mu-server/src/store.rs`. Test: none: no test can end a call at a known point with no wait on the clock.
- I6: The output and notices of a reload hold no secret. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `a_bad_login_prints_no_secret`.

## Not covered

- A fake world keeps its rules if `global.toml` changes, because it has no file of its own.
- A renamed character file is one removal and one add. The files hold no other identity.
- A file that changes while the server reads the directory. The next reload reads it again.
- `mu server status` counts a retired world until it leaves, because it is still listed.
- The journal keeps the events of a removed world. The client hides them with the world.
