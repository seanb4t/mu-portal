# Design

## Context

See `proposal.md` for the reasons. Today `WorldRecipe::setup` in `crates/mu-server/src/host.rs` gives a world with `tls = true` no transport. `Session::connect` in `crates/mu-core/src/session.rs` then refuses the connect with `PortalError::TlsNotSupported`. A world with a transport opens a `Box<dyn ByteStream>` through the trait `Transport` of `crates/mu-core/src/transport.rs`, under `CONNECT_TIMEOUT`. A failed connect records a disconnect event that starts with `the connect failed:`.

The field `tls` is a boolean of `LayerFields` in `crates/mu-core/src/world/layer.rs` and of `World` in `crates/mu-core/src/world/mod.rs`. The table `login` of the same files shows how a table of a layer parses and merges field by field. It also shows how each field keeps its source.

The workspace already has `rustls` with the provider `ring`, for telemetry only. `crates/mu-cli/src/server.rs` and `crates/mu-cli/src/telemetry/pipeline.rs` install `ring` as the default provider of the process. `rcgen` already makes the certificates of the telemetry tests in `crates/mu-cli/tests/support/collector.rs`.

## Goals / Non-Goals

**Goals:**

- One TLS transport in `mu-core`, beside `TcpTransport`, that the server and the tests build the same way.
- One verifier that decides each certificate from the roots and the pin of the world.
- The pin is a field of the configuration. The server keeps no state for TLS and writes no pin.

**Non-Goals:**

- A change to the `Transport` trait.
- A pin on first use, and a verb or an API call for the pin.

## Decisions

### D1: The TLS transport wraps the TCP connect

`TlsTransport` in `mu-core` opens the TCP stream as `TcpTransport` does, then runs `tokio_rustls::TlsConnector::connect`. Both steps run in the one future that `Session::connect` already puts under `CONNECT_TIMEOUT`, so the 10 seconds cover both with no new timer. The `ServerName` comes from `rustls::pki_types::ServerName::try_from(host)`. That gives a DNS name or an IP address, and rustls sends SNI only for a DNS name.

The client configuration uses `ClientConfig::builder_with_provider` with the `aws-lc-rs` provider, and the default protocol versions TLS 1.2 and TLS 1.3. It does not depend on the default provider of the process. The workspace turns off the default features of `rustls`, so D8 turns on `prefer-post-quantum`. With it, the provider puts `X25519MLKEM768` first.

Alternative: a TLS layer in the telnet framer. Rejected, because the framer works on bytes after the connect, and the trust decision belongs to the connect.

### D2: The table `tls` of a world

`LayerFields` gets `tls: Option<TlsFields>`, and `TlsFields` holds `enabled: Option<bool>` and `pin: Option<String>`, as `LoginFields` does. The resolve step merges the two fields apart, so `global.toml` can turn TLS on and a game file can set the pin. Each field keeps its own source for `mu world show`. `World` gets `tls: Tls`, with `enabled: bool` and `pin: Option<Fingerprint>`.

The check of a layer parses `pin` into a `Fingerprint`: 32 pairs of hex digits joined by `:`, in either case. Another value is an error that names the file and `tls.pin`. `connection_field` in `crates/mu-core/src/world/check.rs` names `tls.enabled` and `tls.pin`, so a shared plugin layer cannot set either one.

`NewGame` in `crates/mu-core/src/world/new_files.rs` writes `enabled` in a table `tls` for `mu world add --tls`. The check of a game flag against an existing game compares the flag with `tls.enabled`.

A pin turns TLS on when no layer sets `tls.enabled`. The resolve step then gives `tls.enabled` the source of the pin and logs a warning. A layer that sets `tls.enabled = false` beside a pin is an error that names `tls.pin` and that layer. So a pin never goes with plain TCP, which sends the password in clear text. The owner chose this after the review, over an error for each pin with no `enabled`.

Alternative: a boolean `tls` and a separate field `certificate`. Rejected, because the table groups what belongs to TLS and has room for later fields.

### D3: One verifier for the roots and the pin

`PinningVerifier` in `mu-core` implements `rustls::client::danger::ServerCertVerifier`. It holds a base verifier, the `host:port`, and the pin of the world or none.

1. It asks the base verifier. If the base accepts, a world with no pin accepts the certificate. A world with a pin compares the fingerprint (step 3).
2. If the base fails with `UnknownIssuer`, `Expired`, `NotValidYet`, `InvalidPurpose`, their context forms, or `Other`, the certificate can go to the fallback. An `Other` that holds a `webpki` error goes to the fallback only for `CaUsedAsEndEntity`. An `Other` with no `webpki` error goes to the fallback on macOS, and elsewhere only for the wrong key purpose of `rustls-platform-verifier`. Its type is private, so its text names it. The owner chose this after the review: on Linux an unknown error type refuses, so a second copy of `webpki` cannot widen the fallback. `webpki` gives that error for a certificate that signs itself and says that it is an authority. Each other `webpki` error, such as a broken name constraint, refuses it, and so does each other error. Revocation, a bad signature and a name that does not match are such errors. On macOS, `rustls-platform-verifier` maps a name mismatch, an unknown chain and a revocation to their own errors. It gives each other error of the system, such as an untrusted root or an expired certificate, as `Other`. `webpki` checks the dates before the revocation. So for a date error or an `Other` from the platform, the verifier asks the base again at a time inside the dates of the certificate. It uses that answer.
3. The fallback checks the name (D4). Then, with no pin, it refuses and names the fingerprint and the line `pin = "<fingerprint>"`. With a pin, it compares the SHA-256 fingerprint of the end certificate with the pin. With an equal pin it accepts. With a different pin it refuses and names both.

