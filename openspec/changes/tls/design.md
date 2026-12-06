# Design

## Context

See `proposal.md` for the reasons. Today `WorldRecipe::setup` in `crates/mu-server/src/host.rs` gives a world with `tls = true` no transport. `Session::connect` in `crates/mu-core/src/session.rs` then refuses the connect with `PortalError::TlsNotSupported`. A world with a transport opens a `Box<dyn ByteStream>` through the trait `Transport` of `crates/mu-core/src/transport.rs`, under `CONNECT_TIMEOUT`. A failed connect records a disconnect event that starts with `the connect failed:`.

The workspace already has `rustls` with the provider `ring`, for telemetry only. `crates/mu-cli/src/server.rs` and `crates/mu-cli/src/telemetry/pipeline.rs` install `ring` as the default provider of the process. `rcgen` already makes the certificates of the telemetry tests in `crates/mu-cli/tests/support/collector.rs`.

## Goals / Non-Goals

**Goals:**

- One TLS transport in `mu-core`, beside `TcpTransport`, that the server and the tests build the same way.
- One verifier that decides each certificate: roots first, then a pin.
- A store of pins behind a trait, with a contract that each store runs.

**Non-Goals:**

- A change to the `Transport` trait for a protocol other than TLS.
- A cache of the pins in the memory of the server. Each connect reads the store.

## Decisions

### D1: The TLS transport wraps the TCP connect

`TlsTransport` in `mu-core` opens the TCP stream as `TcpTransport` does, then runs `tokio_rustls::TlsConnector::connect`. Both steps run in the one future that `Session::connect` already puts under `CONNECT_TIMEOUT`, so the 10 seconds cover both with no new timer. The `ServerName` comes from `rustls::pki_types::ServerName::try_from(host)`. That gives a DNS name or an IP address, and rustls sends SNI only for a DNS name.

The client configuration uses `ClientConfig::builder_with_provider` with the `aws-lc-rs` provider, and the default protocol versions TLS 1.2 and TLS 1.3. It does not depend on the default provider of the process. The workspace turns off the default features of `rustls`, so D9 turns on `prefer-post-quantum`. With it, the provider puts `X25519MLKEM768` first.

Alternative: a TLS layer in the telnet framer. Rejected, because the framer works on bytes after the connect, and the trust decision belongs to the connect.

### D2: A connect returns the stream and its notes

`Transport::connect` returns `Connected { stream, notes }` in place of a bare `Box<dyn ByteStream>`. `notes` is a list of lines for the world. The TLS transport puts the pin line there. `Session` records each note as an `Echo` event with the source system, before the connect event. `TcpTransport`, `FakeTransport` in `crates/mu-fake-server/src/memory.rs` and `ScriptedGame` return no note.

Alternative: the transport writes to the journal itself. Rejected, because a transport has no journal and no sequence of events. Another alternative was a side channel from the verifier to the session. Rejected, because it splits one connect over two paths.

### D3: One verifier with a fallback to a pin

`PinningVerifier` in `mu-core` implements `rustls::client::danger::ServerCertVerifier`. It holds a base verifier, the `host:port`, and the pin that the transport read before the handshake.

1. It asks the base verifier. If the base accepts, the certificate is accepted with no fingerprint. Unless the store already holds the mark `roots` for the `host:port`, the verifier records the mark as a new pin, which replaces any fingerprint. A store that cannot be read also gets the mark, so its write fails. A failed write of the mark becomes a line of the world, and the connect goes on.
2. If the base fails with `UnknownIssuer`, `Expired`, `NotValidYet`, their context forms, or `Other`, the certificate goes to the fallback. An `Other` that holds a `webpki` error goes to the fallback only for `CaUsedAsEndEntity`, which `webpki` gives for a certificate that signs itself and says that it is an authority. Each other `webpki` error, such as a broken name constraint, refuses it, and so does each other error. Revocation, a bad signature and a name that does not match are such errors. On macOS, `rustls-platform-verifier` maps a name mismatch, an unknown chain and a revocation to their own errors. It gives each other error of the system, such as an untrusted root or an expired certificate, as `Other`. `webpki` checks the dates before the revocation. So for a date error, or an `Other` from the platform, the verifier asks the base again at a time inside the dates of the certificate, and uses that answer.
3. The fallback checks the name (D4), then compares the SHA-256 fingerprint of the end certificate with the pin. With no pin it records a new pin. With an equal pin it accepts. With a different pin it refuses and names both fingerprints. With the mark `roots` it refuses and names the error of the base, so a game that the roots trusted cannot fall back to a pin.

