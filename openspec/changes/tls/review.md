---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-06T21:00:40+00:00
head: 9652225755ec77e8bb28f94f4e027506e08c0ded
round: 4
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
| R-22 | verify | blocker | in-change | the requirement 'The tables and arrays of a layer' is PARTIAL: The code at head produces both scenarios: TlsFields denies unknown fields, resolve merges tls.enabled and tls.pin apart with their own sources, and render prints each under [tls] with its source. But the scenario A pin from the game and TLS from the global layer has no test of its THEN. Its only test, tls_fields_have_their_own_sources, sets the pin in the character, calls resolve() and compares the sources map. No test runs mu world show and reads the enabled and pin lines under [tls], and no test of show reads the [tls] table at all. Fix: add a mu-cli test in crates/mu-cli/tests/world_config.rs that writes the pin in games/alpha.toml and tls.enabled in global.toml, runs Config::show, and asserts lines_under(text, "tls") holds enabled = true # global.toml and the pin line ending in # games/alpha.toml. | review > requirement — "The tables and arrays of a layer" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each field is known | MET | crates/mu-core/src/world/layer.rs:201 — "pub(crate) struct LayerFile {"; crates/mu-core/src/world/layer.rs:206 — "tls: Option<TlsFields>,"; crates/mu-core/src/world/check.rs:176 — "if let Some(name) = &fields.charset"; crates/mu-core/src/world/check.rs:75 — "return Err(FieldError::new("login.template", "must hold {password}"));"; crates/mu-cli/tests/world_config.rs:435 — "fails_naming(&config.list(), &["games/alpha.toml", "hots"]);"; crates/mu-cli/tests/world_config.rs:447 — "fails_naming(&config.list(), &["games/alpha.toml", "port"]);"; crates/mu-cli/tests/world_config.rs:622 — "fails_naming(&config.list(), &["games/alpha.toml", "login.template"]);"; crates/mu-cli/tests/world_config.rs:463 — "succeeds(&config.list());"; crates/mu-cli/tests/world_config.rs:469 — "fails_naming(&config.list(), &["games/alpha.toml", "charset"]);"; crates/mu-cli/tests/support/mod.rs:191 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 4 |
| The tables and arrays of a layer | PARTIAL | crates/mu-core/src/world/layer.rs:155 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/resolve.rs:35 — ""tls.enabled","; crates/mu-cli/src/world.rs:307 — "let _ = writeln!(text, "{key} = {value} # {source}");"; crates/mu-cli/src/world.rs:332 — ""tls.pin" => world.tls.pin?.to_string().into(),"; crates/mu-core/tests/world_config.rs:119 — "(world.tls, source("tls.enabled"), source("tls.pin")),"; crates/mu-core/tests/world_config.rs:126 — "LayerOrigin::File("characters/alpha/aria.toml".to_owned()),"; crates/mu-cli/tests/world_config.rs:479 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" | The code at head produces both scenarios: TlsFields denies unknown fields, resolve merges tls.enabled and tls.pin apart with their own sources, and render prints each under [tls] with its source. But the scenario A pin from the game and TLS from the global layer has no test of its THEN. Its only test, tls_fields_have_their_own_sources, sets the pin in the character, calls resolve() and compares the sources map. No test runs mu world show and reads the enabled and pin lines under [tls], and no test of show reads the [tls] table at all. Fix: add a mu-cli test in crates/mu-cli/tests/world_config.rs that writes the pin in games/alpha.toml and tls.enabled in global.toml, runs Config::show, and asserts lines_under(text, "tls") holds enabled = true # global.toml and the pin line ending in # games/alpha.toml. | 4 |
| A shared plugin layer cannot set the connection | MET | crates/mu-core/src/world/check.rs:51 — "("tls.enabled", tls.enabled.is_some()),"; crates/mu-core/src/world/check.rs:52 — "("tls.pin", tls.pin.is_some()),"; crates/mu-core/src/world/check.rs:38 — ""a shared plugin cannot set the connection or the login","; crates/mu-core/tests/world_config.rs:220 — ""tls.pin","; crates/mu-core/tests/world_config.rs:256 — "error.contains("colors") && error.contains(field),"; crates/mu-core/tests/world_config.rs:270 — "assert_eq!(worlds[0].columns, 72);" |  | 4 |
| A pin turns TLS on | MET | crates/mu-core/src/world/resolve.rs:205 — "if pin.is_some() && !enabled {"; crates/mu-core/src/world/resolve.rs:213 — "format!("needs TLS, but {origin} sets tls.enabled = false"),"; crates/mu-core/src/world/resolve.rs:219 — "sources.insert("tls.enabled".to_owned(), origin);"; crates/mu-core/tests/world_config.rs:162 — "LayerOrigin::File("characters/alpha/aria.toml".to_owned())"; crates/mu-core/tests/world_config.rs:176 — "error.contains("tls.pin") && error.contains("global.toml")," |  | 4 |
| A world reconnects after a drop | MET | crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/session.rs:886 — "if !cause.reconnects() \|\| self.parts.stopped.load(Ordering::Acquire) {"; crates/mu-core/src/session.rs:1115 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-cli/tests/connection.rs:167 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;"; crates/mu-cli/tests/connection.rs:188 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/connection.rs:200 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-core/tests/connection.rs:641 — "(1, vec![format!("the connect failed: {REFUSAL}")])" |  | 4 |
| mu world add writes a new world | MET | crates/mu-core/src/world/new_files.rs:76 — "if let Some(enabled) = self.tls {"; crates/mu-core/src/world/new_files.rs:78 — "tls.insert("enabled".to_owned(), Value::Boolean(enabled));"; crates/mu-server/src/store/worlds.rs:461 — "let fields = NewGame::new(extends, request.host.clone(), request.port, request.tls)"; crates/mu-cli/tests/world_edit.rs:135 — ""enabled = true # games/alpha.toml","; crates/mu-cli/tests/world_edit.rs:160 — "read(dir.path(), "games/alpha.toml").contains("[tls]\\nenabled = false"),"; crates/mu-cli/tests/world_edit.rs:149 — "assert!(!show(dir.path(), "alpha/aria").contains("[login]"));" |  | 4 |
| An add reuses an existing game | MET | crates/mu-server/src/store/worlds.rs:568 — "if let Some(tls) = request.tls"; crates/mu-server/src/store/worlds.rs:571 — "return Err(differs("tls.enabled", &world.tls.enabled, &tls));"; crates/mu-server/src/store/worlds.rs:566 — "return Err(differs("port", &world.port, &port));"; crates/mu-cli/tests/world_edit.rs:269 — ".file("global.toml", "[tls]\\nenabled = true\\n")"; crates/mu-cli/tests/world_edit.rs:274 — "assert_eq!(read(dir.path(), "games/alpha.toml"), game);"; crates/mu-cli/tests/world_edit.rs:251 — "exits_naming(&output, 1, &["games/alpha.toml", "port"]);" |  | 4 |
| Worlds connect at the start or on request | MET | crates/mu-server/src/host.rs:84 — "let transport: Arc<dyn Transport> = if world.tls.enabled {"; crates/mu-core/src/session.rs:1006 — "if let Some(password) = self.read_secret()? {"; crates/mu-cli/tests/worlds.rs:350 — "// The secret variable is not set, so the connect at the start fails."; crates/mu-cli/tests/worlds.rs:375 — "[("alpha/aria", true, false), ("beta/bryn", false, true)]"; crates/mu-cli/tests/worlds.rs:333 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/worlds.rs:342 — "session.client.connect("alpha/aria").await.unwrap();" |  | 4 |
| A TLS world connects over TLS | MET | crates/mu-server/src/host.rs:84 — "let transport: Arc<dyn Transport> = if world.tls.enabled {"; crates/mu-core/src/tls.rs:197 — ".with_safe_default_protocol_versions()"; crates/mu-core/src/tls.rs:210 — "None => io::Error::new(error.kind(), format!("{key}: {error}")),"; crates/mu-cli/tests/tls.rs:96 — "connected(&mut session, "alpha/aria").await;"; crates/mu-cli/tests/tls.rs:140 — "assert_eq!(text, "the connect failed: it timed out after 10 seconds");"; crates/mu-cli/tests/tls.rs:158 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;" |  | 4 |
| The handshake names the host | MET | crates/mu-core/src/tls.rs:183 — "let server_name = ServerName::try_from(self.host.clone()).map_err(\|error\| {"; crates/mu-fake-server/src/scripted.rs:267 — "server_name: connection.server_name().map(str::to_owned),"; crates/mu-cli/tests/tls.rs:179 — "assert_eq!(names, [Some("localhost".to_owned())]);"; crates/mu-cli/tests/tls.rs:190 — "assert_eq!(names, [None]);" |  | 4 |
| The handshake prefers a post-quantum key exchange | MET | Cargo.toml:111 — ""prefer-post-quantum","; crates/mu-core/src/tls.rs:105 — "Arc::new(rustls::crypto::aws_lc_rs::default_provider())"; crates/mu-cli/tests/tls.rs:204 — "assert_eq!(groups, [Some(NamedGroup::X25519MLKEM768)]);"; crates/mu-cli/tests/tls.rs:218 — "assert_eq!(groups, [Some(NamedGroup::X25519)]);" |  | 4 |
| A world with no pin trusts the roots of the system | MET | crates/mu-server/src/host.rs:58 — "let roots = platform_verifier();"; crates/mu-core/src/tls.rs:486 — "return self.pinned(end_entity);"; crates/mu-core/src/tls.rs:274 — "return Ok(ServerCertVerified::assertion());"; crates/mu-core/tests/tls.rs:72 — "connect_and_read(&transport(&listening, roots(&authority, Vec::new()), None)).await;" |  | 4 |
| A certificate that the roots reject shows its fingerprint | MET | crates/mu-core/src/tls.rs:338 — "if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {"; crates/mu-core/src/tls.rs:55 — "write!(f, "{byte:02X}")?;"; crates/mu-cli/tests/tls.rs:249 — "text.starts_with(&format!("the connect failed: 127.0.0.1:{port}:")) && text.contains(&line),"; crates/mu-cli/tests/tls.rs:274 — "assert_eq!((form(pin), pin), (form(openssl), pin_of(&signed).as_str()));"; crates/mu-core/src/tls.rs:616 — "assert_eq!(Fingerprint::of(&der).to_string(), expected);" |  | 4 |
| A pinned world trusts only the pinned certificate | MET | crates/mu-core/src/tls.rs:277 — "if fingerprint == pin {"; crates/mu-core/src/tls.rs:342 — "return self.pinned(end_entity);"; crates/mu-core/src/world/check.rs:185 — "&& let Err(error) = pin.parse::<Fingerprint>()"; crates/mu-core/tests/tls.rs:90 — ""the connect failed: {}: the certificate is not the pinned one: the pin is SHA-256 \\"; crates/mu-cli/tests/tls.rs:327 — "text.contains(&pin_of(&old)) && text.contains(&pin_of(&new)),"; crates/mu-cli/tests/tls.rs:319 — "connected(&mut session, "alpha/ash").await;"; crates/mu-core/tests/tls.rs:166 — ""the connect failed: {}: the certificate is refused:"," |  | 4 |
| The name of a certificate matches the host | MET | crates/mu-core/src/tls.rs:562 — ".is_ok_and(\|cert\| cert.verify_is_valid_for_subject_name(server_name).is_ok())"; crates/mu-core/src/tls.rs:564 — "common.iter().any(\|name\| name.eq_ignore_ascii_case(host))"; crates/mu-cli/tests/tls.rs:336 — "assert!(text.contains("other.example.org"), "{text}");"; crates/mu-cli/tests/tls.rs:344 — "text.contains("other.example.org") && !text.contains("pin = "),"; crates/mu-cli/tests/tls.rs:352 — "refused_on("localhost", &signed, Some(&pin_of(&signed))).await;" |  | 4 |
| A refused certificate ends the connect | MET | crates/mu-core/src/session.rs:1115 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/tls.rs:492 — "Some(Err(inside)) if !is_date_error(&inside) => error = inside,"; crates/mu-cli/tests/tls.rs:397 — "assert_eq!(game.accepted(), 1);"; crates/mu-core/tests/tls.rs:120 — ""the connect failed: {}: the certificate is revoked","; crates/mu-core/tests/connection.rs:641 — "(1, vec![format!("the connect failed: {REFUSAL}")])" |  | 4 |
| Only macOS errors with no name are fallback causes | MET | crates/mu-core/src/tls.rs:378 — "None => cfg!(target_vendor = "apple") \|\| other.0.to_string() == WRONG_KEY_PURPOSE,"; rustls-platform-verifier@0.7.1:src/verification/mod.rs:45 — "f.write_str("certificate had invalid extensions")"; crates/mu-core/src/tls.rs:669 — "cfg!(target_vendor = "apple")"; crates/mu-core/src/tls.rs:681 — "(true, true)" |  | 4 |
| A system with no roots refuses each TLS world | MET | crates/mu-core/src/tls.rs:182 — ".map_err(\|error\| io::Error::other(CertificateRefused(format!("{key}: {error}"))))?;"; crates/mu-server/src/host.rs:60 — "tracing::warn!("{error}: each TLS world refuses its connect");"; crates/mu-core/tests/tls.rs:316 — ""{}: the roots of the system did not load: none"," |  | 4 |
| A certificate of version 1 is refused | MET | crates/mu-core/src/tls.rs:295 — "Err(error) if is_version_1(&error) => self.refuse(VERSION_1),"; crates/mu-core/src/tls.rs:456 — "error if is_version_1(error) => VERSION_1.to_owned(),"; crates/mu-core/tests/tls.rs:288 — "assert!(text.contains("X.509 version 1"), "{text}");"; crates/mu-core/tests/tls.rs:293 — "let text = version_1_refusal(Arc::new(AcceptsEach)).await;" |  | 4 |
| A pin has the form of a fingerprint | MET | crates/mu-core/src/world/check.rs:187 — "return fail("tls.pin", &error.to_string());"; crates/mu-core/src/tls.rs:76 — "if pair.len() != 2 \|\| !pair.bytes().all(\|digit\| digit.is_ascii_hexdigit()) {"; crates/mu-cli/tests/world_config.rs:441 — "fails_naming(&config.list(), &["games/alpha.toml", "tls.pin"]);"; crates/mu-cli/tests/support/mod.rs:191 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An unknown field | crates/mu-cli/tests/world_config.rs: unknown_field | covered | pass | 4 |
| A port out of range | crates/mu-cli/tests/world_config.rs: port_out_of_range | covered | pass | 4 |
| A template with no password | crates/mu-cli/tests/world_config.rs: template_with_no_password | covered | pass | 4 |
| The case of a character set | crates/mu-cli/tests/world_config.rs: charset_case | covered | pass | 4 |
| A character set that the engine cannot read | crates/mu-cli/tests/world_config.rs: charset_the_engine_cannot_read | covered | pass | 4 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 4 |
| A pin from the game and TLS from the global layer | crates/mu-core/tests/world_config.rs: tls_fields_have_their_own_sources | partial | pass | 4 |
| A plugin sets a field of the connection | crates/mu-core/tests/world_config.rs: plugin_cannot_set_the_connection | covered | pass | 4 |
| A plugin sets a preference | crates/mu-core/tests/world_config.rs: plugin_can_set_a_preference | covered | pass | 4 |
| A pin with no enabled | crates/mu-core/tests/world_config.rs: pin_turns_tls_on | covered | pass | 4 |
| A pin with TLS off | crates/mu-core/tests/world_config.rs: pin_with_tls_off | covered | pass | 4 |
| The game closes the connection | crates/mu-cli/tests/connection.rs: game_close_reconnects | covered | pass | 4 |
| The player disconnects | crates/mu-cli/tests/connection.rs: player_disconnect_does_not_reconnect | covered | pass | 4 |
| Reconnect off | crates/mu-cli/tests/connection.rs: reconnect_off_stays_disconnected | covered | pass | 4 |
| A world on a new game | crates/mu-cli/tests/world_edit.rs: a_world_on_a_new_game | covered | pass | 4 |
| A world with no login | crates/mu-cli/tests/world_edit.rs: a_world_with_no_login | covered | pass | 4 |
| The new world joins the list | crates/mu-cli/tests/world_edit.rs: the_new_world_joins_the_list | covered | pass | 4 |
| A new game with TLS off | crates/mu-cli/tests/world_edit.rs: a_new_game_with_tls_off | covered | pass | 4 |
| A second character on a game | crates/mu-cli/tests/world_edit.rs: a_second_character_on_a_game | covered | pass | 4 |
| A game flag with the same value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_the_same_value | covered | pass | 4 |
| A game flag with another value | crates/mu-cli/tests/world_edit.rs: a_game_flag_with_another_value | covered | pass | 4 |
| A type flag with another value | crates/mu-cli/tests/world_edit.rs: a_type_flag_with_another_value | covered | pass | 4 |
| A flag that equals a value from a type | crates/mu-cli/tests/world_edit.rs: a_flag_that_equals_a_value_from_a_type | covered | pass | 4 |
| Two worlds connect | crates/mu-cli/tests/worlds.rs: two_worlds_connect | covered | pass | 4 |
| A configured world waits | crates/mu-cli/tests/worlds.rs: configured_world_waits | covered | pass | 4 |
| A configured world that connects at the start | crates/mu-cli/tests/worlds.rs: autoconnect_world_connects_at_start | covered | pass | 4 |
| A configured world connects on request | crates/mu-cli/tests/worlds.rs: configured_world_connects_on_request | covered | pass | 4 |
| A failed connect at the start | crates/mu-cli/tests/worlds.rs: failed_autoconnect_does_not_stop_start | covered | pass | 4 |
| A TLS world connects | crates/mu-cli/tests/tls.rs: tls_world_connects | covered | pass | 4 |
| A handshake that does not end | crates/mu-cli/tests/tls.rs: handshake_that_does_not_end | covered | pass | 4 |
| A game with only TLS 1.1 | crates/mu-cli/tests/tls.rs: game_with_only_tls_1_1 | covered | pass | 4 |
| A DNS name | crates/mu-cli/tests/tls.rs: dns_name_is_sent | covered | pass | 4 |
| An IP address | crates/mu-cli/tests/tls.rs: ip_address_sends_no_name | covered | pass | 4 |
| A game that offers X25519MLKEM768 | crates/mu-cli/tests/tls.rs: prefers_x25519mlkem768 | covered | pass | 4 |
| A game that offers only X25519 | crates/mu-cli/tests/tls.rs: falls_back_to_x25519 | covered | pass | 4 |
| A certificate of a trusted authority | crates/mu-core/tests/tls.rs: trusted_authority_with_no_pin_connects | covered | pass | 4 |
| A self-signed certificate with no pin | crates/mu-cli/tests/tls.rs: self_signed_with_no_pin_shows_the_line | covered | pass | 4 |
| The form of the fingerprint | crates/mu-cli/tests/tls.rs: the_line_has_the_form_of_openssl; crates/mu-core/src/tls.rs: tests::fingerprint_form | covered | pass | 4 |
| An expired self-signed certificate | crates/mu-cli/tests/tls.rs: expired_self_signed_with_a_pin | covered | pass | 4 |
| A pin in lower case | crates/mu-cli/tests/tls.rs: pin_in_lower_case | covered | pass | 4 |
| A pin in the game file | crates/mu-cli/tests/tls.rs: pin_in_the_game_file | covered | pass | 4 |
| A changed certificate | crates/mu-cli/tests/tls.rs: changed_certificate_is_refused | covered | pass | 4 |
| A trusted certificate that is not the pinned one | crates/mu-core/tests/tls.rs: trusted_certificate_with_another_pin_is_refused | covered | pass | 4 |
| A pinned certificate with a broken name constraint | crates/mu-core/tests/tls.rs: broken_name_constraint_is_refused | covered | pass | 4 |
| A certificate for another name | crates/mu-cli/tests/tls.rs: certificate_for_another_name | covered | pass | 4 |
| A certificate for another name with no pin | crates/mu-cli/tests/tls.rs: another_name_with_no_pin_shows_no_line | covered | pass | 4 |
| A certificate with only a common name | crates/mu-cli/tests/tls.rs: common_name_only | covered | pass | 4 |
| A common name for another host | crates/mu-cli/tests/tls.rs: common_name_for_another_host | covered | pass | 4 |
| A common name that a subject alternative name hides | crates/mu-cli/tests/tls.rs: common_name_hidden_by_san | covered | pass | 4 |
| No reconnect after a refusal | crates/mu-cli/tests/tls.rs: no_reconnect_after_refusal | covered | pass | 4 |
| A revoked certificate | crates/mu-core/tests/tls.rs: revoked_certificate_is_refused | covered | pass | 4 |
| A pinned certificate that is revoked and expired | crates/mu-core/tests/tls.rs: revoked_and_expired_is_refused | covered | pass | 4 |
| An error with no name | crates/mu-core/src/tls.rs: tests::unnamed_error_falls_back_only_on_apple | covered | pass | 4 |
| A wrong key purpose | crates/mu-core/src/tls.rs: tests::wrong_key_purpose_falls_back | covered | pass | 4 |
| No roots | crates/mu-core/tests/tls.rs: no_roots_is_refused | covered | pass | 4 |
| A version 1 certificate that the roots reject | crates/mu-core/tests/tls.rs: version_1_certificate_is_refused | covered | pass | 4 |
| A version 1 certificate that the roots accept | crates/mu-core/tests/tls.rs: version_1_certificate_past_the_roots_is_refused | covered | pass | 4 |
| A short pin | crates/mu-cli/tests/world_config.rs: a_short_pin | covered | pass | 4 |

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

