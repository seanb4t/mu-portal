# Design

## Context

See proposal.md for the eleven items of #336 and the two decisions of the owner. The relevant code is in `crates/mu-core/src/tls.rs`, `crates/mu-core/src/transport.rs`, `crates/mu-core/src/session.rs` and `crates/mu-core/src/connection.rs`.

These facts come from the current code and from the source of the locked crates:

- The peer can close TCP with no `close_notify`. Then a read of rustls 0.23 returns `io::ErrorKind::UnexpectedEof` with the text `peer closed connection without sending TLS close_notify`. tokio-rustls 0.26 passes that error through. The session maps each read error to `Cause::Lost`.
- `TlsTransport::open` makes the `ServerName` from the host before the TCP connect. A host such as `bad host` fails there, as a plain `io::Error` of kind `InvalidInput`. The session maps it to `Cause::ConnectFailed`, which reconnects.
- The session decides "only the user can fix it" by a downcast of the inner error to `CertificateRefused`.
- `check_name` reads a common name with `x509_parser`'s `as_str`. That function reads only `NumericString`, `PrintableString`, `UTF8String` and `IA5String`. It gives an error for each other form, such as `BMPString`, and the check drops that name.
- `ScriptedGame` already implements `Transport`, as an in-memory fake. `Journal` has a contract suite in `crates/mu-core/src/journal/contract.rs`, behind the feature `contract`.

## Goals / Non-Goals

**Goals:**

- Fix each behavior item of #336 inside the TLS transport and the name check.
- Change nothing in the session loop except the name of the marker.
- Add the contract suite of `Transport` in a crate that can reach both the fake game and every implementation.

**Non-Goals:**

- No check of the host at configuration time.
- No change to the plain TCP transport other than the contract tests that it must pass.

## Decisions

### D1: The TLS stream turns a missing close_notify into the end of the stream

`TlsTransport::open` wraps the `TlsStream` in a small private type of `tls.rs`. Its `poll_read` turns an error of kind `UnexpectedEof` into the end of the stream: it gives `Ok` with no byte, and each later read does the same. Its writes go through unchanged. The session then reads 0 bytes and ends the connection with `Cause::Closed`, as for TCP. The rustls manual, in its part on an unexpected EOF, says that an application can treat this error as a normal EOF when the close of TCP never ends one of its messages. A MUSH stream does not fully meet that rule: the framer shows a cut line as a prompt, and lost lines leave no sign. The risk is the same as on plain TCP, and no more, so the change accepts it. A debug log line records each such close. A cut in the middle of a TLS record gives the same error, so it also reads as the end. Each other error of a read stays an error.

Alternatives:

- Map `UnexpectedEof` to `Cause::Closed` in the session. This puts a TLS rule in the session, which knows no transport. The contract suite also states that a drop reads as the end, so the rule belongs to the transport.
- Use an option of rustls or tokio-rustls that ignores a missing `close_notify`. Neither crate has one in the locked versions. Task 1.1 reads the current documentation to make sure.

### D2: One marker for a connect that only the user can fix

The type `CertificateRefused` moves from `tls.rs` to `transport.rs` as `Refused(String)`. Its meaning becomes "a connect that only the user can fix". `TlsTransport::open` returns it for a refused certificate, as now, and also for a host that is not a valid `ServerName`. The text of that error is `<host:port>: the host is not a valid server name for TLS: <error of rustls>`. The session already maps the marker to `Cause::Refused`, which does not reconnect. The doc of `Cause::Refused` changes to the wider meaning. The span value stays `connect_failed`.

The error of `with_safe_default_protocol_versions` also becomes `Refused`, because a reconnect cannot fix a bad crypto provider either.

Alternatives:

- A second marker type beside `CertificateRefused`. Two types for one rule make the session check two downcasts, and the next case needs a third.
- A check of the host at configuration time. A plain TCP world takes any non-empty host, so the check depends on `tls.enabled` and moves a transport rule into the configuration. The proposal leaves it out.

### D3: The common name matches by address or by name

`check_name` compares a common name with the host in one of two ways, by the kind of `ServerName`:

- For an IP address, it parses the common name as `std::net::IpAddr` and compares the two addresses. A common name that does not parse does not match.
- For a DNS name, it removes one final `.` from each name and compares them with no regard to ASCII case.

The compare is a pure function, `common_name_matches`, so that a proptest can cover each address and each text form.

The path through the subject alternative names, which `webpki` checks, does not change.

### D4: The name check says what it cannot read

- Each failure to read the certificate gives the refusal `the certificate does not parse: <error of the parser>`. This covers three places: `X509Certificate::from_der`, the read of the subject alternative names, and `webpki::EndEntityCert::try_from`. Before, the first gave no cause, the second said `the names of the certificate do not parse`, and the third read as a name mismatch.
- When a subject alternative name of the kind of the host exists, `check_name` asks `webpki::EndEntityCert::try_from`, with the refusal above when it fails.
- `check_name` counts each common name that `as_str` cannot read. When the check refuses the certificate and the count is above 0, the list of names in the refusal ends with `a common name that the server cannot read`.

### D5: The pin error carries the value

`FingerprintError` holds the text that did not parse. Its message is `<text, quoted> is not a SHA-256 fingerprint: 32 hex pairs joined by ':'`. When the text contains `=`, the message adds `. Keep only the text after the last '='`. The callers in `crates/mu-core/src/world/resolve.rs` and `crates/mu-core/src/world/check.rs` already put the message after the file and `tls.pin`, so they do not change. A pin is a public hash, so the value can show in an error.

### D6: The contract suite of Transport lives in mu-fake-server

