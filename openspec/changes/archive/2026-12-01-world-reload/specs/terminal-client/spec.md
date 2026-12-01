# Spec Delta

## ADDED Requirements

### Requirement: The client follows the list of the worlds after a reload
WHEN the server tells that its list of the worlds changed, the client SHALL ask for the list again, with no restart and no key press. If a list is with the server at that time, the client SHALL ask once more after its reply.

#### Scenario: A new world appears
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user adds the world `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows `beta/bryn`

#### Scenario: A change during a list
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server tells that the list changed, and the reply comes
- **THEN** the client asks for the list again

### Requirement: A world that leaves the list leaves the screen
WHEN a successful list does not hold a world, the client SHALL hide that world and its tab, and move the focus from it to the next world. It SHALL keep the lines, the editor text and the history of the world, and SHALL show them if a later list holds the world again.

#### Scenario: A removed world leaves
- **GIVEN** `mu client` shows `alpha/aria` and `beta/bryn`, with the focus on `beta/bryn`
- **WHEN** the user removes the character file of `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows no tab of `beta/bryn`, and the focus is on `alpha/aria`

#### Scenario: A world comes back
- **GIVEN** the client hid `beta/bryn`, which had the line `hello` in its pane
- **WHEN** a later list holds `beta/bryn`, and the user gives it the focus
- **THEN** the screen shows `hello`

#### Scenario: Old events of a removed world
- **GIVEN** the journal holds events of `beta/bryn`, and the server no longer lists it
- **WHEN** the user starts `mu client`
- **THEN** the screen shows no tab of `beta/bryn`

#### Scenario: The last world leaves
- **GIVEN** the client shows only `alpha/aria`
- **WHEN** a list holds no world
- **THEN** no world has the focus, and a send shows that no world is in focus