The signature of the handshake always goes through `rustls::crypto::verify_tls12_signature` and `verify_tls13_signature` with the algorithms of the provider. A pin never skips it. The verifier keeps its result in a `Mutex` that the transport reads after the handshake.

The server uses `rustls_platform_verifier::Verifier` as the base. A test uses `rustls::client::WebPkiServerVerifier` with a test authority, and with a CRL for the revoked case. This is the one difference between the server and a test.

Alternative: a pin of the public key (SPKI). Rejected, because the owner compares the fingerprint with `openssl x509 -fingerprint -sha256`, which hashes the whole certificate.

### D4: The name check of the fallback

A certificate that falls back did not pass the name check of the base verifier. So the fallback checks the name itself. It parses the end certificate with `x509-parser`. The kind of a name is a DNS name for a DNS host, or an IP address for an IP host. If the certificate has a subject alternative name of that kind, the check uses `webpki::EndEntityCert::verify_is_valid_for_subject_name`. Wildcards then follow the rules of `webpki`. Otherwise the common name must equal the host, with no regard to ASCII case and with no wildcard.

### D5: The store of the pins is a trait

`CertificatePins` in `mu-core` has three calls: `pin_of(host_port)`, `pin(host_port, pin)` and `forget(host_port) -> bool`. A `Pin` is a fingerprint or the mark `roots`. Each call returns a `Result` whose error names the store. `MemoryPins` in `mu-core` serves the tests and the offline engine. `FilePins` in `mu-server` keeps the TOML file `certificates.toml`, with one table `pins` from `host:port` to the fingerprint text or to `roots`.

`FilePins` reads the whole file at each call. It writes through `write_whole` of `crates/mu-server/src/write.rs`, which syncs a temporary file and renames it over the old one. A crash then leaves the old file or the new one. A file of the wrong shape, such as `pins = 1`, is as bad as a file that does not parse. A file that does not parse is an error at each call, and the store never writes over it. The calls run in `tokio::task::spawn_blocking` from the transport.

The contract of `CertificatePins` follows the pattern of `crates/mu-core/src/journal/contract.rs`: a macro `pins_contract!` under the feature `contract`, run by both stores.

`mu-cli` resolves the path, because `mu-cli` reads the environment. One function of `crates/mu-cli/src/journal.rs` gives a file in the data directory of `mu`, with the file name as a parameter. `default_journal` and the path of the pins both call it. The path of the pins does not depend on the journal choice. A memory journal and a journal file keep the pins in the same place. `mu-cli` passes the path to `HostBuilder::certificates`. The tests of `mu-cli` set `XDG_DATA_HOME` to a temporary directory, so no test writes a pin to the data directory of the developer.

### D6: A refused certificate is its own failure

The transport returns an `io::Error` whose inner error is `CertificateRefused`, a type of `mu-core`. `Session` looks for that type with `io::Error::get_ref` and `downcast_ref`, and maps it to the new `Cause::Refused` of `crates/mu-core/src/connection.rs`. `Cause::Refused` does not reconnect, and its `end` value is `connect_failed`, so the set of values of `mu.connection.end` stays as the telemetry spec states it. The refused connect records the same disconnect event as a failed connect, then goes to `disconnected` and starts no wait. A store error during the fallback also becomes `CertificateRefused`, with the path of the file in its text.

### D7: The recipe gives a TLS world its transport

`WorldRecipe::setup` builds a `TlsTransport` for a world with `tls = true`, with the platform verifier and the pin store of the host. `WorldSetup::without_transport` stays for the offline recipe. `PortalError::TlsNotSupported` becomes `PortalError::NoTransport`, with a message that names the world and says that this engine has no connection to a game.

