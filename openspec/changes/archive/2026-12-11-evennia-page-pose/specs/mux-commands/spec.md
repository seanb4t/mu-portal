# Spec Delta

## MODIFIED Requirements

### Requirement: Evennia gets the page command it reads
WHEN a page reaches the scripts of `evennia`, the scripts SHALL join its names with commas. The game SHALL get `page`, a space, the names, ` = `, the mark and the text. IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it. The row of `mux-page` of `evennia` in the guide `guides/configuration.md` SHALL say that the script changes the mark `;` to `:`.

#### Scenario: Pages on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob Ann=hi`, `PAGE Bob=:waves`, `p Bob=hi; bye`, `p Bob=:a;b`, `p hi` and `p`
- **THEN** stdout is the lines `page Bob,Ann = hi`, `page Bob = :waves`, `page Bob = hi; bye`, `page Bob = :a;b`, `p hi` and `p`

#### Scenario: A pose with no space in a page on Evennia
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob=;'s hat`, `p Bob= ;'s hat`, `p Bob=;s hat` and `p Bob=;`
- **THEN** stdout is the lines `page Bob = :'s hat`, `page Bob = :'s hat`, `page Bob = :s hat` and `page Bob = :`
- **AND** stderr is empty

#### Scenario: The guide names the page of Evennia
- **WHEN** a reader reads `docs/src/content/docs/guides/configuration.md`
- **THEN** the row of `mux-page` of `evennia` in the table of the built-in scripts says that the script changes the mark `;` to `:`
