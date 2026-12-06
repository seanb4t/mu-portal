---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-06T14:30:44+00:00
head: b8f01e928459a5f7449b3bc2019a027c148e4635
round: 3
next_id: 22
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
| R-20 | verify | blocker | in-change | Task 8.2 is not done. Its step is a suite review of the branch, not this review or the archive, so it is not the exception for an open review task. | tasks.md > 8. Review and integration — "- [ ] 8.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run `mise run check`, and tick task 8.2. |  |  | unmet-requirement |
| R-21 | verify | should-fix | in-change | When the roots accept a certificate and the store of the pins cannot be read, the verifier accepts with no mark and the world records no line. The requirement says that a store that cannot keep the mark gives a line that names the host:port and the error, and the test trusted_certificate_with_broken_store asserts that no line comes. | specs/world-tls/spec.md > Requirement: The roots of the system come first — "IF the store cannot keep the mark, THEN the connect SHALL go on, and the world SHALL record a line that names the `host:" | Choose one. Either give a trusted certificate whose store read failed a note that names the host:port and the PinsError, and change trusted_certificate_with_broken_store to expect that note. Or narrow the requirement to a failed write of the mark, so that it matches D3's "If the store cannot be read, the verifier records nothing." |  |  | unmet-requirement |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A world reconnects after a drop | MET | crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/session.rs:1119 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-core/src/session.rs:886 — "if !cause.reconnects() \|\| self.parts.stopped.load(Ordering::Acquire) {"; crates/mu-core/src/tls.rs:141 — "Some(refused) => io::Error::other(refused),"; crates/mu-core/tests/connection.rs:681 — "(1, vec![format!("the connect failed: {REFUSAL}")])"; crates/mu-cli/tests/connection.rs:167 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;"; crates/mu-cli/tests/connection.rs:188 — "assert_eq!(game.connects(), 1);"; crates/mu-cli/tests/connection.rs:200 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;" |  | 3 |
| Worlds connect at the start or on request | MET | crates/mu-core/src/session.rs:1006 — "if let Some(password) = self.read_secret()? {"; crates/mu-server/src/host.rs:96 — "let transport: Arc<dyn Transport> = if world.tls {"; crates/mu-cli/tests/worlds.rs:350 — "// The secret variable is not set, so the connect at the start fails."; crates/mu-cli/tests/worlds.rs:377 — "[("alpha/aria", true, false), ("beta/bryn", false, true)]"; crates/mu-cli/tests/worlds.rs:333 — "assert_eq!(game.connects(), 1);" |  | 3 |
| A TLS world connects over TLS | MET | crates/mu-core/src/tls.rs:133 — "let tcp = open_tcp(&self.host, self.port).await?;"; crates/mu-server/src/host.rs:97 — "Arc::new(TlsTransport::new("; crates/mu-cli/tests/tls.rs:161 — "session.line("alpha/aria", "You say, \\"hello\\"").await;"; crates/mu-cli/tests/tls.rs:203 — "assert_eq!(text, "the connect failed: it timed out after 10 seconds");"; crates/mu-cli/tests/tls.rs:220 — "assert!(text.starts_with("the connect failed:"), "{text}");" |  | 3 |
| The handshake names the host | MET | crates/mu-core/src/tls.rs:108 — "let server_name = ServerName::try_from(self.host.clone()).map_err(\|error\| {"; crates/mu-cli/tests/tls.rs:243 — "assert_eq!(names, [Some("localhost".to_owned())]);"; crates/mu-cli/tests/tls.rs:253 — "assert_eq!(names, [None]);" |  | 3 |
| The handshake prefers a post-quantum key exchange | MET | Cargo.toml:111 — ""prefer-post-quantum","; crates/mu-core/src/tls.rs:37 — "Arc::new(rustls::crypto::aws_lc_rs::default_provider())"; crates/mu-cli/tests/tls.rs:266 — "assert_eq!(groups, [Some(NamedGroup::X25519MLKEM768)]);"; crates/mu-cli/tests/tls.rs:279 — "assert_eq!(groups, [Some(NamedGroup::X25519)]);" |  | 3 |
| The roots of the system come first | MET | crates/mu-core/src/tls.rs:265 — "Ok(None \| Some(Pin::Fingerprint(_))) => self.decide(Decision::NewPin(Pin::Roots)),"; crates/mu-core/src/tls.rs:166 — ""could not record that the roots of the system trust {key}: {error}""; crates/mu-server/src/host.rs:64 — "roots: platform_verifier(),"; crates/mu-core/tests/tls.rs:115 — "(Vec::new(), Some(Pin::Roots))"; crates/mu-core/tests/tls.rs:128 — "assert_eq!(pins.pin_of(&key(&listening)).unwrap(), Some(Pin::Roots));"; crates/mu-core/tests/tls.rs:143 — ""could not record that the roots of the system trust {}: the pins file is read-only"," |  | 3 |
| A game that the roots trusted never falls back to a pin | MET | crates/mu-core/src/tls.rs:348 — "Ok(Some(Pin::Roots)) => self.refuse(format_args!("; crates/mu-core/src/tls.rs:349 — ""the roots of the system trusted the game before, and they refuse this \\"; crates/mu-core/tests/tls.rs:168 — ""the connect failed: {key}: the roots of the system trusted the game before, \\"; crates/mu-core/tests/tls.rs:172 — "Some(Pin::Roots)" |  | 3 |
| The name of a certificate matches the host | MET | crates/mu-core/src/tls.rs:341 — "if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {"; crates/mu-core/src/tls.rs:504 — "common.iter().any(\|name\| name.eq_ignore_ascii_case(host))"; crates/mu-cli/tests/tls.rs:298 — "assert!(text.contains("other.example.org"), "{text}");"; crates/mu-cli/tests/tls.rs:306 — "assert_eq!(pins, "");"; crates/mu-cli/tests/tls.rs:318 — "for common_name in ["localhost", "LOCALHOST"] {" |  | 3 |
| The first certificate of a game is pinned | MET | crates/mu-core/src/tls.rs:347 — "Ok(None) => self.decide(Decision::NewPin(Pin::Fingerprint(fingerprint))),"; crates/mu-core/src/tls.rs:431 — "Ok(()) => return self.fallback(end_entity, server_name, &error),"; crates/mu-cli/tests/tls.rs:372 — ".starts_with(&format!("pinned the certificate of 127.0.0.1:{port}")),"; crates/mu-cli/tests/tls.rs:392 — "assert_eq!(worlds, ["alpha/aria"]);" |  | 3 |
| A new pin shows as a line of the world | MET | crates/mu-core/src/tls.rs:155 — ""pinned the certificate of {key}: SHA-256 {fingerprint}""; crates/mu-core/src/session.rs:1088 — "self.record(EventKind::Echo, Origin::System, note, depth)"; crates/mu-core/src/pins.rs:39 — "write!(f, "{byte:02X}")?;"; crates/mu-cli/tests/tls.rs:343 — "[("alpha/aria", pin_line(port, &signed))]"; crates/mu-cli/tests/tls.rs:345 — "assert!(lines[0].seq < connect.seq);"; crates/mu-core/src/pins.rs:199 — "assert_eq!(Fingerprint::of(&der).to_string(), expected);" |  | 3 |
| A pinned game must show the pinned certificate | MET | crates/mu-core/src/tls.rs:358 — ""the certificate changed: the pin is SHA-256 {pinned}, and the game showed SHA-256 \\"; crates/mu-cli/src/server.rs:258 — "Some(path) => builder = builder.certificates(path),"; crates/mu-cli/tests/tls.rs:407 — "assert_eq!(pin_lines(&second), []);"; crates/mu-cli/tests/tls.rs:437 — "&& text.contains("mu world forget-certificate alpha/aria"),"; crates/mu-cli/tests/tls.rs:440 — "assert_eq!(data.pins_text(), moved);" |  | 3 |
| A refused certificate ends the connect | MET | crates/mu-core/src/session.rs:1119 — "matches!(error.get_ref(), Some(inner) if inner.is::<CertificateRefused>());"; crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-core/src/tls.rs:397 — "rustls::Error::InvalidCertificate(CertificateError::Revoked) => {"; crates/mu-cli/tests/tls.rs:458 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/tls.rs:463 — "assert_eq!(game.accepted(), 1);"; crates/mu-core/tests/tls.rs:212 — ""the connect failed: {}: the certificate is revoked"," |  | 3 |
| The pins live in one file | MET | crates/mu-cli/src/journal.rs:104 — ""certificates.toml","; crates/mu-cli/src/journal.rs:89 — ".or_else(\|\| xdg_base(home).map(\|home\| home.join(".local").join("share").join("mu")))"; crates/mu-cli/tests/tls.rs:486 — "assert!(data.pins_text().contains(&format!("127.0.0.1:{port}")));"; crates/mu-cli/tests/tls.rs:501 — "let text = std::fs::read_to_string(home.join(".local/share/mu/certificates.toml"))"; crates/mu-cli/tests/tls.rs:518 — ".arg("memory")," |  | 3 |
| A bad file of pins refuses the pin | MET | crates/mu-core/src/tls.rs:346 — "Err(error) => self.refuse(error),"; crates/mu-server/src/pins.rs:43 — "PinsError(format!("the pins file {}: {reason}", self.path.display()))"; crates/mu-cli/tests/tls.rs:546 — "text.starts_with("the connect failed:") && text.contains("certificates.toml"),"; crates/mu-cli/tests/tls.rs:549 — "assert_eq!(data.pins_text(), "not toml [");"; crates/mu-core/tests/tls.rs:186 — "assert_eq!(connect_and_read(&transport).await, Vec::<String>::new());"; crates/mu-server/src/pins.rs:209 — "assert_eq!(fs::read(&path).unwrap(), bytes, "{bytes:?}");" |  | 3 |
| mu world forget-certificate removes a pin | MET | crates/mu-server/src/service.rs:876 — "let forgot = tokio::task::spawn_blocking(move \|\| pins.forget(&key))"; crates/mu-server/src/pins.rs:120 — "if pins.remove(host_port).is_none() {"; crates/mu-cli/src/world.rs:226 — "format!("{world}: forgot the certificate of {key}\\n")"; crates/mu-cli/src/world.rs:228 — "format!("{world}: no certificate is pinned for {key}\\n")"; crates/mu-cli/tests/tls.rs:573 — "format!("alpha/aria: forgot the certificate of 127.0.0.1:{port}\\n"),"; crates/mu-cli/tests/tls.rs:579 — "assert!(!data.pins_text().contains(&format!("127.0.0.1:{port}")));"; crates/mu-cli/tests/tls.rs:614 — "assert!(pinned.seq < connect.seq);"; crates/mu-cli/tests/tls.rs:626 — ""alpha/aria: no certificate is pinned for mux.example.org:4201\\n".to_owned(),"; crates/mu-server/tests/host.rs:430 — "assert_eq!(fs::read_to_string(&pins).unwrap(), "[pins]\\n");" |  | 3 |
| forget-certificate refuses a world it cannot act on | MET | crates/mu-server/src/service.rs:866 — ".ok_or_else(\|\| ConnectError::not_found(format!("unknown world {id}")))?;"; crates/mu-server/src/service.rs:869 — ""{id}: the world does not use TLS, so it has no certificate to forget""; crates/mu-cli/src/lib.rs:44 — "report(&format_args!("mu {verb}: {error}"));"; crates/mu-server/tests/host.rs:442 — "assert_eq!(error.code, connectrpc::ErrorCode::NotFound);"; crates/mu-server/tests/host.rs:462 — "assert_eq!(error.code, connectrpc::ErrorCode::FailedPrecondition);"; crates/mu-server/tests/host.rs:467 — "assert_eq!(fs::read_to_string(&pins).unwrap(), text);"; crates/mu-cli/tests/tls.rs:640 — "assert_eq!(output.status.code(), Some(1));"; crates/mu-cli/tests/tls.rs:657 — "text.contains("alpha/aria") && text.contains("does not use TLS")," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The game closes the connection | crates/mu-cli/tests/connection.rs: game_close_reconnects | covered | pass | 3 |
| The player disconnects | crates/mu-cli/tests/connection.rs: player_disconnect_does_not_reconnect | covered | pass | 3 |
| Reconnect off | crates/mu-cli/tests/connection.rs: reconnect_off_stays_disconnected | covered | pass | 3 |
| Two worlds connect | crates/mu-cli/tests/worlds.rs: two_worlds_connect | covered | pass | 3 |
| A configured world waits | crates/mu-cli/tests/worlds.rs: configured_world_waits | covered | pass | 3 |
| A configured world that connects at the start | crates/mu-cli/tests/worlds.rs: autoconnect_world_connects_at_start | covered | pass | 3 |
| A configured world connects on request | crates/mu-cli/tests/worlds.rs: configured_world_connects_on_request | covered | pass | 3 |
| A failed connect at the start | crates/mu-cli/tests/worlds.rs: failed_autoconnect_does_not_stop_start | covered | pass | 3 |
| A TLS world connects | crates/mu-cli/tests/tls.rs: tls_world_connects | covered | pass | 3 |
| A handshake that does not end | crates/mu-cli/tests/tls.rs: handshake_that_does_not_end | covered | pass | 3 |
| A game with only TLS 1.1 | crates/mu-cli/tests/tls.rs: game_with_only_tls_1_1 | covered | pass | 3 |
| A DNS name | crates/mu-cli/tests/tls.rs: dns_name_is_sent | covered | pass | 3 |
| An IP address | crates/mu-cli/tests/tls.rs: ip_address_sends_no_name | covered | pass | 3 |
| A game that offers X25519MLKEM768 | crates/mu-cli/tests/tls.rs: prefers_x25519mlkem768 | covered | pass | 3 |
| A game that offers only X25519 | crates/mu-cli/tests/tls.rs: falls_back_to_x25519 | covered | pass | 3 |
| A certificate of a trusted authority | crates/mu-core/tests/tls.rs: trusted_authority_marks_the_roots | covered | pass | 3 |
| A trusted certificate after a pin | crates/mu-core/tests/tls.rs: trusted_authority_replaces_a_fingerprint | covered | pass | 3 |
| A store that cannot keep the mark | crates/mu-core/tests/tls.rs: trusted_certificate_with_read_only_store | covered | pass | 3 |
| A self-signed certificate after a trusted one | crates/mu-core/tests/tls.rs: trusted_game_never_falls_back | covered | pass | 3 |
| A certificate for another name | crates/mu-cli/tests/tls.rs: certificate_for_another_name | covered | pass | 3 |
| A certificate with only a common name | crates/mu-cli/tests/tls.rs: common_name_only | covered | pass | 3 |
| A common name for another host | crates/mu-cli/tests/tls.rs: common_name_for_another_host | covered | pass | 3 |
| A common name that a subject alternative name hides | crates/mu-cli/tests/tls.rs: common_name_hidden_by_san | covered | pass | 3 |
| An expired self-signed certificate | crates/mu-cli/tests/tls.rs: expired_self_signed_is_pinned | covered | pass | 3 |
| Two characters on one game | crates/mu-cli/tests/tls.rs: two_characters_share_a_pin | covered | pass | 3 |
| The first connect to a self-signed game | crates/mu-cli/tests/tls.rs: first_connect_pins | covered | pass | 3 |
| The form of the fingerprint | crates/mu-core/src/pins.rs: tests::fingerprint_form | covered | pass | 3 |
| The same certificate again | crates/mu-cli/tests/tls.rs: same_certificate_after_restart | covered | pass | 3 |
| A changed certificate | crates/mu-cli/tests/tls.rs: changed_certificate_is_refused | covered | pass | 3 |
| No reconnect after a refusal | crates/mu-cli/tests/tls.rs: no_reconnect_after_refusal | covered | pass | 3 |
| A revoked certificate that also expired | crates/mu-core/tests/tls.rs: revoked_and_expired_is_refused | covered | pass | 3 |
| A revoked certificate | crates/mu-core/tests/tls.rs: revoked_certificate_is_refused | covered | pass | 3 |
| The default place of the pins | crates/mu-cli/tests/tls.rs: pins_in_xdg_data_home | covered | pass | 3 |
| An empty data home | crates/mu-cli/tests/tls.rs: pins_with_no_data_directory | covered | pass | 3 |
| A memory journal | crates/mu-cli/tests/tls.rs: pins_with_a_memory_journal | covered | pass | 3 |
| A file of pins that does not parse | crates/mu-cli/tests/tls.rs: unparsable_pins_file | covered | pass | 3 |
| A file of pins that does not parse and a trusted certificate | crates/mu-core/tests/tls.rs: trusted_certificate_with_broken_store | covered | pass | 3 |
| Forget a pin | crates/mu-cli/tests/tls.rs: forget_a_pin | covered | pass | 3 |
| A new certificate after a forget | crates/mu-cli/tests/tls.rs: new_certificate_after_forget | covered | pass | 3 |
| No pin to forget | crates/mu-cli/tests/tls.rs: no_pin_to_forget | covered | pass | 3 |
| An unknown world | crates/mu-cli/tests/tls.rs: forget_unknown_world; crates/mu-server/tests/host.rs: forget_certificate_refuses_an_unknown_world | covered | pass | 3 |
| A world with TLS off | crates/mu-cli/tests/tls.rs: forget_world_with_tls_off; crates/mu-server/tests/host.rs: forget_certificate_refuses_a_world_with_tls_off | covered | pass | 3 |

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
- exit 0: `cargo nextest run -p mu-core -p mu-cli --test connection --locked`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=notes_come_before_the_connect)'`
- exit 0: `bash -c '! rg -q TlsNotSupported crates'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/pins/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=pins::tests::fingerprint_form)'`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/pins/)'`
- exit 0: `openspec validate tls --strict`
- exit 0: `cargo nextest run -p mu-fake-server --locked -E 'test(=scripted::tests::listen_tls_records_the_handshake)'`
- exit 0: `cargo build -p mu-core --locked`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/^trusted_/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/^revoked_/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(/pin_never_skips/)'`
- exit 0: `cargo nextest run -p mu-core --test connection --locked -E 'test(=refused_certificate_starts_no_wait)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/trusted_|pins/)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --test journal --locked`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=no_pins_under_home)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/^(tls_world_connects|handshake_that_does_not_end|game_with_only_tls_1_1|dns_name_is_sent|ip_address_sends_no_name|prefers_x25519mlkem768|falls_back_to_x25519)$/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/another_name|hidden_by_san|another_host/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_only)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/^(first_connect_pins|expired_self_signed_is_pinned|two_characters_share_a_pin)$/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/restart|refus/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/pins_/)'`
- exit 0: `cargo nextest run -p mu-cli -p mu-server --locked`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/forget_certificate/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/forget/)'`
- exit 0: `mise run docs:check`
- exit 0: `bash -c '! rg -q "cannot connect yet" docs/src/content/docs'`
- exit 0: `mise run docs:check`
- exit 0: `openspec validate tls --strict`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=game_close_reconnects)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=player_disconnect_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=reconnect_off_stays_disconnected)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=two_worlds_connect)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=configured_world_waits)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=autoconnect_world_connects_at_start)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=configured_world_connects_on_request)'`
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=failed_autoconnect_does_not_stop_start)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=tls_world_connects)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=handshake_that_does_not_end)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=game_with_only_tls_1_1)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=dns_name_is_sent)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=ip_address_sends_no_name)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=prefers_x25519mlkem768)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=falls_back_to_x25519)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_authority_marks_the_roots)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_authority_replaces_a_fingerprint)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_certificate_with_read_only_store)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_game_never_falls_back)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=certificate_for_another_name)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_only)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_for_another_host)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_hidden_by_san)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=expired_self_signed_is_pinned)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=two_characters_share_a_pin)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=first_connect_pins)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=pins::tests::fingerprint_form)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=same_certificate_after_restart)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=changed_certificate_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=no_reconnect_after_refusal)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=revoked_and_expired_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=revoked_certificate_is_refused)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=pins_in_xdg_data_home)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=pins_with_no_data_directory)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=pins_with_a_memory_journal)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=unparsable_pins_file)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=trusted_certificate_with_broken_store)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=forget_a_pin)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=new_certificate_after_forget)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=no_pin_to_forget)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=forget_unknown_world)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=forget_certificate_refuses_an_unknown_world)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=forget_world_with_tls_off)'`
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=forget_certificate_refuses_a_world_with_tls_off)'`

