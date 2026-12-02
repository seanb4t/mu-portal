# Proposal

## Why

GitHub issue #247 tracks this change. You cannot define or delete a world from `mu`. You must know the layer layout (game, character, `extends`), write or delete the TOML files by hand, and run `mu config reload`. The reload of `world-reload` (#246) lets the running server apply such files, so a command can now write them and apply the result.

## What Changes

- New verb `mu world add <game>/<character>`, with the flags `--host`, `--port`, `--tls`, `--type`, `--login-name` and `--secret env:<NAME>`.
- New verb `mu world remove <game>/<character>`.
- Two new API calls, `AddWorld` and `RemoveWorld`. The server checks each call, writes or deletes the files in its configuration directory, and applies the world with the per-world apply of `world-reload`. The server stays the one owner of the configuration, as the decision page "Configuration ownership" asks. This is the first part of #173.
- If no server listens on the socket, both verbs start one, as `mu client` does.
- If the game file does not exist, `AddWorld` writes `games/<game>.toml`. It always writes `characters/<game>/<character>.toml`.
- `RemoveWorld` deletes only the character file.
- An attached terminal client shows a new world and hides a removed one, with the list counter of `world-reload`.

## Capabilities

### New Capabilities

- `world-editing`: the API calls that add and remove a world, and the verbs `mu world add` and `mu world remove`.

### Modified Capabilities

- `config-store`: a world write through the API now applies its own world. Before this change, only `mu config reload` applied worlds.
- `world-config`: `--config` belongs to `mu world list`, `mu world show` and `mu world match`. `mu world add` and `mu world remove` write the directory of the server.
- `client-bootstrap`: `mu world add` and `mu world remove` take the URL of the server from `--server` and `MU_SERVER`, as `mu client` does.

## Impact

- `crates/mu-proto`: `AddWorld` and `RemoveWorld` and their messages.
- `crates/mu-server`: the store checks, writes and deletes the world files, and applies one world under the reload lock.
- `crates/mu-core`: the text of a new game file and of a new character file, and the check of a world that is not written yet.
- `crates/mu-client`: the two calls.
- `crates/mu-cli`: the two verbs, and the server start that `mu client` uses, moved so that both can use it.
- `docs` and `architecture`: the configuration guide, the CLI reference, the decision page "Configuration ownership", and the model of the API.

## Choices the owner will notice

- If no server listens, each verb starts one. `mu config` and `mu layout` never start one.
- Output of a good add: one line for each file that it wrote, with its path relative to the configuration directory, and then `<id>: added`.
- Output of a good remove: `<id>: removed`, or `<id>: removed, stays until it disconnects` for a connected world.
- Exit status: 0 for a good call, 1 for a refused call, 2 for a usage error.
- `--secret` takes only `env:<NAME>`. Any other value is a usage error that does not print the value.
- `--login-name` and `--secret` go together. One without the other is refused.
- A new game needs `--host`, `--port` and `--type`. `--tls` is optional. `--type` writes `extends`. With no `--type`, the error lists the built-in types. mu picks no default type, because a wrong type gives the wrong charset and login template.
- If the game exists, the add accepts a game flag with the same value as the file. A different value is refused. The error names `games/<game>.toml` and the field. The add then writes nothing.
- The add refuses an id that already has a character file, or that is a fake world.
- The add checks the new world with every check of a file, as `mu world list` does. A bad value names the field and writes nothing.
- The add writes the game file first. If the write of the character file fails, it deletes the new game file.
- An add or a remove applies only its own world. Other changed files wait for `mu config reload`.
- The add never connects the new world, because it has no `--autoconnect`.
- The remove of the last character of a game keeps the game file.
- The remove refuses an unknown id and a fake world.
- If the server has no configuration directory, both calls are refused. A directory that is missing is made.
- Untested: a hand edit of the same file while a call runs. The revision check of #173 covers it later.

## Not in this change

- `mu world edit` and its API call.
- A `/world add` entry or form in the terminal client.
- An `--autoconnect` flag, and any field other than the listed flags.
- The BeipMU importer. It can reuse `AddWorld` later.
- The revision check before each write (the rest of #173).
- The remove of a game file, a type file or `global.toml`.

## Where this differs from the convention of the field

- Many tools write a configuration file directly. Here the CLI asks the server, and the server writes, so a later remote client and an MCP server use the same path.
- `git remote add` and similar commands write one file. This add can write two files. If the second write fails, it deletes the first file.
