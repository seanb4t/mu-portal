# Design

## Context

See proposal.md for the motivation. Today `crates/mu-core/src/secret.rs` holds `SecretRef` with one variant, `Env`, and a synchronous trait `SecretStore`. `EnvSecretStore` is its one implementation. The session reads the password in `Session::connect` through `SecretSource::read`, before it starts the connect future (`crates/mu-core/src/session.rs`). A failed read returns `PortalError::NoSecret`, which the `Connect` call turns into `failed_precondition`. `Host` in `crates/mu-server/src/host.rs` holds the store as `Arc<dyn SecretStore + Send + Sync>`, and `mu-cli` gives it an `EnvSecretStore`.

`AddWorld` in `crates/mu-server/src/service.rs` checks the request, and `crates/mu-server/src/store.rs` writes the files under the lock of the store. The request carries `NewLogin { name, secret }`, where `secret` is a reference (`crates/mu-proto/proto/mu/v1/portal.proto`). The world verbs of `crates/mu-cli/src/world.rs` reach the server through `reached`. If nothing listens, `reached` starts a server. `server.toml` is parsed in `crates/mu-cli/src/server_config.rs` and has only `[telemetry]`.

## Goals / Non-Goals

**Goals:**

- One async seam for every store, so that a slow store never blocks a thread of the runtime.
- The server is the only process that reads or writes a secret.
- No path to a store can show a dialog or wait for a person.

**Non-Goals:**

- A cache of passwords. Each connect reads again, as today.
- A store on the client machine.
- A change of the journal or of the mask of a password.

## Decisions

### D1: An async `SecretStore` with a time limit, in `mu-core`

The trait becomes `trait SecretStore: Send + Sync { fn get(&self, reference: &SecretRef) -> BoxFuture<'_, Result<Secret, SecretError>>; }`, with a boxed future as `Transport::connect` has. `load_password` becomes async and wraps each `get` in `tokio::time::timeout(READ_LIMIT, ..)`, with `READ_LIMIT = 60 s`. A timeout gives `SecretError::TimedOut(reference)`. `SecretError` gets `Store { reference, cause }` for an error of a store, whose `cause` is a text that the store makes and that never holds a value. The variants that named an environment variable now name the reference, and the `Display` of a reference is its text.

`SecretRef` gets two variants: `Keychain { service, account }` and `OnePassword(String)`, which keeps the whole `op://` text. `FromStr` applies the rules of the requirement "The forms of a secret reference". `BadSecretRef` names the three forms.

Alternative: `async fn` in the trait. Rejected: the trait is used as `dyn`, and `Transport` already uses a boxed future for that reason.

### D2: The session awaits the read in its actor

`Session::connect` becomes async and awaits `read_secret` before it starts the connect future. So a `Connect` call still fails with `failed_precondition` and records no event, as the requirement "The secret is read at each connect" asks. The read blocks only the actor of that world, for at most `READ_LIMIT`. Other worlds have their own actors. A call to the same world waits in the channel of the actor during the read.

Alternative: read inside the connect future. Rejected: the `Connect` call then succeeds and the connect fails later. That breaks the contract of `failed_precondition`.

### D3: One routed store in `mu-server`, with a backend for each form

`crates/mu-server/src/secrets.rs` (new) holds `SecretRouter`, which implements `SecretStore` and the write trait of D5. It sends `env:` to `EnvSecretStore`, `keychain:` to a `Keychain` backend (D4), and `op://` to `OnePassword` (D6). `mu-cli` builds it from `[secrets]` and the environment. The builder method `secrets` of `Host` changes to take `Arc<SecretRouter>`, the concrete type. `Host` keeps that `Arc`, and gives `Store` and the service the write side through it. The recipe of each world gets a clone, which coerces to the read alias `Secrets` of `crates/mu-server/src/host.rs`. The new type has another name than that alias, so the two do not clash.

