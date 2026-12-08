# Design

## Context

See proposal.md for the motivation. The function `key_of` of `crates/mu-core/src/world/dir.rs` maps the path of each `.toml` file of the configuration directory to a layer. One arm of its `match` takes a top `client.toml` in any case, and returns an error that tells the user to move the file. The last arm returns the generic error for any other path. The tests `a_leftover_client_toml`, `the_socket_flag` and `the_client_takes_the_flag` cover the guards. `mu client` does not define `--socket` or `--config` in `crates/mu-cli/src/lib.rs`.

## Goals / Non-Goals

**Goals:**

- Remove the guards, their tests and their scenarios. Keep each other behavior.

**Non-Goals:**

- No new error text and no new test for `client.toml`.
- No change to the flags of `mu client`.

## Decisions

### D1: The generic arm takes client.toml

Delete `OLD_CLIENT_FILE` and its arm in `key_of`. A top `client.toml` then reaches the last arm, which returns the generic error with the path. The configuration error names the file, so `mu server` and `mu world` stop with exit status 1, and stderr names `client.toml`.

Alternative: keep a special arm with a shorter text. The requester asked for no new special case, and the generic text already lists the valid files.

### D2: Drop the guard tests, and add none

Delete `a_leftover_client_toml`, `the_socket_flag` and `the_client_takes_the_flag`. The test `stray_file` already covers a stray top file through `worlds.toml`. A test that `mu client` refuses an undefined flag would test the command parser, not code of the project.

### D3: The spec drops two scenarios through REMOVED and ADDED

OpenSpec refuses a MODIFIED requirement that drops a scenario, and it refuses REMOVED and ADDED of the same name. So the delta removes "The configuration directory" and "The files of the configuration directory", and adds "Where the configuration directory is" and "What the configuration directory holds". The text and the other scenarios stay word for word. The owner chose this on 2026-12-08.

Alternatives: keep the two scenarios, or edit the main spec by hand outside the delta. The owner refused both.

## Risks / Trade-offs

- [A user with an old `client.toml` gets no hint where to move it] → The project has no published release, so no such user exists.
- [The archive moves the two requirements to the end of `world-config`] → The order has no meaning for a reader or a test. Upstream issue Fission-AI/OpenSpec#1697 tracks a scenario operator.

## Requirement map

| Requirement | Decision |
|---|---|
| Where the configuration directory is | D2, D3 |
| What the configuration directory holds | D1, D2, D3 |

## Reuse

- The generic error arm of `key_of` in `crates/mu-core/src/world/dir.rs` takes the top `client.toml`.
- The test `stray_file` in `crates/mu-cli/tests/world_config.rs` covers a stray top file.

## Invariants

- I1: A top `.toml` file other than `global.toml` and `server.toml` is an error that names the file. Enforced: `crates/mu-core/src/world/dir.rs`. Test: `stray_file`.

## Not covered

- The refusal of `--socket` and `--config` by `mu client`. The command parser gives it, and the project owns no code for it.
- No test passes a top `client.toml`. After D1 it has no code path of its own, and `stray_file` tests the generic arm that takes it. Task 1.2 checks it once by hand.
- No test starts `mu server` with a stray top file. The test `stray_file` covers `mu world list`, and `mu server` reads the directory through the same code.