### D8: ForgetCertificate

`ForgetCertificate` takes a world id and returns the `host`, the `port` and whether a pin was there. The service resolves the world from the store. An unknown world fails with `not_found`. A world with `tls = false` fails with `failed_precondition`. A store error fails with `internal` and names the file. `mu world forget-certificate` follows `mu world remove` in `crates/mu-cli/src/world.rs` and `crates/mu-client/src/lib.rs`.

### D9: aws-lc-rs everywhere

`rustls` takes the features `aws_lc_rs` and `prefer-post-quantum` in place of `ring`. `tonic` takes `tls-aws-lc` in place of `tls-ring`. `rcgen` turns off its default features and takes `aws_lc_rs` and `pem`. `x509-parser` keeps its `verify` feature off, because that feature pulls `ring`. If `opentelemetry-otlp` has an `aws-lc` TLS feature, it moves to that feature. Otherwise it keeps only the features that leave the provider to rustls. A task reads the documentation of both crates first. The calls that install the default provider in `crates/mu-cli/src/server.rs`, `crates/mu-cli/src/telemetry/pipeline.rs` and `crates/mu-cli/tests/support/collector.rs` install `aws-lc-rs`. A test checks that `ring` is not in the dependency tree of `mu`.

The decision page of the telemetry gave the OpenSSL license of `aws-lc-sys` as the reason for `ring`. The owner chose an exception in `deny.toml` for it. The pinned `aws-lc-sys` no longer carries the OpenSSL license. Its licenses are ISC, Apache-2.0, MIT and BSD-3-Clause, which the allow list already holds, so `deny.toml` needs no exception. A link to the new decision page replaces the old reason.

### D10: A fake game over TLS

`ScriptedGame` gets `listen_tls`, which accepts TCP connections and wraps each one in `tokio_rustls::TlsAcceptor` with a server configuration from the test. The game records the server name and the key exchange group of each handshake. The tests make their certificates with `rcgen`, as the telemetry tests do.

## Risks / Trade-offs

- [On one platform, the platform verifier reports a self-signed certificate with an error other than `UnknownIssuer`] → The fallback list is in one function. A test on each CI platform runs a self-signed game through the platform verifier.
- [`aws-lc-rs` needs a C compiler, and cmake on some targets] → A task reads its build documentation. CI runs on Linux and macOS, so a missing tool fails the build there.
- [Two worlds pin one `host:port` at once] → `FilePins` holds a lock of the process for each read and write. The second world then finds the pin of the first, or writes an equal one.
- [A pin of an expired self-signed certificate lets an attacker with the stolen key in] → The same is true for any pin model. The pin is the choice of the owner.

## Migration Plan

None. The project has no published release.

## Requirement map

| Requirement | Decision |
|---|---|
| A TLS world connects over TLS | D1, D7 |
| The handshake names the host | D1 |
| The handshake prefers a post-quantum key exchange | D1, D9 |
| The roots of the system come first | D3, D5 |
| A game that the roots trusted never falls back to a pin | D3, D5 |
| The name of a certificate matches the host | D3, D4 |
| The first certificate of a game is pinned | D3, D5 |
| A new pin shows as a line of the world | D2 |
| A pinned game must show the pinned certificate | D3, D5 |
| A refused certificate ends the connect | D3, D6 |
| The pins live in one file | D5 |
| A bad file of pins refuses the pin | D5, D6 |
| mu world forget-certificate removes a pin | D5, D8 |
| forget-certificate refuses a world it cannot act on | D8 |
| A world reconnects after a drop | D6 |
| Worlds connect at the start or on request | D7 |

## Reuse

