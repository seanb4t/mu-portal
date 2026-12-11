# Proposal

## Why

The GitHub issue #400 tracks this change, and the change closes it. It also closes #295, #287 in part, and #348. Today `login.secret` takes only `env:<NAME>`, so each password must be in the environment of the server before the server starts. The owner keeps the passwords of the games in the macOS Keychain and in 1Password. The owner wants to use them from there at the Phase 1 acceptance evening (#340). Later the server can run on another machine, so no secret must need a person at the server machine.

## What Changes

- A secret store is the place that holds a password. The trait `SecretStore` becomes async, with `Send + Sync`, and each read has a limit of 60 seconds (#295).
- `login.secret` takes two new forms beside `env:<NAME>`:
  - `keychain:<service>/<account>`: an item of the macOS Keychain. The text up to the first `/` is the service, and the rest is the account.
  - `op://<vault>/<item>/<field>`: a field of a 1Password item. The server reads it with `op read`, the command-line tool of 1Password.
- No read and no write of a secret asks a person. The server never shows a Keychain dialog, and it never asks 1Password to unlock. A read that needs a person fails at once, with an error that names the reference.
- The server runs `op` only with a 1Password service account. A service account is a token that reads and writes the vaults that its owner granted, with no person. `server.toml` gets the table `[secrets.onepassword]` with `vault` and `service_account_token`. The server gives `op` a cleared environment and no stdin.
- `server.toml` gets the table `[secrets]` with the field `store`: `keychain` or `onepassword`. It names the store where the server keeps a password that it gets from `mu world add`.
- `mu world add` asks for the password of a login, unless the command gives `--secret`. The verb sends the password to the server through the API. The server stores it and writes the reference to the character file. **BREAKING**: `--login-name` without `--secret` asks for a password and no longer exits with status 2.
- `--secret` takes each form of a secret reference.
- New verb `mu world password <game>/<character>` asks for a new password and stores it in place of the old one.
- `mu world remove` also deletes the item that the server made for that world.
- New verb `mu secret`, for the secrets of the server itself: `set`, `list`, `remove` and `check`.
- The API gets a `oneof` for the password of a new login, with a reserved field for a password that the store makes. The change #401 uses it later.

## Capabilities

### New Capabilities

- `secret-stores`: the forms of a secret reference, and how the server reads and writes each one. It holds the rule that no secret asks a person, and the time limit. It also holds the tables `[secrets]` and `[secrets.onepassword]` of `server.toml`, and the verb `mu secret`.

### Modified Capabilities

- `world-config`: `login.secret` takes `env:`, `keychain:` and `op://`.
- `world-editing`: `mu world add` asks for the password unless the command gives `--secret`. `--secret` takes each form. `mu world password` is new. `mu world remove` deletes the item that the server made.
- `world-connection`: the error of a secret that cannot be read names the reference, not only a variable.
- `cli-entrypoint`: the list of verbs gets `secret`.

## Choices the owner will notice

- A read of a secret has a limit of 60 seconds. A read that runs out fails the connect as a missing secret does, and the world does not reconnect. While a read runs, the calls to that world wait, at most 60 seconds. Other worlds do not wait.
- The default of `[secrets].store` is `keychain` on macOS. On Linux there is no default, and `mu world add` without `--secret` fails with an error that names `--secret` and `[secrets].store`.
- The verb asks the server whether it can store a password before it asks the user. So a user never types a password that the server then refuses.
- On a terminal, the verb asks twice with no echo. If the two answers differ, the verb writes nothing and exits with status 1. When stdin is not a terminal, the verb reads one line from stdin. Empty stdin exits with status 2 and names `--secret`.
- The server checks the password before it stores it: not empty, no line break, and not one to four stars, which the mask cannot hide. Each cause has its own error.
- The Keychain item of a world has the service `mu` and the account `<game>/<character>`. Its reference is `keychain:mu/<game>/<character>`. Its label is `mu: <game>/<character>`, and its comment holds the host and the port.
- The 1Password item of a world is a Login item in the vault of `[secrets.onepassword]`. Its title is `mu <game>/<character>`, its username is the login name, and its URL is `telnet://<host>:<port>`, or `telnets://` with TLS. It has the tag `mu` and the fields `mu.world` and `mu.type`. Its reference uses the id of the item, so a new title in 1Password does not break it.
- The server gives a password to `op` as a JSON template on stdin, never as an argument. Other processes can read the arguments of a process.
- The default of `service_account_token` is `keychain:mu-server/op-service-account`. The field takes `env:` or `keychain:`, never `op://`. The server reads the token at each run of `op`, so a new token needs no restart.
- With no service account, the server does not run `op`. A read of an `op://` reference then fails with an error that names `[secrets.onepassword]`.
- The server finds `op` on its `PATH`. `[secrets.onepassword].program` can name another path.
- `mu secret set <name>` stores a secret of the server in the Keychain item `mu-server` / `<name>`, and prints its reference. No world item uses the service `mu-server`, so a world cannot share an item with a server secret. A name holds only letters, digits, `-` and `_`. Server secrets are always in the Keychain, because the token of 1Password cannot be in 1Password. On Linux, `mu secret set` fails.
- `mu secret list` prints the names, never a value. `mu secret check <reference>` reads the reference in the server, as a connect does, and prints `<reference>: readable` or the error.
- `mu world remove` deletes only an item that the server made for that world: the Keychain item `mu` / `<game>/<character>`, or a 1Password item with the tag `mu` whose field `mu.world` is the id. It never deletes an item that the user named with `--secret`. If the delete fails, the remove prints the error and exits with status 1, and the character file is gone.
- `mu world password` works only on a world whose secret is an item that the server made. For `env:` and a reference of the user, it fails and says where the password lives.
- A `mu` that `cargo build` made again has a new code identity, and the Keychain does not trust it. Its reads of a Keychain item fail until `mu world password` or `mu secret set` writes the item again. Signed builds (#257) end this.
- Untested on CI: the real Keychain and the real 1Password. Contract tests of the Keychain store run on macOS only. The tests of `op` run a fake `op` on `PATH`.
- Untested: the limits of 1Password on the count of calls of a service account. Each connect makes one call.

## Where this differs from the convention of the field

- TinyFugue, MUSHclient and Mudlet keep a password in their own world file, or ask for it at each connect. Here no file holds a password, and nothing asks at a connect.
- Many tools that read 1Password use the desktop app, which asks the user to unlock. Here the server never uses the desktop app.

## What is not in this change

- A password that the store makes, and the one-step flow for a new character (#401).
- A 1Password Connect server. The table `[secrets.onepassword]` leaves room for `connect_host` and `connect_token`.
- `secret-service:` (the Linux Secret Service), `pass:` and a form that runs any command. They stay in #287.
- The secret stores of a server with no desktop session (#9).
- `mu world edit` (#346).
- A reload of `server.toml` (#269). A change of `[secrets]` applies at the next start.

## Impact

- `crates/mu-core`: `secret.rs` gets the async trait, the new forms, the time limit, and a writable store with a `NewPassword` enum. `session.rs` awaits the read.
- `crates/mu-server`: a Keychain store and a 1Password store that runs `op`. The add stores a password in the store of `[secrets].store`, and the remove deletes the item. The new calls of the API.
- `crates/mu-proto`: `NewLogin` gets a `oneof` for the password. New calls for the store, the password of a world and the secrets of the server.
- `crates/mu-cli`: the prompt of `mu world add` and `mu world password`, the verb `mu secret`, and the tables of `server.toml`.
- `Cargo.toml`, `deny.toml` and `crates/mu-cli/tests/workspace_boundary.rs`: the crates of the Keychain and of the prompt.
- `crates/mu-cli/tests/`: tests on the built binary, with a test store in memory and a fake `op`.
- `docs/`: the guide of the configuration, and a page on secrets.