Server secrets use the Keychain service `mu-server`, and world items use the service `mu`. So a world such as `server/op-service-account` never shares an item with a server secret, and `names` of the service `mu-server` lists only server secrets.

The token of the service account is a `SecretRef`. `OnePassword` reads it through the same `SecretRouter`, which refuses an `op://` token. So a token never leads to a loop.

### D4: The Keychain backend

A trait `Keychain` in `crates/mu-server/src/secrets/keychain.rs` (new) has `get`, `set`, `delete` and `names`, each on a service and an account. Two implementations exist:

- `AppleKeychain`, only on macOS. It uses the crate `security-framework`, the Rust binding of the Security framework, which the workspace already has through its TLS crates. Each call runs in `tokio::task::spawn_blocking`, because the calls of the Security framework block.
- `MemoryKeychain`, a map behind a mutex. If `MU_KEYCHAIN=memory` is set, `mu-cli` selects it, on each system.

No dialog: `AppleKeychain` turns off the interaction of the Security framework with `SecKeychain::disable_user_interaction`, so an access that needs a person fails with `errSecInteractionNotAllowed`. The setting holds for the whole process, and the lock that the call returns turns it on again when it is dropped. So the backend keeps one lock in a process-wide `OnceLock`, which is never dropped. `set` writes with `PasswordOptions::new_generic_password`, with `set_label` and `set_comment`. `names` searches with `ItemSearchOptions`: the class of a generic password, the service, the attributes, and no limit.

The crate `keyring-core` with its store `apple-native-keyring-store` was the first choice. Its documentation says that the store ignores each attribute of an item, so it cannot set a label or a comment. It also has no way to turn off the interaction.

On Linux with no `MU_KEYCHAIN`, the `Keychain` backend is none. Then a `keychain:` read fails with a `Store` error that says that the server has no Keychain.

Alternative: run `/usr/bin/security`. Rejected: it takes a password as an argument (`-w`), which other processes can read.

### D5: A write side of the store, with room for a made password

A trait `PasswordStore` in `crates/mu-server/src/secrets.rs` (new) has `store(&self, item: &ItemInfo, password: NewPassword) -> BoxFuture<Result<SecretRef, WriteError>>`, `owns(&self, reference, world) -> bool`, `replace(&self, reference, item, password)` and `delete(&self, reference, world)`. `replace` writes a new password over an item that the server made, so the reference stays the same. `WriteError` names the store and the cause, never a reference that does not exist yet: a refused password, no store, a failed store, the time limit, or an item that the server did not make. `ItemInfo` holds the world id, the type, the login name, the host, the port and TLS. `NewPassword` is an enum with one variant, `Given(Secret)`. The change #401 adds `Generate`. `SecretRouter` routes a write to the store of `[secrets].store`. `SecretRouter` wraps `store`, `owns` and `delete` in `tokio::time::timeout(READ_LIMIT, ..)`, as `load_password` wraps a read.

`crates/mu-core/src/secret.rs` exports `check_new_password(&str)`, which needs no reference. It refuses an empty password first, with its own error, then a line break, then one to four stars. `check_password` calls it, so a read and a write share one rule. The server runs it before each store.

### D6: The 1Password backend runs `op` with a cleared environment

`crates/mu-server/src/secrets/onepassword.rs` (new) runs the program of `[secrets.onepassword].program` with `tokio::process::Command`, through the crate `process-wrap`. Each run calls `env_clear`, then sets `HOME`, `PATH`, `OP_SERVICE_ACCOUNT_TOKEN` and `OP_BIOMETRIC_UNLOCK_ENABLED=false`, and sets `kill_on_drop(true)`. So the timeout of D1 ends the process. Each run also has the wrapper `ProcessSession` of `process-wrap`, which calls `setsid` in the child before the exec. So `op` runs in a new session with no controlling terminal, even when the server still has one. The workspace forbids `unsafe` code, and `pre_exec` is `unsafe`, so the crate of the watchexec project does that part. A read sets stdin to null. A write pipes a JSON template to stdin and closes it.

