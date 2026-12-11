## MODIFIED Requirements

### Requirement: The repository holds an image of each Phase 1 game
The repository SHALL hold one Dockerfile for each of the families TinyMUX, AresMUSH and Evennia, in the tests of `mu-server`. Each base image SHALL carry a digest. The release of each game SHALL be an argument that Renovate reads: a release after a Renovate comment, or a commit of a branch that a `git-refs` custom manager of `renovate.json` reads. The TinyMUX image SHALL pin a commit of the TinyMUX `master` branch.

#### Scenario: Each family has its Dockerfile
- **WHEN** a reader lists the game directories in the tests of `mu-server`
- **THEN** the list is exactly `aresmush`, `evennia` and `tinymux`, and each one holds a `Dockerfile`

#### Scenario: Each pin is one that Renovate reads
- **WHEN** a reader reads each of the three Dockerfiles and `renovate.json`
- **THEN** each `FROM` line names an image with a tag and a `sha256` digest
- **AND** the argument that holds the release of the game follows a `# renovate:` comment that names its datasource and its package, or holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile

#### Scenario: The TinyMUX image follows master
- **WHEN** a reader reads `renovate.json`
- **THEN** one custom manager reads the TinyMUX Dockerfile of the live tests, with the datasource `git-refs`, the package `https://github.com/brazilofmux/tinymux` and the current value `master`

## ADDED Requirements

### Requirement: Text reaches each game in UTF-8
The test SHALL send a line that holds ASCII text and the text `café ✓ 日本 😀` to each game, with a command that shows the line back. The line that comes back SHALL hold the same text, because each family reads and writes UTF-8.

#### Scenario: UTF-8 on each family
- **GIVEN** a world of type `tinymux`, `aresmush` or `evennia` that logged in
- **WHEN** the world sends the line with `think` on TinyMUX, `emit` on AresMUSH or `say` on Evennia
- **THEN** a line from the game holds `café ✓ 日本 😀`

## REMOVED Requirements

### Requirement: Text reaches the game in the character set of its type
**Reason**: The type `tinymux` now reads and writes UTF-8, so no family gets `?` in place of a character. The requirement "Text reaches each game in UTF-8" replaces it.
**Migration**: A game that needs ISO-8859-1 sets `charset = "iso-8859-1"` in its game file.
