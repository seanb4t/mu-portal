# Spec Delta

## Purpose

Defines how a world with `tls = true` reaches its game over TLS. It covers the handshake, the trust in the roots of the system and the pin of a certificate on first use. It also covers the refusal of a certificate and the verb that forgets a pin.

## ADDED Requirements

### Requirement: A TLS world connects over TLS
WHEN a world with `tls = true` connects, the server SHALL open a TCP connection to its `host` and `port`. It SHALL then finish a TLS 1.2 or TLS 1.3 handshake before the first byte of the telnet protocol. The connect time of 10 seconds SHALL cover the TCP connect and the handshake. IF the handshake fails for a cause other than a refused certificate, THEN the connect SHALL count as a failed connect.

#### Scenario: A TLS world connects
- **GIVEN** a fake game over TLS on `127.0.0.1`, with a self-signed certificate for `127.0.0.1`
- **AND** a configured world `alpha/aria` with `tls = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`, then sends `hello`
- **THEN** the stream holds a connect event for `alpha/aria`
- **AND** the stream then holds a game event with the text `You say, "hello"`

#### Scenario: A handshake that does not end
- **GIVEN** a test listens on `127.0.0.1`, accepts each connection and sends nothing, and a configured world `alpha/aria` with `tls = true` on its port and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** within 11 seconds the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** `ListWorlds` then returns `alpha/aria` in the state `reconnecting`

#### Scenario: A game with only TLS 1.1
- **GIVEN** a test on `127.0.0.1` that answers each ClientHello with a `protocol_version` alert, and a configured world `alpha/aria` with `tls = true` on its port and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** `ListWorlds` then returns `alpha/aria` in the state `reconnecting`

### Requirement: The handshake names the host
WHERE the `host` of a TLS world is a DNS name, the handshake SHALL send it as the server name. WHERE the `host` is an IP address, the handshake SHALL send no server name.

#### Scenario: A DNS name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a certificate for `localhost`, and a configured world `alpha/aria` with `host = "localhost"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads the server name `localhost`

#### Scenario: An IP address
- **GIVEN** a fake game over TLS on `127.0.0.1` with a certificate for `127.0.0.1`, and a configured world `alpha/aria` with `host = "127.0.0.1"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads no server name

### Requirement: The handshake prefers a post-quantum key exchange
WHEN the game offers the key exchange group `X25519MLKEM768`, the handshake SHALL use it.

#### Scenario: A game that offers X25519MLKEM768
- **GIVEN** a fake game over TLS 1.3 that offers `X25519MLKEM768` and `X25519`, and a configured world `alpha/aria` with `tls = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads the key exchange group `X25519MLKEM768`

#### Scenario: A game that offers only X25519
- **GIVEN** a fake game over TLS 1.3 that offers only `X25519`, and a configured world `alpha/aria` with `tls = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

### Requirement: The roots of the system come first
WHEN the trusted roots accept the certificate of a game for its `host`, the server SHALL accept the certificate with no fingerprint. It SHALL keep the mark `roots` for the `host:port`, in place of any pin, and record no line about a pin. IF the store cannot keep the mark, THEN the connect SHALL go on, and the world SHALL record a line that names the `host:port` and the error. The server SHALL use the trust store of the system as its trusted roots.

#### Scenario: A certificate of a trusted authority
- **GIVEN** an engine whose trusted roots are a test authority, and a fake game over TLS with a certificate for `127.0.0.1` that the authority signs
- **WHEN** the world of the game connects
- **THEN** the stream holds a connect event for the world, and no `Echo` line that contains `pinned`
- **AND** the store of the pins holds the mark `roots` for the `host:port`

#### Scenario: A trusted certificate after a pin
- **GIVEN** the store of the pins holds a fingerprint for the `host:port` of a game whose certificate the test authority signs
- **WHEN** the world of the game connects
- **THEN** the store of the pins holds the mark `roots` for the `host:port`

#### Scenario: A store that cannot keep the mark
- **GIVEN** a store of pins that holds no pin and fails each write, and a game whose certificate the test authority signs
- **WHEN** the world of the game connects
- **THEN** the connect succeeds, with one line that names the `host:port` and the error of the store

### Requirement: A game that the roots trusted never falls back to a pin
WHILE the mark `roots` exists for the `host:port` of a world, the server SHALL refuse each certificate that the roots reject. The text of the disconnect event SHALL name the `host:port`, the error of the roots and `mu world forget-certificate <id>`. The mark SHALL stay.

#### Scenario: A self-signed certificate after a trusted one
- **GIVEN** a game on `127.0.0.1:<port>` whose certificate the test authority signs, and a world that connected to it once
- **AND** the game on that port now shows a self-signed certificate for `127.0.0.1`
- **WHEN** the world connects
- **THEN** the stream holds a disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>: the roots of the system trusted the game before` and names `mu world forget-certificate alpha/aria`
- **AND** the store of the pins holds the mark `roots` for `127.0.0.1:<port>`

