## MODIFIED Requirements

### Requirement: The client follows the list of the worlds after a reload
WHEN the server tells that its list of the worlds changed, the client SHALL ask for the list again, with no restart and no key press. If a list is with the server at that time, the client SHALL ask once more after its reply. WHEN the client resumes its stream, it SHALL also ask for the list again, and count the changes of the list from 0, because the server can be a new instance with the same journal.

#### Scenario: A new world appears
- **GIVEN** `mu client` is attached to a server with the world `alpha/aria`
- **WHEN** the user adds the world `beta/bryn` and runs `mu config reload`
- **THEN** the screen shows `beta/bryn`

#### Scenario: A change during a list
- **GIVEN** the client asked for the list of the worlds, and the reply did not come yet
- **WHEN** the server tells that the list changed, and the reply comes
- **THEN** the client asks for the list again

#### Scenario: A resume asks for the list
- **GIVEN** the client holds the list of the worlds after 3 changes of the list
- **WHEN** the stream resumes, the reply to the list comes, and the server tells that the list changed once
- **THEN** the client asks for the list at the resume and again after the change
