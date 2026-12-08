# Proposal

## Why

`mu` has no published build, so it keeps no backward compatibility before its first release. Some code, tests and spec scenarios from earlier changes still guard the move away from an older setup. GitHub issue #216 tracks their removal.

## What Changes

The change closes #216.

Behavior that the owner will notice:

- A file `client.toml` at the top of the configuration directory is now a stray file, like any other `.toml` file there. `mu server` and `mu world` still stop with exit status 1, and stderr still names the file. The error no longer tells the user to move the content to `clients/global.toml`. It gives the generic text, which lists the files of the configuration.
- The same holds for `client.toml` in another case, such as `CLIENT.TOML`.

Removed tests and scenarios:

- The test `a_leftover_client_toml` and the scenario "A leftover client.toml" of `world-config`. The scenario "A stray file" covers a stray top file.
- The test `the_socket_flag` and the requirement "mu client refuses the old socket flag" of `client-bootstrap`.
- The test `the_client_takes_the_flag` and the scenario "The client takes the flag" of `world-config`. It checks that `mu client` refuses `--config`. It came with the change that moved the client configuration to the server.

Not in this change:

- No change to the flags of `mu client`. It still does not define `--socket` or `--config`, so the command parser still refuses them with exit status 2. No test checks that refusal any more, because it proves only that the parser refuses a flag that the command does not define.
- No new error text and no new special case for `client.toml`.

Untested items: the refusal of `--socket` and `--config` by `mu client`, as above.

Where the change differs from the convention of the field: none. The rename of the two requirements is the only change to the structure of a spec, and it comes from the gap of OpenSpec above.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: **BREAKING** the requirements "The configuration directory" and "The files of the configuration directory" go away, and two requirements with new names take their place. The scenario "A leftover client.toml" and the scenario "The client takes the flag" go away. OpenSpec cannot drop one scenario from a requirement: a MODIFIED requirement must keep each scenario. So the delta adds "Where the configuration directory is" and "What the configuration directory holds", with the same text as the removed ones and their other scenarios. The archive puts the two requirements at the end of the spec. Upstream issue Fission-AI/OpenSpec#1697 tracks the gap.
- `client-bootstrap`: **BREAKING** the requirement "mu client refuses the old socket flag" goes away.

## Impact

- `crates/mu-core/src/world/dir.rs`: `OLD_CLIENT_FILE` and its arm in `key_of`.
- `crates/mu-cli/tests/world_config.rs`: `a_leftover_client_toml`.
- `crates/mu-cli/tests/client.rs`: `the_socket_flag` and `the_client_takes_the_flag`.
- `openspec/specs/world-config/spec.md` and `openspec/specs/client-bootstrap/spec.md`, through the delta specs.
- `docs/src/content/docs/guides/configuration.md`: the two sentences on `client.toml`.
