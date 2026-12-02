# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How does the builder get the transport of a configured world: does the recipe in `mu-server` pick it, or does the builder take a new connector trait?

**Answer:** The recipe picks it. TCP for a world that is not TLS, and TLS (#58) later goes into the same recipe. Fake worlds come in as whole world setups. No new trait.

### Q2: The check of `server.toml` reads the telemetry table, and the telemetry code is in `mu-cli`. Does `ServerCheck` become a builder method, or does the reading of `server.toml` move into `mu-server`?

**Answer:** A builder method that `mu-cli` fills with its check. The telemetry code stays in `mu-cli`.

### Q3: Does this change add a test for the rule "`mu-cli` only composes", or does review alone enforce it?

**Answer:** Add a source-rule test. The test fails when the source of `mu-cli` names a part of the recipe or of the engine. The Contributing page for the workspace names the test as the enforcement.
