# Spec Delta

## MODIFIED Requirements

### Requirement: A world reconnects after a drop
With `reconnect.mode = "backoff"`, a world SHALL connect again after a drop that the player did not ask for, and after a failed connect. A drop that the player asked for is a `Disconnect` call or a disconnect from a handler. The world SHALL NOT reconnect after such a drop. It SHALL NOT reconnect after a refused certificate or a failed read of the secret. It SHALL NOT reconnect at the stop of the server. With `reconnect.mode = "off"`, the world SHALL NOT reconnect.

#### Scenario: The game closes the connection
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected to a fake game on TCP
- **WHEN** the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `reconnecting`
- **AND** the stream later holds a connect event for `alpha/aria`

#### Scenario: The player disconnects
- **GIVEN** a configured world `alpha/aria` with the default reconnect, connected
- **WHEN** a client calls `Disconnect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no new connection

#### Scenario: Reconnect off
- **GIVEN** a configured world `alpha/aria` with `reconnect.mode = "off"`, connected
- **WHEN** the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

## REMOVED Requirements

### Requirement: A TLS world cannot connect yet
**Reason**: A world with `tls = true` now connects over TLS. The requirements of the capability `world-tls` state how.
**Migration**: None. A world with `tls = true` connects with no change to its configuration.
