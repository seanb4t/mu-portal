## ADDED Requirements

### Requirement: A TLS close without close_notify is a close
IF a TLS game ends the TCP connection without a TLS `close_notify`, THEN the server SHALL end the connection as a close of the game, the same as for a plain TCP game. The disconnect event SHALL read `the game closed the connection`. The span of the connection SHALL end with `closed` and with no status `error`.

#### Scenario: A game that drops the connection
- **GIVEN** a fake game over TLS on `127.0.0.1` that sends `hello` and then drops the TCP connection with no `close_notify`
- **AND** a configured world `alpha/aria` on its port with `tls.enabled = true`, the pin of its certificate and `reconnect.mode = "off"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a game event with the text `hello`
- **AND** the stream then holds a disconnect event for `alpha/aria` whose text is `the game closed the connection`

#### Scenario: The span of a dropped connection
- **GIVEN** a TLS world whose game drops the TCP connection with no `close_notify`
- **WHEN** the connection ends
- **THEN** the span `world.connection` ends with `mu.connection.end` equal to `closed` and no status `error`

### Requirement: A host that TLS cannot name refuses the connect
IF the `host` of a TLS world is neither a DNS name nor an IP address that a TLS handshake can name, THEN the connect SHALL fail before the TCP connect. Its disconnect event SHALL start with `the connect failed:`, name the `host:port`, and say that the host is not a valid server name for TLS. The world SHALL go to the state `disconnected` and SHALL NOT reconnect, with any reconnect mode.

#### Scenario: A host with a space
- **GIVEN** a configured world `alpha/aria` with `host = "bad host"`, `tls.enabled = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: bad host:` and contains `not a valid server name`
- **AND** `ListWorlds` returns `alpha/aria` in the state `disconnected`

### Requirement: A common name matches by address or by name
WHERE the name check uses the common name, a common name SHALL match an IP address `host` when it is the text of the same address, in any form that the standard text of IP addresses allows. A common name SHALL match a DNS name `host` when the two names are equal with no regard to ASCII case and to one final dot on either name.

#### Scenario: An IPv6 address in its long form
- **GIVEN** a certificate whose common name is `0:0:0:0:0:0:0:1`, with no subject alternative name
- **WHEN** the name check runs for the host `::1`
- **THEN** the check accepts the certificate

#### Scenario: A common name with a final dot
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost.`, with no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

#### Scenario: A host with a final dot
- **GIVEN** a certificate whose common name is `localhost`, with no subject alternative name
- **WHEN** the name check runs for the host `localhost.`
- **THEN** the check accepts the certificate

#### Scenario: Another address
- **GIVEN** a certificate whose common name is `::2`, with no subject alternative name
- **WHEN** the name check runs for the host `::1`
- **THEN** the check refuses the certificate

### Requirement: A refusal of the name check names what it cannot read
IF the name check cannot read a certificate, THEN the refusal SHALL say that the certificate does not parse and give the cause. It SHALL NOT say that the certificate is for another name. IF a common name of the certificate is not text that the server can read, THEN a refusal for the name SHALL contain `a common name that the server cannot read`.

#### Scenario: A certificate that the check cannot read
- **GIVEN** a certificate for `localhost` with an extension that is marked critical and that the server does not know
- **WHEN** the name check runs for the host `localhost`
- **THEN** the refusal contains `does not parse`
- **AND** the refusal does not contain `the certificate is for`

#### Scenario: A common name in a form the server cannot read
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose only common name is `localhost` as a `BMPString`, with no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains `a common name that the server cannot read`

## MODIFIED Requirements

### Requirement: A pin has the form of a fingerprint
The value of `tls.pin` SHALL be 32 pairs of hex digits joined by `:`, in either case. Another value SHALL be an error of the configuration that names the file and `tls.pin`. The error SHALL show the value. IF the value contains `=`, THEN the error SHALL tell the user to keep only the text after the last `=`.

#### Scenario: A short pin
- **GIVEN** the game `alpha` sets `tls.pin = "AB:CD"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `tls.pin`
- **AND** the exit status is 1

#### Scenario: The bad value is shown
- **GIVEN** the game `alpha` sets `tls.pin = "AB:CD"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `"AB:CD"`

#### Scenario: A pin with the prefix of openssl
- **GIVEN** the game `alpha` sets `tls.pin` to `sha256 Fingerprint=` followed by a valid fingerprint
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `sha256 Fingerprint=` and tells the user to keep only the text after `=`
- **AND** the exit status is 1
