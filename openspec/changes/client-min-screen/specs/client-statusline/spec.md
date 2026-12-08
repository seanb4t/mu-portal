## MODIFIED Requirements

### Requirement: The statusline shows two lists of segments
The block `statusline` SHALL show one row. The segments of `left` SHALL start at the left edge. The segments of `right` SHALL end at the right edge. The segments of one side SHALL have ` | ` between them. A segment with no value SHALL not show, and SHALL take no separator. If the two sides do not fit, the right side SHALL show in full and the left side SHALL be cut at its end.

#### Scenario: The default segments
- **GIVEN** the configuration directory of the server holds no `clients` directory, and a server has the fake world `alpha/aria`, which is connected
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 24 starts with `alpha/aria | connected`

#### Scenario: A narrow terminal
- **GIVEN** the layout `default` is in use, `[statusline]` with `left = ["world", "notice"]` and `right = ["state"]`, the connected fake world `alpha/aria`, and a notice of 40 letters `x`
- **WHEN** the user starts `mu client` in a terminal of 40 columns
- **THEN** the row of the statusline starts with `alpha/aria | x` and ends with `connected`
