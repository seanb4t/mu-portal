# Proposal

## Why

A world with `tls = true` cannot connect today, and the server refuses it. The owner plays on games that offer TLS, and the plain TCP connection sends the password in clear text. This change is the last change of the Phase 1 plan. The GitHub issue #58 tracks it.

## What Changes

- A world with `tls = true` connects over TLS 1.2 or TLS 1.3. The server uses `tokio-rustls` behind the `Transport` trait. The TCP connect and the TLS handshake share the existing connect time of 10 seconds.
- If the host is a DNS name, the server sends it as the server name (SNI). If the host is an IP address, the server sends no server name.
- The server trusts the root certificates of the system first. It uses `rustls-platform-verifier`, so macOS and Linux use their own trust stores.
- Some certificates fail the roots only because of an unknown issuer, a certificate that signs itself, or the dates. For those, the server falls back to a pin. A pin is the SHA-256 fingerprint of the certificate, which the server keeps for the `host:port` of the game.
  - The name of the certificate must match the host in every case. A DNS name or an IP address in the subject alternative names must match. If the certificate has no subject alternative name of that kind, its common name must match.
  - At the first connect to a `host:port` with no pin, the server pins the certificate and goes on. The world records an `Echo` line from the system, before its connect event, that names the `host:port` and the fingerprint.
  - At a later connect, the certificate must have the pinned fingerprint.
- The server refuses each other certificate: a name that does not match, a revoked certificate, a bad signature, and a fingerprint that differs from the pin. A refused certificate ends the connect with a disconnect event that starts with `the connect failed:` and names the cause. A world does not reconnect after a refused certificate, with any reconnect mode. Other handshake failures, such as a reset or the timeout, count as a failed connect and reconnect under `backoff`.
- A new verb, `mu world forget-certificate <game>/<character>`, removes the pin of the `host:port` of that world. The next connect then pins the certificate again. The verb uses a new API call, `ForgetCertificate`.
- The server keeps the pins in the file `certificates.toml` in the data directory of `mu`: `$XDG_DATA_HOME/mu`, else `~/.local/share/mu`. That is the default directory of the journal.
- The whole workspace moves from the `ring` crypto provider to `aws-lc-rs`, telemetry and the test certificates included. With the `rustls` feature `prefer-post-quantum`, the handshake prefers the hybrid post-quantum group `X25519MLKEM768`. If the game does not offer that group, it uses `X25519`.
- The licenses of `aws-lc-sys` are ISC, Apache-2.0, MIT and BSD-3-Clause, which the allow list of `deny.toml` already holds. `deny.toml` does not change.
- **BREAKING**: the requirement "A TLS world cannot connect yet" goes away, together with its error in `mu-core`. `Connect` on a world with `tls = true` no longer fails with `failed_precondition`.

## Choices the owner will notice

- Defaults: TLS is off unless a world sets `tls = true`. The pin of a new `host:port` happens with no question.
- Refusals: a certificate for another name, a revoked certificate, a changed fingerprint, and a game that offers only TLS 1.0 or TLS 1.1. rustls does not support TLS 1.0 or TLS 1.1.
- Limits: the connect time of 10 seconds now covers the TCP connect and the handshake.
- Pins belong to a `host:port`, not to a world. Two characters on one game share one pin, and `forget-certificate` on one of them forgets it for both.
- A certificate that the roots accept needs no fingerprint. The server marks its `host:port` as trusted by the roots, in place of any old pin. A later certificate that the roots refuse does not fall back to a pin for that `host:port`, and is refused until `forget-certificate` removes the mark. So an attacker cannot replace the certificate of a trusted game with a self-signed one. A game can move from a self-signed certificate to one that the roots accept with no step by the owner.
- The fingerprint shows as SHA-256 in upper-case hex pairs joined by `:`. That is the form of `openssl x509 -fingerprint -sha256`, so the owner can compare the two.
- A renewed self-signed certificate has a new fingerprint, even with the same key, so the owner runs `forget-certificate` after each renewal.
- `forget-certificate` on a world with `tls = false` fails and says that the world does not use TLS. On a world with no pin, it succeeds and says that no certificate was pinned.
- The build needs a C compiler for `aws-lc-rs`, on Linux and on macOS.
- Untested: the trust of a real system root store at the level of the binary. A test cannot add a root to the store of the system. A test of `mu-core` checks the root path with a test authority instead. No test connects to a real game over TLS.

## Where this differs from the convention of the field

- A pin on first use with no question is the `accept-new` model of SSH, not the model of a browser. A browser refuses a self-signed certificate.
- If the certificate has no subject alternative name of that kind, the common name counts. Otherwise it does not. Browsers ignore the common name. Many self-signed certificates of MU servers carry only a common name.
- The pin ignores the dates of the certificate. A browser refuses an expired certificate.
- The issue #58 says "no contract changes". The change adds one API call, `ForgetCertificate`. It changes no existing call.
- The goal puts TLS behind the transport seam. The change also changes that seam: `Transport::connect` returns the stream and lines for the world, so that the TLS transport can report a new pin.

## What is not in this change

- Client certificates, STARTTLS, and a plain connection that turns into TLS later.
- A per-world file of extra authorities, and a switch that turns verification off.
- A question to the owner before the first pin, and a view of the pins in the terminal client or in `mu world show`.
- TLS 1.0 and TLS 1.1.
- Encrypted Client Hello, OCSP stapling as a requirement, and certificate transparency.
- A move of the pins into the journal, and the ML-DSA and ML-KEM work on the journal.

## Capabilities

### New Capabilities

- `world-tls`: how a world with `tls = true` reaches its game: the handshake, the trust in the roots, the pin on first use, the refusals, and the verb `mu world forget-certificate`.

### Modified Capabilities

- `world-connection`: the refusal of a TLS world goes away, the connect time covers the handshake, and a world does not reconnect after a refused certificate.
- `world-sessions`: the scenario "A failed connect at the start" uses a TLS world to make a connect fail. It needs another cause of failure.
- `client-bootstrap`: `mu world forget-certificate` takes the URL of the server as the other client verbs do.

## Impact

- `mu-core`: a TLS transport beside `TcpTransport`, and a certificate verifier that falls back to a pin. A trait for the store of the pins gets contract tests. `PortalError::TlsNotSupported` and `WorldSetup::without_transport` for TLS go away.
- `mu-server`: the file store of the pins, the host recipe that gives a TLS world its transport, and the `ForgetCertificate` call.
- `mu-proto`: the `ForgetCertificate` call.
- `mu-client` and `mu-cli`: the verb `mu world forget-certificate`.
- `mu-fake-server` or the test support: a fake game over TLS, with certificates from `rcgen`.
- Dependencies: `tokio-rustls`, `rustls-platform-verifier`, `x509-parser` and `sha2` enter `mu-core` through `[workspace.dependencies]`. `rustls`, `opentelemetry-otlp`, `tonic` and `rcgen` move from their `ring` features to `aws-lc-rs`. The allowlist in `crates/mu-cli/tests/workspace_boundary.rs` grows.
- Documentation: the pages `index.md`, `guides/first-run.md` and `guides/configuration.md` stop saying that a TLS world cannot connect. The configuration guide explains TLS, the pins and `forget-certificate`. A new decision page covers the trust model and the crypto provider.