- Read: `op read <reference>`. The value is stdout with one line end taken off. A non-zero exit gives a `Store` error with the first line of stderr, cut to 200 characters on a character boundary, never on a byte. For a write, the server first masks the password in that line with `Secret::mask`.
- Write: `op item create --vault <vault> --format json -` with the template of a Login item. The template has the category `LOGIN`, the title `mu <world id>`, the fields `username` and `password` of the Login template, `tags: ["mu"]`, `urls` with the `telnet://` or `telnets://` URL as the primary URL, and a section `mu` with the text fields `world` and `type`. In the notation of `op`, these fields are `mu.world` and `mu.type`. The JSON on stdout is the item, as `op item get --format json` prints it, and the id is its field `id`. The reference is `op://<vault>/<id>/password`.
- Owns: `op item get <id> --vault <vault> --format json`, then a check of the tag `mu` and the field `world` of the section `mu`.
- Delete: `op item delete <id> --vault <vault>`, after `owns`.
- New password: `op item edit <id> --vault <vault>` with a template on stdin. The documentation of `op` says that `op item edit` reads a template from piped input. The template is the JSON of `owns`, with the value of the field `password` replaced. So the item and its reference stay the same, and the character file does not change. The old value is in that JSON, so it is only in the memory of the server, as a `Secret`.

Clearing the environment also answers which credential `op` uses: only the token is in it. The documentation of `op` says that `OP_CONNECT_HOST` and `OP_CONNECT_TOKEN` take precedence over `OP_SERVICE_ACCOUNT_TOKEN`, so a Connect server of the user would win: `env_clear` removes them. It also says that `OP_BIOMETRIC_UNLOCK_ENABLED=false` turns off the integration with the desktop app. The server sets it, so `op` cannot ask the app to unlock, even if the app is open. A service account deletes an item only in a vault where it has the permission `write_items`, the same permission that a create needs.

### D7: The tables of `server.toml`

`crates/mu-cli/src/server_config.rs` gets `[secrets]` with `store`, and `[secrets.onepassword]` with `vault`, `service_account_token` and `program`, each with `deny_unknown_fields`. The check runs at the start and in the check mode of a restart, as for `[telemetry]`. It refuses a bad `store`, an `op://` token, and `store = "onepassword"` with no `vault`. If the Keychain backend exists, the default of `store` is `keychain`. Otherwise there is no default. The table leaves room for `connect_host` and `connect_token`, which a later change adds as an alternative to the token.

### D8: The API

