---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-10T20:50:47+00:00
head: 33c0aad9eb38663283896d73dbda633009120a3b
round: 3
next_id: 25
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-17 | verify | blocker | in-change | ver-1.1: Task 6.2 is not done: apply.json lists it with done false, and it is a suite review, not this review or the archive.; ver-5.1: Task 6.2 is not done: the suite review of the branch has not run, and its step is not this review or the archive. | tasks.md > 6. Reviews and the whole check — "- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.1: Run /sb:suite-review on the branch, fix or triage each blocker and major finding, and tick 6.2 when mise run check exits 0.; ver-5.1: Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run mise run check, and tick 6.2. |  |  | unmet-requirement |
| R-18 | verify | blocker | in-change | ver-1.2: Task 6.3 is not done: apply.json lists it with done false, and no verification run records mise run check.; ver-5.2: Task 6.3 is not done: no recorded run of mise run check on the branch, and the task box is open. | tasks.md > 6. Reviews and the whole check — "- [ ] 6.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | ver-1.2, ver-5.2: Run mise run check on the branch, and tick 6.3 when it exits 0. |  | severity? should-fix 0.78 | unmet-requirement |
| R-22 | verify | blocker | in-change | the requirement 'The server reads 1Password with a service account' is PARTIAL: 'An error of op' holds and has a test. 'A read through op' has no test of its WHEN and THEN: no test connects a world whose login.secret is op://MUSH/aria/password and checks that the game gets the login line with s3cret-pw. The only op connect test, a_missing_1password_field, uses a failing fake op. The unit contract test checks only the value that load_password gives. Fix: in crates/mu-cli/tests/connection.rs, add a test that serves a fake op printing s3cret-pw, connects alpha/aria, waits for the login line with s3cret-pw, and checks the read args and OP_SERVICE_ACCOUNT_TOKEN in op-runs.jsonl. | review > requirement — "The server reads 1Password with a service account" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-23 | verify | blocker | in-change | the requirement 'mu secret set stores a secret of the server' is PARTIAL: Four scenarios are met and proven by passing runs. The scenario No Keychain is produced by the code (no Keychain off macOS without MU_KEYCHAIN, and the set fails at its first list with exit 1), and no_keychain asserts it, but that test is compiled out on macOS and no recorded run passed it. A passing Linux run of cargo nextest run -p mu-cli --test secret_verb --locked closes it. | review > requirement — "mu secret set stores a secret of the server" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-24 | verify | blocker | in-change | the requirement 'An add asks only a server that can store' is PARTIAL: The code asks GetSecretStore before the prompt and fails with an error that names the flag and the table of the store, but the only test of the CLI scenario, a_server_with_no_store, compiles only off macOS. The recorded runs ran on macOS (the macOS-only Keychain test passed), so no run passed it; only the server reason ran. A recorded run of the world_edit tests on Linux makes it MET. | review > requirement — "An add asks only a server that can store" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-3 | verify | should-fix | in-change | mu secret list and mu secret remove send their store call through reached, whose one server wait (5 s by default) bounds the start, the first list and the Keychain call. D10 says a call that reaches a store waits READ_LIMIT plus the server wait; only set and check use store_call. | design.md > D10: The prompt and the verbs in `mu-cli` — "A call that reaches a store waits `READ_LIMIT` plus the server wait, so a slow store is not cut at 5 s." | In list and remove, reach the server with Reached::first(bootstrap, async \|_\| Ok(())) and run the Keychain call with store_call, as check does; or record in D10 that list and remove keep the server wait. | regression |  | drift |
| R-19 | verify | should-fix | in-change | mu world remove reaches the store (owns, then delete, which run op for an op:// item) through reached, whose one wait of 5 s bounds the whole call. D10 says a call that reaches a store waits READ_LIMIT plus the server wait. A slow op cuts the verb at 5 s, so it prints the late text, not the line of the remove and the error of the delete that the requirement asks for. | crates/mu-cli/src/world.rs:273 — "match reached(bootstrap, async \|client\| client.remove_world(&world).await) {" | Run the remove through Reached::first for the list and Reached::store_call for RemoveWorld, as the add with a password does, or give reached a store wait for the remove. |  |  | drift |
| R-20 | verify | should-fix | in-change | mu world password sends GetSecretStore with a world through Reached::first, bounded by the 5 s server wait. For an op:// world the server runs owns, which reads the token and runs op item get, so the call reaches a store and a slow op cuts the verb at 5 s, against D10. | crates/mu-cli/src/world.rs:232 — "let (server, store) = match Reached::first(bootstrap, async \|client\| {" | Bound the GetSecretStore call with a world by READ_LIMIT plus the server wait: list in Reached::first, then call GetSecretStore through store_call. |  |  | drift |
| R-21 | verify | should-fix | in-change | For a world whose secret is an op:// item of the user, when owns fails (no service account, or op fails), GetSecretStore returns the bare store error. stderr names the token reference or the cause of op, not the reference of the world, which the requirement asks for another world. | crates/mu-server/src/service.rs:963 — "Err(error) => return Err(secret_status(&error))," | In get_secret_store, prefix an owns error with the reference of the world, such as format!("{reference}: {error}"), and add a test with an op:// world and no service account. |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b5e05dfa0710406a063620c70eea0e9ff4dcf33e | 355acfd4e00b9b1f4986916e0e72c5d5de62026d54a5f3a3f91fa8f709b45d1f | ae1f404fda92 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 4a185eee33de57e6797f9c724c042e78ef66e64f | bec58e3ca9448b7028713da0c888b9c29c2d8fcd2d69662015b07a7629ebd0ff | 9c3636e3d3c7 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 33c0aad9eb38663283896d73dbda633009120a3b | 2e339858d8f69baa3b93ea72d6f096b3c017adc8e3d1a2ae62f1d1e222e5ff79 | 77c7c7c32f1f | changes-requested | 8 | 0 | 1 | 15 |  |

## Judge

judge: 12 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One binary with verbs | MET | crates/mu-cli/src/lib.rs:97 — "    Secret(secret_verb::SecretArgs),"; crates/mu-cli/src/lib.rs:96 — "    /// Set, list, remove and check the secrets of a running server"; crates/mu-cli/src/lib.rs:131 — "        Some(Verb::Secret(args)) => secret_verb::run(&args),"; crates/mu-cli/tests/cli.rs:48 — "            "client", "config", "layout", "secret", "server", "version", "world""; crates/mu-cli/tests/cli.rs:52 — "        assert!(!description.is_empty(), "{verb} has a description");"; crates/mu-cli/tests/cli.rs:67 — "        assert!(help.contains(&description), "{verb}");" |  | 3 |
| The forms of a secret reference | MET | crates/mu-core/src/secret.rs:71 — "if (3..=4).contains(&parts.len()) && parts.iter().all(\|part\| is_part(part)) {"; crates/mu-core/src/secret.rs:48 — "!text.is_empty() && !text.chars().any(char::is_control)"; crates/mu-cli/tests/world_config.rs:774 — "&["characters/alpha/aria.toml", "login.secret"],"; crates/mu-cli/tests/world_config.rs:763 — "assert!(succeeds(&config.show("alpha/aria")).contains("op://MUSH/aria/login/password"));" |  | 3 |
| An error of a secret names the reference | MET | crates/mu-server/src/secrets.rs:282 — "KeychainError::Missing => SecretError::Missing(reference.clone()),"; crates/mu-core/src/session.rs:1182 — ".map_err(\|error\| no_secret(error.to_string())),"; crates/mu-cli/tests/server.rs:363 — "assert_eq!(error.code, "failed_precondition");"; crates/mu-cli/tests/server.rs:365 — "error.message.contains("keychain:mu/alpha/aria")," |  | 3 |
| A read has a time limit | MET | crates/mu-core/src/secret.rs:269 — "let secret = tokio::time::timeout(READ_LIMIT, store.get(reference))"; crates/mu-server/src/secrets/onepassword.rs:57 — "command.wrap(ProcessSession).wrap(KillOnDrop);"; crates/mu-server/src/secrets.rs:897 — "rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).unwrap();"; crates/mu-core/src/secret.rs:434 — "assert_eq!(started.elapsed(), READ_LIMIT);" |  | 3 |
| The server reads 1Password with a service account | PARTIAL | crates/mu-server/src/secrets/onepassword.rs:73 — ".run(token, &["read", &text], None)"; crates/mu-server/src/secrets.rs:794 — "assert_eq!(runs[0]["args"], json!(["read", "op://MUSH/aria/password"]));"; crates/mu-cli/tests/secret_verb.rs:280 — "exits_naming(&output, 1, &["op://MUSH/aria/password", "item not found"]);"; crates/mu-cli/tests/connection.rs:168 — "let error = session.client.connect("alpha/aria").await.unwrap_err();" | 'An error of op' holds and has a test. 'A read through op' has no test of its WHEN and THEN: no test connects a world whose login.secret is op://MUSH/aria/password and checks that the game gets the login line with s3cret-pw. The only op connect test, a_missing_1password_field, uses a failing fake op. The unit contract test checks only the value that load_password gives. Fix: in crates/mu-cli/tests/connection.rs, add a test that serves a fake op printing s3cret-pw, connects alpha/aria, waits for the login line with s3cret-pw, and checks the read args and OP_SERVICE_ACCOUNT_TOKEN in op-runs.jsonl. | 3 |
| op never asks a person | MET | crates/mu-server/src/secrets/onepassword.rs:39 — "command.env_clear();"; crates/mu-server/src/secrets/onepassword.rs:47 — ".env("OP_BIOMETRIC_UNLOCK_ENABLED", "false")"; crates/mu-cli/tests/secret_verb.rs:309 — ".env("OP_SESSION_x", Some("leak"))"; crates/mu-cli/tests/secret_verb.rs:349 — "assert_eq!(op_runs(bin.path())[0]["tty"], false);"; crates/mu-server/src/secrets.rs:836 — "assert_eq!(run["session_leader"], true, "{run}");" |  | 3 |
| 1Password needs a service account | MET | crates/mu-server/src/secrets.rs:308 — ".map_err(\|cause\| store_error(reference, &cause))?;"; crates/mu-server/src/secrets.rs:296 — "format!("[secrets.onepassword] cannot read the token of the service account: {error}")"; crates/mu-cli/tests/secret_verb.rs:370 — ""keychain:mu-server/op-service-account","; crates/mu-cli/tests/secret_verb.rs:373 — "assert_eq!(op_runs(bin.path()), Vec::<Value>::new());" |  | 3 |
| The Keychain never asks a person | MET | crates/mu-server/src/secrets/keychain.rs:164 — ".get_or_init(\|\| SecKeychain::disable_user_interaction().map_err(Error::code))"; crates/mu-server/src/secrets/keychain.rs:176 — "INTERACTION_NOT_ALLOWED \| AUTH_FAILED => KeychainError::NeedsPerson,"; crates/mu-server/src/secrets/keychain.rs:351 — "assert_eq!(read.unwrap().expose(), "s3cret-pw");" |  | 3 |
| The Keychain in memory | MET | crates/mu-cli/src/server_config.rs:94 — "Some(value) if value == "memory" => true,"; crates/mu-cli/src/server.rs:255 — "let keychain = if settings.memory_keychain {"; crates/mu-cli/tests/secret_verb.rs:262 — "assert_eq!(stdout(&output), "keychain:mu-server/tok: readable\\n");" |  | 3 |
| The table [secrets] of server.toml | MET | crates/mu-cli/src/server_config.rs:99 — "None => keychain.then_some(StoreKind::Keychain),"; crates/mu-cli/src/server_config.rs:103 — "Some(_) => return Err(field("store", "the stores are keychain and onepassword")),"; crates/mu-cli/tests/server.rs:322 — "fails_naming(&output, &["server.toml", "secrets.store"]);"; crates/mu-cli/src/server_config.rs:287 — "assert_eq!(secrets_of("", None).unwrap().store, expected);" |  | 3 |
| The table [secrets.onepassword] of server.toml | MET | crates/mu-cli/src/server_config.rs:114 — "if matches!(token, SecretRef::OnePassword(_)) {"; crates/mu-cli/src/server_config.rs:126 — "if store == Some(StoreKind::OnePassword) && onepassword.vault.is_none() {"; crates/mu-cli/tests/server.rs:333 — "!stderr(&output).contains("ops_hunter2"),"; crates/mu-cli/tests/server.rs:352 — "fails_naming(&output, &["server.toml", "secrets.onepassword.vault"]);"; crates/mu-cli/tests/secret_verb.rs:297 — "assert_eq!(op_runs(&bin).len(), 1);" |  | 3 |
| The server checks a password before it stores it | MET | crates/mu-core/src/secret.rs:184 — "if password.is_empty() {"; crates/mu-server/src/secrets.rs:592 — "check_new_password(value.expose())?;"; crates/mu-cli/tests/secret_verb.rs:240 — "assert_eq!(stdout(&secret(&server, &["list"], "").await), "");"; crates/mu-cli/tests/secret_verb.rs:252 — "ok(&secret(&server, &["set", "tok"], "*****\\n").await);"; crates/mu-server/tests/host.rs:538 — "assert!(message.contains("the password is empty"), "{message}");" |  | 3 |
| The server writes a password to the Keychain | MET | crates/mu-server/src/secrets.rs:433 — "let label = format!("mu: {account}");"; crates/mu-server/src/secrets.rs:442 — "keychain.set(WORLD_SERVICE, &written, &new)"; crates/mu-cli/tests/world_edit.rs:1230 — "reads(&mut session, "reader", "keychain:mu/alpha/aria", "new-pw").await;"; crates/mu-cli/tests/world_edit.rs:1256 — ""keychain:mu-server/op-service-account","; crates/mu-server/src/secrets.rs:1012 — ""mu: alpha/aria".to_owned()," |  | 3 |
| The server writes a password to 1Password | MET | crates/mu-server/src/secrets.rs:354 — ""category": "LOGIN","; crates/mu-server/src/secrets/onepassword.rs:138 — "let args = ["item", "create", "--vault", vault, "--format", "json", "-"];"; crates/mu-server/src/secrets.rs:467 — "Ok(SecretRef::OnePassword(format!("; crates/mu-cli/tests/secret_verb.rs:417 — "args.windows(2).any(\|pair\| pair == ["--vault", "MUSH"]),"; crates/mu-cli/tests/secret_verb.rs:424 — "assert_eq!(template["category"], "LOGIN");"; crates/mu-cli/tests/secret_verb.rs:443 — "assert_eq!(field("world")["section"]["label"], "mu");" |  | 3 |
| mu secret set stores a secret of the server | PARTIAL | crates/mu-server/src/secrets.rs:603 — "keychain.set(SERVER_SERVICE, &account, &new)"; crates/mu-server/src/secrets.rs:408 — "return Err(failed("the server has no Keychain".to_owned()));"; crates/mu-cli/src/secret_verb.rs:91 — "if let Some(code) = bad_name("set", name) {"; crates/mu-cli/tests/secret_verb.rs:135 — "#[cfg(not(target_os = "macos"))]"; crates/mu-cli/tests/secret_verb.rs:101 — "assert_eq!(stdout(&output), "keychain:mu-server/op-service-account\\n");" | Four scenarios are met and proven by passing runs. The scenario No Keychain is produced by the code (no Keychain off macOS without MU_KEYCHAIN, and the set fails at its first list with exit 1), and no_keychain asserts it, but that test is compiled out on macOS and no recorded run passed it. A passing Linux run of cargo nextest run -p mu-cli --test secret_verb --locked closes it. | 3 |
| mu secret list and remove | MET | crates/mu-cli/src/secret_verb.rs:118 — "names.sort();"; crates/mu-cli/src/secret_verb.rs:136 — "Ok(_) => crate::print("secret", &format!("{name}: removed\\n")),"; crates/mu-server/src/service.rs:1063 — "return Err(ConnectError::not_found(format!("; crates/mu-cli/tests/secret_verb.rs:157 — "assert_eq!(stdout(&listed), "a-tok\\nb-tok\\n");"; crates/mu-cli/tests/secret_verb.rs:183 — "assert_eq!(stdout(&secret(&server, &["list"], "").await), "b-tok\\n");" |  | 3 |
| mu secret check reads a reference | MET | crates/mu-server/src/service.rs:1082 — "load_password(self.secrets.as_ref(), &reference)"; crates/mu-cli/src/secret_verb.rs:142 — "if reference.parse::<SecretRef>().is_err() {"; crates/mu-cli/src/secret_verb.rs:153 — "Ok(_) => crate::print("secret", &format!("{reference}: readable\\n")),"; crates/mu-cli/tests/secret_verb.rs:208 — "assert_eq!(stdout(&output), "env:ARIA_PW: readable\\n");"; crates/mu-cli/tests/secret_verb.rs:220 — "assert_eq!(output.status.code(), Some(2));" |  | 3 |
| mu secret reaches only a private socket | MET | crates/mu-cli/src/client.rs:176 — "private_dir(dir, current_uid()).map_err(\|error\| error.to_string())?;"; crates/mu-cli/src/client.rs:196 — "start_server(socket, &self.log, None)?;"; crates/mu-cli/tests/secret_verb.rs:229 — "fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();"; crates/mu-cli/tests/secret_verb.rs:231 — "exits_naming(&output, 1, &[shared.to_str().unwrap()]);" |  | 3 |
| A password is a secret reference | MET | crates/mu-core/src/secret.rs:59 — "} else if let Some(rest) = text.strip_prefix("keychain:") {"; crates/mu-core/src/secret.rs:69 — "} else if let Some(rest) = text.strip_prefix("op://") {"; crates/mu-core/src/world/resolve.rs:451 — "ConfigError::field(&id, "login.secret", "is not a secret reference")"; crates/mu-cli/src/world.rs:460 — ""login.secret" => login?.secret().to_string().into(),"; crates/mu-cli/tests/world_config.rs:668 — "fails_naming(&output, &["characters/alpha/aria.toml", "login.password"]);"; crates/mu-cli/tests/world_config.rs:680 — "assert!(!stderr(&output).contains("hunter2"));"; crates/mu-cli/tests/world_config.rs:693 — "fails_naming(&output, &["characters/alpha/aria.toml", field]);"; crates/mu-cli/tests/world_config.rs:723 — "assert!(succeeds(&output).contains("env:ARIA_PW"));"; crates/mu-cli/tests/world_config.rs:736 — "assert!(succeeds(&output).contains("keychain:mu/alpha/aria"));" |  | 3 |
| The secret is read at each connect | MET | crates/mu-core/src/session.rs:1128 — "if let Some(password) = self.read_secret().await? {"; crates/mu-core/src/session.rs:1025 — "if let Err(error) = self.connect(0, true).await {"; crates/mu-core/src/secret.rs:294 — "Self::Store(reference, store) => load_password(store.as_ref(), reference).await,"; crates/mu-server/src/convert.rs:15 — "PortalError::NotConnected(_) \| PortalError::NoTransport(_) \| PortalError::NoSecret(..) => {"; crates/mu-core/src/secret.rs:155 — "#[error("{reference}: {cause}")]"; crates/mu-cli/tests/connection.rs:134 — "assert_eq!(error.code, "failed_precondition");"; crates/mu-cli/tests/connection.rs:135 — "assert!(error.message.contains("env:ARIA_PW"), "{}", error.message);"; crates/mu-cli/tests/connection.rs:171 — "error.message.contains("op://MUSH/aria/password"),"; crates/mu-cli/tests/connection.rs:194 — "assert!(leaks.is_empty(), "{leaks:?}");"; crates/mu-core/tests/connection.rs:443 — "assert!(events(&portal).is_empty(), "{:#?}", events(&portal));" |  | 3 |
| A reconnect stops when the secret is gone | MET | crates/mu-core/src/session.rs:1026 — "self.conn = Conn::Down;"; crates/mu-core/src/session.rs:1027 — "self.set_state(WorldState::Disconnected);"; crates/mu-core/src/session.rs:592 — "Conn::Down \| Conn::Waiting { .. } => std::future::pending().await,"; crates/mu-core/tests/connection.rs:462 — "event.kind == EventKind::Disconnected && event.text.contains("env:PW")"; crates/mu-core/tests/connection.rs:469 — "assert_eq!((game.connects(), game.refused()), (1, 0));" |  | 3 |
| --secret takes a reference and asks nothing | MET | crates/mu-cli/src/world.rs:173 — "return add_usage("; crates/mu-cli/src/world.rs:110 — "requires = "login_name","; crates/mu-cli/tests/world_edit.rs:453 — "exits_naming(&output, 2, &["--login-name"]);"; crates/mu-cli/tests/world_edit.rs:465 — "ok(&add(&server, "alpha/aria", &flags).await);"; crates/mu-cli/tests/world_edit.rs:1102 — "ok(&add(&server, "alpha/aria", &flags).await);" |  | 3 |
| An add asks for the password | MET | crates/mu-cli/src/password.rs:44 — "if first != again {"; crates/mu-cli/src/password.rs:65 — "if line.is_empty() {"; crates/mu-cli/src/world.rs:211 — "Err(PromptError::Empty(_)) => {"; crates/mu-cli/tests/world_edit.rs:1146 — "assert_eq!(verb.exit_code().await, 0);"; crates/mu-cli/tests/world_edit.rs:1159 — "assert_eq!(verb.exit_code().await, 1);"; crates/mu-cli/tests/world_edit.rs:1169 — "assert!(!exists(dir.path(), "characters/alpha/aria.toml"));" |  | 3 |
| An add asks only a server that can store | PARTIAL | crates/mu-cli/src/world.rs:203 — "if store.store.is_none() {"; crates/mu-cli/src/world.rs:197 — "let (server, store) = match Reached::first(&args.bootstrap, async \|client\| {"; crates/mu-cli/tests/world_edit.rs:1174 — "#[cfg(not(target_os = "macos"))]"; crates/mu-server/tests/host.rs:552 — "assert_eq!(store.store, None);" | The code asks GetSecretStore before the prompt and fails with an error that names the flag and the table of the store, but the only test of the CLI scenario, a_server_with_no_store, compiles only off macOS. The recorded runs ran on macOS (the macOS-only Keychain test passed), so no run passed it; only the server reason ran. A recorded run of the world_edit tests on Linux makes it MET. | 3 |
| The server stores the password of an add | MET | crates/mu-server/src/store/worlds.rs:203 — "store_password(passwords.as_ref(), &plan.world, &login, password).await?;"; crates/mu-server/src/store/worlds.rs:217 — "return Err(match passwords.delete(&reference, &id).await {"; crates/mu-cli/tests/world_edit.rs:1205 — "reads_nothing(&server, "keychain:mu/alpha/aria").await;"; crates/mu-cli/tests/world_edit.rs:1218 — "reads_nothing(&server, "keychain:mu/alpha/aria").await;" |  | 3 |
| mu world password stores a new password | MET | crates/mu-cli/src/world.rs:246 — "Ok(_) => crate::print("world", &format!("{world}: password changed\\n")),"; crates/mu-server/src/service.rs:961 — "Some(secrets::WriteError::NotMade(reference.clone()).to_string()),"; crates/mu-server/src/service.rs:105 — "ConnectError::failed_precondition(format!("{id}: the world has no login"))"; crates/mu-cli/tests/world_edit.rs:1276 — "assert_eq!(stdout(&output), "alpha/aria: password changed\\n");"; crates/mu-cli/tests/world_edit.rs:1291 — "exits_naming(&output, 1, &["env:ARIA_PW"]);"; crates/mu-cli/tests/world_edit.rs:1297 — "exits_naming(&output, 1, &["alpha/aria", "no login"]);" |  | 3 |
| The server knows the items that it made | MET | crates/mu-server/src/secrets.rs:475 — "Ok(service == WORLD_SERVICE && account == world.as_str())"; crates/mu-server/src/secrets.rs:346 — "tagged && field"; crates/mu-cli/tests/world_edit.rs:1304 — "exits_naming(&output, 1, &["keychain:mu/alpha/ann"]);" |  | 3 |
| A remove deletes the item that the server made | MET | crates/mu-server/src/store/worlds.rs:488 — "Ok(true) => passwords.delete(reference, id).await,"; crates/mu-cli/tests/world_edit.rs:1313 — "reads_nothing(&server, "keychain:mu/alpha/aria").await;"; crates/mu-server/tests/host.rs:487 — "assert_eq!(keychain.get("games", "aria").unwrap().expose(), "s3cret-pw");"; crates/mu-cli/tests/world_edit.rs:1351 — "assert!(!runs.contains(r#""delete""#), "{runs}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the verbs | crates/mu-cli/tests/cli.rs: help_lists_verbs | covered | pass | 3 |
| Help for one verb | crates/mu-cli/tests/cli.rs: help_for_one_verb | covered | pass | 3 |
| Each form is a reference | crates/mu-cli/tests/world_config.rs: each_form_is_a_reference | covered | pass | 3 |
| A section in a 1Password reference | crates/mu-cli/tests/world_config.rs: a_section_in_a_1password_reference | covered | pass | 3 |
| A Keychain reference with no account | crates/mu-cli/tests/world_config.rs: a_keychain_reference_with_no_account | covered | pass | 3 |
| A 1Password reference with no field | crates/mu-cli/tests/world_config.rs: a_1password_reference_with_no_field | covered | pass | 3 |
| A missing Keychain item | crates/mu-cli/tests/server.rs: a_missing_keychain_item | covered | pass | 3 |
| A 1Password read that does not end | crates/mu-server/src/secrets.rs: tests::a_1password_read_that_does_not_end | covered | pass | 3 |
| A read through op | crates/mu-server/src/secrets.rs: tests::the_1password_store_keeps_the_contract | partial | pass | 3 |
| An error of op | crates/mu-cli/tests/secret_verb.rs: an_error_of_op | covered | pass | 3 |
| The environment of op | crates/mu-cli/tests/secret_verb.rs: the_environment_of_op | covered | pass | 3 |
| op has no terminal | crates/mu-cli/tests/secret_verb.rs: op_has_no_terminal; crates/mu-server/src/secrets.rs: tests::op_has_no_terminal | covered | pass | 3 |
| No token | crates/mu-cli/tests/secret_verb.rs: no_token | covered | pass | 3 |
| A read of an item that mu wrote | crates/mu-server/src/secrets/keychain.rs: tests::a_read_of_an_item_that_mu_wrote | covered | pass | 3 |
| A test Keychain | crates/mu-cli/tests/secret_verb.rs: a_test_keychain | covered | pass | 3 |
| A bad store | crates/mu-cli/tests/server.rs: a_bad_store | covered | pass | 3 |
| A raw token is not printed | crates/mu-cli/tests/server.rs: a_raw_token_is_not_printed | covered | pass | 3 |
| A token in 1Password | crates/mu-cli/tests/server.rs: a_token_in_1password | covered | pass | 3 |
| The 1Password store needs a vault | crates/mu-cli/tests/server.rs: the_1password_store_needs_a_vault | covered | pass | 3 |
| Another op program | crates/mu-cli/tests/secret_verb.rs: another_op_program | covered | pass | 3 |
| A password with a line break | crates/mu-cli/tests/secret_verb.rs: a_password_with_a_line_break | covered | pass | 3 |
| Four stars and five stars | crates/mu-cli/tests/secret_verb.rs: four_stars_and_five_stars | covered | pass | 3 |
| An empty password through the API | crates/mu-server/tests/host.rs: an_empty_server_secret_through_the_api | covered | pass | 3 |
| Replace an item | crates/mu-cli/tests/world_edit.rs: replace_an_item | covered | pass | 3 |
| A world of the game server | crates/mu-cli/tests/world_edit.rs: a_world_of_the_game_server | covered | pass | 3 |
| The item of a world | crates/mu-cli/tests/secret_verb.rs: the_item_of_a_world | covered | pass | 3 |
| Set the token of 1Password | crates/mu-cli/tests/secret_verb.rs: set_the_token_of_1password | covered | pass | 3 |
| A bad name | crates/mu-cli/tests/secret_verb.rs: a_bad_name | covered | pass | 3 |
| A name at the limit | crates/mu-cli/tests/secret_verb.rs: a_name_at_the_limit | covered | pass | 3 |
| The server checks the name | crates/mu-server/tests/host.rs: a_server_secret_name_with_a_slash_is_refused | covered | pass | 3 |
| No Keychain | crates/mu-cli/tests/secret_verb.rs: no_keychain; crates/mu-server/src/secrets.rs: server_secret_tests::no_keychain_stores_no_server_secret | partial | pass | 3 |
| List and remove | crates/mu-cli/tests/secret_verb.rs: list_and_remove | covered | pass | 3 |
| A world item is no server secret | crates/mu-cli/tests/secret_verb.rs: a_world_item_is_no_server_secret | covered | pass | 3 |
| Remove an unknown name | crates/mu-cli/tests/secret_verb.rs: remove_an_unknown_name | covered | pass | 3 |
| A variable of the server | crates/mu-cli/tests/secret_verb.rs: a_variable_of_the_server | covered | pass | 3 |
| Not a reference | crates/mu-cli/tests/secret_verb.rs: not_a_reference | covered | pass | 3 |
| A shared socket directory | crates/mu-cli/tests/secret_verb.rs: a_shared_socket_directory | covered | pass | 3 |
| A password in a file | crates/mu-cli/tests/world_config.rs: password_in_a_file | covered | pass | 3 |
| A secret that is not a reference | crates/mu-cli/tests/world_config.rs: secret_that_is_not_a_reference | covered | pass | 3 |
| A value of the wrong type under login | crates/mu-cli/tests/world_config.rs: wrong_type_under_login | covered | pass | 3 |
| Show does not read the secret | crates/mu-cli/tests/world_config.rs: show_does_not_read_the_secret | covered | pass | 3 |
| Show does not read a Keychain item | crates/mu-cli/tests/world_config.rs: show_does_not_read_a_keychain_item | covered | pass | 3 |
| A missing variable | crates/mu-cli/tests/connection.rs: missing_secret_variable_at_connect | covered | pass | 3 |
| A missing 1Password field | crates/mu-cli/tests/connection.rs: a_missing_1password_field | covered | pass | 3 |
| The login line hides the password | crates/mu-cli/tests/connection.rs: login_line_hides_the_password | covered | pass | 3 |
| A secret that is gone at a reconnect | crates/mu-core/tests/connection.rs: secret_gone_at_reconnect_stops | covered | pass | 3 |
| A password as the secret | crates/mu-cli/tests/world_edit.rs: a_password_as_the_secret_is_not_printed | covered | pass | 3 |
| A password that starts with two hyphens | crates/mu-cli/tests/world_edit.rs: a_password_with_two_hyphens_is_not_printed | covered | pass | 3 |
| A secret with no name | crates/mu-cli/tests/world_edit.rs: a_secret_with_no_name_is_a_usage_error | covered | pass | 3 |
| The secret is not read | crates/mu-cli/tests/world_edit.rs: the_secret_is_not_read | covered | pass | 3 |
| A 1Password reference | crates/mu-cli/tests/world_edit.rs: a_1password_reference | covered | pass | 3 |
| A password on stdin | crates/mu-cli/tests/world_edit.rs: a_password_on_stdin | covered | pass | 3 |
| Two answers on a terminal | crates/mu-cli/tests/world_edit.rs: two_answers_on_a_terminal | covered | pass | 3 |
| Two answers that differ | crates/mu-cli/tests/world_edit.rs: two_answers_that_differ | covered | pass | 3 |
| Empty stdin | crates/mu-cli/tests/world_edit.rs: empty_stdin | covered | pass | 3 |
| A server with no store | crates/mu-cli/tests/world_edit.rs: a_server_with_no_store | covered | pass | 3 |
| A world that does not resolve stores nothing | crates/mu-cli/tests/world_edit.rs: a_world_that_does_not_resolve_stores_nothing | covered | pass | 3 |
| A refused write keeps no password | crates/mu-cli/tests/world_edit.rs: a_refused_write_keeps_no_password | covered | pass | 3 |
| A new password | crates/mu-cli/tests/world_edit.rs: a_new_password | covered | pass | 3 |
| A password in a variable | crates/mu-cli/tests/world_edit.rs: a_password_in_a_variable | covered | pass | 3 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login_gets_no_password | covered | pass | 3 |
| A Keychain item of another world | crates/mu-cli/tests/world_edit.rs: a_keychain_item_of_another_world | covered | pass | 3 |
| Remove a world with a stored password | crates/mu-cli/tests/world_edit.rs: remove_a_world_with_a_stored_password | covered | pass | 3 |
| Keep an item of the user | crates/mu-server/tests/host.rs: keep_an_item_of_the_user | covered | pass | 3 |
| Keep a 1Password item of the user | crates/mu-cli/tests/world_edit.rs: keep_a_1password_item_of_the_user | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate secret-stores --strict`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/secret::/)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --test connection --locked`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `mise run deny`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/keychain::/)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/secrets::/)'`
- exit 0: `cargo nextest run -p mu-cli --test server --test connection --locked`
- exit 0: `cargo nextest run -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --test cli --locked`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=secrets::keychain::tests::a_read_of_an_item_that_mu_wrote)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(=help_for_one_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(=help_lists_verbs)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=a_missing_1password_field)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=login_line_hides_the_password)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=missing_secret_variable_at_connect)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_password_with_a_line_break)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_test_keychain)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=an_error_of_op)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=another_op_program)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=four_stars_and_five_stars)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=no_token)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=op_has_no_terminal)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=secrets::tests::op_has_no_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=the_environment_of_op)'`
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=a_bad_store)'`
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=a_missing_keychain_item)'`
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=a_raw_token_is_not_printed)'`
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=a_token_in_1password)'`
- exit 0: `cargo nextest run -p mu-cli --test server --locked -E 'test(=the_1password_store_needs_a_vault)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_1password_reference_with_no_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_keychain_reference_with_no_account)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_section_in_a_1password_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=each_form_is_a_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=password_in_a_file)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=secret_that_is_not_a_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=show_does_not_read_a_keychain_item)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=show_does_not_read_the_secret)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=wrong_type_under_login)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_1password_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_keychain_item_of_another_world)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_password)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_as_the_secret_is_not_printed)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_in_a_variable)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_on_stdin)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_password_with_two_hyphens_is_not_printed)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_refused_write_keeps_no_password)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_secret_with_no_name_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_server_with_no_store)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_of_the_game_server)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_that_does_not_resolve_stores_nothing)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_with_no_login_gets_no_password)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=empty_stdin)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=keep_a_1password_item_of_the_user)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=remove_a_world_with_a_stored_password)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=replace_an_item)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_secret_is_not_read)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=two_answers_on_a_terminal)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=two_answers_that_differ)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=secret_gone_at_reconnect_stops)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=secrets::tests::a_1password_read_that_does_not_end)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=secrets::tests::the_1password_store_keeps_the_contract)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=an_empty_server_secret_through_the_api)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=keep_an_item_of_the_user)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_bad_name)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_name_at_the_limit)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_shared_socket_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_variable_of_the_server)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=a_world_item_is_no_server_secret)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=list_and_remove)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=no_keychain)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=secrets::server_secret_tests::no_keychain_stores_no_server_secret)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=not_a_reference)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=remove_an_unknown_name)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=set_the_token_of_1password)'`
- exit 0: `cargo nextest run -p mu-cli --test secret_verb --locked -E 'test(=the_item_of_a_world)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=a_server_secret_name_with_a_slash_is_refused)'`