## Dropped

None.

## Lens notes

- verify: Task 8.1 is open, and its step is this review, so it gets no open-task finding.
- verify: The clause 'SHALL NOT reconnect after a refused certificate' is produced by Cause::Refused (reconnects() false) and the downcast in Session::on_connect, and is asserted by refused_certificate_starts_no_wait (one transport connect, one disconnect text after 120 paused seconds) and by no_reconnect_after_refusal in crates/mu-cli/tests/tls.rs. A refused handshake signature also records a Refused decision in PinningVerifier::signature_checked, so it does not reconnect either.
- verify: Verification run 20 (refused_certificate_starts_no_wait) and run 8 (connection tests of mu-core and mu-cli) exited 0.
- verify: Tasks 8.1 and 8.2 of tasks.md are open in apply.json. Task 8.1 is this review. This batch grades one requirement and leaves the completeness check of the whole change, task 8.2 included, to batch 1.
- verify: failed_autoconnect_does_not_stop_start removes ARIA_PW and asserts alpha/aria is disconnected. Session::connect returns NoSecret before set_state(Connecting), and the default reconnect mode is backoff, so a connect attempt to mux.example.org would show connecting or a reconnect wait, not disconnected.
- verify: D7 holds at head: WorldRecipe::setup in crates/mu-server/src/host.rs builds TlsTransport for world.tls with platform_verifier() and the pins of the host, and TcpTransport otherwise. WorldSetup::without_transport stays for the offline recipe only.
- verify: No test of mu-cli or mu-server still expects a TLS world to be refused. The tests that set tls = true are in crates/mu-cli/tests/tls.rs, world_edit.rs and mu-server/tests/host.rs, and they expect a connect or a ForgetCertificate result.
- verify: unlisted-edge: while the mark roots exists, a certificate that the roots reject for a cause that is not a fallback cause (revoked), or a fallback certificate for another name, is refused with the text of cause() or check_name (crates/mu-core/src/tls.rs:439 and :342). That text does not name `mu world forget-certificate <id>`, which the requirement 'A game that the roots trusted never falls back to a pin' asks for each certificate that the roots reject. The refusal itself is right, and a forget would not let those certificates in, so the hint would mislead. The wording of the requirement could narrow to the certificates that fall back.
- verify: first_connect_pins builds its expected fingerprint with Fingerprint::of, the helper that production uses. The form of the text is checked on its own against an openssl fixture in pins::tests::fingerprint_form, so the pair still fails on a wrong form or on a hash of the wrong certificate.
- verify: Task 8.2 (suite-review, `mise run check`) is open. The operation guidance orders it after this review passes, and the run of `mise run check` in verification-runs.txt exited 0. This batch raises no open-task finding for it. The batch that owns completeness decides.
- verify: D1 and D9: the workspace gives rustls the features aws_lc_rs and prefer-post-quantum (Cargo.toml:110-111), and TlsTransport builds its config with builder_with_provider and the aws-lc-rs provider (crates/mu-core/src/tls.rs:37, :127). This matches the decisions.
- verify: Tasks 8.1 and 8.2 are open in apply.json. 8.1 is this review. 8.2 runs /sb:suite-review after this review passes, per the operation guidance of apply.json, so it stays open while the review runs. No open-task finding in this batch.
- verify: The removal of the mark roots by forget-certificate has no binary-level test (a test cannot add a system root). FilePins::forget removes any key whatever its value, and pins_follow_a_model in crates/mu-core/src/pins/contract.rs runs forgets over Pin::Roots values on both stores.
- verify: The service and the TLS transport build the key with the same mu_core::pins::host_port, so forget-certificate removes the key the verifier wrote (crates/mu-server/src/service.rs:875, crates/mu-core/src/tls.rs:103).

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
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Review and integration"],"- [ ] 8.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 9dbd5201257c012f392c2907770fb12d4d364998 | 3 |  |  | Task 8.2 is not done. Its step is a suite review of the branch, not this review or the archive, so it is not the exception for an open review task. |
| R-21 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: The roots of the system come first"],"IF the store cannot keep the mark, THEN the connect SHALL go on, and the world SHALL record a line that names the `host:port` and the error."] | fixed | fd6b122226f1ceafb999ce2a3642075913be9369 | 3 |  |  | When the roots accept a certificate and the store of the pins cannot be read, the verifier accepts with no mark and the world records no line. The requirement says that a store that cannot keep the mark gives a line that names the host:port and the error, and the test trusted_certificate_with_broken_store asserts that no line comes. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | 33fdf5bc1ac99bcce0dd9a51545ea0a05a64e3e5 |
| Cargo.toml | aa4ac7c1a363fa33f6236b8647b8b82934c9125e |
| crates/mu-cli/Cargo.toml | 1189bfc605d2bb2d579fb401a2a2dfbd75b77172 |
| crates/mu-cli/src/journal.rs | c12fad3c5e2bc3710ffbb36dda456d3d853d683b |
| crates/mu-cli/src/server.rs | 73d8ee0b7e7bd01274e1c95623265941e6ec86d6 |
| crates/mu-cli/src/telemetry/pipeline.rs | 08a38118a7fcd44191804b80aed10a9cef81d5dc |
| crates/mu-cli/src/world.rs | a2f52b41498ac5347264a3357ef62890fba1e349 |
| crates/mu-cli/tests/connection.rs | dc0614a84359e54752086416afe517113c846178 |
| crates/mu-cli/tests/support/collector.rs | 586834ef037dcfd882ebbea627af5085dd38bce0 |
| crates/mu-cli/tests/support/mod.rs | ef5a30c288f2f08133639cc7d5203eb48bde7e09 |
| crates/mu-cli/tests/tls.rs | 7b6010dc6b08971532949fb489d5176261dbb9c4 |
| crates/mu-cli/tests/workspace_boundary.rs | 9dfab547f8d7cc087ae023ceddb96a56e5c5e90c |
| crates/mu-cli/tests/worlds.rs | faec3f98d54f61f254a9ea663126f9d1dc3ab2cf |
| crates/mu-client/src/lib.rs | 3ab5ab1f6668b0035ca7784065389dd9961fc066 |
| crates/mu-core/Cargo.toml | 23bc6f2d9d9bf6ed5fa420b01564a0ce2d3aa6ad |
| crates/mu-core/src/connection.rs | 2951048f4de7334fc86896746964eb56ae6ca1c4 |
| crates/mu-core/src/error.rs | 9c88e70d56a276b487f895abbe5b006c8aa6e8b9 |
| crates/mu-core/src/lib.rs | 1daa92d90afc5d8143a43b3b01cb1adee1bb43dc |
| crates/mu-core/src/pins.rs | 2b25989ba38a21459e95d26fef61edc2b7c32d61 |
| crates/mu-core/src/pins/contract.rs | 8a9938018ff13adcfdfe0a1d43bb78ba1e3ffa18 |
| crates/mu-core/src/portal.rs | 9046e8bc4ba511e5330c7eda7a417c7b4ace0926 |
| crates/mu-core/src/session.rs | e63fb9fa2375af2011c9693fb8f61bc7309c8240 |
| crates/mu-core/src/tls.rs | 476c35296042f3a36e8b81d759889d2dbce6ed33 |
| crates/mu-core/src/transport.rs | 1304ebf3e56c967a6477dd34791008438e613c7f |
| crates/mu-core/tests/connection.rs | 05adb5d250a9d8037698ca96a4513574b2cc0fed |
| crates/mu-core/tests/fixtures/tls/game.der | 7d76d3563a001e3000ccc849d723038b201f1df7 |
| crates/mu-core/tests/fixtures/tls/game.fingerprint | 9451ff8c5007534cc4c610f28038f089b7cd7049 |
| crates/mu-core/tests/support/mod.rs | 78563bfe7890c4fde6489675a0140270878e74ae |
| crates/mu-core/tests/telnet_transcripts.rs | 8b58f53dfd83ff9e2e4504a64c772c85275e8af2 |
| crates/mu-core/tests/tls.rs | 89b2465fea7176bc0e8a5b9379efdfc059a42613 |
| crates/mu-fake-server/Cargo.toml | b0ca55741b336f113bd734ffab207dbfc5bca90a |
| crates/mu-fake-server/src/certificates.rs | 8ead7e39cdc6b32561cf175164da8b95ed15a6d9 |
| crates/mu-fake-server/src/lib.rs | 33a805b296d0fa7a9d1d97a59b0095c48cb120df |
| crates/mu-fake-server/src/memory.rs | 922f7293b890d48abcc3937c361a1b002226d69a |
| crates/mu-fake-server/src/scripted.rs | b848d50fa82f88dbc69329b3a0349826a3f85fbe |
| crates/mu-proto/proto/mu/v1/portal.proto | 5df4ecea5d15b786d14b3dafe178eb4a5c995ede |
| crates/mu-server/Cargo.toml | 50ff2244e21a8e0a15fc0263cbff6e64ddb1c2d0 |
| crates/mu-server/src/convert.rs | 54691f80ff8f5c2b5182eace3042dccf193e5b25 |
| crates/mu-server/src/host.rs | 3306edf60f17e7737c56a4cb89bc51286e15ed7f |
| crates/mu-server/src/lib.rs | 045c1f7aa337bb642875265a0abb73268d81df10 |
| crates/mu-server/src/pins.rs | cf7147cce826356a4f0de1f8534d9d42c70fe1c4 |
| crates/mu-server/src/service.rs | f9e0d4d64b5c87599b77b3f8763a4a7451328ee4 |
| crates/mu-server/src/store.rs | 106eafb7b1b504690a76fce4c2b7ed03fb0df9c0 |
| crates/mu-server/tests/host.rs | c3e182d8a8f6bcc69cb325ae35d8920ee94c3ace |
| docs/src/content/docs/decisions/telemetry.md | 27584890ed08ce92c3776a57cd60f97a08f319c7 |
| docs/src/content/docs/decisions/tls.md | ca772a0c7184e69144110bfab862e31735267117 |
| docs/src/content/docs/guides/configuration.md | d2a84b3924a4c645e3760df1e3bc27c3767ffbfe |
| docs/src/content/docs/guides/first-run.md | bb571bdd80cdb526938cd0968b6d55dd122ec71b |
| docs/src/content/docs/index.md | 06f3dadbe33b0a0cc8a6a6c18a6353def898c6bd |
| openspec/changes/tls/.openspec.yaml | e1dcea229f481e63b374424422816146030999db |
| openspec/changes/tls/clarify.md | 8b4584c3660c93703f0cff91e36778ee44745a12 |
| openspec/changes/tls/design.md | b64db938005784142eb7fda4a86718d1275bf7ed |
| openspec/changes/tls/proposal.md | 383354de25d390069479455faa5d422f082fba14 |
| openspec/changes/tls/specs/world-connection/spec.md | 83f228cc7f20b793b076b3f6bc558557f744ebf5 |
| openspec/changes/tls/specs/world-sessions/spec.md | 9c57f7a782edc9e7f8d01dd706e89ce9c82f81ad |
| openspec/changes/tls/specs/world-tls/spec.md | 047f4cbd92bdc4c52b361169abbd66ff44be0501 |
| openspec/changes/tls/tasks.md | sha256:3688bb67b23ef55427251ee07e87e6445980be640748e30ecee451dacc6045e6 |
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
