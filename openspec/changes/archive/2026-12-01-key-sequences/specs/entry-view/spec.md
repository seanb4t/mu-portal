## ADDED Requirements

### Requirement: The keys of an entry show its key sequences
The keys of an entry SHALL include each key sequence that binds it, after its single keys. A sequence SHALL show its steps by their key names, joined by one space. Its word `leader` SHALL show as the first key of the panes that runs `leader`: a single key first, then a wheel step. IF no key runs `leader`, THEN the word SHALL show as `leader`.

#### Scenario: A default sequence
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses F1
- **THEN** the row of `focus-next` holds `ctrl+n, ctrl+g f n`

#### Scenario: A sequence follows the leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+o" = "leader"` and `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `ctrl+o l n`

#### Scenario: A sequence with no leader key
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+g" = "none"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user starts `mu client` and presses F1
- **THEN** the row of `layout-next` holds `leader l n`
