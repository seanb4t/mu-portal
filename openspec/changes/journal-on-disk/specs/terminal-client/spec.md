## MODIFIED Requirements

### Requirement: The client follows the list of the worlds after a reload
WHEN the server tells that its list of the worlds changed, the client SHALL ask for the list again, with no restart and no key press. If a list is with the server at that time, the client SHALL ask once more after its reply. The server SHALL name its instance id with each count of the changes of its list, because each start of the server counts from 0. The client SHALL ask for the list again when the instance id or the count differs from the last pair that it saw.

#### Scenario: A new world appears
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user adds the world `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows `beta/bryn`

#### Scenario: A change during a list
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server tells that the list changed, and the reply comes
- **THEN** the client asks for the list again

#### Scenario: The watch names the instance
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** a client opens the watch of the configuration
- **THEN** its first message carries the instance id that `GetServerStatus` reports

#### Scenario: A new instance with the same count
- **GIVEN** the client holds the list of the worlds after 1 change of the list of the instance `instance-a`
- **WHEN** the watch tells 1 change of the list of the instance `instance-b`
- **THEN** the client asks for the list again
- **AND** after its reply, the same pair again asks for nothing