The signature of the handshake always goes through `rustls::crypto::verify_tls12_signature` and `verify_tls13_signature` with the algorithms of the provider. A pin never skips it. These functions read the certificate through `webpki`, which cannot read X.509 version 1. So a certificate of version 1 is refused on each platform, also with its pin, with a refusal that names version 1. The owner chose this over a check of the raw public key, which needs code of our own for TLS 1.2.

If the roots of the system do not load, the transport refuses each connect with a `CertificateRefused`, so the world does not reconnect. The recipe logs a warning once at the start.

The server uses `rustls_platform_verifier::Verifier` as the base. A test uses `rustls::client::WebPkiServerVerifier` with a test authority, and with a CRL for the revoked case. This is the one difference between the server and a test.

Alternative: a pin of the public key (SPKI). Rejected, because the owner compares the fingerprint with `openssl x509 -fingerprint -sha256`, which hashes the whole certificate.

Alternative: a pin that only adds a certificate to the roots. Rejected by the owner: a pin means one certificate, so the roots cannot replace it.

### D4: The name check of the fallback

A certificate that falls back did not pass the name check of the base verifier. So the fallback checks the name itself. It parses the end certificate with `x509-parser`. The kind of a name is a DNS name for a DNS host, or an IP address for an IP host. If the certificate has a subject alternative name of that kind, the check uses `webpki::EndEntityCert::verify_is_valid_for_subject_name`. Wildcards then follow the rules of `webpki`. Otherwise the common name must equal the host, with no regard to ASCII case and with no wildcard. A certificate that fails the name check gets no line `pin = `. So the refusal never asks the owner to pin a certificate for another name.

### D5: The pin lives in the configuration

The server reads the pin from the resolved world at each connect, and never writes it. A changed pin takes effect after `mu config reload`, as each other field does. The design has no store of pins, no trait for one and no file in the data directory.

Alternative: a pin on first use that the server keeps in a file or writes into the configuration. Rejected by the owner after the first implementation: it needs a store, a mark for the roots, a verb to forget a pin, and writes of the server into files of the owner.

### D6: A refused certificate is its own failure

The transport returns an `io::Error` whose inner error is `CertificateRefused`, a type of `mu-core`. `Session` looks for that type with `io::Error::get_ref` and `downcast_ref`, and maps it to the new `Cause::Refused` of `crates/mu-core/src/connection.rs`. `Cause::Refused` does not reconnect, and its `end` value is `connect_failed`, so the set of values of `mu.connection.end` stays as the telemetry spec states it. The refused connect records the same disconnect event as a failed connect, then goes to `disconnected` and starts no wait.

### D7: The recipe gives a TLS world its transport

`WorldRecipe::setup` builds a `TlsTransport` for a world with `tls.enabled = true`, with the platform verifier and the pin of the world. `WorldSetup::without_transport` stays for the offline recipe. `PortalError::TlsNotSupported` becomes `PortalError::NoTransport`, with a message that names the world and says that this engine has no connection to a game.

### D8: aws-lc-rs everywhere

`rustls` takes the features `aws_lc_rs` and `prefer-post-quantum` in place of `ring`. `tonic` takes `tls-aws-lc` in place of `tls-ring`. `rcgen` turns off its default features and takes `aws_lc_rs` and `pem`. `x509-parser` keeps its `verify` feature off, because that feature pulls `ring`. If `opentelemetry-otlp` has an `aws-lc` TLS feature, it moves to that feature. Otherwise it keeps only the features that leave the provider to rustls. A task reads the documentation of both crates first. The calls that install the default provider in `crates/mu-cli/src/server.rs`, `crates/mu-cli/src/telemetry/pipeline.rs` and `crates/mu-cli/tests/support/collector.rs` install `aws-lc-rs`. A test checks that `ring` is not in the dependency tree of `mu`.

The decision page of the telemetry gave the OpenSSL license of `aws-lc-sys` as the reason for `ring`. The owner chose an exception in `deny.toml` for it. The pinned `aws-lc-sys` no longer carries the OpenSSL license. Its licenses are ISC, Apache-2.0, MIT and BSD-3-Clause, which the allow list already holds, so `deny.toml` needs no exception. A link to the new decision page replaces the old reason.

### D9: A fake game over TLS

`ScriptedGame` gets `listen_tls`, which accepts TCP connections and wraps each one in `tokio_rustls::TlsAcceptor` with a server configuration from the test. The game records the server name and the key exchange group of each handshake. The tests make their certificates with `rcgen`, as the telemetry tests do.

