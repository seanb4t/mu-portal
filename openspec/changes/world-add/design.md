# Design

## Context

See proposal.md. The state of the code at the start of this change:

- `Store::write` in `crates/mu-server/src/store.rs` runs one write at a time under the reload lock, in a task that the caller cannot stop. It ends with a reload that applies no world.
- `Store::apply` reads the directory, gets the world edits from `world_edits`, and makes each edit in the `Portal`. The lock holds the applied set of worlds.
- `DirSnapshot` in `crates/mu-core/src/world/snapshot.rs` holds the bytes of each file of the directory. `WorldLoad::of` resolves every world of a snapshot and gives the good worlds and the errors.
- `write::write_whole` in `crates/mu-server/src/write.rs` writes a file through a temporary file and a rename, and keeps links and permissions.
- If nothing listens, `mu client` starts a server. The code is inside `client::run` in `crates/mu-cli/src/client.rs`.
- `mu world` reads the files with no server. `remote::call` serves verbs that never start a server.

## Goals / Non-Goals

**Goals:**

- One check decides whether a new world is good: the check of the files.
- An add or a remove changes the engine for one world only.

**Non-Goals:**

- A revision check against a hand edit (#173).
- A general API to edit any field of any layer.

## Decisions

### D1: The check runs on a snapshot with the new files
`DirSnapshot` gets a method that returns a copy with one more file. The add takes a snapshot, adds the planned game file and character file as bytes, and runs `WorldLoad::of` on it. The new world must be in `worlds()`, and no error must name the new files or the new id. An error of another file that the new world uses, such as `global.toml` or a type file, also refuses the add. So the add runs every check of `mu world list`, with no second copy of the rules. A new game with no `type` is refused before the snapshot, with an error that names `--type` and the built-in types, because the file check refuses a game with no `extends`. Alternative: write the files and reload, then undo on an error. Rejected, because a refused call must write nothing.

### D2: mu-core makes the text of the new files
`NewGame` in `crates/mu-core/src/world/` makes the text of a game file from `host`, `port`, `tls` and `extends`. A second function makes the text of a character file from an optional `NewLogin`. `NewGame::new` refuses an empty `extends`, an empty host and port 0, and `NewLogin::new` refuses an empty name and a name with a line break. `AddWorld::new` in the server refuses an empty `extends`, and takes the login as a `NewLogin`, so no caller of `Store::add_world` can skip a check of the handler. It builds a `toml::Table` and prints it with the `toml` crate, which `mu-core` already uses, so each value is quoted as TOML needs. Alternative: `toml_edit`, as `write.rs` does. Rejected, because a new file has no comments to keep, and `mu-core` would need a new dependency. The same text goes into the snapshot of D1 and to the disk.

### D3: The game flags of an existing game
With a game file, the add compares each game flag with the world that D1 resolves with no game flag. `--host`, `--port` and `--tls` compare with the resolved values. `--type` compares with the `extends` of the game file. A difference refuses the call with the path and the field. Alternative: compare with the game file alone. Rejected, because a type or `global.toml` can set `tls` and `port`, and the user sees the resolved value in `mu world show`.

### D4: Store::add_world and Store::remove_world
Both run in one task under the reload lock, as `Store::write` does, so a caller that goes away leaves no half-made add. The add makes each check and then makes the directories. If the game is new, it writes the game file. Then it writes the character file. Each file is a new file: the write refuses a file, a link or a directory at its path, so the add never replaces a file, also when one appears between the check and the write. If the character write fails, it deletes the new game file. The snapshot holds only TOML files, so the add also asks the file system whether `games`, `characters` and `characters/<game>` are directories or missing. The remove deletes the character path with `remove_file`, which deletes a link and not its target. Both refuse an id in `fake_worlds`. Before its write, the add asks the file system whether the character path exists, with `symlink_metadata`. So a file in another case on a file system that ignores case also refuses the add. If the store has no root, both refuse with the text `the server has no configuration directory`. The add makes a missing root with `ensure_dir`.

### D5: Apply one world
After its files, the call takes a new snapshot and runs the reload of the client part, as a write does. A new function gives the edit of one id: it compares the entry of that id in the applied set with the world of that id in the snapshot, and changes only that entry. `world_edits` and this function share the compare of one world. The applied set changes only for that id. Alternative: filter the result of `world_edits`. Rejected, because `world_edits` changes the applied set for every world, so a later reload would then miss a hand edit. So the edit of another file waits for `mu config reload`. A new world is an `Added` edit. A remove does not read the worlds again: under the same lock as the delete, it takes the world out of the applied set and out of the engine, so a bad file elsewhere cannot keep it. A removed world is a `Removed` or `RemovedAfterDisconnect` edit. If the character file is gone and the applied set has the world, as after a hand delete, the remove takes the world out of the engine. If the retire fails, the world goes back into the applied set, so a retry or a reload removes it. A remove also drops the notices of the deleted file from the client part. An add over a world that the engine still has reports `Added`, or `Changed` for a connected world that the add gives new values, as after a remove that waits for a disconnect. For that compare, the store keeps the values of each world that a remove leaves in the engine until it disconnects. `Store::add_world` gives a `WorldAdded` with an `AddChange`, and `Store::remove_world` a `WorldRemoved` with a `RemoveChange`, so neither can report a change of the other. A notice of the engine or of a second read of the directory makes the verb exit with status 1, as `mu config reload` does. The list counter of `world-reload` then tells each attached client.

### D6: Two API calls
`portal.proto` gets `AddWorld` and `RemoveWorld`. `AddWorldRequest` holds the world id, and `host`, `port`, `tls`, `extends` and `login` as `optional` fields. `login` is a `NewLogin` message with `name` and `secret`, so the two go together by the schema. The reply holds the written paths and one optional `WorldChange`, which is not set when the server did not apply the world. `RemoveWorldRequest` holds the world id, and its reply holds one optional `WorldChange`. A refused call is `invalid_argument`, as the refused layout writes are, also for a text that is no world id. A failed write is `internal`. No error text holds a line of a file. The server checks the form `env:<NAME>` of `secret` again, because another client can call the API. The text of that error does not hold the value.

### D7: The verbs
`mu world add` and `mu world remove` take `BootstrapArgs`, not `ConfigArgs`. Clap parses the id as a `WorldId` and `--port` as a `u16`. `--login-name` and `--secret` each require the other. `--secret` is a plain string, and the verb checks its form after the parse. The error names `--secret` and `env:<NAME>` and never the value, and the exit status is 2. Clap does not parse `--secret` as a `SecretRef`, because clap and the error of `SecretRef` both print the value. So a bad id, a bad port number, a lone half of the login and a password exit with status 2 before any call. The verbs print the written paths and the change line with `world_lines` of `mu config reload`, which writes each control character as U+FFFD. `world_lines` becomes `pub(crate)`.

### D8: One way to reach or start a server
A part of `client::run` moves to its own function in `crates/mu-cli/src/client.rs`. That part checks the socket directory, finds a listener, starts `mu server` and waits for its answer. `mu client` and the two verbs call it. The verbs pass no `--config`, so the started server reads `MU_CONFIG` and the rest of the environment, as the server that `mu client` starts does. The verbs keep the private check of the socket directory.

## Risks / Trade-offs

- [A hand edit between the check and the write] → Each write makes a new file and refuses a file that is there, so the add never replaces a file. A hand edit of another file in between waits for the revision check of #173.
- [The started server reads another directory than the user expects] → It reads the same environment as `mu world list`. The output names each path relative to that directory.
- [The written game file has no comments] → The add writes only the listed fields. The user edits the file later.

## Requirement map

| Requirement | Decision |
|---|---|
| mu world add writes a new world | D2, D4, D6, D7 |
| An add reuses an existing game | D3, D4 |
| An add checks the world before it writes | D1 |
| A refusal names only its own world | D1 |
| An add refuses a world that exists | D4 |
| An add takes no password | D6, D7 |
| An add writes both files or neither | D4 |
| mu world remove deletes the character file | D4, D5 |
| A remove refuses a world that it cannot remove | D4 |
| An add or a remove of a world that the engine still has | D5 |
| A call that the server cannot finish exits with status 1 | D5, D7 |
| An add or a remove applies only its own world | D5 |
| The world verbs start a server | D8 |
| A world call needs a configuration directory | D4 |
| The world verbs reach only a private socket | D8 |
| An attached client follows an add and a remove | D5 |
| Only a reload or a world write applies the worlds | D5 |
| The server URL | D7, D8 |

## Reuse

- The snapshot copy follows `DirSnapshot` in `crates/mu-core/src/world/snapshot.rs`.
- The check uses `WorldLoad` in `crates/mu-core/src/world/dir.rs`.
- The file text uses `toml::Table`, as the entries of `crates/mu-core/src/world/mod.rs` do.
- The new text functions are in `crates/mu-core/src/world/new_files.rs` (new).
- The writes use `write_whole` and `ensure_dir` in `crates/mu-server/src/write.rs`.
- The calls follow `Store::write` and `Store::apply` in `crates/mu-server/src/store.rs`.
- The handlers follow `save_layout` and `reload_config` in `crates/mu-server/src/service.rs`.
- The client calls follow `reload_config` in `crates/mu-client/src/lib.rs`.
- The verbs live in `crates/mu-cli/src/world.rs`, and print with `world_lines` of `crates/mu-cli/src/config_verb.rs`.
- The server start moves inside `crates/mu-cli/src/client.rs`, with `start_server` and `answers`.
- The binary tests are in `crates/mu-cli/tests/world_edit.rs` (new), with `crates/mu-cli/tests/support/mod.rs` and its `reload` helper.
- The client tests drive `mu client` with the top-row wait of `crates/mu-cli/tests/support/process.rs`, as `crates/mu-cli/tests/client.rs` does.
- The fake TCP game is `ScriptedGame` in `crates/mu-fake-server/src/scripted.rs`.

## Invariants

- I1: A refused add writes no file and makes no directory. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `a_bad_port_writes_nothing`, `a_new_game_with_no_type_writes_nothing`, `a_new_game_with_no_host_writes_nothing`, `a_bad_global_file_writes_nothing` and `a_refused_add_makes_no_directory`.
- I2: No secret value leaves the call in an error or an output. Enforced: the form check of `--secret` in `crates/mu-cli/src/world.rs`, which clap does not see, and the check of `secret` in `crates/mu-server/src/service.rs`. Test: `a_password_as_the_secret_is_not_printed` and `the_api_refuses_a_password_without_its_value`.
- I3: An add or a remove applies no other world. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `another_new_file_waits_for_the_reload`, `a_remove_leaves_the_other_new_files` and `a_world_write_leaves_the_other_worlds`.
- I4: The add never writes over an existing character file. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `a_character_file_that_exists_is_refused` and `a_character_file_in_another_case_is_refused`.
- I5: A remove never deletes the target of a link or a game file. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `remove_a_linked_character_file` and `remove_the_last_character_of_a_game`.
- I6: A new game always names its type. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `a_new_game_with_no_type_writes_nothing`.

## Not covered

- A hand edit of another file between the check and the write, such as `global.toml`. The revision check of #173 covers it.
- If a later write of the same add fails, a directory that the add made stays. A directory holds no world.
- A crash between the write of the game file and the write of the character file leaves the game file. A game file alone makes no world.
- A game file in another case on a file system that ignores case, such as `games/Alpha.toml`. The add does not see it as the game. Follow-up R-15.
- A directory that the server cannot read between the write of an add and its second read. No test makes the directory change in that window. The add then gives a notice and keeps the files, as the remove does, and a test covers the remove.
- A second remove of a world that waits for its disconnect. The character file is gone, so the remove refuses the world as unknown, although the engine still lists it until the disconnect.
- Two servers on one configuration directory. Each one writes, and neither knows of the other.
