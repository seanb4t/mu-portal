---
verdict: approve
phase: implementation
reviewed_at: 2026-12-06T21:33:45+00:00
head: 55f521cb6350cb1e22b6624867a1a18cff884a41
round: 6
next_id: 23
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 171bf0028471e1e9a0d94cf3899e564b60599bda | 86168729bf01c636ca278e2ac05031d710b22791d55cf55291d7d0a527d49d1f | 9b64ae57194a | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | fd1a7db9581694cee2c231d9fffb12a47b62d40ae964093e1083d7e4e7601ac2 | a12c07da053a | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | b8f01e928459a5f7449b3bc2019a027c148e4635 | dc76cbe9724994b46bbccfe8ee6ef822f080667039424ea49676680e991d8998 | ddfd3e8b1d51 | changes-requested | 2 | 0 | 0 | 19 |  |
| 4 | implementation | pass | 9652225755ec77e8bb28f94f4e027506e08c0ded | f10c451201bbad890ef89c5bb34707a52fba2f225dfc08d871c652cc265206e5 | 08b532ce4643 | changes-requested | 1 | 0 | 0 | 2 |  |
| 5 | implementation | retry | e37f48c482699963a0e6d8ba67b68c22a23df0ba | f10c451201bbad890ef89c5bb34707a52fba2f225dfc08d871c652cc265206e5 | 08b532ce4643 | approve | 0 | 0 | 0 | 1 |  |
| 6 | implementation | pass | 55f521cb6350cb1e22b6624867a1a18cff884a41 | 1a5f43dd61793d16c8b94ff6d3326dfc03d7e3709a5de16ecb295465a1a5f244 | 08b532ce4643 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each field is known | MET | crates/mu-core/src/world/layer.rs:206 — "tls: Option<TlsFields>,"; crates/mu-core/src/world/check.rs:179 — "return fail("charset", "must be UTF-8 or ISO-8859-1");"; crates/mu-cli/tests/world_config.rs:435 — "fails_naming(&config.list(), &["games/alpha.toml", "hots"]);"; crates/mu-cli/tests/world_config.rs:464 — "fails_naming(&config.list(), &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_config.rs:486 — "fails_naming(&config.list(), &["games/alpha.toml", "charset"]);"; crates/mu-cli/tests/world_config.rs:639 — "fails_naming(&config.list(), &["games/alpha.toml", "login.template"]);"; crates/mu-cli/tests/support/mod.rs:191 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 6 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:156 — "pub struct TlsFields {"; crates/mu-core/src/world/resolve.rs:35 — ""tls.enabled","; crates/mu-cli/src/world.rs:331 — ""tls.enabled" => world.tls.enabled.into(),"; crates/mu-cli/tests/world_config.rs:457 — "has_line(tls, "enabled = true # global.toml");"; crates/mu-cli/tests/world_config.rs:458 — "has_line(tls, &format!("pin = \\"{pin}\\" # games/alpha.toml"));"; crates/mu-cli/tests/world_config.rs:496 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 6 |
| A shared plugin layer cannot set the connection | MET | crates/mu-core/src/world/check.rs:51 — "("tls.enabled", tls.enabled.is_some()),"; crates/mu-core/src/world/check.rs:52 — "("tls.pin", tls.pin.is_some()),"; crates/mu-core/tests/world_config.rs:256 — "error.contains("colors") && error.contains(field),"; crates/mu-core/tests/world_config.rs:270 — "assert_eq!(worlds[0].columns, 72);" |  | 6 |
| A pin turns TLS on | MET | crates/mu-core/src/world/resolve.rs:213 — "format!("needs TLS, but {origin} sets tls.enabled = false"),"; crates/mu-core/src/world/resolve.rs:219 — "sources.insert("tls.enabled".to_owned(), origin);"; crates/mu-core/tests/world_config.rs:162 — "LayerOrigin::File("characters/alpha/aria.toml".to_owned())"; crates/mu-core/tests/world_config.rs:176 — "error.contains("tls.pin") && error.contains("global.toml")," |  | 6 |
| A world reconnects after a drop | MET | crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/session.rs:886 — "if !cause.reconnects() \|\| self.parts.stopped.load(Ordering::Acquire) {"; crates/mu-core/src/session.rs:1115 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-core/src/tls.rs:209 — "Some(refused) => io::Error::other(refused),"; crates/mu-cli/tests/connection.rs:167 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;"; crates/mu-cli/tests/connection.rs:187 — "session.no_connect_after("alpha/aria", gone.seq).await;"; crates/mu-cli/tests/connection.rs:200 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-core/tests/connection.rs:640 — "(transport.0.load(Ordering::SeqCst), texts),"; crates/mu-cli/tests/tls.rs:397 — "assert_eq!(game.accepted(), 1);" |  | 6 |
| mu world add writes a new world | MET | crates/mu-core/src/world/new_files.rs:76 — "if let Some(enabled) = self.tls {"; crates/mu-core/src/world/new_files.rs:79 — "table.insert("tls".to_owned(), Value::Table(tls));"; crates/mu-server/src/store/worlds.rs:461 — "let fields = NewGame::new(extends, request.host.clone(), request.port, request.tls)"; crates/mu-cli/src/world.rs:331 — ""tls.enabled" => world.tls.enabled.into(),"; crates/mu-cli/tests/world_edit.rs:135 — ""enabled = true # games/alpha.toml","; crates/mu-cli/tests/world_edit.rs:160 — "read(dir.path(), "games/alpha.toml").contains("[tls]\\nenabled = false"),"; crates/mu-cli/tests/world_edit.rs:149 — "assert!(!show(dir.path(), "alpha/aria").contains("[login]"));" |  | 6 |
| An add reuses an existing game | MET | crates/mu-server/src/store/worlds.rs:568 — "if let Some(tls) = request.tls"; crates/mu-server/src/store/worlds.rs:571 — "return Err(differs("tls.enabled", &world.tls.enabled, &tls));"; crates/mu-server/src/store/worlds.rs:566 — "return Err(differs("port", &world.port, &port));"; crates/mu-cli/tests/world_edit.rs:273 — "ok(&add(&server, "alpha/ann", &["--tls"]).await);"; crates/mu-cli/tests/world_edit.rs:274 — "assert_eq!(read(dir.path(), "games/alpha.toml"), game);"; crates/mu-cli/tests/world_edit.rs:251 — "exits_naming(&output, 1, &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_edit.rs:260 — "exits_naming(&output, 1, &["games/alpha.toml", "extends"]);" |  | 6 |
| Worlds connect at the start or on request | MET | crates/mu-server/src/host.rs:84 — "let transport: Arc<dyn Transport> = if world.tls.enabled {"; crates/mu-core/src/session.rs:993 — "A refusal or a failed read starts nothing."; crates/mu-core/src/session.rs:1004 — "return Err(PortalError::NoTransport(self.world().clone()));"; crates/mu-cli/tests/worlds.rs:377 — "[("alpha/aria", true, false), ("beta/bryn", false, true)]"; crates/mu-cli/tests/worlds.rs:333 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/worlds.rs:342 — "session.client.connect("alpha/aria").await.unwrap();" |  | 6 |
| A TLS world connects over TLS | MET | crates/mu-server/src/host.rs:84 — "let transport: Arc<dyn Transport> = if world.tls.enabled {"; crates/mu-core/src/tls.rs:202 — "let tcp = open_tcp(&self.host, self.port).await?;"; crates/mu-core/src/session.rs:1125 — "let reason = format!("the connect failed: it timed out after {seconds} seconds");"; crates/mu-cli/tests/tls.rs:98 — "session.line("alpha/aria", "You say, \\"hello\\"").await;"; crates/mu-cli/tests/tls.rs:140 — "assert_eq!(text, "the connect failed: it timed out after 10 seconds");"; crates/mu-cli/tests/tls.rs:158 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;" |  | 6 |
| The handshake names the host | MET | crates/mu-core/src/tls.rs:183 — "let server_name = ServerName::try_from(self.host.clone()).map_err(\|error\| {"; crates/mu-fake-server/src/scripted.rs:267 — "server_name: connection.server_name().map(str::to_owned),"; crates/mu-cli/tests/tls.rs:179 — "assert_eq!(names, [Some("localhost".to_owned())]);"; crates/mu-cli/tests/tls.rs:190 — "assert_eq!(names, [None]);" |  | 6 |
| The handshake prefers a post-quantum key exchange | MET | crates/mu-core/src/tls.rs:105 — "Arc::new(rustls::crypto::aws_lc_rs::default_provider())"; Cargo.toml:111 — ""prefer-post-quantum","; crates/mu-fake-server/src/scripted.rs:269 — ".negotiated_key_exchange_group()"; crates/mu-cli/tests/tls.rs:204 — "assert_eq!(groups, [Some(NamedGroup::X25519MLKEM768)]);"; crates/mu-cli/tests/tls.rs:218 — "assert_eq!(groups, [Some(NamedGroup::X25519)]);" |  | 6 |
| A world with no pin trusts the roots of the system | MET | crates/mu-server/src/host.rs:58 — "let roots = platform_verifier();"; crates/mu-core/src/tls.rs:486 — "return self.pinned(end_entity);"; crates/mu-core/src/tls.rs:273 — "let Some(pin) = self.pin else {"; crates/mu-core/tests/tls.rs:75 — "connect_and_read(&transport(&listening, roots(&authority, Vec::new()), None)).await;"; crates/mu-core/tests/tls.rs:68 — "assert_eq!(&hello, b"hello");" |  | 6 |
| A certificate that the roots reject shows its fingerprint | MET | crates/mu-core/src/tls.rs:344 — "let fingerprint = Fingerprint::of(end_entity);"; crates/mu-core/src/tls.rs:55 — "write!(f, "{byte:02X}")?;"; crates/mu-cli/tests/tls.rs:249 — "text.starts_with(&format!("the connect failed: 127.0.0.1:{port}:")) && text.contains(&line),"; crates/mu-cli/tests/tls.rs:239 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-core/src/tls.rs:617 — "assert_eq!(Fingerprint::of(&der).to_string(), expected);"; crates/mu-cli/tests/tls.rs:274 — "assert_eq!((form(pin), pin), (form(openssl), pin_of(&signed).as_str()));" |  | 6 |
| A pinned world trusts only the pinned certificate | MET | crates/mu-core/src/tls.rs:277 — "if fingerprint == pin {"; crates/mu-core/src/tls.rs:76 — "if pair.len() != 2 \|\| !pair.bytes().all(\|digit\| digit.is_ascii_hexdigit()) {"; crates/mu-core/tests/tls.rs:93 — ""the connect failed: {}: the certificate is not the pinned one: the pin is SHA-256 \\"; crates/mu-cli/tests/tls.rs:327 — "text.contains(&pin_of(&old)) && text.contains(&pin_of(&new)),"; crates/mu-cli/tests/tls.rs:319 — "connected(&mut session, "alpha/ash").await;"; crates/mu-cli/tests/tls.rs:299 — "pin_of(&signed).to_ascii_lowercase()"; crates/mu-core/tests/tls.rs:169 — ""the connect failed: {}: the certificate is refused:"," |  | 6 |
| The name of a certificate matches the host | MET | crates/mu-core/src/tls.rs:338 — "if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {"; crates/mu-core/src/tls.rs:564 — "common.iter().any(\|name\| name.eq_ignore_ascii_case(host))"; crates/mu-cli/tests/tls.rs:336 — "assert!(text.contains("other.example.org"), "{text}");"; crates/mu-cli/tests/tls.rs:344 — "text.contains("other.example.org") && !text.contains("pin = "),"; crates/mu-cli/tests/tls.rs:352 — "refused_on("localhost", &signed, Some(&pin_of(&signed))).await;"; crates/mu-cli/tests/tls.rs:228 — "assert!(text.starts_with("the connect failed:"), "{text}");" |  | 6 |
| A refused certificate ends the connect | MET | crates/mu-core/src/session.rs:1115 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/tls.rs:492 — "Some(Err(inside)) if !is_date_error(&inside) => error = inside,"; crates/mu-cli/tests/tls.rs:397 — "assert_eq!(game.accepted(), 1);"; crates/mu-core/tests/tls.rs:123 — ""the connect failed: {}: the certificate is revoked","; crates/mu-core/tests/tls.rs:142 — "revoked(&authority, &signed, Some(Fingerprint::of(&signed.der))).await;" |  | 6 |
| Only macOS errors with no name are fallback causes | MET | crates/mu-core/src/tls.rs:378 — "None => cfg!(target_vendor = "apple") \|\| other.0.to_string() == WRONG_KEY_PURPOSE,"; rustls-platform-verifier@0.7.1:src/verification/mod.rs:45 — "f.write_str("certificate had invalid extensions")"; crates/mu-core/src/tls.rs:669 — "is_fallback_cause(&unnamed("an untrusted root")),"; crates/mu-core/src/tls.rs:682 — "(true, true)" |  | 6 |
| A system with no roots refuses each TLS world | MET | crates/mu-core/src/tls.rs:182 — ".map_err(\|error\| io::Error::other(CertificateRefused(format!("{key}: {error}"))))?;"; crates/mu-server/src/host.rs:60 — "tracing::warn!("{error}: each TLS world refuses its connect");"; crates/mu-core/tests/tls.rs:323 — ""{}: the roots of the system did not load: none"," |  | 6 |
| A certificate of version 1 is refused | MET | crates/mu-core/src/tls.rs:295 — "Err(error) if is_version_1(&error) => self.refuse(VERSION_1),"; crates/mu-core/src/tls.rs:456 — "error if is_version_1(error) => VERSION_1.to_owned(),"; crates/mu-core/tests/tls.rs:295 — "assert!(text.contains("X.509 version 1"), "{text}");"; crates/mu-core/tests/tls.rs:300 — "let text = version_1_refusal(Arc::new(AcceptsEach)).await;" |  | 6 |
| A pin has the form of a fingerprint | MET | crates/mu-core/src/world/check.rs:185 — "&& let Err(error) = pin.parse::<Fingerprint>()"; crates/mu-core/src/world/check.rs:187 — "return fail("tls.pin", &error.to_string());"; crates/mu-cli/tests/world_config.rs:441 — "fails_naming(&config.list(), &["games/alpha.toml", "tls.pin"]);"; crates/mu-cli/tests/support/mod.rs:191 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An unknown field | crates/mu-cli/tests/world_config.rs: unknown_field | covered | pass | 6 |
| A port out of range | crates/mu-cli/tests/world_config.rs: port_out_of_range | covered | pass | 6 |
| A template with no password | crates/mu-cli/tests/world_config.rs: template_with_no_password | covered | pass | 6 |
| The case of a character set | crates/mu-cli/tests/world_config.rs: charset_case | covered | pass | 6 |
| A character set that the engine cannot read | crates/mu-cli/tests/world_config.rs: charset_the_engine_cannot_read | covered | pass | 6 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 6 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 6 |
| A plugin sets a field of the connection | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_connection | covered | pass | 6 |
| A plugin sets a preference | crates/mu-core/tests/world_config.rs: plugin_can_set_a_preference | covered | pass | 6 |
| A pin with no enabled | crates/mu-core/tests/world_config.rs: pin_turns_tls_on | covered | pass | 6 |
| A pin with TLS off | crates/mu-core/tests/world_config.rs: pin_with_tls_off | covered | pass | 6 |
| The game closes the connection | crates/mu-cli/tests/connection.rs: game_close_reconnects | covered | pass | 6 |
| The player disconnects | crates/mu-cli/tests/connection.rs: player_disconnect_does_not_reconnect | covered | pass | 6 |
| Reconnect off | crates/mu-cli/tests/connection.rs: reconnect_off_stays_disconnected | covered | pass | 6 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | covered | pass | 6 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 6 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 6 |
| A new game with TLS off | crates/mu-cli/tests/world_edit.rs: a_new_game_with_tls_off | covered | pass | 6 |
| A second character on a game | crates/mu-cli/tests/world_edit.rs: a_second_character_on_a_game | covered | pass | 6 |
| A game flag with the same value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_the_same_value | covered | pass | 6 |
| A game flag with another value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_another_value | covered | pass | 6 |
| A type flag with another value | crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_value | covered | pass | 6 |
| A flag that equals a value from a type | crates/mu-cli/tests/world_edit.rs: a_flag_that_equals_a_value_from_a_type | covered | pass | 6 |
| Two worlds connect | crates/mu-cli/tests/worlds.rs: two_worlds_connect | covered | pass | 6 |
| A configured world waits | crates/mu-cli/tests/worlds.rs: configured_world_waits | covered | pass | 6 |
| A configured world that connects at the start | crates/mu-cli/tests/worlds.rs: autoconnect_world_connects_at_start | covered | pass | 6 |
| A configured world connects on request | crates/mu-cli/tests/worlds.rs: configured_world_connects_on_request | covered | pass | 6 |
| A failed connect at the start | crates/mu-cli/tests/worlds.rs: failed_autoconnect_does_not_stop_start | covered | pass | 6 |
| A TLS world connects | crates/mu-cli/tests/tls.rs: tls_world_connects | covered | pass | 6 |
| A handshake that does not end | crates/mu-cli/tests/tls.rs: handshake_that_does_not_end | covered | pass | 6 |
| A game with only TLS 1.1 | crates/mu-cli/tests/tls.rs: game_with_only_tls_1_1 | covered | pass | 6 |
| A DNS name | crates/mu-cli/tests/tls.rs: dns_name_is_sent | covered | pass | 6 |
| An IP address | crates/mu-cli/tests/tls.rs: ip_address_sends_no_name | covered | pass | 6 |
| A game that offers X25519MLKEM768 | crates/mu-cli/tests/tls.rs: prefers_x25519mlkem768 | covered | pass | 6 |
| A game that offers only X25519 | crates/mu-cli/tests/tls.rs: falls_back_to_x25519 | covered | pass | 6 |
| A certificate of a trusted authority | crates/mu-core/tests/tls.rs: trusted_authority_with_no_pin_connects | covered | pass | 6 |
| A self-signed certificate with no pin | crates/mu-cli/tests/tls.rs: self_signed_with_no_pin_shows_the_line | covered | pass | 6 |
| The form of the fingerprint | crates/mu-cli/tests/tls.rs: the_line_has_the_form_of_openssl; crates/mu-core/src/tls.rs: tests::fingerprint_form | covered | pass | 6 |
| An expired self-signed certificate | crates/mu-cli/tests/tls.rs: expired_self_signed_with_a_pin | covered | pass | 6 |
| A pin in lower case | crates/mu-cli/tests/tls.rs: pin_in_lower_case | covered | pass | 6 |
| A pin in the game file | crates/mu-cli/tests/tls.rs: pin_in_the_game_file | covered | pass | 6 |
| A changed certificate | crates/mu-cli/tests/tls.rs: changed_certificate_is_refused | covered | pass | 6 |
| A trusted certificate that is not the pinned one | crates/mu-core/tests/tls.rs: trusted_certificate_with_another_pin_is_refused | covered | pass | 6 |
| A pinned certificate with a broken name constraint | crates/mu-core/tests/tls.rs: broken_name_constraint_is_refused | covered | pass | 6 |
| A certificate for another name | crates/mu-cli/tests/tls.rs: certificate_for_another_name | covered | pass | 6 |
| A certificate for another name with no pin | crates/mu-cli/tests/tls.rs: another_name_with_no_pin_shows_no_line | covered | pass | 6 |
| A certificate with only a common name | crates/mu-cli/tests/tls.rs: common_name_only | covered | pass | 6 |
| A common name for another host | crates/mu-cli/tests/tls.rs: common_name_for_another_host | covered | pass | 6 |
| A common name that a subject alternative name hides | crates/mu-cli/tests/tls.rs: common_name_hidden_by_san | covered | pass | 6 |
| No reconnect after a refusal | crates/mu-cli/tests/tls.rs: no_reconnect_after_refusal | covered | pass | 6 |
| A revoked certificate | crates/mu-core/tests/tls.rs: revoked_certificate_is_refused | covered | pass | 6 |
| A pinned certificate that is revoked and expired | crates/mu-core/tests/tls.rs: revoked_and_expired_is_refused | covered | pass | 6 |
| An error with no name | crates/mu-core/src/tls.rs: tests::unnamed_error_falls_back_only_on_apple | covered | pass | 6 |
| A wrong key purpose | crates/mu-core/src/tls.rs: tests::wrong_key_purpose_falls_back | covered | pass | 6 |
| No roots | crates/mu-core/tests/tls.rs: no_roots_is_refused | covered | pass | 6 |
| A version 1 certificate that the roots reject | crates/mu-core/tests/tls.rs: version_1_certificate_is_refused | covered | pass | 6 |
| A version 1 certificate that the roots accept | crates/mu-core/tests/tls.rs: version_1_certificate_past_the_roots_is_refused | covered | pass | 6 |
| A short pin | crates/mu-cli/tests/world_config.rs: a_short_pin | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `gh run list --branch feat/tls --limit 1`
- exit 0: `cargo tree -e features -i rustls --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked`
- exit 0: `cargo deny check licenses`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked -E 'test(/ring/)'`
- exit 0: `cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::fingerprint_form)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-core --test world_config --locked -E 'test(/pin|tls/)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_cannot_set_the_connection)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked`
- exit 0: `openspec validate tls --strict`
- exit 0: `cargo nextest run -p mu-fake-server --locked -E 'test(=scripted::tests::listen_tls_records_the_handshake)'`
- exit 0: `cargo build -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/^trusted_/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/^(revoked_|broken_)/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/pin_never_skips|self_signed_authority/)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=refused_certificate_starts_no_wait)'`
- exit 0: `bash -c '! rg -q TlsNotSupported crates'`
- exit 0: `bash -c '! rg -q "certificates.toml|CertificatePins|FilePins" crates'`
- exit 0: `git diff --quiet origin/main -- crates/mu-proto`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/^(tls_world_connects|handshake_that_does_not_end|game_with_only_tls_1_1|dns_name_is_sent|ip_address_sends_no_name|prefers_x25519mlkem768|falls_back_to_x25519)$/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/^(self_signed_with_no_pin_shows_the_line|the_line_has_the_form_of_openssl)$/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/with_a_pin|lower_case|game_file|changed_certificate/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/another_name|common_name|another_host|hidden_by_san/)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(/^pin_(turns|with)/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/falls_back/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=no_roots_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/^version_1_/)'`
- exit 0: `bash -c '! rg -q "certificates\.toml|forget-certificate|ForgetCertificate|Pin::Roots" crates docs architecture'`
- exit 0: `bash -c '! rg -q "fn listen_tls_on|pub fn chain|pub async fn world\\(&self, id" crates'`
- exit 0: `mise run docs:check`
- exit 0: `bash -c '! rg -q "cannot connect yet" docs/src/content/docs'`
- exit 0: `mise run docs:check`
- exit 0: `mise run check`
- exit 0: `openspec validate tls --strict`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=game_close_reconnects)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=player_disconnect_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=reconnect_off_stays_disconnected)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=another_name_with_no_pin_shows_no_line)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=certificate_for_another_name)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=changed_certificate_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_for_another_host)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_hidden_by_san)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_only)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=dns_name_is_sent)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=expired_self_signed_with_a_pin)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=falls_back_to_x25519)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=game_with_only_tls_1_1)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=handshake_that_does_not_end)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=ip_address_sends_no_name)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=no_reconnect_after_refusal)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=pin_in_lower_case)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=pin_in_the_game_file)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=prefers_x25519mlkem768)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=self_signed_with_no_pin_shows_the_line)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=the_line_has_the_form_of_openssl)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=tls_world_connects)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_short_pin)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=charset_case)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=charset_the_engine_cannot_read)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=port_out_of_range)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=template_with_no_password)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_field)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=unknown_mode)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_flag_that_equals_a_value_from_a_type)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_game_flag_with_the_same_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_new_game_with_tls_off)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_second_character_on_a_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_type_flag_with_another_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_on_a_new_game)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=a_world_with_no_login)'`
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(=the_new_world_joins_the_list)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=autoconnect_world_connects_at_start)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=configured_world_connects_on_request)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=configured_world_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=failed_autoconnect_does_not_stop_start)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=two_worlds_connect)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=broken_name_constraint_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=no_roots_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=revoked_and_expired_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=revoked_certificate_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_authority_with_no_pin_connects)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_certificate_with_another_pin_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=version_1_certificate_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=version_1_certificate_past_the_roots_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=pin_turns_tls_on)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=pin_with_tls_off)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_can_set_a_preference)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=plugin_cannot_set_the_connection)'`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked -E 'test(=tls_fields_have_their_own_sources)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::fingerprint_form)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::unnamed_error_falls_back_only_on_apple)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::wrong_key_purpose_falls_back)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_from_the_game_and_tls_from_the_global_layer)'`