## Risks / Trade-offs

- [On one platform, the platform verifier reports a self-signed certificate with an error other than `UnknownIssuer`] → The fallback list is in one function. A test on each CI platform runs a self-signed game through the platform verifier.
- [`aws-lc-rs` needs a C compiler, and cmake on some targets] → A task reads its build documentation. CI runs on Linux and macOS, so a missing tool fails the build there.
- [The owner pins a certificate without a comparison] → The refusal shows the fingerprint in the form of `openssl`. The owner can compare it with the fingerprint that the game publishes. The pin is the choice of the owner.
- [A pin of an expired self-signed certificate lets an attacker with the stolen key in] → The same is true for any pin model. The pin is the choice of the owner.

## Migration Plan

None. The project has no published release.

## Requirement map

| Requirement | Decision |
|---|---|
| A TLS world connects over TLS | D1, D7 |
| The handshake names the host | D1 |
| The handshake prefers a post-quantum key exchange | D1, D8 |
| A world with no pin trusts the roots of the system | D3, D7 |
| A certificate that the roots reject shows its fingerprint | D3, D4 |
| A pinned world trusts only the pinned certificate | D3, D5 |
| The name of a certificate matches the host | D3, D4 |
| A refused certificate ends the connect | D3, D6 |
| A pin has the form of a fingerprint | D2 |
| Each field is known | D2 |
| The tables and arrays of a layer | D2 |
| A shared plugin layer cannot set the connection | D2 |
| mu world add writes a new world | D2 |
| An add reuses an existing game | D2 |
| A world reconnects after a drop | D6 |
| Worlds connect at the start or on request | D7 |

## Reuse

- `crates/mu-core/src/transport.rs`: `TlsTransport` follows `TcpTransport`.
- `crates/mu-core/src/tls.rs` (new): `TlsTransport`, `PinningVerifier`, `CertificateRefused` and `Fingerprint`, on `tokio-rustls`, `rustls`, `rustls-platform-verifier`, `x509-parser` and `sha2`.
- `crates/mu-core/src/world/layer.rs`, `resolve.rs`, `check.rs` and `mod.rs`: `TlsFields` follows `LoginFields`.
- `crates/mu-core/src/world/new_files.rs` and `crates/mu-server/src/store/worlds.rs`: the writer and the flag check of `mu world add`.
- `crates/mu-server/src/host.rs`: the recipe.
- `crates/mu-core/src/connection.rs`: `Cause::Refused`.
- `crates/mu-fake-server/src/scripted.rs`: `listen_tls` follows `listen`.
- `crates/mu-cli/tests/support/collector.rs`: the `rcgen` certificates of the tests.
- `crates/mu-cli/tests/workspace_boundary.rs`: the allowlist of crates.
- `docs/src/content/docs/decisions/tls.md` (new): follows `docs/src/content/docs/decisions/telemetry.md`.

## Invariants

- I1: A pin never skips the check of the handshake signature, in TLS 1.2 and in TLS 1.3. Enforced: `crates/mu-core/src/tls.rs`. Test: `pin_never_skips_the_tls12_signature` and `pin_never_skips_the_tls13_signature`.
- I2: A pin never skips the name check. Enforced: `crates/mu-core/src/tls.rs`. Test: the scenarios "A certificate for another name" and "A common name that a subject alternative name hides".
- I3: A refused certificate never starts a reconnect wait. Enforced: `crates/mu-core/src/session.rs`. Test: the scenario "No reconnect after a refusal".
- I4: A pinned world never accepts a certificate with another fingerprint, also one that the roots trust. Enforced: `crates/mu-core/src/tls.rs`. Test: `trusted_certificate_with_another_pin_is_refused`.
- I5: The server writes no pin and no file for TLS. Enforced: review alone, because no code path writes a pin.
- I7: A pin never goes with plain TCP. Enforced: `crates/mu-core/src/world/resolve.rs`. Test: `pin_turns_tls_on` and `pin_with_tls_off` in `crates/mu-core/tests/world_config.rs`.
- I6: `mu` does not link `ring`. The tree of `mu` is the normal and build edges from the binary of `mu-cli`. A dev edge does not count. Enforced: `Cargo.toml`. Test: `mu_links_no_ring` in `crates/mu-cli/tests/workspace_boundary.rs`, with the fixture cases `ring_through_a_dev_edge_passes` and `ring_through_a_normal_edge_fails`.

## Not covered

- Revocation on Linux. `rustls-platform-verifier` checks revocation only where the platform does, which is macOS. A certificate with an unknown issuer has no revocation data that the server can read.
- A wildcard in a common name. The fallback compares the common name exactly, and only `webpki` handles wildcards in subject alternative names.
- A host name with non-ASCII letters. `ServerName::try_from` takes the host as it is, with no conversion to punycode.
- An error of macOS that `rustls-platform-verifier` gives as `Other`, such as a certificate that the user marked as never trusted. It goes to the fallback, which still checks the name, the pin and the signature.
- A certificate of X.509 version 1. The server refuses it.
- The system trust store at the level of the binary. A test cannot add a root to it.
