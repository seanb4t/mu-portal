# Spec Delta

## ADDED Requirements

### Requirement: The binary does not assemble the engine
The Rust source of `mu-cli` SHALL name no part of the recipe for a world. It SHALL name no part of the engine that the server host builds. The recipe parts are the TCP transport, the telnet framer, the telnet settings, the quiet login moment and the secret source of a world. The engine parts are the memory journal, the journal of the server and the `Portal`. The test of the source rules SHALL read each Rust file of `mu-cli` as tokens, so a comment or a string does not count.

#### Scenario: The source of the repository passes
- **GIVEN** the Rust files under `crates/mu-cli/src` of the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: A file that names a part of the recipe fails
- **GIVEN** a Rust file of `mu-cli` whose code names the telnet framer
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and the name

#### Scenario: A comment or a string does not count
- **GIVEN** a Rust file of `mu-cli` that names the `Portal` only in a comment and in a string
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

#### Scenario: A path to a part counts
- **GIVEN** a Rust file of `mu-cli` whose code names the memory journal by its full path through `mu_core`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file and the line