### Requirement: The name of a certificate matches the host
IF the name of a certificate does not match the `host` of the world, THEN the server SHALL refuse the certificate. This rule SHALL also hold for a certificate that falls back to a pin. A DNS name or an IP address among the subject alternative names SHALL match. IF the certificate has no subject alternative name of the kind of the `host`, THEN its common name SHALL match instead.

#### Scenario: A certificate for another name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `other.example.org`, and a configured world `alpha/aria` with `host = "127.0.0.1"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains `other.example.org`
- **AND** the file of the pins holds no pin for that port

#### Scenario: A certificate with only a common name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost`
- **AND** the certificate has no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

#### Scenario: A common name for another host
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `other.example.org`
- **AND** the certificate has no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** the file of the pins holds no pin for that port

#### Scenario: A common name that a subject alternative name hides
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost`
- **AND** the only subject alternative name of the certificate is the DNS name `other.example.org`
- **AND** a configured world `alpha/aria` with `host = "localhost"` and `tls = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`

### Requirement: The first certificate of a game is pinned
A fallback cause is an unknown issuer, a certificate that signs itself, or the dates of the certificate. WHEN the roots reject a certificate only for fallback causes, and its `host:port` has no pin, the server SHALL pin and accept it. The pin SHALL be the SHA-256 fingerprint of the certificate, kept for the `host:port` of the world.

#### Scenario: An expired self-signed certificate
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `127.0.0.1` that expired a day ago
- **AND** a configured world `alpha/aria` with `tls = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds an `Echo` line that starts with `pinned the certificate of 127.0.0.1:<port>`, and then a connect event for `alpha/aria`

#### Scenario: Two characters on one game
- **GIVEN** a fake game over TLS with a self-signed certificate, and the worlds `alpha/aria` and `alpha/ash` on its `host` and port
- **WHEN** `alpha/aria` connects, and then `alpha/ash` connects
- **THEN** the stream holds one `Echo` line that contains `pinned`, for `alpha/aria`
- **AND** the stream holds a connect event for each world

### Requirement: A new pin shows as a line of the world
WHEN the server pins a certificate, the world SHALL record an `Echo` line with the source system before its connect event. The text SHALL be `pinned the certificate of <host>:<port>: SHA-256 <fingerprint>`. The fingerprint SHALL be upper-case hex pairs joined by `:`.

#### Scenario: The first connect to a self-signed game
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `127.0.0.1`, and no file of pins
- **AND** a configured world `alpha/aria` with `tls = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds an `Echo` line of `alpha/aria` with the source system and the text `pinned the certificate of 127.0.0.1:<port>: SHA-256 <fingerprint>`
- **AND** the stream then holds a connect event for `alpha/aria`
- **AND** the file of the pins holds the pin of `127.0.0.1:<port>`

#### Scenario: The form of the fingerprint
- **GIVEN** a self-signed certificate whose `openssl x509 -fingerprint -sha256` value is `<value>`
- **WHEN** a world pins it
- **THEN** the `Echo` line ends with `SHA-256 <value>`, in upper-case hex pairs joined by `:`

### Requirement: A pinned game must show the pinned certificate
WHILE a pin exists for the `host:port` of a world, the server SHALL compare the pin with each certificate that the roots reject. IF the fingerprint of the certificate differs from the pin, THEN the server SHALL refuse the certificate. The text of the disconnect event SHALL name the `host:port`, the pinned fingerprint, the new fingerprint and `mu world forget-certificate <id>`. The pins SHALL stay after a restart of the server.

#### Scenario: The same certificate again
- **GIVEN** the world `alpha/aria` pinned the certificate of its fake game, and the server restarted
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`, and no `Echo` line that contains `pinned`

#### Scenario: A changed certificate
- **GIVEN** the world `alpha/aria` pinned the certificate of its fake game, and the game now has another self-signed certificate for the same name
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains both fingerprints and `mu world forget-certificate alpha/aria`
- **AND** the file of the pins still holds the old fingerprint

### Requirement: A refused certificate ends the connect
IF the server refuses the certificate of a game, THEN the connect SHALL fail. Its disconnect event SHALL start with `the connect failed:` and name the `host:port` and the cause. The world SHALL go to the state `disconnected` and SHALL NOT reconnect, with any reconnect mode. IF the roots reject a certificate for a cause that is not a fallback cause, THEN the server SHALL refuse it.

