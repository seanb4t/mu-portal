# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Only mu config reload applies the worlds`
- TO: `### Requirement: Only a reload or a world write applies the worlds`

## MODIFIED Requirements

### Requirement: Only a reload or a world write applies the worlds
A write through the API other than `AddWorld` and `RemoveWorld`, such as a saved layout, SHALL NOT add, change or remove a world. `AddWorld` and `RemoveWorld` SHALL apply only the world that they name.

#### Scenario: A saved layout leaves the worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then added the good files of `beta/bryn`
- **WHEN** the user runs `mu layout use` with a built-in layout
- **THEN** an API call lists `alpha/aria` and not `beta/bryn`

#### Scenario: A world write leaves the other worlds
- **GIVEN** a server serves `<dir>` with the world `alpha/aria`, and the user then removed the character file of `alpha/aria` by hand
- **WHEN** the user runs `mu world add beta/bryn` with `--host b.example.org --port 4000 --type tinymux`
- **THEN** an API call lists `alpha/aria` and `beta/bryn`
