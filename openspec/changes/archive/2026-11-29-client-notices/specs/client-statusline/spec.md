## MODIFIED Requirements

### Requirement: The segments of the statusline
`[statusline]` SHALL hold `left` and `right`, two lists of segments. Their defaults SHALL be `["world", "state", "notice"]` and `["idle"]`. These segments SHALL be about the world in focus:

- `world`: the world id
- `state`: `connecting`, `connected`, `disconnected` or `reconnecting`
- `connected`: the time since the world connected, while it is connected
- `idle`: the time since the last send to the world from any client
- `typed`: the count of characters in the editor with the input focus

#### Scenario: The typed count
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["typed"]` and `right = []`, and the world in focus is the fake world `alpha/aria`
- **WHEN** the user types `héllo`
- **THEN** the row of the statusline starts with `5`

#### Scenario: The state after a disconnect
- **GIVEN** the layout `default` is in use, the default segments, and the connected fake world `alpha/aria` in focus
- **WHEN** the user runs the command `/disconnect`
- **THEN** the row of the statusline starts with `alpha/aria | disconnected`

#### Scenario: The idle time after a send
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = []` and `right = ["idle"]`, and the connected fake world `alpha/aria` in focus
- **WHEN** the user types `hi` and presses Enter
- **THEN** the row of the statusline ends with a time from `0:00` to `0:09`

#### Scenario: The connected time
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["connected"]` and `right = []`, and the fake world `alpha/aria` connected at the start of the test
- **WHEN** the user starts `mu client`
- **THEN** the row of the statusline starts with a time from `0:00` to `0:09`

#### Scenario: No connected time while disconnected
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["world", "connected"]` and `right = []`, and the disconnected fake world `alpha/aria` in focus
- **WHEN** the client draws the screen
- **THEN** the row of the statusline holds `alpha/aria` and no `|`

### Requirement: No world in focus
With no world in focus, the statusline SHALL show `no world` at the left edge. If a side lists `notice`, the segment `notice` SHALL follow `no world` after ` | `. The statusline SHALL show no other segment.

#### Scenario: No worlds
- **GIVEN** the layout `default` is in use, and a server with no world
- **WHEN** the user starts `mu client`
- **THEN** the row of the statusline starts with `no world`

#### Scenario: A notice with no world
- **GIVEN** the layout `default` is in use, the default segments, and a server with no world
- **WHEN** an info notice that is not a reply comes
- **THEN** the row of the statusline starts with `no world | 💬 `

## ADDED Requirements

### Requirement: The segment notice
The segment `notice` SHALL show the newest info notice that is not a reply. It holds no world. The requirement "An info notice shows in the statusline" of `client-notices` gives its time and its style.

#### Scenario: The default left side holds the notice
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `statusline.left = ["world", "state", "notice"]` with the source `default`
