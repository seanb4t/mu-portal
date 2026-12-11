# Spec Delta

## MODIFIED Requirements

### Requirement: The guide lists the default keys of each context
The part "Default keys" of `docs/src/content/docs/guides/client.md` SHALL hold one table for each key context: `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]`. Each table SHALL list the defaults of its context with their entries: each key, each key sequence and each wheel step. It SHALL hold no other row.

#### Scenario: The arrange table of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the fourth table of the part "Default keys"
- **THEN** it holds the row `ctrl+z` with `undo`, the row `a` with `arrange-pick-1`, and no row of a wheel step

#### Scenario: The quit rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads each table of the part "Default keys"
- **THEN** it holds the row `ctrl+c` with `quit` and the row `ctrl+d` with `quit`

#### Scenario: The wheel rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the first table of the part "Default keys"
- **THEN** it holds the row `wheel-up` with `scroll-up` and the row `wheel-down` with `scroll-down`

#### Scenario: The sequence rows of the guide
- **GIVEN** the file `docs/src/content/docs/guides/client.md` of the repository
- **WHEN** a reader reads the first table of the part "Default keys"
- **THEN** it holds the row `ctrl+g` with `leader` and the row `leader l n` with `layout-next`
