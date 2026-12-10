# Spec Delta

## ADDED Requirements

### Requirement: The commands in their TinyMUX form work on each live game
For each family, the test SHALL send an emit, an `@emit`, a pose and a page in their TinyMUX form. Each line SHALL go through the scripts of the built-in type. The page SHALL go to the account of the world. Each line SHALL hold a text that no other line holds. For each line, a line from the game that does not hold the line as sent SHALL hold that text. AresMUSH refuses a page to the sender alone, so its check SHALL find the answer of the game to the page instead.

#### Scenario: The commands on TinyMUX
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p wizard=:` with a fourth text
- **THEN** for each text, a line from the game holds it

#### Scenario: The commands on AresMUSH
- **GIVEN** a world of type `aresmush` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p Headwiz,Headwiz=:` with a fourth text
- **THEN** for each of the first three texts, a line from the game holds it
- **AND** a line from the game holds `You can't PM just yourself.`

#### Scenario: The commands on Evennia
- **GIVEN** a world of type `evennia` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `;'s` with a third text, and `p admin=:` with a fourth text
- **THEN** for each of the first two texts, a line from the game holds it
- **AND** a line from the game holds `admin's` and the third text
- **AND** a line from the game holds `admin` and the fourth text

#### Scenario: A refused page on Evennia reaches no game
- **GIVEN** a world of type `evennia` that logged in
- **WHEN** the world sends `p admin=;'s` with a text, and then `:` with a second text
- **THEN** the journal holds one echo event with `Evennia has no pose with no space in a page.`
- **AND** a line from the game holds the second text
- **AND** no line from the game before it holds the first text
