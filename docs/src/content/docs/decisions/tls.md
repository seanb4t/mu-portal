---
title: TLS
description: A TLS world trusts the roots of the system first, then a pin of the certificate on first use, with the crypto provider aws-lc-rs.
sidebar:
  order: 28
---

## Decision

A world with `tls = true` connects with TLS 1.2 or TLS 1.3, through `tokio-rustls`. The TCP connect and the handshake share the connect time of 10 seconds. If the host is a DNS name, the handshake sends it as the server name (SNI). If the host is an IP address, the handshake sends no server name.

### Trust

The server trusts the roots of the system first, through `rustls-platform-verifier`. So macOS and Linux each use their own trust store. A certificate that the roots accept needs no fingerprint. The server keeps the mark `roots` for its `host:port`, in place of any old pin. A later certificate that the roots refuse does not fall back to a pin for that `host:port`, and the server refuses it.

Some certificates fail the roots only because of an unknown issuer, a certificate that signs itself, or the dates. Such a certificate falls back to a pin. A certificate that signs itself and says that it is an authority counts too. On macOS, the platform gives some of these causes as an error that rustls does not name, such as an untrusted root or an expired certificate. Such an error also falls back to a pin, and the name check still applies. The platform gives a wrong key purpose as such an error too, on Linux and on macOS, so that certificate also falls back. For a date error or such an error of the platform, the server asks the roots again at a time inside the dates of the certificate. So a revoked certificate that also expired is still refused, where the platform checks revocation.

A pin is the SHA-256 fingerprint of the whole certificate, which the server keeps for the `host:port` of the game.

- The name of the certificate must match the host, on the pin path too. A DNS name or an IP address in the subject alternative names must match. If the certificate has no subject alternative name of that kind, its common name must equal the host.
- At the first connect to a `host:port` with no pin, the server pins the certificate and goes on. The world records a line from the system that names the `host:port` and the fingerprint.
- At a later connect, the certificate must have the pinned fingerprint.
- The check of the handshake signature never stops for a pin.

The server refuses each other certificate, such as a certificate for another name, a revoked certificate or a bad signature. It also refuses a handshake that the key of the certificate did not sign, and a fingerprint that differs from the pin. A refused certificate ends the connect, and the world does not connect again by itself. `mu world forget-certificate` removes the pin of a world, so that the next connect pins the new certificate.

A Linux system with no root certificate gives no roots. Then each TLS world fails its connect with the reason, and the other worlds connect.

The pins are in the file `certificates.toml` in the directory `mu` under `XDG_DATA_HOME`. If that variable is not set, empty or relative, the directory `mu` is under `~/.local/share`.

### Crypto provider

Each part of the workspace that uses rustls uses the provider `aws-lc-rs`: the game connections, the telemetry export and the certificates of the tests. A test makes sure that the binary does not link `ring`. The feature `prefer-post-quantum` of rustls puts the hybrid post-quantum key exchange `X25519MLKEM768` first. If the game does not offer it, the handshake uses `X25519`.

The licenses of `aws-lc-sys` are ISC, Apache-2.0, MIT and BSD-3-Clause, which the list of `deny.toml` already allows. The build of `aws-lc-sys` needs a C compiler on Linux and on macOS, and no other tool.

## Reason

The roots of the system cover a game with a certificate from a public authority, and an authority that the owner installed. Many games run with a certificate that signs itself, or with one that expired. A pin on first use, as the `accept-new` choice of SSH does, lets the owner play such a game and still notices a changed certificate. The fingerprint has the form of `openssl x509 -fingerprint -sha256`, so the owner can compare the two.

The mark of the roots stops a downgrade. Without it, a host on the network path can show a self-signed certificate for a game that the roots trust. The server then pins that certificate with no question. The mark protects only after one connect that the roots trusted. A first connect, a connect after `mu world forget-certificate` and a connect after the loss of the pins file still pin a self-signed certificate. A line `"<host>:<port>" = "roots"` in the pins file before the first connect closes that gap. A game that renews its certificate from an authority needs no step by the owner, because the mark holds no fingerprint.

The name check on the pin path stops a certificate for another host from passing as a pin. The common name counts only with no subject alternative name of that kind, because many certificates of games carry only a common name.

No switch turns the verification off. A world with `tls = true` either proves the certificate or keeps a pin of it.

`aws-lc-rs` offers the post-quantum key exchange, and the project prefers post-quantum cryptography. One provider for the whole workspace keeps one crypto library in the binary.

## Source

The OpenSpec change `tls` recorded it. The `world-tls` capability holds the requirements. The guide [The configuration](/guides/configuration/) describes `tls` and the pins.