## Dropped

None.

## Lens notes

- verify: Task 6.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: The open-task findings ver-1 and ver-2 are change-wide; batch 1 raises them once for the change.
- verify: unlisted-edge: with no Keychain backend (Linux, no MU_KEYCHAIN), store = "keychain" in [secrets] stops the start with "this server has no Keychain" (crates/mu-cli/src/server_config.rs line 101). The requirement says server.toml SHALL accept the value keychain, and D7 does not list this refusal. Neither a scenario nor Not covered names this input. Refusing it is a sensible result, so this is no blocker.
- verify: Open tasks 6.1, 6.2 and 6.3 (review, suite review, mise run check) are change-wide and belong to no requirement of this batch. This batch writes no open-task finding for them.
- verify: For the write requirements of another batch: OnePassword::run (crates/mu-server/src/secrets/onepassword.rs line 60) writes the template with write_all before it reads the output. If op exits before it reads stdin, the write fails with a broken pipe. The error then says 'cannot run <program>' and the stderr of op is lost.
- verify: The scenarios 'A test Keychain' and 'No Keychain' name a Linux server. The verification runs ran on macOS, so a_test_keychain ran with MU_KEYCHAIN=memory there, and the Linux-only tests that are cfg(not(target_os = "macos")) did not run in this round.
- verify: The clause that mu server --help does not name MU_KEYCHAIN has no scenario. The code reads the variable only through std::env::var_os in server_config.rs, with no clap attribute, so the help text cannot name it.
- verify: Batch 3 graded only its five requirements. Tasks 6.2 (suite-review) and 6.3 (mise run check) are open in apply.json; by the operation guidance 6.2 runs only after this review passes, so this batch raises no open-task finding for them and leaves completeness to the batch or merge that owns it.
- verify: I2 holds for the create: the template goes on stdin (onepassword.rs run writes it to the piped stdin), and the_item_of_a_world checks every recorded argument for the password.
- verify: The CI matrix runs ubuntu-latest and macos-latest, so the Linux-only no_keychain test runs in CI; the recorded runs of this round are from a macOS host only.
- verify: Batch 4 grades only its one requirement. Tasks 6.2 and 6.3 of tasks.md are open in apply.json; they are change-wide, so this batch leaves the open-task findings to the batch that checks completeness. Task 6.1 is this review and stays open.
- verify: wrong_type_under_login checks that stderr lacks the word integer for login.secret = 5, not the digit 5, which other text of stderr can hold. The check still fails if the serde message, which quotes the value, reaches stderr, so it is no finding.
- verify: The parse of login.secret at resolution is SecretRef::from_str (crates/mu-core/src/secret.rs line 51), called from crates/mu-core/src/world/resolve.rs line 450 and crates/mu-core/src/world/check.rs line 208. mu world show prints the reference through its Display at crates/mu-cli/src/world.rs line 460 and reads no store.
- verify: The open-task findings ver-1 and ver-2 hold for the whole change, not for the requirements of batch 5; other batches may raise the same tasks.
- verify: secret_gone_at_reconnect_stops checks the game saw 1 connect at the moment of the disconnect event, and does not wait for a later attempt. The scenario THEN holds; Conn::Down has no attempt timer in poll (session.rs line 592), so the code makes no more attempts.
- verify: Task 6.1 is open, but its only step is this review, so it gets no finding.
- verify: open-task: tasks 6.2 and 6.3 of tasks.md are not done (6.1 is this review). They are change-wide, so this batch leaves their open-task findings to the batch that holds them, to avoid a duplicate.
- verify: unlisted-edge: mu world password with an empty stdin exits 1, while the requirement says it asks as an add asks, and an add exits 2 and names --secret. No scenario covers it, and --secret has no meaning for this verb.
- verify: unlisted-edge: RemoveWorld takes the secret from the applied set, so a world whose file was written by hand with no reload is removed with no delete of its item.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: op never asks a person"],"The server SHALL run `op` with stdin closed and with no terminal."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? should-fix 0.67 | No decision gives op no terminal: D6 clears the environment and nulls stdin, but op keeps the controlling terminal of the server, which the background start puts only in a new process group. |
| R-2 | 1 | 3 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The server writes a password to the Keychain"],"the item SHALL have the service `mu` and the account `<game>/<character>`."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | scope? in-change 0.80 | A world of the game `server` shares the Keychain item of a server secret. An add of server/op-service-account replaces the item of the 1Password service account, its remove deletes it, and mu secret list can show world items. |
| R-3 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D10: The prompt and the verbs in `mu-cli`"],"It reaches the server through the `reached` helper of `crates/mu-cli/src/world.rs`, which moves to a shared module so that both verbs use it."] | fixed | d9c649784e9a6c261c296ab6adc975c24b11e915 | 3 |  |  | D10 sends mu world add, mu world password and mu secret through reached, whose one wait (5 s by default) bounds the start, the list and the call, so a store call or a check under the 60 s limit, and a prompt inside the call, are cut at 5 s. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The API"],"the request types implement no `Debug` that prints the field"] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? blocker 0.64 | D8 says the request types implement no Debug that prints the password, but buffa-codegen 0.9.2 emits a Debug impl for each message that prints each field unless the field has [debug_redact = true]. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: A write side of the store, with room for a made password"],"The server checks a password with the checks of `check_password` in `crates/mu-core/src/secret.rs` before it stores it."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | D5 reuses check_password, but it is private to mu-core, needs a reference that a write has not got yet, and refuses an empty password as one to four stars, so the error of an empty password names the wrong cause. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: One routed store in `mu-server`, with a backend for each form"],"gives it to `Host` through the builder method `secrets`, which exists. The recipe of each world keeps one `Arc` of it."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? blocker 0.64 | D3 hands the routed store to Host through the existing builder method, but that method takes the read-only type alias of host.rs line 28 (a dyn SecretStore), which drops the write trait, and Store gets only the recipe, so the add and the remove have no path to PasswordStore. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The 1Password backend runs `op` with a cleared environment"],"A non-zero exit gives a `Store` error with the first line of stderr, cut to 200 characters."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The cut of the stderr line to 200 characters has no test at 200, 201 or with multibyte text, where a byte slice panics in the read. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: Each read and write of a store ends in at most 60 seconds. Enforced: `crates/mu-core/src/secret.rs`."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | I4 puts the write limit in secret.rs, where load_password wraps only get; no task names the timeout of store, owns and delete, and no test runs a write that does not end while the store lock is held. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/secret-stores/spec.md","Scenario: A 1Password read that does not end"],"the fake `op` process is gone"] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | Task 3.3 names no step that proves the fake op process is gone, and the fake op records no pid, so the test passes without kill_on_drop; it also does not say the read goes through load_password, where the limit lives. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The writes, the API and the verbs"],"If a failed file write keeps the item, make sure that `a_character_directory_that_refuses_the_write` fails."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | Task 4.3 checks the new scenario with a_character_directory_that_refuses_the_write, a test that already exists and adds with no login, so it can never hold an item and never fails when the item is kept. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: The forms of a secret reference"],"Each part SHALL be non-empty and SHALL hold no control character."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The parse rule of each non-empty part with no control character has edges no task tests: empty account after the slash, empty service, empty op part, five op parts, and a control character (env: accepts one today). |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/secret-stores/spec.md","Requirement: mu secret set stores a secret of the server"],"A name SHALL hold 1 to 64 letters, digits, `-` and `_`. Another name SHALL exit with status 2."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The name rule of 1 to 64 characters is tested only with ../tok: no test passes 64, 65 or an empty name, and none reaches the server-side check of D10 past the verb. |
| R-13 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The server checks a password before it stores it"],"IF a password is empty, holds a CR or an LF, or is one to four stars, THEN the server SHALL store nothing."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | check_password refuses an empty password as one to four stars, since MASK.contains("") is true, so the store names the wrong cause; only the CR edge is tested at the store, not empty, **** or *****. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: No error, log line, event or answer of the API holds the value of a secret. Enforced: `crates/mu-core/src/secret.rs`."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | I1 is tested only on a missing reference, which holds no value; the write pipes the password to op, and no test makes op fail with its stdin on stderr to show the Store error does not hold it. |
| R-15 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/secret-stores/spec.md","Requirement: The table [secrets.onepassword] of server.toml"],"`service_account_token` is a reference of the form `env:` or `keychain:`"] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  |  | The token field is tested only with an op:// reference; a raw token pasted into service_account_token, the likely mistake, has no test that the start error names the field and not the value. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"the child process with a bounded wait follows `crates/mu-server/src/control.rs`, which runs the check mode of a restart."] | resolved | resolved in round 3 from fixed 8fc8991f107f58874c62c8b948014f82a55b323c | 1 |  | severity? should-fix 0.65 | Reuse says the child process of op with a bounded wait follows control.rs, but control.rs runs no child process: it times a preflight closure. The child with kill_on_drop is in mu-cli/src/server.rs. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 4e52b90e52d902adcfa361e7d6ebf0196b92d38b | 3 |  |  | ver-1.1: Task 6.2 is not done: apply.json lists it with done false, and it is a suite review, not this review or the archive.; ver-5.1: Task 6.2 is not done: the suite review of the branch has not run, and its step is not this review or the archive. |
| R-18 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"- [ ] 6.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | 4e52b90e52d902adcfa361e7d6ebf0196b92d38b | 3 |  | severity? should-fix 0.78 | ver-1.2: Task 6.3 is not done: apply.json lists it with done false, and no verification run records mise run check.; ver-5.2: Task 6.3 is not done: no recorded run of mise run check on the branch, and the task box is open. |
| R-19 | 3 | 3 | should-fix | in-change | drift | ["path","crates/mu-cli/src/world.rs",273] | fixed | d9c649784e9a6c261c296ab6adc975c24b11e915 | 3 |  |  | mu world remove reaches the store (owns, then delete, which run op for an op:// item) through reached, whose one wait of 5 s bounds the whole call. D10 says a call that reaches a store waits READ_LIMIT plus the server wait. A slow op cuts the verb at 5 s, so it prints the late text, not the line of the remove and the error of the delete that the requirement asks for. |
| R-20 | 3 | 3 | should-fix | in-change | drift | ["path","crates/mu-cli/src/world.rs",232] | fixed | d9c649784e9a6c261c296ab6adc975c24b11e915 | 3 |  |  | mu world password sends GetSecretStore with a world through Reached::first, bounded by the 5 s server wait. For an op:// world the server runs owns, which reads the token and runs op item get, so the call reaches a store and a slow op cuts the verb at 5 s, against D10. |
| R-21 | 3 | 3 | should-fix | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",963] | fixed | d9c649784e9a6c261c296ab6adc975c24b11e915 | 3 |  |  | For a world whose secret is an op:// item of the user, when owns fails (no service account, or op fails), GetSecretStore returns the bare store error. stderr names the token reference or the cause of op, not the reference of the world, which the requirement asks for another world. |
| R-22 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server reads 1Password with a service account"] | fixed | d9c649784e9a6c261c296ab6adc975c24b11e915 | 3 |  |  | the requirement 'The server reads 1Password with a service account' is PARTIAL: 'An error of op' holds and has a test. 'A read through op' has no test of its WHEN and THEN: no test connects a world whose login.secret is op://MUSH/aria/password and checks that the game gets the login line with s3cret-pw. The only op connect test, a_missing_1password_field, uses a failing fake op. The unit contract test checks only the value that load_password gives. Fix: in crates/mu-cli/tests/connection.rs, add a test that serves a fake op printing s3cret-pw, connects alpha/aria, waits for the login line with s3cret-pw, and checks the read args and OP_SERVICE_ACCOUNT_TOKEN in op-runs.jsonl. |
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu secret set stores a secret of the server"] | refuted | Both Linux-only tests, no_keychain and a_server_with_no_store, pass in a Linux container at 269a0f7b, and the round 4 run file records the passing runs. |  | operator override |  | the requirement 'mu secret set stores a secret of the server' is PARTIAL: Four scenarios are met and proven by passing runs. The scenario No Keychain is produced by the code (no Keychain off macOS without MU_KEYCHAIN, and the set fails at its first list with exit 1), and no_keychain asserts it, but that test is compiled out on macOS and no recorded run passed it. A passing Linux run of cargo nextest run -p mu-cli --test secret_verb --locked closes it. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An add asks only a server that can store"] | refuted | Both Linux-only tests, no_keychain and a_server_with_no_store, pass in a Linux container at 269a0f7b, and the round 4 run file records the passing runs. |  | operator override |  | the requirement 'An add asks only a server that can store' is PARTIAL: The code asks GetSecretStore before the prompt and fails with an error that names the flag and the table of the store, but the only test of the CLI scenario, a_server_with_no_store, compiles only off macOS. The recorded runs ran on macOS (the macOS-only Keychain test passed), so no run passed it; only the server reason ran. A recorded run of the world_edit tests on Linux makes it MET. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | f4ee31cb0592e435bc79559641edd9cb2fcd3cf1 |
| Cargo.toml | f5a682b30142b38ad4e00849548e102b13bbf93a |
| crates/mu-cli/Cargo.toml | d15d08df12176760976679d2bcc25a86ff3ca745 |
| crates/mu-cli/src/lib.rs | 90772adf5c02d56b2154fa8956cbfaf32af7a76b |
| crates/mu-cli/src/password.rs | 121147744bf7ec9760f40dae3e94665019f054b3 |
| crates/mu-cli/src/reached.rs | 8fd0f3dac4fa8b3c81f24dd84ccf47d4671efdd3 |
| crates/mu-cli/src/secret_verb.rs | f1f7644eddcfa9c9dd1f0784a49af4cc085f2e09 |
| crates/mu-cli/src/server.rs | 098f19d4965eba7f0d497f6379ba8aa0657a8074 |
| crates/mu-cli/src/server_config.rs | 5a8895452e43df53d6725b802b3a3986ec1f8fe5 |
| crates/mu-cli/src/world.rs | 647ad27e2f304fc4652871925eddc94dae920ded |
| crates/mu-cli/tests/cli.rs | b261d9d738d3d7449a17f780d294cad830932b64 |
| crates/mu-cli/tests/connection.rs | 80f219d3b7a8debd855da3c2d869941ad92675b2 |
| crates/mu-cli/tests/secret_verb.rs | ddaab7a89ed90ba05e9dc928801be3f62bc1d3a1 |
| crates/mu-cli/tests/server.rs | 38e1d22728c7566b3224ae09b8db40fed44e4b98 |
| crates/mu-cli/tests/support/mod.rs | 83cf9156c686743dd02499f14ed529d00ab94994 |
| crates/mu-cli/tests/support/process.rs | 8a0188a59f700ebc993ea7415182da8ce9318001 |
| crates/mu-cli/tests/workspace_boundary.rs | c0631d09ae0cfa432a5e2e51fb576e4d7052012a |
| crates/mu-cli/tests/world_config.rs | 46f0b2b8bde8420db7eeaa1f56bdf6ef57d81e4e |
| crates/mu-cli/tests/world_edit.rs | 97be8acf60a73d442a5235e3cc302ac5f86c3eba |
| crates/mu-client/src/lib.rs | b40af71ca565cba3fec946e22cc51fbf374a3166 |
| crates/mu-core/src/lib.rs | 102dba945578c7156178b1da35b038878e8fcdf9 |
| crates/mu-core/src/secret.rs | 99f6bec7312161639fc143f6ab89b7461c1114e8 |
| crates/mu-core/src/secret/contract.rs | c035f8676fa2b9e0be828dbe6d8f207e13991cf1 |
| crates/mu-core/src/session.rs | 91b011057e22a6bd7eaa43b0fcec3fc2a790dfe3 |
| crates/mu-core/tests/connection.rs | 0c816b029d6730d5a4a51e70bdf1fd5510bc8abc |
| crates/mu-proto/proto/mu/v1/portal.proto | 85a6fb9ee14a75c13a20058d7ab4a0cfbab9c2bd |
| crates/mu-proto/src/lib.rs | b7816b6221f2cc028fb0ece9881aff693ead750d |
| crates/mu-server/Cargo.toml | 6bf00ee0f680822a28258d3f79aee4eb993cca0a |
| crates/mu-server/src/host.rs | 20c297fd9df1e4011305a751c6b6ecc5412abd4b |
| crates/mu-server/src/lib.rs | e75c101dd367c9bdd9dc465f4e2990c8874c9fe6 |
| crates/mu-server/src/secrets.rs | ffa573f67e39889d073395c262de7295808a6640 |
| crates/mu-server/src/secrets/keychain.rs | a3dab965aab61b40ff6f22b05a640a0aab0c88a4 |
| crates/mu-server/src/secrets/onepassword.rs | 347284906296bfa67c42f97de6f5d53300564ab2 |
| crates/mu-server/src/serve.rs | a3785072a44d89f8dc848b5410c2363cb323fda6 |
| crates/mu-server/src/service.rs | e0e626a14b4a1aaca06ab509286238e9130fffc3 |
| crates/mu-server/src/store.rs | d7a4246300a86d20a0c59375a453c3e48464eb2d |
| crates/mu-server/src/store/worlds.rs | 5101e0095470f899d977af2be09229b344808bc9 |
| crates/mu-server/tests/host.rs | 0f518146a93f54fdc8a8008c45c2ab84c6d176da |
| crates/mu-server/tests/store.rs | f6b20cd03f08ad9727a1b39050f7bf4b8e4c1c81 |
| crates/mu-server/tests/support/fake_op.py | 5bba6e86916e2a6cd87df44f94d5f06d5479a47b |
| docs/src/content/docs/decisions/where-the-server-runs.md | cdc5a21dcbf9d12c0d026d012e608d65eb3803e0 |
| docs/src/content/docs/guides/client.md | 817afd102ffd1f0c2859c803e1841898247de426 |
| docs/src/content/docs/guides/configuration.md | 95af83592ff10a1aa37e12c2701a38ab21f6ad5c |
| docs/src/content/docs/guides/layouts.md | 609cc97d458a117afe6ff4ca0f5615d9c8ee2cfd |
| docs/src/content/docs/guides/secrets.md | 69763ab35b901af0172b1781b152baca721438f4 |
| docs/src/content/docs/guides/server.md | 8d494d48ae006cb5bc7c0f2df49ce4dafdae1187 |
| docs/src/content/docs/guides/telemetry.md | 7c79f6f7406a602e4f8abb735130599a00323266 |
| openspec/changes/secret-stores/.openspec.yaml | e2447c186758f1e822ae1139854384279dab154d |
| openspec/changes/secret-stores/clarify.md | 357d55cf04bfcebbb536ef59cf11781c002433f6 |
| openspec/changes/secret-stores/design.md | aeab23efa003d3775b1c575492d0c4c7cbd08bd0 |
| openspec/changes/secret-stores/proposal.md | 22f72efda1b8f507d670c5718371561893695e8b |
| openspec/changes/secret-stores/specs/cli-entrypoint/spec.md | 54c066c01928126e932598954b4018a9727e519c |
| openspec/changes/secret-stores/specs/secret-stores/spec.md | f4bfe935d43f14587f56822f7c09b3f3c28ca658 |
| openspec/changes/secret-stores/specs/world-config/spec.md | e8ba78bec9e7b271a07ece9eca0b394221b4bf37 |
| openspec/changes/secret-stores/specs/world-connection/spec.md | 77a210633a293e51e282b56b10c51078c864aecf |
| openspec/changes/secret-stores/specs/world-editing/spec.md | 4f4d1576ef02602226cd21a8551524de72a75d45 |
| openspec/changes/secret-stores/tasks.md | sha256:a0b7d5704b1735bb1256a17b94779b98db91dd974e6ebba900970c93f83c188d |
| openspec/review.json | absent |

## Plan review (2026-12-10)

Verdict approve at head 4a185eee33de57e6797f9c724c042e78ef66e64f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