`NewLogin` gets `oneof password { string secret = 2; string given = 3; }`. A field cannot have the name of its oneof, so the password is `given`. The number 4 is reserved for a made password (#401). Field 2 keeps its number, so the old form stays on the wire. New calls:

- `GetSecretStore`: the kind of the store of `[secrets].store`, or none with the reason. With a world, it names the store of the item that the server made for that world, or none with the reason, such as a reference that the server did not make. So `mu world password` asks nothing for such a world.
- `SetWorldPassword`: a world id and a password.
- `SetServerSecret`, `ListServerSecrets`, `RemoveServerSecret`: a name, and a value for the set.
- `CheckSecret`: a reference. The answer is success, or the error.

No answer holds a value. The generated code gives each message a `Debug` that prints each field. So each field that holds a password or a secret value gets the option `[debug_redact = true]`: `NewLogin.given`, and the value fields of `SetWorldPassword` and `SetServerSecret`. A test checks that the `Debug` text of each of these requests holds no value. The tracing of the service records only the call name.

### D9: The add stores the password after the checks, and undoes it on a failed write

`Store` in `crates/mu-server/src/store.rs` resolves and checks the new world first. Then it calls `PasswordStore::store`, and writes the files with the reference that the store gave. If a file write fails, it calls `delete` on the new item. A failed store writes no file. The call runs under the lock of the store, so a slow store holds back a reload for at most `READ_LIMIT`.

`RemoveWorld` deletes the character file first, as today. Then it deletes the item, if `owns` is true for the world. A failed delete gives a notice in the answer, and the verb exits with status 1.

### D10: The prompt and the verbs in `mu-cli`

`crates/mu-cli/src/password.rs` (new) asks for a password. On a terminal, it uses the crate `rpassword` to read twice from the terminal with no echo, and compares the answers. Otherwise it reads one line from stdin and takes off its line end. `mu world add` and `mu world password` call `GetSecretStore` before they ask. `mu secret set` asks the same way. The prompt runs between two calls: first `GetSecretStore` through `reached`, then the prompt, then the write call. The wait of `reached` (the server wait, 5 s by default) bounds the start and the first call only. A call that reaches a store waits `READ_LIMIT` plus the server wait, so a slow store is not cut at 5 s. So does `mu secret check`.

`crates/mu-cli/src/secret_verb.rs` (new) holds `mu secret` with `set`, `list`, `remove` and `check`. It reaches the server through the `reached` helper of `crates/mu-cli/src/world.rs`, which moves to a shared module so that both verbs use it. A name of a server secret is checked in the verb and again in the server.

### D11: The items that the server made

For the Keychain, `owns` is true only for the reference `keychain:mu/<game>/<character>` of that world. For 1Password, it is true only for an item with the tag `mu`, whose field `mu.world` holds the world id. `mu world password` and the remove use only `owns`.

### D12: Dependencies

`security-framework` (macOS only), `process-wrap` and `rpassword` enter through `[workspace.dependencies]`, and the list `ALLOWED_CRATES` of `crates/mu-cli/tests/workspace_boundary.rs`. `security-framework` is already in `Cargo.lock` through the TLS crates. Its license is `MIT OR Apache-2.0`. `process-wrap` is `Apache-2.0 OR MIT`, with only its features `tokio1`, `process-session` and `kill-on-drop`. `rpassword` and its one dependency `rtoolbox` are `Apache-2.0`. `deny.toml` allows both. `rpassword` reads from `/dev/tty` by default, not from stdin, so the prompt of D10 tests `stdin` for a terminal first and reads stdin itself when it is not one.

### D13: The tests

- Contract tests of `SecretStore` in `crates/mu-core/src/secret.rs`: a function that takes any store, a reference that it holds, its value, and a reference that it lacks. It checks the value, an error that names the missing reference, and that no error text holds the value. They run for `EnvSecretStore`, `SecretRouter` with `MemoryKeychain`, `OnePassword` with a fake `op`, and `AppleKeychain` on macOS only.
- Contract tests of `Keychain` in `crates/mu-server/src/secrets/keychain.rs`: set, get, replace, delete, names. They run for `MemoryKeychain` everywhere, and for `AppleKeychain` on macOS only, with a service name that holds the id of the test run.
- Contract tests of `PasswordStore`: store, then read the reference, then `owns`, then delete. They run for the Keychain side with `MemoryKeychain` and for `OnePassword` with a fake `op`.
- The fake `op` is a Python script with no dependency outside the standard library: `crates/mu-server/tests/support/fake_op.py` (new). It answers `read`, `item create`, `item get`, `item edit` and `item delete` from a JSON file. It records its arguments, its environment, its stdin, its process id, whether it leads its session, and whether `/dev/tty` opens. A test runner does not always have a terminal, so the unit test checks that `op` leads a new session, which has no controlling terminal by definition. A mode quotes the field values of the JSON on its stdin in the first line of stderr, as an error of `op` can, and exits 1. A mode never exits.
- The tests on the built binary set `MU_KEYCHAIN=memory`, and put the fake `op` first on `PATH` or in `program`.
- The terminal scenarios run `mu world add` in a pty through `portable-pty`, as `crates/mu-cli/tests/support/process.rs` does for the client.
- The time limit is tested on a paused clock. With `tokio::time::pause`, the timeout fires as soon as the runtime has nothing else to do. The test does not wait for the wall clock. In the mode that never exits, the fake `op` holds a lock on a file and then opens a FIFO, so the test pauses the clock only after `op` runs. After the error, the test takes the lock, which is free only when the process of `op` ended.

The no-dialog rule of the Keychain has no test that can see a dialog. The scenario "A read of an item that mu wrote" runs on macOS only. Review covers the code that turns off the interaction.

### D14: Docs

The guide of the configuration gets the forms of `login.secret`, `[secrets]`, and the steps to set up a service account. A new page `docs/src/content/docs/guides/secrets.md` (new) explains the stores, `mu secret`, and what a rebuilt unsigned `mu` does to the Keychain. The decision page `where-the-server-runs.md` names the stores that exist now.

## Risks / Trade-offs

- [A rebuilt unsigned `mu` loses the trust of its Keychain items] → The read fails with a clear error. `mu world password` or `mu secret set` writes the item again. Signed builds (#257) end this.
- [At an add, the lock of the store waits up to 60 s for a slow store] → Only an add, a remove and `mu world password` hold it during a store call. A reload waits, and its client waits with it. An add is rare.
- [A crash after a store and before the file write leaves an orphan item] → For the Keychain, the next add of the world replaces it. For 1Password, the item stays, and its tag `mu` and field `mu.world` show what it was.
- [A store write that runs out of time can still end in the store] → The Keychain call runs on in its thread, and `op` can make the item before the server stops it. The error says that the store can still make the change. An orphan item of an add stays as after a crash.
- [A world names a secret of the server, and its game gets the token of 1Password] → The check of a layer and the resolve of a world refuse a `login.secret` under the Keychain service `mu-server`.
- [The 1Password limits on calls] → Each connect makes one call. A reconnect stops after its attempts, so a loop of calls has an end.
- [`op` changes its output] → The JSON of `op item create` and `op item get` is the stable format of `op`. A failed parse gives a `Store` error that names the call.

## Requirement map

| Requirement | Decision |
|---|---|
| The forms of a secret reference | D1 |
| An error of a secret names the reference | D1, D6 |
| A read has a time limit | D1, D6 |
| The server reads 1Password with a service account | D3, D6 |
| op never asks a person | D6 |
| 1Password needs a service account | D3, D6 |
| The Keychain never asks a person | D4 |
| The Keychain in memory | D4 |
| The table [secrets] of server.toml | D7 |
| The table [secrets.onepassword] of server.toml | D7 |
| The server checks a password before it stores it | D5 |
| The server writes a password to the Keychain | D4, D5 |
| The server writes a password to 1Password | D5, D6 |
| mu secret set stores a secret of the server | D8, D10 |
| mu secret list and remove | D8, D10 |
| mu secret check reads a reference | D8, D10 |
| mu secret reaches only a private socket | D10 |
| --secret takes a reference and asks nothing | D1, D10 |
| An add asks for the password | D10 |
| An add asks only a server that can store | D8, D10 |
| The server stores the password of an add | D9 |
| mu world password stores a new password | D6, D8, D11 |
| The server knows the items that it made | D11 |
| A remove deletes the item that the server made | D9, D11 |
| A password is a secret reference | D1 |
| The secret is read at each connect | D1, D2 |
| A reconnect stops when the secret is gone | D1, D2 |
| One binary with verbs | D10 |

## Reuse

- `crates/mu-core/src/secret.rs`: the async trait, the new forms and the limit extend the existing seam.
- `crates/mu-core/src/session.rs`: the read stays in `connect`, which becomes async.
- `crates/mu-server/src/secrets.rs` (new): follows the `Arc<dyn ..>` seams of `crates/mu-server/src/host.rs`.
- `crates/mu-server/src/secrets/keychain.rs` (new): the crate `security-framework`, which `Cargo.lock` already holds.
- `crates/mu-server/src/secrets/onepassword.rs` (new): the child process with `kill_on_drop` and a bounded wait follows the check run of a restart in `crates/mu-cli/src/server.rs`.
- `crates/mu-server/src/store.rs`: the add and the remove keep their order of checks and writes.
- `crates/mu-server/src/service.rs`: the new calls follow `add_world` and `remove_world`.
- `crates/mu-proto/proto/mu/v1/portal.proto`: the new calls follow `AddWorld`.
- `crates/mu-cli/src/server_config.rs`: `[secrets]` follows `[telemetry]`.
- `crates/mu-cli/src/password.rs` (new): the crate `rpassword` reads with no echo.
- `crates/mu-cli/src/secret_verb.rs` (new): follows `crates/mu-cli/src/world.rs` and its helper `reached`.
- `crates/mu-cli/tests/support/process.rs`: the pty of the terminal scenarios.
- `crates/mu-server/tests/support/fake_op.py` (new): the fake `op`.
- `docs/src/content/docs/guides/secrets.md` (new): the guide of the stores.

## Invariants

- I1: No error, log line, event or answer of the API holds the value of a secret. Enforced: `crates/mu-core/src/secret.rs`, `crates/mu-server/src/secrets/onepassword.rs` and the option `debug_redact` of `crates/mu-proto/proto/mu/v1/portal.proto`. Test: the contract test of `SecretStore` that checks each error text, the contract run of `PasswordStore` with a fake `op` that echoes its stdin to stderr, and the test of the `Debug` text of the requests.
- I2: No argument of a run of `op` holds a password. Enforced: `crates/mu-server/src/secrets/onepassword.rs`. Test: the scenario "The item of a world".
- I3: `op` runs with only `HOME`, `PATH`, `OP_SERVICE_ACCOUNT_TOKEN` and `OP_BIOMETRIC_UNLOCK_ENABLED=false` in its environment, and stdin null or the template. Enforced: `crates/mu-server/src/secrets/onepassword.rs`. Test: the scenario "The environment of op".
- I4: Each read and write of a store ends in at most 60 seconds. Enforced: `load_password` in `crates/mu-core/src/secret.rs` for a read, and `SecretRouter` in `crates/mu-server/src/secrets.rs` for a write. Test: the scenario "A 1Password read that does not end" and the test `a_1password_write_that_does_not_end`, both on a paused clock.
- I5: A refused add leaves no item, and an add whose file write fails deletes its item. Enforced: `crates/mu-server/src/store.rs`. Test: the scenarios "A world that does not resolve stores nothing" and "A refused write keeps no password".
- I6: The server deletes and replaces only the items that it made. Enforced: `crates/mu-server/src/secrets.rs`. Test: the scenarios "Keep an item of the user", "Keep a 1Password item of the user", "A Keychain item of another world" and "A world of the game server".
- I7: The token of the service account is never an `op://` reference. Enforced: `crates/mu-cli/src/server_config.rs` and `crates/mu-server/src/secrets.rs`. Test: the scenario "A token in 1Password".
- I9: `op` runs in a new session with no controlling terminal. Enforced: `crates/mu-server/src/secrets/onepassword.rs`. Test: the scenario "op has no terminal".
- I8: The Keychain backend never shows a dialog. Enforced: `crates/mu-server/src/secrets/keychain.rs`. Test: none: no test can see a dialog of macOS. Review covers it.

## Not covered

- A Keychain item that another build of `mu` wrote. The read fails, and the user writes it again. A test needs two signed builds.
- The limits of 1Password on calls, and a service account that 1Password revoked. Both give a `Store` error from `op`, and no test reaches the real service.
- Two servers on two sockets that write the same item. One user runs one server in Phase 1.
- A crash between the store and the file write. The orphan item is named in Risks.
- A password that is not UTF-8. The prompt and the API take text only.
- The Linux Secret Service, `pass:` and a command form (#287).
