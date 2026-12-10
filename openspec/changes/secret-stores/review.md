---
verdict: approve
phase: plan
reviewed_at: 2026-12-10T18:10:16+00:00
head: 4a185eee33de57e6797f9c724c042e78ef66e64f
round: 2
next_id: 17
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| I want to pull up the keychain/op secret integration work | goal | The forms of a secret reference; A password is a secret reference; The server reads 1Password with a service account; op never asks a person; 1Password needs a service account; The Keychain never asks a person; The Keychain in memory; The table [secrets.onepassword] of server.toml; An error of a secret names the reference; A read has a time limit; The secret is read at each connect; A reconnect stops when the secret is gone |
| I don't really feel like trying to get world secrets into env vars | goal | An add asks for the password; An add asks only a server that can store; The server stores the password of an add; The server writes a password to the Keychain; The server writes a password to 1Password; The table [secrets] of server.toml; --secret takes a reference and asks nothing |
| A secret store is the place that holds a password. The trait `SecretStore` becomes async, with `Send + Sync`, and each read has a limit of 60 seconds (#295). | what-changes | A read has a time limit; The secret is read at each connect; A reconnect stops when the secret is gone |
| `login.secret` takes two new forms beside `env:<NAME>`: | what-changes | The forms of a secret reference; A password is a secret reference |
| `keychain:<service>/<account>`: an item of the macOS Keychain. The text up to the first `/` is the service, and the rest is the account. | what-changes | The forms of a secret reference; The Keychain never asks a person; The Keychain in memory; An error of a secret names the reference |
| `op://<vault>/<item>/<field>`: a field of a 1Password item. The server reads it with `op read`, the command-line tool of 1Password. | what-changes | The forms of a secret reference; The server reads 1Password with a service account; An error of a secret names the reference |
| No read and no write of a secret asks a person. The server never shows a Keychain dialog, and it never asks 1Password to unlock. A read that needs a person fails at once, with an error that names the reference. | what-changes | op never asks a person; The Keychain never asks a person; 1Password needs a service account; An error of a secret names the reference |
| The server runs `op` only with a 1Password service account. A service account is a token that reads and writes the vaults that its owner granted, with no person. `server.toml` gets the table `[secrets.onepassword]` with `vault` and `service_account_token`. The server gives `op` a cleared environment and no stdin. | what-changes | The server reads 1Password with a service account; 1Password needs a service account; The table [secrets.onepassword] of server.toml; op never asks a person |
| `server.toml` gets the table `[secrets]` with the field `store`: `keychain` or `onepassword`. It names the store where the server keeps a password that it gets from `mu world add`. | what-changes | The table [secrets] of server.toml |
| `mu world add` asks for the password of a login, unless the command gives `--secret`. The verb sends the password to the server through the API. The server stores it and writes the reference to the character file. **BREAKING**: `--login-name` without `--secret` asks for a password and no longer exits with status 2. | what-changes | An add asks for the password; An add asks only a server that can store; The server stores the password of an add; The server checks a password before it stores it; The server writes a password to the Keychain; The server writes a password to 1Password |
| `--secret` takes each form of a secret reference. | what-changes | --secret takes a reference and asks nothing |
| New verb `mu world password <game>/<character>` asks for a new password and stores it in place of the old one. | what-changes | mu world password stores a new password; The server knows the items that it made |
| `mu world remove` also deletes the item that the server made for that world. | what-changes | A remove deletes the item that the server made; The server knows the items that it made |
| New verb `mu secret`, for the secrets of the server itself: `set`, `list`, `remove` and `check`. | what-changes | mu secret set stores a secret of the server; mu secret list and remove; mu secret check reads a reference; mu secret reaches only a private socket; One binary with verbs |
| The API gets a `oneof` for the password of a new login, with a reserved field for a password that the store makes. The change #401 uses it later. | what-changes | The server stores the password of an add; --secret takes a reference and asks nothing |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b5e05dfa0710406a063620c70eea0e9ff4dcf33e | 355acfd4e00b9b1f4986916e0e72c5d5de62026d54a5f3a3f91fa8f709b45d1f | ae1f404fda92 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 4a185eee33de57e6797f9c724c042e78ef66e64f | bec58e3ca9448b7028713da0c888b9c29c2d8fcd2d69662015b07a7629ebd0ff | 9c3636e3d3c7 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: op never asks a person"],"The server SHALL run `op` with stdin closed and with no terminal."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? should-fix 0.67 | No decision gives op no terminal: D6 clears the environment and nulls stdin, but op keeps the controlling terminal of the server, which the background start puts only in a new process group. |
| R-2 | 1 | 1 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The server writes a password to the Keychain"],"the item SHALL have the service `mu` and the account `<game>/<character>`."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | scope? in-change 0.80 | A world of the game `server` shares the Keychain item of a server secret. An add of server/op-service-account replaces the item of the 1Password service account, its remove deletes it, and mu secret list can show world items. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The prompt and the verbs in `mu-cli`"],"It reaches the server through the `reached` helper of `crates/mu-cli/src/world.rs`, which moves to a shared module so that both verbs use it."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | D10 sends mu world add, mu world password and mu secret through reached, whose one wait (5 s by default) bounds the start, the list and the call, so a store call or a check under the 60 s limit, and a prompt inside the call, are cut at 5 s. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The API"],"the request types implement no `Debug` that prints the field"] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? blocker 0.64 | D8 says the request types implement no Debug that prints the password, but buffa-codegen 0.9.2 emits a Debug impl for each message that prints each field unless the field has [debug_redact = true]. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: A write side of the store, with room for a made password"],"The server checks a password with the checks of `check_password` in `crates/mu-core/src/secret.rs` before it stores it."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | D5 reuses check_password, but it is private to mu-core, needs a reference that a write has not got yet, and refuses an empty password as one to four stars, so the error of an empty password names the wrong cause. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: One routed store in `mu-server`, with a backend for each form"],"gives it to `Host` through the builder method `secrets`, which exists. The recipe of each world keeps one `Arc` of it."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? blocker 0.64 | D3 hands the routed store to Host through the existing builder method, but that method takes the read-only type alias of host.rs line 28 (a dyn SecretStore), which drops the write trait, and Store gets only the recipe, so the add and the remove have no path to PasswordStore. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The 1Password backend runs `op` with a cleared environment"],"A non-zero exit gives a `Store` error with the first line of stderr, cut to 200 characters."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The cut of the stderr line to 200 characters has no test at 200, 201 or with multibyte text, where a byte slice panics in the read. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: Each read and write of a store ends in at most 60 seconds. Enforced: `crates/mu-core/src/secret.rs`."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | I4 puts the write limit in secret.rs, where load_password wraps only get; no task names the timeout of store, owns and delete, and no test runs a write that does not end while the store lock is held. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/secret-stores/spec.md","Scenario: A 1Password read that does not end"],"the fake `op` process is gone"] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | Task 3.3 names no step that proves the fake op process is gone, and the fake op records no pid, so the test passes without kill_on_drop; it also does not say the read goes through load_password, where the limit lives. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The writes, the API and the verbs"],"If a failed file write keeps the item, make sure that `a_character_directory_that_refuses_the_write` fails."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | Task 4.3 checks the new scenario with a_character_directory_that_refuses_the_write, a test that already exists and adds with no login, so it can never hold an item and never fails when the item is kept. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: The forms of a secret reference"],"Each part SHALL be non-empty and SHALL hold no control character."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The parse rule of each non-empty part with no control character has edges no task tests: empty account after the slash, empty service, empty op part, five op parts, and a control character (env: accepts one today). |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: mu secret set stores a secret of the server"],"A name SHALL hold 1 to 64 letters, digits, `-` and `_`. Another name SHALL exit with status 2."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The name rule of 1 to 64 characters is tested only with ../tok: no test passes 64, 65 or an empty name, and none reaches the server-side check of D10 past the verb. |
| R-13 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The server checks a password before it stores it"],"IF a password is empty, holds a CR or an LF, or is one to four stars, THEN the server SHALL store nothing."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | check_password refuses an empty password as one to four stars, since MASK.contains("") is true, so the store names the wrong cause; only the CR edge is tested at the store, not empty, **** or *****. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: No error, log line, event or answer of the API holds the value of a secret. Enforced: `crates/mu-core/src/secret.rs`."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | I1 is tested only on a missing reference, which holds no value; the write pipes the password to op, and no test makes op fail with its stdin on stderr to show the Store error does not hold it. |
| R-15 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The table [secrets.onepassword] of server.toml"],"`service_account_token` is a reference of the form `env:` or `keychain:`"] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The token field is tested only with an op:// reference; a raw token pasted into service_account_token, the likely mistake, has no test that the start error names the field and not the value. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"the child process with a bounded wait follows `crates/mu-server/src/control.rs`, which runs the check mode of a restart."] | fixed | 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? should-fix 0.65 | Reuse says the child process of op with a bounded wait follows control.rs, but control.rs runs no child process: it times a preflight closure. The child with kill_on_drop is in mu-cli/src/server.rs. |