#### Scenario: No reconnect after a refusal
- **GIVEN** a fake game over TLS with a self-signed certificate for `other.example.org`, and a configured world `alpha/aria` with `host = "127.0.0.1"`, `tls = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no second connection within `reconnect.initial` plus one second

#### Scenario: A revoked certificate that also expired
- **GIVEN** an engine whose trusted roots are a test authority that reports the certificate of the game as revoked
- **AND** the certificate expired a day ago
- **WHEN** the world of the game connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and names the revocation
- **AND** the store of the pins holds no pin

#### Scenario: A revoked certificate
- **GIVEN** an engine whose trusted roots are a test authority that reports the certificate of the game as revoked
- **WHEN** the world of the game connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and names the revocation
- **AND** the store of the pins holds no pin

### Requirement: The pins live in one file
The server SHALL keep the pins in the file `certificates.toml` in the directory `mu` under `XDG_DATA_HOME`. IF `XDG_DATA_HOME` is not set, empty or relative, THEN the directory SHALL be `mu` under `~/.local/share`. The place SHALL NOT depend on the journal of the server. The server SHALL create the file and its directory at the first pin.

#### Scenario: The default place of the pins
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`, and a fake game over TLS with a self-signed certificate
- **WHEN** its world connects
- **THEN** `<dir>/data/mu/certificates.toml` exists and holds the pin

#### Scenario: An empty data home
- **GIVEN** `XDG_DATA_HOME` is empty, `HOME` is `<dir>/home`, and a fake game over TLS with a self-signed certificate
- **WHEN** its world connects
- **THEN** `<dir>/home/.local/share/mu/certificates.toml` holds the pin

#### Scenario: A memory journal
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`, a server that keeps its journal in memory, and a fake game over TLS with a self-signed certificate
- **WHEN** its world connects
- **THEN** `<dir>/data/mu/certificates.toml` holds the pin

### Requirement: A bad file of pins refuses the pin
IF the file of the pins cannot be read, parsed or written, THEN a connect that needs a pin SHALL fail as a refused certificate. Its text SHALL name the file. The server SHALL NOT replace a file that it cannot parse.

#### Scenario: A file of pins that does not parse
- **GIVEN** `<dir>/data/mu/certificates.toml` holds `not toml [`, and a fake game over TLS with a self-signed certificate
- **WHEN** its world connects
- **THEN** the stream holds a disconnect event whose text starts with `the connect failed:` and names `certificates.toml`
- **AND** the file still holds `not toml [`

#### Scenario: A file of pins that does not parse and a trusted certificate
- **GIVEN** an engine whose trusted roots are a test authority, and a store of pins that cannot be read
- **AND** a fake game with a certificate that the authority signs
- **WHEN** the world of the game connects
- **THEN** the journal holds a connect event for the world
- **AND** the connect gives one line that names the `host:port` and the error of the store

### Requirement: mu world forget-certificate removes a pin
`mu world forget-certificate <game>/<character>` SHALL ask the server to remove the pin or the mark `roots` of the `host:port` of the world, through the API call `ForgetCertificate`. The command SHALL print `<id>: forgot the certificate of <host>:<port>` and exit with status 0. WHEN no pin exists for that `host:port`, it SHALL print `<id>: no certificate is pinned for <host>:<port>` and exit with status 0. The next connect SHALL pin again.

#### Scenario: Forget a pin
- **GIVEN** a server serves `<dir>/conf` on `<dir>/s.sock`, and the world `alpha/aria` pinned the certificate of its fake game on `127.0.0.1:<port>`
- **WHEN** the user runs `mu world forget-certificate alpha/aria --server unix://<dir>/s.sock`
- **THEN** stdout is `alpha/aria: forgot the certificate of 127.0.0.1:<port>`, and the exit status is 0
- **AND** the file of the pins holds no pin for `127.0.0.1:<port>`

#### Scenario: A new certificate after a forget
- **GIVEN** the world `alpha/aria` pinned a certificate, the game now has another one, and the user ran `mu world forget-certificate alpha/aria`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds an `Echo` line that names the new fingerprint, and then a connect event for `alpha/aria`

#### Scenario: No pin to forget
- **GIVEN** a server with the configured world `alpha/aria` with `tls = true` on `mux.example.org:4201`, and no pin
- **WHEN** the user runs `mu world forget-certificate alpha/aria` on its socket
- **THEN** stdout is `alpha/aria: no certificate is pinned for mux.example.org:4201`, and the exit status is 0

### Requirement: forget-certificate refuses a world it cannot act on
IF the world of `ForgetCertificate` is unknown, THEN the call SHALL fail with `not_found`. IF the world has `tls = false`, THEN the call SHALL fail with `failed_precondition`. Its message SHALL name the world and say that the world does not use TLS. A call that fails SHALL change no pin. `mu world forget-certificate` SHALL print the message to stderr and exit with status 1.

#### Scenario: An unknown world
- **WHEN** the user runs `mu world forget-certificate nowhere/nobody` on the socket of a server
- **THEN** stderr names `nowhere/nobody`, and the exit status is 1

#### Scenario: A world with TLS off
- **GIVEN** a server with the configured world `alpha/aria` with `tls = false`
- **WHEN** the user runs `mu world forget-certificate alpha/aria` on its socket
- **THEN** stderr contains `alpha/aria` and `does not use TLS`, and the exit status is 1