## Dropped

None.

## Lens notes

- verify: Task 7.2 is open. Its only step is this review, so it is the exception and gets no open-task finding.
- verify: Prior row R-20 (fixed) named an open suite-review task. Task 7.1, the suite review at head, is done in apply.json, so the defect is gone and is not raised again.
- verify: The tests of Each field is known (unknown_field, port_out_of_range, template_with_no_password, charset_case, charset_the_engine_cannot_read, unknown_mode) are not named in verification-runs.txt. They ran in cargo nextest run -p mu-cli -p mu-server --locked and in mise run check, which both exited 0.
- verify: A pin turns TLS on says the server logs a warning. resolve.rs line 216 calls tracing::warn!, but no test asserts the warning. Neither scenario names it in its THEN, so the grade does not rest on it.
- verify: For The tables and arrays of a layer, a mu-cli test that writes global.toml with [tls] enabled = true and games/alpha.toml with [tls] pin, runs mu world show alpha/aria, and asserts the [tls] lines end with # global.toml and # games/alpha.toml would make the row covered.
- verify: The modified clause 'It SHALL NOT reconnect after a refused certificate' has no scenario of its own in this requirement. It holds at head: on_connect maps an io::Error whose inner error is CertificateRefused to Cause::Refused (crates/mu-core/src/session.rs:1113-1121), Cause::reconnects is false for Refused (crates/mu-core/src/connection.rs:83), and after_drop then rests in Disconnected (crates/mu-core/src/session.rs:886). refused_certificate_starts_no_wait (crates/mu-core/tests/connection.rs:621) asserts one connect and one disconnect text after 120 s on the paused clock, and no_reconnect_after_refusal (crates/mu-cli/tests/tls.rs:378) asserts the same end to end; runs 18 and 26 passed.
- verify: Handshake failures that are not a refusal still reconnect under backoff: handshake_that_does_not_end and game_with_only_tls_1_1 (crates/mu-cli/tests/tls.rs:141, 158) assert the state reconnecting.
- verify: The three scenario tests in crates/mu-cli/tests/connection.rs predate the change; the diff only removes the old TLS-refusal test there. The runs of cargo nextest run -p mu-cli -p mu-server passed.
- verify: Task 7.2 is open, and its only step is this review, so it gets no open-task finding.
- verify: a_world_on_a_new_game checks the line enabled = true # games/alpha.toml without the [tls] heading above it. tls.enabled is the only field path named enabled in FIELD_PATHS (crates/mu-cli/src/world.rs value_of), so the line can only come from the table tls.
- verify: Task 7.2 is the one open task. Its step is this review, so it gets no open-task finding.
- verify: Decision D2 for this batch holds: NewGame::text writes enabled in a table tls (crates/mu-core/src/world/new_files.rs:76-80), and check_game_flags compares --tls with world.tls.enabled (crates/mu-server/src/store/worlds.rs:568-572).
- verify: Task 7.2 is open, but its only step is this review, so it is the exception of Completeness and gets no open-task finding.
- verify: D7 holds at head: WorldRecipe::setup builds a TlsTransport for tls.enabled with the roots and the pin of the world, and PortalError::NoTransport replaces TlsNotSupported with a message that names the world.
- verify: The failed connect of the scenario comes from the secret read in Session::connect, which runs before the transport starts, so the world stays disconnected and never reaches mux.example.org.
- verify: Task 7.2 is open, and its only step is this review, so it is the exception of Completeness and gets no open-task finding.
- verify: unnamed_error_falls_back_only_on_apple compares with cfg!(target_vendor = "apple"). The recorded run on macOS proves only the macOS half of the scenario An error with no name. The half for other systems rests on the Linux job of CI.
- verify: wrong_key_purpose_falls_back builds its input from the production constant WRONG_KEY_PURPOSE, so a typo in the constant would not fail it. The constant matches the Display text of EkuError in rustls-platform-verifier 0.7.1 (src/verification/mod.rs line 45) at head.
- verify: handshakes() in crates/mu-cli/tests/tls.rs reads what the fake game recorded after the client's connect event. The game records the handshake in a spawned task after accept, so the read can race with that record. This is a risk of flakes, not a false pass.
- verify: trusted_authority_with_no_pin_connects asserts at the level of the transport (the read of hello), not the journal connect event that its scenario names. The other mu-core TLS tests go through the portal and the journal.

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
| R-22 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The tables and arrays of a layer"] | fixed | 90a3d6f6ccf9f58bd5c1c64f273f4b33fe005a09 | 4 |  |  | the requirement 'The tables and arrays of a layer' is PARTIAL: The code at head produces both scenarios: TlsFields denies unknown fields, resolve merges tls.enabled and tls.pin apart with their own sources, and render prints each under [tls] with its source. But the scenario A pin from the game and TLS from the global layer has no test of its THEN. Its only test, tls_fields_have_their_own_sources, sets the pin in the character, calls resolve() and compares the sources map. No test runs mu world show and reads the enabled and pin lines under [tls], and no test of show reads the [tls] table at all. Fix: add a mu-cli test in crates/mu-cli/tests/world_config.rs that writes the pin in games/alpha.toml and tls.enabled in global.toml, runs Config::show, and asserts lines_under(text, "tls") holds enabled = true # global.toml and the pin line ending in # games/alpha.toml. |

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
| crates/mu-cli/tests/world_config.rs | 3e2e601ecc809436adeeadaa058bb0565bcfca7d |
| crates/mu-cli/tests/world_edit.rs | 4e0722e7e7e66bc1dc7fa7079f00f924548220f8 |
| crates/mu-cli/tests/worlds.rs | faec3f98d54f61f254a9ea663126f9d1dc3ab2cf |
| crates/mu-core/Cargo.toml | 23bc6f2d9d9bf6ed5fa420b01564a0ce2d3aa6ad |
| crates/mu-core/src/connection.rs | 44427d00a79a449fa424bcb84c23ad4dc88893a8 |
| crates/mu-core/src/error.rs | 9c88e70d56a276b487f895abbe5b006c8aa6e8b9 |
| crates/mu-core/src/lib.rs | ad41f9042f8600ed62c45b2c81df59a122a757a1 |
| crates/mu-core/src/portal.rs | 9046e8bc4ba511e5330c7eda7a417c7b4ace0926 |
| crates/mu-core/src/session.rs | a0fc5aa7a5fc7f48e430e0c901c0ae6fb64acc90 |
| crates/mu-core/src/tls.rs | 746a66cd14dc3cfcbd4d68faf7d6d510188cb349 |
| crates/mu-core/src/transport.rs | aee7f429c6f78ab5467f263b0b11bee3560a3e73 |
| crates/mu-core/src/world/check.rs | 0ea359e21fe3a99708b727b27fbf869c0d0cc891 |
| crates/mu-core/src/world/layer.rs | fc4158d844a8e6d46abe40e1c3ad541d47fe3779 |
| crates/mu-core/src/world/mod.rs | f6534dec1ba9bf3bb015218d8fed2c43a7ac2ec2 |
| crates/mu-core/src/world/new_files.rs | 2e113195c39c5dee26099895a62cc757f0ec6af2 |
| crates/mu-core/src/world/resolve.rs | 395d4977d6d63bdcb0ced5bb6f625854e1265910 |
| crates/mu-core/tests/connection.rs | 8406161d8569dbcca5585e93cfef1cdf11a64e76 |
| crates/mu-core/tests/fixtures/tls/game-v1.der | 5cc33d2d6940df424346a69649a3ef5146591856 |
| crates/mu-core/tests/fixtures/tls/game-v1.key | 0e2fa8adcf8c4fdfe72ea4cb6cb3d419606562be |
| crates/mu-core/tests/fixtures/tls/game.der | 7d76d3563a001e3000ccc849d723038b201f1df7 |
| crates/mu-core/tests/fixtures/tls/game.fingerprint | 9451ff8c5007534cc4c610f28038f089b7cd7049 |
| crates/mu-core/tests/tls.rs | 53ce2d00afef6729baf4317c0a18001dd374ced6 |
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
| openspec/changes/tls/tasks.md | sha256:410d186e362cb2f2a9d62aaf55402bfaceec2d963e242ec928444241d3e3d8aa |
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
