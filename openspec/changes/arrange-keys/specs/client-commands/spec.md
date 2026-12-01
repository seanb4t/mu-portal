# Spec Delta

## MODIFIED Requirements

### Requirement: Each entry has one group
Each entry of the registry SHALL have one group. The groups SHALL be, in order, `Editor`, `History`, `Scroll`, `Focus`, `Worlds`, `Panes`, `Layouts`, `Arrange`, `Modal` and `Client`. Each group SHALL hold at least one entry.

#### Scenario: Each group holds an entry
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** a row of an entry shows under each of the ten headings
- **AND** `send` shows under `Editor`, `connect` under `Worlds`, `layout-use` under `Layouts`, `modal-run` under `Modal` and `quit` under `Client`
