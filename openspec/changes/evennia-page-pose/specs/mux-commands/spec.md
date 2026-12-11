# Spec Delta

## MODIFIED Requirements

### Requirement: Evennia gets the page command it reads
WHEN a page reaches the scripts of `evennia`, the scripts SHALL join its names with commas. The game SHALL get `page`, a space, the names, ` = `, the mark and the text. IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it.

#### Scenario: Pages on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob Ann=hi`, `PAGE Bob=:waves`, `p hi` and `p`
- **THEN** stdout is the lines `page Bob,Ann = hi`, `page Bob = :waves`, `p hi` and `p`

#### Scenario: A pose with no space in a page on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob=;'s hat`, `p Bob= ;'s hat` and `p Bob=;s hat`
- **THEN** stdout is the lines `page Bob = :'s hat`, `page Bob = :'s hat` and `page Bob = :s hat`
- **AND** stderr is empty