## Dropped

None.

## Lens notes

- verify: No test asserts the warning that resolve.rs logs when a pin turns TLS on (tracing::warn! at crates/mu-core/src/world/resolve.rs:216). No scenario names the warning in a THEN, so the grade of 'A pin turns TLS on' does not rest on it.
- verify: unlisted-edge: global.toml sets tls.enabled = false, a game sets tls.enabled = true, and the character sets tls.pin. resolve.rs errors only on the merged value, so this resolves with TLS on and no error. The requirement text says a layer that sets tls.enabled = false beside a pin is an error; the scenario and the proposal (a pin never goes with plain TCP) read as the merged value, so this is a note, not a finding.
- verify: Prior row R-22 (no test of mu world show for the [tls] lines) is closed at head: pin_from_the_game_and_tls_from_the_global_layer runs mu world show and asserts both source comments, and verification run 98 passed it.
- verify: The new clause of the requirement, no reconnect after a refused certificate, holds at head: TlsTransport maps a verifier refusal to io::Error::other(CertificateRefused), Session::on_connect downcasts it to Cause::Refused, and Cause::reconnects returns false for Refused. refused_certificate_starts_no_wait (mu-core, paused clock, backoff 5, 120 s advance, asserts 1 connect and one disconnect text) and no_reconnect_after_refusal (mu-cli, asserts game.accepted() == 1) both passed in the recorded runs.
- verify: Decision D6 holds at head: Cause::Refused has end value connect_failed, is_error true and reconnects false, and cause_map in crates/mu-core/src/connection.rs pins all three.
- verify: a_world_on_a_new_game checks the line 'enabled = true # games/alpha.toml' with contains and not under the [tls] heading. tls.enabled is the only path of FIELD_PATHS (crates/mu-core/src/world/resolve.rs:27) whose key is 'enabled', so the check is equal to one under [tls].
- verify: No test runs `mu world add` on an existing game with a --tls value that differs from the resolved tls.enabled. The code refuses it with the field tls.enabled (crates/mu-server/src/store/worlds.rs:568-571). No scenario names this case, so the grade does not depend on it.
- verify: failed_autoconnect_does_not_stop_start points alpha/aria at mux.example.org:4201. If the read of the login variable did not fail, the world would be connecting or, under the default backoff, reconnecting at the ListWorlds call, so the assertion of disconnected can fail for the reason the scenario names.
- verify: No test of crates/mu-cli/tests or crates/mu-server/tests expects a TLS world to be refused: the TLS test of crates/mu-cli/tests/connection.rs was removed, and crates/mu-server/tests holds no TLS case.
- verify: wrong_key_purpose_falls_back feeds the production constant WRONG_KEY_PURPOSE as the error text. At the pinned rustls-platform-verifier 0.7.1 the EkuError text matches (src/verification/mod.rs:45), but a later version that changes the text would leave the test green while Linux stops falling back for a wrong key purpose.
- verify: the_line_has_the_form_of_openssl checks the value of the pin against pin_of, which calls Fingerprint::of, the helper the production refusal uses. The tie of that helper to the openssl value rests on the unit test fingerprint_form and the fixture game.fingerprint.
- verify: Decisions D1, D3, D4, D6, D7, D8 (rustls features aws_lc_rs and prefer-post-quantum) and D9 match the code at head. No decision drift found for the requirements of this batch.
- verify: Every row of prior.json is closed (resolved); none is raised again in this batch.
- verify: All 98 verification runs exited 0, including each test named in the matrix.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A decision page in the documentation records the trust model and the crypto provider."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The What Changes item for the decision page has no requirement in any delta spec. Only task 7.3 produces it. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The TLS transport wraps the TCP connect"],"The default key exchange groups of that provider put `X25519MLKEM768` first."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D1 says the default groups of the aws-lc-rs provider put X25519MLKEM768 first. That order needs the rustls default feature prefer-post-quantum, which the workspace's default-features = false drops and D9 does not add, so the client sends only an X25519 key share. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/decisions/telemetry.md",55] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D9 and task 1.6 treat the move to aws-lc-rs as a feature swap. The telemetry decision page that task 1.6 edits says ring was chosen because the aws-lc-sys license is outside deny.toml. No decision or task changes deny.toml, and `mise run check` runs cargo deny. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: A refused certificate is its own failure"],"That is the path of a failed read of the secret today."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D6 says a refused certificate takes the path of a failed secret read. At head that read fails inside connect() before any down() or disconnect event. A refused handshake arrives in on_connect, where Cause::ConnectFailed reconnects. D6 names no Cause and no mu.connection.end value, and the telemetry spec fixes that value set. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q2: The workspace uses the `ring` crypto provider. `ring` has no post-quantum key exchange, and `aws-lc-rs` prefers `X25519MLKEM768`. Which provider?"],"`aws-lc-rs` for the whole workspace, telemetry included."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | Clarify Q2 asks for aws-lc-rs across the whole workspace. D9 moves only rustls, tonic and opentelemetry-otlp. It leaves rcgen on its default ring feature, and with it rcgen turns on x509-parser's verify, which pulls ring. D10 then spreads rcgen to more test crates, and the cargo-metadata test of I6 can find ring. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"Its atomic write follows the writes of `crates/mu-server/src/store.rs`."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  | severity? blocker 0.64 | The Reuse section says the atomic write of FilePins follows the writes of store.rs. store.rs has no temporary file or rename. The atomic write is write_whole in crates/mu-server/src/write.rs, which syncs the file before the rename. A new copy can skip the sync and lose the crash promise of D5. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-cli/tests/support/mod.rs",35] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The mu-cli TLS tests start mu server with the test environment, which sets no XDG_DATA_HOME, so each pin lands in the real data directory of the developer. A port that a later run reuses with a new rcgen certificate then gets a changed-certificate refusal. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: The pins live in one file"],"IF `XDG_DATA_HOME` is not set, empty or relative, THEN the directory SHALL be `mu` under `~/.local/share`."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The requirement names the edges of XDG_DATA_HOME that is empty or relative, and task 5.6 tests only an absolute XDG_DATA_HOME. A pins path built apart from xdg_base would pass the planned tests and write to a relative directory. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The store of the pins is a trait"],"It reuses the data directory that `crates/mu-cli/src/journal.rs` already resolves for `journal.db`, and passes the path to `HostBuilder::certificates`."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D5 derives the pins directory from the directory that journal.rs resolves for journal.db, but that resolution gives no directory for --journal-kind memory and another directory for --journal-file. The spec puts the pins under XDG_DATA_HOME in every case, and no task tests either journal choice. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One verifier with a fallback to a pin"],"The signature of the handshake always goes through `rustls::crypto::verify_tls12_signature` and `verify_tls13_signature` with the algorithms of the provider."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | I1 covers both TLS versions, but task 4.5 names one signature check. rustls calls verify_tls12_signature and verify_tls13_signature apart, so a PinningVerifier that returns assertion() from the TLS 1.2 method passes the planned test. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["path","Cargo.lock",2969] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | rcgen 0.14.10 with default features depends on ring, and it stays a dev-dependency of mu-cli after task 1.3. The planned I6 test names no rule for dev edges. A test that counts any ring in the resolve fails after 1.3. A test that drops every non-normal edge misses ring that reaches mu through mu-fake-server, a normal dependency of mu-cli that gains TLS in task 1.5. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: The store never writes over a file that it cannot parse."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | I3 holds only on the syntax error `not toml [`. A file that is valid TOML but has the wrong shape, such as `pins = 1` or a pin that is not a string, is not tested. A lenient read (serde default, or skip of bad entries) would treat it as empty and write over it with the planned tests green. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The TLS transport"],"Make sure that each test fails with the fallback turned into a plain accept."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | Task 4.4 proves its tests by turning the fallback into a plain accept, but none of its three tests reaches the fallback. A trusted certificate passes the base and a revoked one is refused before the fallback, so the named mutation leaves all three green. The THEN 'no pin' needs the mutation that skips the roots. |
| R-14 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The name check of the fallback"],"Otherwise the common name must equal the host, with no regard to ASCII case and with no wildcard."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The common-name rule is an equality with one tested side for a DNS host: common_name_only expects a connect. No test refuses a certificate with no SAN whose CN differs from a DNS host. Task 5.3's mutation also cannot fail common_name_only, which expects a connect with the name check removed. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The store of the pins is a trait"],"It writes a temporary file in the same directory and renames it over the old one."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | FilePins writes its own temp-file-and-rename, and the Reuse row points at store.rs, which has no such write. The helper write_whole in mu-server/src/write.rs already does it, with fsync and kept permissions. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"TLS for game connections with `tokio-rustls`, behind the transport seam. A world with `tls = true` then connects. No contract changes."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  | severity? should-fix 0.84 | The goal asks for TLS behind the transport seam with no contract changes, and the proposal says the existing Transport trait. D2 changes the return type of Transport::connect, a seam by the project's rules. The proposal's deviation section records only ForgetCertificate. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["dependency",["rustls-webpki@0.103.17","src/verify_cert.rs"],75] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | webpki checks the validity dates of the end certificate before the trust anchor and before the CRL. A certificate that is both revoked and expired therefore reports Expired, a fallback cause, and gets pinned. No scenario covers this, and Not covered does not list it. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","3. The store of the pins"],"The contract covers a pin, a read, a forget, a forget with no pin, and two `host:port` keys that stay apart."] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The pins contract is an invariant over unbounded keys and fingerprints (round trip of pin then pin_of, idempotent forget, keys that stay apart, Fingerprint text round trip), and task 3.1 plans five fixed cases only. |
| R-19 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-cli/src/journal.rs",82] | resolved | resolved in round 3 from fixed 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The Reuse row for the data directory names journal.rs, but the only resolver there, default_journal, hard-codes the file name journal.db. A second path for certificates.toml would copy the XDG_DATA_HOME then HOME logic. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Review and integration"],"- [ ] 8.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed 9dbd5201257c012f392c2907770fb12d4d364998 | 3 |  |  | Task 8.2 is not done. Its step is a suite review of the branch, not this review or the archive, so it is not the exception for an open review task. |
| R-21 | 3 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: The roots of the system come first"],"IF the store cannot keep the mark, THEN the connect SHALL go on, and the world SHALL record a line that names the `host:port` and the error."] | resolved | resolved in round 4 from fixed fd6b122226f1ceafb999ce2a3642075913be9369 | 3 |  |  | When the roots accept a certificate and the store of the pins cannot be read, the verifier accepts with no mark and the world records no line. The requirement says that a store that cannot keep the mark gives a line that names the host:port and the error, and the test trusted_certificate_with_broken_store asserts that no line comes. |
| R-22 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The tables and arrays of a layer"] | resolved | resolved in round 5 from fixed 90a3d6f6ccf9f58bd5c1c64f273f4b33fe005a09 | 4 |  |  | the requirement 'The tables and arrays of a layer' is PARTIAL: The code at head produces both scenarios: TlsFields denies unknown fields, resolve merges tls.enabled and tls.pin apart with their own sources, and render prints each under [tls] with its source. But the scenario A pin from the game and TLS from the global layer has no test of its THEN. Its only test, tls_fields_have_their_own_sources, sets the pin in the character, calls resolve() and compares the sources map. No test runs mu world show and reads the enabled and pin lines under [tls], and no test of show reads the [tls] table at all. Fix: add a mu-cli test in crates/mu-cli/tests/world_config.rs that writes the pin in games/alpha.toml and tls.enabled in global.toml, runs Config::show, and asserts lines_under(text, "tls") holds enabled = true # global.toml and the pin line ending in # games/alpha.toml. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 33fdf5bc1ac99bcce0dd9a51545ea0a05a64e3e5 |
| Cargo.toml | aa4ac7c1a363fa33f6236b8647b8b82934c9125e |
| crates/mu-cli/Cargo.toml | 1189bfc605d2bb2d579fb401a2a2dfbd75b77172 |
| crates/mu-cli/src/server.rs | 8ef2a60c309b9b0edb73ad45419e6aaaeacb56be |
| crates/mu-cli/src/telemetry/pipeline.rs | 08a38118a7fcd44191804b80aed10a9cef81d5dc |
| crates/mu-cli/src/world.rs | c8bd0fcb146a2a452ef43f0aba1093518f1f51e9 |
| crates/mu-cli/tests/connection.rs | dc0614a84359e54752086416afe517113c846178 |
| crates/mu-cli/tests/support/collector.rs | 586834ef037dcfd882ebbea627af5085dd38bce0 |
| crates/mu-cli/tests/tls.rs | 5be5f81f7392bd6ac5dceb11b9c673750f1f5f27 |
| crates/mu-cli/tests/workspace_boundary.rs | 9dfab547f8d7cc087ae023ceddb96a56e5c5e90c |
| crates/mu-cli/tests/world_config.rs | cdd3a7fb08ab32d9689d94c988b7892b4474391b |
| crates/mu-cli/tests/world_edit.rs | 4e0722e7e7e66bc1dc7fa7079f00f924548220f8 |
| crates/mu-cli/tests/worlds.rs | faec3f98d54f61f254a9ea663126f9d1dc3ab2cf |
| crates/mu-core/Cargo.toml | 23bc6f2d9d9bf6ed5fa420b01564a0ce2d3aa6ad |
| crates/mu-core/src/connection.rs | 44427d00a79a449fa424bcb84c23ad4dc88893a8 |
| crates/mu-core/src/error.rs | 9c88e70d56a276b487f895abbe5b006c8aa6e8b9 |
| crates/mu-core/src/lib.rs | ad41f9042f8600ed62c45b2c81df59a122a757a1 |
| crates/mu-core/src/portal.rs | 9046e8bc4ba511e5330c7eda7a417c7b4ace0926 |
| crates/mu-core/src/session.rs | a0fc5aa7a5fc7f48e430e0c901c0ae6fb64acc90 |
| crates/mu-core/src/tls.rs | b882d99cf0e6c865bf5fbe5237d1d7b0558f5ab2 |
| crates/mu-core/src/transport.rs | aee7f429c6f78ab5467f263b0b11bee3560a3e73 |
| crates/mu-core/src/world/check.rs | 0ea359e21fe3a99708b727b27fbf869c0d0cc891 |
| crates/mu-core/src/world/layer.rs | fc4158d844a8e6d46abe40e1c3ad541d47fe3779 |
| crates/mu-core/src/world/mod.rs | f6534dec1ba9bf3bb015218d8fed2c43a7ac2ec2 |
| crates/mu-core/src/world/new_files.rs | 2e113195c39c5dee26099895a62cc757f0ec6af2 |
| crates/mu-core/src/world/resolve.rs | 395d4977d6d63bdcb0ced5bb6f625854e1265910 |
| crates/mu-core/tests/connection.rs | 8406161d8569dbcca5585e93cfef1cdf11a64e76 |
| crates/mu-core/tests/fixtures/tls/game-v1.key.pem | aa3d5be9df4681bb20d91e511e48ca1cf4ac8199 |
| crates/mu-core/tests/fixtures/tls/game-v1.pem | 9e51d50a6f682a53fe7b9c51af0c7be947440608 |
| crates/mu-core/tests/fixtures/tls/game.fingerprint | 9451ff8c5007534cc4c610f28038f089b7cd7049 |
| crates/mu-core/tests/fixtures/tls/game.pem | cb28623770014e88e21e96b820dede688fa86d16 |
| crates/mu-core/tests/tls.rs | 1f08e246770ccf4090afd37c1c413841b98f43c1 |
| crates/mu-core/tests/world_config.rs | cb6ab1aff5d0bba0f7867f6d427405b955a44f80 |
| crates/mu-fake-server/Cargo.toml | b0ca55741b336f113bd734ffab207dbfc5bca90a |
| crates/mu-fake-server/src/certificates.rs | 26bc1a4013cb44ca4f64aeab6a77dd3787dfb4fd |
| crates/mu-fake-server/src/lib.rs | 33a805b296d0fa7a9d1d97a59b0095c48cb120df |
| crates/mu-fake-server/src/scripted.rs | 345cc485f326ccc3a67396b4cdebd1e668fce60d |
| crates/mu-server/src/convert.rs | 54691f80ff8f5c2b5182eace3042dccf193e5b25 |
| crates/mu-server/src/host.rs | f6b3f52b42d1d38f0c6df1f67b53a7a10f870e2b |
| crates/mu-server/src/store/worlds.rs | 4a95eb57d136024de45419c43ec32398c52d0a3e |
| crates/mu-server/tests/host.rs | 1dbe42b5ab422128df572eb65efb87c318699133 |
| docs/src/content/docs/decisions/telemetry.md | 27584890ed08ce92c3776a57cd60f97a08f319c7 |
| docs/src/content/docs/decisions/tls.md | 07216f3e6b316749aef088837d4ff7281dd9f5ae |
| docs/src/content/docs/guides/configuration.md | 7f2f5cad723dee1d7f22370b0416acc5275f7262 |
| docs/src/content/docs/guides/first-run.md | bb571bdd80cdb526938cd0968b6d55dd122ec71b |
| docs/src/content/docs/index.md | 57333b45c8e51b5b7de025155eff52ce2c1776bc |
| openspec/changes/tls/.openspec.yaml | e1dcea229f481e63b374424422816146030999db |
| openspec/changes/tls/clarify.md | fca60d788c9940df2c6daf1ea72e2663e9dc211f |
| openspec/changes/tls/design.md | e1d82811a90b110552b79aa64836224341348d44 |
| openspec/changes/tls/proposal.md | a9143e453a8c0f04357e3c9de1f573a22c24e6d0 |
| openspec/changes/tls/specs/world-config/spec.md | 3cfdafd4e35f902f0ee03cda054628bbf89de00a |
| openspec/changes/tls/specs/world-connection/spec.md | 0d681e4ff1fcb9eb0a2f14426712d77b99087356 |
| openspec/changes/tls/specs/world-editing/spec.md | c40df0a02b64d43a4db236eabe0036c3c8fb23fd |
| openspec/changes/tls/specs/world-sessions/spec.md | 9c57f7a782edc9e7f8d01dd706e89ce9c82f81ad |
| openspec/changes/tls/specs/world-tls/spec.md | 66c9c492f0bef1c7d7b77d78a283439c8ebae53b |
| openspec/changes/tls/tasks.md | sha256:70e084fdf18603c4900f8c34e0b66c2041e83c776971f851a21b9f387c7b04f6 |
| openspec/review.json | absent |

## Plan review (2026-12-06)

Verdict approve at head 71a1177d206a92e7fbad07b46adc1277c6d8c77f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
