# Proposal

## Why

A world with TLS on cannot connect today, and the server refuses it. The owner plays on games that offer TLS, and the plain TCP connection sends the password in clear text. This change is the last change of the Phase 1 plan. The GitHub issue #58 tracks it.

## What Changes

- **BREAKING**: the field `tls` of a world becomes a table with two fields. `enabled` turns TLS on. `pin` is the SHA-256 fingerprint of the one certificate that the world trusts. `mu world add --tls` writes `enabled` in the table.
- A world with TLS on connects over TLS 1.2 or TLS 1.3. The server uses `tokio-rustls` behind the `Transport` trait. The TCP connect and the TLS handshake share the existing connect time of 10 seconds.
- If the host is a DNS name, the server sends it as the server name (SNI). If the host is an IP address, the server sends no server name.
- With no pin, the server trusts only the root certificates of the system. It uses `rustls-platform-verifier`, so macOS and Linux use their own trust stores.
- With a pin, the server trusts only the certificate whose SHA-256 fingerprint is the pin, also a certificate that the roots trust.
  - The roots can reject the pinned certificate only because of an unknown issuer, a certificate that signs itself, or the dates. Each other error of the roots, such as a revocation, refuses it.
  - The name of the certificate must match the host. A DNS name or an IP address in the subject alternative names must match. If the certificate has no subject alternative name of that kind, its common name must match.
- The roots can reject the certificate of a world with no pin for those same causes, with a name that matches. The disconnect event then shows its fingerprint and the line `pin = "<fingerprint>"` for the table `tls`. The owner compares the fingerprint, adds the line and runs `mu config reload`.
- The server refuses each other certificate: a name that does not match, a revoked certificate, a bad signature, and a fingerprint that differs from the pin. A refused certificate ends the connect with a disconnect event that starts with `the connect failed:` and names the cause. A world does not reconnect after a refused certificate, with any reconnect mode. Other handshake failures, such as a reset or the timeout, count as a failed connect and reconnect under `backoff`.
- A pin turns TLS on when no layer sets `enabled`, with a warning in the log. A pin beside `enabled = false` is an error of the configuration, so a pin never goes with plain TCP.
- The server refuses a certificate of X.509 version 1, also with its pin, because rustls cannot read it. The refusal says so.
- If the roots of the system do not load, the server logs a warning at the start, and each TLS world refuses its connect with no reconnect.
- The server never writes a pin and keeps no file of its own for TLS. `mu world show` shows `enabled` and `pin` with the file that sets each one.
- The whole workspace moves from the `ring` crypto provider to `aws-lc-rs`, telemetry and the test certificates included. With the `rustls` feature `prefer-post-quantum`, the handshake prefers the hybrid post-quantum group `X25519MLKEM768`. If the game does not offer that group, it uses `X25519`.
- The licenses of `aws-lc-sys` are ISC, Apache-2.0, MIT and BSD-3-Clause, which the allow list of `deny.toml` already holds. `deny.toml` does not change.
- **BREAKING**: the requirement "A TLS world cannot connect yet" goes away, together with its error in `mu-core`. `Connect` on a world with TLS on no longer fails with `failed_precondition`.

## Choices the owner will notice

- Defaults: TLS is off unless a world sets `enabled = true` in its table `tls`. No world has a pin unless the owner writes one.
- A game with a self-signed certificate needs one step before its first connect: the owner adds the pin that the refusal shows.
- A pin belongs to the layer that sets it. A pin in `games/<game>.toml` serves each character of that game.
- A pin trusts one certificate and nothing else. A game that moves to a certificate that the roots trust is refused until the owner removes the pin.
- Refusals: a certificate for another name, a revoked certificate, and a fingerprint that differs from the pin. A game that offers only TLS 1.0 or TLS 1.1 is refused too. rustls does not support TLS 1.0 or TLS 1.1.
- Limits: the connect time of 10 seconds now covers the TCP connect and the handshake.
- The fingerprint shows as SHA-256 in upper-case hex pairs joined by `:`. That is the form of `openssl x509 -fingerprint -sha256`, so the owner can compare the two. The configuration accepts the hex digits in either case.
- A renewed self-signed certificate has a new fingerprint, even with the same key, so the owner changes the pin after each renewal.
- The build needs a C compiler for `aws-lc-rs`, on Linux and on macOS.
- Untested: the trust of a real system root store at the level of the binary. A test cannot add a root to the store of the system. A test of `mu-core` checks the root path with a test authority instead. No test connects to a real game over TLS.

## Where this differs from the convention of the field

- A pin of the whole certificate is stricter than a browser, which trusts any certificate that the roots trust. It is the model of a known-hosts line of SSH that the owner writes.
- If the certificate has no subject alternative name of that kind, the common name counts. Otherwise it does not. Browsers ignore the common name. Many self-signed certificates of MU servers carry only a common name.
- The pin ignores the dates of the certificate. A browser refuses an expired certificate.

## What is not in this change

- Client certificates, STARTTLS, and a plain connection that turns into TLS later.
- A per-world file of extra authorities, and a switch that turns verification off.
- A pin on first use, a question to the owner before a pin, and a verb that writes or removes a pin.
- More than one pin for a world.
- TLS 1.0 and TLS 1.1.
- Encrypted Client Hello, OCSP stapling as a requirement, and certificate transparency.

## Capabilities

### New Capabilities

- `world-tls`: how a world with TLS on reaches its game: the handshake, the trust in the roots or in a pin, the name check and the refusals.

### Modified Capabilities

- `world-config`: the field `tls` becomes a table with `enabled` and `pin`, and a shared plugin layer cannot set either field.
- `world-editing`: `mu world add --tls` writes `enabled` in the table `tls`.
- `world-connection`: the refusal of a TLS world goes away, the connect time covers the handshake, and a world does not reconnect after a refused certificate.
- `world-sessions`: the scenario "A failed connect at the start" uses a TLS world to make a connect fail. It needs another cause of failure.

## Impact

- `mu-core`: the table `tls` of a layer and of a resolved world. A TLS transport beside `TcpTransport`, and a certificate verifier for the roots and the pin. `PortalError::TlsNotSupported` and `WorldSetup::without_transport` for TLS go away.
- `mu-server`: the host recipe that gives a TLS world its transport, and the writer of `mu world add`.
- `mu-proto`: no change. `mu-cli`: the flag `--tls` writes the table.
- `mu-fake-server` or the test support: a fake game over TLS, with certificates from `rcgen`.
- Dependencies: `tokio-rustls`, `rustls-platform-verifier`, `x509-parser` and `sha2` enter `mu-core` through `[workspace.dependencies]`. `rustls`, `opentelemetry-otlp`, `tonic` and `rcgen` move from their `ring` features to `aws-lc-rs`. The allowlist in `crates/mu-cli/tests/workspace_boundary.rs` grows.
- Documentation: the pages `index.md`, `guides/first-run.md` and `guides/configuration.md` stop saying that a TLS world cannot connect. The configuration guide explains the table `tls`, the pin and the fingerprint. A new decision page covers the trust model and the crypto provider.