- `crates/mu-core/src/transport.rs`: `TlsTransport` follows `TcpTransport`, and `Connected` changes the return of `Transport::connect`.
- `crates/mu-core/src/tls.rs` (new): `TlsTransport`, `PinningVerifier`, `CertificateRefused` and `Fingerprint`, on `tokio-rustls`, `rustls`, `rustls-platform-verifier`, `x509-parser` and `sha2`.
- `crates/mu-core/src/pins.rs` (new): `CertificatePins` and `MemoryPins`.
- `crates/mu-core/src/pins/contract.rs` (new): follows `crates/mu-core/src/journal/contract.rs`.
- `crates/mu-server/src/pins.rs` (new): `FilePins`. Its write calls `write_whole` of `crates/mu-server/src/write.rs`.
- `crates/mu-server/src/host.rs`: the recipe and `HostBuilder::certificates`.
- `crates/mu-server/src/service.rs`: `ForgetCertificate` follows the handler of `RemoveWorld`.
- `crates/mu-proto/proto/mu/v1/portal.proto`: the call and its messages follow `RemoveWorld`.
- `crates/mu-client/src/lib.rs` and `crates/mu-cli/src/world.rs`: the verb follows `mu world remove`.
- `crates/mu-cli/src/journal.rs`: one function for a file in the data directory, which `default_journal` and the path of `certificates.toml` call.
- `crates/mu-cli/tests/support/mod.rs`: the test environment sets `XDG_DATA_HOME`.
- `crates/mu-core/src/connection.rs`: `Cause::Refused`.
- `crates/mu-fake-server/src/scripted.rs`: `listen_tls` follows `listen`.
- `crates/mu-cli/tests/support/collector.rs`: the `rcgen` certificates of the tests.
- `crates/mu-cli/tests/workspace_boundary.rs`: the allowlist of crates.
- `docs/src/content/docs/decisions/tls.md` (new): follows `docs/src/content/docs/decisions/telemetry.md`.

## Invariants

- I1: A pin never skips the check of the handshake signature, in TLS 1.2 and in TLS 1.3. Enforced: `crates/mu-core/src/tls.rs`. Test: `pin_never_skips_the_tls12_signature` and `pin_never_skips_the_tls13_signature`.
- I2: A pin never skips the name check. Enforced: `crates/mu-core/src/tls.rs`. Test: the scenarios "A certificate for another name" and "A common name that a subject alternative name hides".
- I3: The store never writes over a file that it cannot parse or that has the wrong shape. Enforced: `crates/mu-server/src/pins.rs`. Test: `never_writes_over_a_bad_file` and the scenario "A file of pins that does not parse".
- I4: A refused certificate never starts a reconnect wait. Enforced: `crates/mu-core/src/session.rs`. Test: the scenario "No reconnect after a refusal".
- I5: Each store of pins gives the same answers for the same calls. Enforced: `crates/mu-core/src/pins/contract.rs`. Test: `pins_contract!` on `MemoryPins` and `FilePins`.
- I7: A `host:port` that the roots trusted never falls back to a pin until `forget-certificate`. Enforced: `crates/mu-core/src/tls.rs`. Test: `trusted_game_never_falls_back`.
- I6: `mu` does not link `ring`. The tree of `mu` is the normal and build edges from the binary of `mu-cli`. A dev edge does not count. Enforced: `Cargo.toml`. Test: `mu_links_no_ring` in `crates/mu-cli/tests/workspace_boundary.rs`, with the fixture cases `ring_through_a_dev_edge_passes` and `ring_through_a_normal_edge_fails`.

## Not covered

- Revocation on Linux. `rustls-platform-verifier` checks revocation only where the platform does, which is macOS. A certificate with an unknown issuer has no revocation data that the server can read. Such a certificate falls back to a pin on any platform.
- A wildcard in a common name. The fallback compares the common name exactly, and only `webpki` handles wildcards in subject alternative names.
- A host name with non-ASCII letters. `ServerName::try_from` takes the host as it is, with no conversion to punycode.
- An error of macOS that `rustls-platform-verifier` gives as `Other`, and a wrong key purpose, which it gives as `Other` on Linux and on macOS. Both fall back to a pin, and the fallback still checks the name and the signature.
- Two server processes on one file of pins. The lock is per process. The project runs one server per user.
- The system trust store at the level of the binary. A test cannot add a root to it.