The suite needs a game to talk to, and `mu-fake-server` depends on `mu-core`. So the suite cannot live in `mu-core`. It goes in `crates/mu-fake-server/src/contract.rs`, behind a new feature `contract`, with a macro `transport_contract!` that follows `journal_contract!`.

The macro takes a value of a trait `Setup`. A setup starts a game that runs a `Script` and gives a `Transport` to it. It also gives a transport whose connect fails. The cases are:

- `carries_bytes_both_ways`: the transport reads what the game sends, and the game reads what the transport writes.
- `close_reads_as_end`: after the game closes, a read gives 0 bytes.
- `drop_reads_as_end`: after the game drops the connection with no `close_notify`, a read gives 0 bytes, and a second read also gives 0 bytes.
- `failed_connect_is_not_refused`: a connect to no game fails, and its error is not `Refused`.

The suite runs against `TcpTransport` and `TlsTransport` in `crates/mu-core/tests/transport_contract.rs`, and against `ScriptedGame` in the unit tests of `crates/mu-fake-server/src/scripted.rs`. This removes nothing from the Seams table of `docs/src/content/docs/contributing/workspace.md`, because its last column says "None" for the contract rule.

Alternatives:

- A suite in `mu-core` with its own small game over a socket. This repeats what `ScriptedGame` already does.

### D7: The fake game can drop a connection

`Step::Drop` ends a connection with no shutdown: the game aborts its reader task, as `Step::Close` does, and drops its halves of the stream. `tokio::io::split` keeps the socket open while one half lives, so the abort is needed. Over TLS, no `close_notify` goes out. Over TCP and the in-memory stream, it acts like `Step::Close`.

### D8: The world struct is TlsSettings

`mu_core::world::Tls` becomes `mu_core::world::TlsSettings`, and the root export changes with it. The module `mu_core::tls` keeps its name, because more code names the module than the struct. No alias stays, because the project keeps no backward compatibility before its first release.

### D9: The handshake tests wait for the handshake

`ScriptedGame::wait_for_handshakes(count)` waits on the `watch` channel of the handshakes, as `wait_for_connects` does. The helper `handshakes` of `crates/mu-cli/tests/tls.rs` waits for one handshake before it reads the list. This fixes every test that uses the helper.

### D10: The two scope notes need no file change

The `taplo` step of `hk.pkl` writes the new form of `Cargo.toml`, so the form stays. The host test helper stays. When the change closes #336, each item gets a note there.

## Requirement map

| Requirement | Decision |
|---|---|
| A TLS close without close_notify is a close | D1, D6, D7 |
| A host that TLS cannot name refuses the connect | D2 |
| A common name matches by address or by name | D3 |
| A refusal of the name check names what it cannot read | D4 |
| A pin has the form of a fingerprint | D5 |
| A world reconnects after a drop | D2 |

## Reuse

- The marker `Refused` follows `CertificateRefused` in `crates/mu-core/src/tls.rs`, and moves to `crates/mu-core/src/transport.rs`.
- The contract suite follows `crates/mu-core/src/journal/contract.rs`, in `crates/mu-fake-server/src/contract.rs` (new).
- The runner of the suite for the real transports is `crates/mu-core/tests/transport_contract.rs` (new), with the certificates of `crates/mu-fake-server/src/certificates.rs`.
- `wait_for_handshakes` follows `wait_for_connects` in `crates/mu-fake-server/src/scripted.rs`.
- The span test follows `lost_connection_span_is_error` in `crates/mu-cli/tests/telemetry_engine.rs`. It runs on a real clock, not on `run_paused`, because a real TLS socket does not move with the paused clock.
- The name-check tests build certificates with rcgen, as `crates/mu-fake-server/src/certificates.rs` does.

## Invariants

- I1: A read of the TLS stream never gives an error for a missing `close_notify`. It gives the end of the stream. Enforced: `crates/mu-core/src/tls.rs`. Test: `drop_reads_as_end` of the contract suite, run for `TlsTransport`.
- I2: A connect error that carries `Refused` never starts a reconnect wait, with any reconnect mode. Enforced: `crates/mu-core/src/connection.rs` (`Cause::reconnects`) and `crates/mu-core/src/session.rs`. Test: `cause_map` and `bad_host_does_not_reconnect`.
- I3: The name check never accepts a certificate that `webpki` cannot read on the path of the subject alternative names. Enforced: `crates/mu-core/src/tls.rs`. Test: `unreadable_certificate_does_not_parse`.
- I5: A common name matches an IP host only when it parses to the same address. Enforced: `crates/mu-core/src/tls.rs` (`common_name_matches`). Test: `any_address_form_matches`.
- I4: A pin error shows the text that did not parse. Enforced: `crates/mu-core/src/tls.rs`. Test: `pin_error_shows_the_value`.

## Not covered

- A `BMPString` or `UniversalString` common name never matches. This is also true when it names the host. Such a name is rare and the subject alternative names are the standard place for the name.
- A TLS game that closes without `close_notify` in the middle of a message cannot be told apart from a normal close. A MUSH stream has no message frame for TLS to protect, so the change accepts this.
- No live test connects over `::1`. The fake game listens only on `127.0.0.1`, so the IPv6 forms are tested on the name check alone.
- The CN path of a certificate of X.509 version 1 does not change. Such a certificate has no subject alternative name, so `webpki` is not asked in the name check, and the signature check refuses it as before.

## Risks / Trade-offs

- [An attack on TCP can cut the output of a game, and the cut reads as a normal close] → A MUSH session has no state that a cut can corrupt. The world reconnects after a close.
- [`Cause::Refused` no longer tells the two cases apart] → The text of the disconnect event names the cause. The span keeps `connect_failed`.
- [`mu-fake-server` gets a new feature, `contract`] → The feature only gates a module of tests, as in `mu-core`.

## Migration Plan

None.

## Open Questions

None.
