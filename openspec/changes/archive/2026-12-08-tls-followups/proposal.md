# Proposal

## Why

The suite review of the `tls` change found eleven minor items, which issue #336 tracks. Most of them make a TLS world behave differently from a plain TCP world, or give a refusal text that hides the real cause. Phase 1 closes only after #336, so this change fixes each item or records the owner's decision on it.

## What Changes

The change closes #336.

Behavior that the owner will notice:

- A TLS game can drop the TCP connection without a TLS `close_notify`. The server now ends that connection as a close, the same as for a plain TCP game. The disconnect event reads `the game closed the connection`, and the span ends with `closed` and no error status. Before, the event read `the connection failed: peer closed connection without sending TLS close_notify` and the span ended with `lost`. The owner chose this on 2026-12-08. Many MUSH servers close a TLS connection without `close_notify`.
- A TLS world can have a `host` that is not a valid TLS server name, such as `bad host`. Its connect now fails once and does not reconnect, with any reconnect mode. The world goes to the state `disconnected`. Before, a world with `reconnect.mode = "backoff"` tried again with the same error. The owner chose this on 2026-12-08.
- The marker for "a connect that only the user can fix" now covers this host error as well as a refused certificate. The type `mu_core::tls::CertificateRefused` becomes `mu_core::transport::Refused`, and `Cause::Refused` covers both cases. The span value stays `connect_failed`.
- The client configuration of TLS can fail to build, for example with a bad crypto provider. That error is now a refusal with no reconnect, the same as the host error. A reconnect cannot fix it.
- The fallback name check compares a common name with the host as an address or as a name, not as text. An IPv6 common name in another text form of the same address now matches. A final dot on the host or on the common name no longer causes a mismatch.
- In the name check, `x509-parser` or `webpki` can fail to read a certificate or its names. The refusal now says that the certificate does not parse, and gives the error of the parser. Before, the refusal said that the certificate is for another name.
- A common name that the server cannot read as text, such as a `BMPString`, is now named in the refusal as `a common name that the server cannot read`. Before, the refusal left it out with no word.
- The configuration error for a bad `tls.pin` now shows the bad value. The output of `openssl x509 -fingerprint` holds `=`. When the value holds `=`, the error tells the user to keep only the part after `=`. The server still does not accept the prefix.

Structure and tests:

- `Transport` gets a contract test suite, as the Seams rule of the Contributing pages asks. It runs against `TcpTransport`, `TlsTransport` and the fake game `ScriptedGame`.
- The world struct `mu_core::Tls` becomes `mu_core::TlsSettings`, so that it no longer differs from the module `mu_core::tls` only in case.
- The flaky TLS tests wait for the handshake count that they expect, through a new `ScriptedGame::wait_for_handshakes`. This fixes `ip_address_sends_no_name`, `dns_name_is_sent` and the other tests that use the same helper.
- The fake game gets a script step that drops the TCP connection without a TLS `close_notify`.

Decisions on the two scope notes of #336, made in this change. The owner can reverse them in review:

- The new form of the root `Cargo.toml` stays. The `taplo` step of the `hk` hooks writes that form, so the hook writes the new form again at the next commit. No file changes.
- The host test helper that waits for a successful connect stays where it is. It is already merged, and a separate change only moves it. No file changes.

Not in this change:

- No check of the `host` at configuration time. The check stays in the TLS transport, so a plain TCP world keeps any non-empty host.
- No decode of a `BMPString` or `UniversalString` common name. The refusal names such a name, but the name never matches.
- No acceptance of the `sha256 Fingerprint=` prefix in `tls.pin`.
- No change for a plain TCP world.

Untested items:

- The IPv6 forms of the common name are tested on the name check alone, not on a live connection over `::1`. The fake game listens only on `127.0.0.1`.

Where the change differs from the convention of the field: TLS treats a missing `close_notify` as a possible truncation attack, and many clients report it as an error. This change reports it as a normal close. A MUSH stream has no message boundary that a truncation can break, and the world reconnects after either cause.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-tls`: a TLS close without `close_notify` is a close. A host that TLS cannot name refuses the connect. The name check compares addresses and final dots, and names what it cannot read. The pin error shows the value with a hint.
- `world-connection`: the list of cases with no reconnect names a host that TLS cannot name, through the wider "only the user can fix" refusal.

## Impact

- `crates/mu-core/src/tls.rs`: the read path of `TlsTransport`, `TlsTransport::open`, `check_name` and `FingerprintError`.
- `crates/mu-core/src/transport.rs`: the marker `Refused` and its doc.
- `crates/mu-core/src/session.rs` and `crates/mu-core/src/connection.rs`: the check for `Refused` and the doc of `Cause::Refused`.
- `crates/mu-core/src/world/` and `crates/mu-core/src/lib.rs`: the rename of `Tls` to `TlsSettings`, with its users in `mu-cli`.
- `crates/mu-fake-server/`: the step that drops a connection, `wait_for_handshakes`, and the contract suite of `Transport` behind a feature.
- Tests in `crates/mu-core/tests/`, `crates/mu-cli/tests/tls.rs` and `crates/mu-fake-server/`.
- No new dependency. No change to the API schema or the configuration form.
