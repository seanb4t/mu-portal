# Spec Delta

## ADDED Requirements

### Requirement: The server host uses the parts that its caller gives
The server host SHALL record each event in the journal that its caller gives. It SHALL run each server handler that its caller gives, in the order of the calls. It SHALL read the password of a configured world from the secret store that its caller gives. A configured world SHALL get the same setup at the start, at a reload and at an add through the API.

#### Scenario: The given journal holds the events
- **GIVEN** a host with a given journal and one configured world on a TCP port that the test listens on
- **WHEN** the host serves and the world connects
- **THEN** the given journal holds the event of the connect

#### Scenario: Each given handler runs
- **GIVEN** a host with two given handlers that count the events they get
- **WHEN** the host serves and a world connects
- **THEN** each handler counted the event of the connect

#### Scenario: The given secret store gives the password
- **GIVEN** a host with a given secret store that holds the password of a configured world with a login
- **WHEN** the world connects to a TCP port that the test listens on
- **THEN** the listener reads the login line with that password

#### Scenario: A reload and an add use the recipe of the start
- **GIVEN** a host that serves
- **WHEN** a reload adds a configured world, or the API adds one, on a TCP port that the test listens on
- **THEN** the world connects to that port
