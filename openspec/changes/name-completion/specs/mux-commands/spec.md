## MODIFIED Requirements

### Requirement: Each built-in type holds its command scripts
Each built-in type SHALL hold these scripts, with these ids: `tinymux` holds `mux-emit`, `mux-page` and `mux-whisper`. `pennmush` holds none, and uses those of `tinymux`. `rhostmush` holds `mux-emit` and `mux-page`. `aresmush` holds `mux-page`. `evennia` holds `mux-pose`, `mux-page` and `mux-whisper`.

#### Scenario: The scripts of a PennMUSH world
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, in that order, and each one once

#### Scenario: The scripts of a RhostMUSH world
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout lists the scripts `mux-emit`, `mux-page` and `mux-whisper`, in that order, and each one once

### Requirement: PennMUSH pages a list with spaces
WHEN a page with a comma and no double quote in its list reaches the scripts of `pennmush`, the game SHALL get the command word as typed, a space, the names with spaces between them, `=`, the mark and the text. A name that holds a space SHALL be in double quotes. Each other page SHALL pass as typed.

#### Scenario: A list with commas on PennMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,Bob=:waves`, `page Bob Ann=hi`, `p "Jo Ann" Bob=hi` and `p Bob= :waves`
- **THEN** stdout is the lines `p "Jo Ann" Bob=:waves`, `page Bob Ann=hi`, `p "Jo Ann" Bob=hi` and `p Bob= :waves`

### Requirement: RhostMUSH doubles the backslash and pages a list with commas
WHEN an emit with a backslash reaches the scripts of `rhostmush`, the game SHALL get `\\` and the text. An emit in the form `emit` SHALL become `@emit`, as on `tinymux`. WHEN a page with a comma and no double quote in its list reaches the scripts, the game SHALL get the command word as typed, the names with commas and no space between them, `=`, the mark and the text. A name with a space SHALL be in double quotes. Each other page SHALL pass as typed.

#### Scenario: Emit on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `\\hi` and `emit hi`
- **THEN** stdout is the lines `\\hi`, `\\hi` and `@emit hi`

#### Scenario: A page on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob, Ann=hi` and `p Bob Ann=hi`
- **THEN** stdout is the lines `p Bob,Ann=hi` and `p Bob Ann=hi`

#### Scenario: A name with a space on RhostMUSH
- **GIVEN** `games/alpha.toml` sets `extends = "rhostmush"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,=hi`, `p Jo Ann, Bob=:waves` and `p "Jo Ann",Bob=hi`
- **THEN** stdout is the lines `p "Jo Ann"=hi`, `p "Jo Ann",Bob=:waves` and `p "Jo Ann",Bob=hi`

## ADDED Requirements

### Requirement: TinyMUX pages and whispers a list with commas
This requirement holds for a page on `tinymux` and `pennmush`, and for a whisper on `tinymux`, `pennmush` and `rhostmush`. WHEN such a line with a comma and no double quote in its list reaches the scripts, they SHALL join its names with spaces, and put a name that holds a space in double quotes. The game SHALL get the command word as typed, a space, the names, `=`, the mark and the text. Each other page and whisper SHALL pass as typed.

#### Scenario: A page on TinyMUX
- **GIVEN** `games/alpha.toml` sets `extends = "tinymux"`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Jo Ann,=hi`, `page Jo Ann, Bob=:waves`, `p Bob Ann=hi`, `p "Jo Ann", Bob=hi` and `p hello, you`
- **THEN** stdout is the lines `p "Jo Ann"=hi`, `page "Jo Ann" Bob=:waves`, `p Bob Ann=hi`, `p "Jo Ann", Bob=hi` and `p hello, you`

#### Scenario: A whisper on TinyMUX and its children
- **GIVEN** `games/alpha.toml` sets `extends` to `tinymux`, `pennmush` or `rhostmush`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `w Jo Ann, Bob=hi` and `w Bob=hi`
- **THEN** stdout is the lines `w "Jo Ann" Bob=hi` and `w Bob=hi`
