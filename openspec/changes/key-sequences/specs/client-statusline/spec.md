## ADDED Requirements

### Requirement: The statusline shows the next keys of a waiting sequence
WHILE a key sequence waits, the row of the statusline SHALL show a hint in place of its segments. The hint SHALL start with the steps so far, then `: `. Each next key SHALL follow, by its key name, with two spaces between them. A next key that ends a binding SHALL show the name of its entry. A next key that goes on SHALL show the group of the entries under it. IF those entries are of more than one group, THEN it SHALL show `more`. The hint SHALL be cut at the end of the row.

#### Scenario: The hint after the leader
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G
- **THEN** the row of the statusline starts with `leader: f Focus  w Worlds  p Panes  l Layouts  s Scroll  h help  c commands`

#### Scenario: The hint after a group
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G and L
- **THEN** the row of the statusline starts with `leader l: n layout-next  l layout-list  p layout-plan  a arrange`

#### Scenario: A group of more than one kind
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader x n" = "layout-next"` and `"leader x f" = "focus-next"`, and a server serves that directory
- **WHEN** the user starts `mu client` and presses Ctrl+G
- **THEN** the row of the statusline holds `x more`

#### Scenario: The segments come back
- **GIVEN** the layout `default` is in use with the built-in keys
- **WHEN** the user presses Ctrl+G and Esc
- **THEN** the row of the statusline shows its segments again
