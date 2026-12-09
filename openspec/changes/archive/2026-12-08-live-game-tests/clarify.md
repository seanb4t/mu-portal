# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The requester asked for the next Phase 1 item, which is #82, and then answered the three questions below. The numbers of the goal are the numbers of these questions.

## Questions

### Q1: Which games do the live tests cover: the three Phase 1 games (TinyMUX, AresMUSH and Evennia), or also PennMUSH and RhostMUSH?

**Answer:** The three Phase 1 games. ("your game choices are fine")

### Q2: How do the tests start the games: testcontainers-rs from inside `cargo test`, off by default, or shell scripts around `docker run`?

**Answer:** testcontainers-rs, and the tests are off by default, so `mise run check` needs no Docker. ("yes, test containers")

### Q3: When does CI run the live tests: on every pull request, or in a separate job for changes to the game images, the telnet code of `mu-core` and the image pins, plus once a week?

**Answer:** A separate job, for those changes and once a week. ("yes")
