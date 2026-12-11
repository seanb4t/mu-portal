# Design

## Context

See proposal.md for the motivation. The quirks of each built-in type are TOML text in `crates/mu-core/src/world/types/`. `tinymux.toml` sets `charset = "iso-8859-1"`. `pennmush.toml` and `rhostmush.toml` extend `tinymux` and set no `charset`. The telnet framer in `crates/mu-core/src/framer.rs` answers a CHARSET request with ACCEPTED only for its own set, and its set never changes in a session. This change keeps the framer as it is.

The live TinyMUX image, `crates/mu-server/tests/games/tinymux/Dockerfile`, clones the tag in `ARG TINYMUX_VERSION` with `git clone --branch`. The Renovate preset `customManagers:dockerfileVersions` reads that argument through the `# renovate:` comment before it. The test `game_images_pin_their_releases` in `crates/mu-cli/tests/repo_config.rs` requires that comment before each `ARG *_VERSION`.

The facts about the servers come from their sources, read on 2026-12-11:

- TinyMUX `Build-2.14.0.11`: the server sends the CHARSET request `;UTF-8;ISO-8859-1;ISO-8859-2;US-ASCII;CP437` (`mux/src/telnet.cpp`, `send_charset_request`). The default for a client that does not negotiate is Latin-1, and UTF-8 is not a possible default (`mux/src/net.cpp`, `default_charset_nametab`).
- TinyMUX up to that tag reads its UTF-8 table through plain `char` (`mux/src/telnet.cpp`, `process_input_helper`). On a host where `char` is unsigned, no command gets an answer after an accept of UTF-8. The TinyMUX commit `5d1c811d` on `master` fixes it, and no tag holds it yet. A run of the live test on an arm64 image showed the failure, and a run with ISO-8859-1 passed.
- PennMUSH `188p0`: `telnet_charset` offers UTF-8 first, and `telnet_charset_sb` sets `CONN_UTF8` on an accept (`src/bsd.c`).
- RhostMUSH `9ae9a39`: the server sends a CHARSET request that holds only `UTF-8`, after a space (`src/telnet_io.c`). After an accept, it sends UTF-8 only to a player with the toggle `UTF8`, or with accents on. Each other player gets text with the accents stripped, in both modes (`src/netcommon.c`).
- The telnet spike ran PennMUSH `188p0` and RhostMUSH `9ae9a39` after a UTF-8 accept. PennMUSH sent each character outside ASCII as `?`, and RhostMUSH sent `café ✓` as `cafe ?`. For PennMUSH, the cause is the build with no ICU. It checks each input byte with `isprint()` in the C locale, on the UTF-8 path and on the other path (`src/bsd.c`, `save_command`; `hdrs/charclass.h`). So ISO-8859-1 gives the same `?` on that build, and UTF-8 is no worse on either server.

## Goals / Non-Goals

**Goals:**

- A world of the TinyMUX family accepts the UTF-8 that its game offers, with no setting by the user.
- The live TinyMUX test passes on an arm64 host and on x86-64.

**Non-Goals:**

- A change of the framer, or of the CHARSET answer.
- A detection of a game that cannot read UTF-8 (#431).
- A change of the images of the telnet spike.

## Decisions

### D1: `tinymux` sets UTF-8, and its children inherit it

`tinymux.toml` sets `charset = "utf-8"`. The tests of the scenarios of `world-config` enforce it through `mu world show`. `pennmush.toml` and `rhostmush.toml` stay without a `charset`, so they get the value of `tinymux` through `extends`. `mu world show` then names `built-in tinymux` as the source of `charset` for each of the three types.

Alternative: remove `charset` from `tinymux.toml`, so that the default `utf-8` applies. Rejected: the source of the value then reads `default`. An explicit value states the choice for the family, and the scenario "Sources of fields" keeps `built-in tinymux`.

### D2: The live TinyMUX image builds a commit of `master`

`ARG TINYMUX_VERSION` holds a commit of 40 hex digits on `master` that holds `5d1c811d`. The build stage downloads the GitHub archive of that commit with `curl` and unpacks it with `tar`. The RhostMUSH image of the telnet spike does the same (`spikes/telnet-engine/servers/rhostmush/Dockerfile`). `git` leaves the build stage. The step that gives each file a fixed time stays. The archive gives every file the time of the commit, so the step keeps the order that `make` needs: the generated files are newer than their sources and older than the files that `configure` writes.

Alternative: keep the tag and patch the one line with `sed`. The owner chose the commit pin, as RhostMUSH has (clarify.md, Q3).

### D3: A `git-refs` custom manager moves the commit

`renovate.json` gets one custom manager for `crates/mu-server/tests/games/tinymux/Dockerfile`. Its match string captures `ARG TINYMUX_VERSION=(?<currentDigest>[0-9a-f]{40})`. It sets `depNameTemplate` `brazilofmux/tinymux`, `packageNameTemplate` `https://github.com/brazilofmux/tinymux`, `currentValueTemplate` `master` and `datasourceTemplate` `git-refs`. This is the form of the RhostMUSH manager in the same file. The documentation of the `git-refs` datasource, read on 2026-12-11, gives this form: the branch in `currentValue`, and the commit in `currentDigest`. The test `tinymux_image_follows_master` enforces the fields. The preset `customManagers:dockerfileVersions` reads no line of the file, because no `# renovate:` comment stays.

### D4: The pin test accepts a commit that a custom manager reads

`pin_gaps` gets the set of release arguments that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile. A release argument with no `# renovate:` comment before it is a gap, unless it is in that set and its value is 40 lowercase hex digits. `game_images_pin_their_releases` builds the set from `renovate.json`. A manager counts if one of its `managerFilePatterns` is `/^<path>$/`, its `datasourceTemplate` is `git-refs`, and a match string is exactly `ARG <NAME>=(?<currentDigest>[0-9a-f]{40})`. A function `managed_arguments(renovate, path)` builds the set, so that a test can fail each condition alone. A new test, `tinymux_image_follows_master`, finds each manager whose `managerFilePatterns` names the TinyMUX Dockerfile. It asserts that there is exactly one, and checks the fields that the requirement names. The cases of `pin_gaps` gain these inputs. A commit of 40 lowercase hex digits with a manager is no gap. A commit with no manager is a gap. With a manager, 39 digits, 41 digits and 40 digits with one uppercase letter are each a gap. The cases of `managed_arguments` fail each condition alone: another path, the datasource `github-tags`, another argument name, and a match string that captures `currentValue`.

### D7: A framer test sends the request of each family

The framer test file `crates/mu-core/tests/telnet_framer.rs` gets `charset_request_of_each_family`. It gives a UTF-8 framer the CHARSET request of TinyMUX, of PennMUSH and of RhostMUSH, as their sources send them, and asserts ACCEPTED `UTF-8` for each. The RhostMUSH request has a space as its separator and one name. The test changes no code of the framer. It proves that the type `tinymux` gets the UTF-8 that each of the three servers offers.

### D5: The live test expects UTF-8 back from TinyMUX

The `echoed` text of `TINYMUX` in `crates/mu-server/tests/live_games.rs` becomes `café ✓ 日本 😀`, and the comment about ISO-8859-1 goes.

### D6: The documentation states the new value and the way out

The configuration guide (`docs/src/content/docs/guides/configuration.md`) says, after the table of the built-in types, that the TinyMUX family reads and writes UTF-8. It also gives the fix for a TinyMUX game on an ARM host that answers nothing after the login: `charset = "iso-8859-1"` in the game file. The decision page of the telnet engine keeps the table of the spike as a record. Its list of quirks and its part "Not tested" state the cause of the stall and the new character set. The page of the world-type profiles gets another example of a quirk. No page names a GitHub issue or a commit, and no page states a version. Review alone enforces this decision, because no test reads the prose of a page.

## Requirement map

| Requirement | Decision |
|---|---|
| A layer names its parent with extends | D1 |
| Built-in types set only quirks | D1 |
| The quirks of the built-in types | D1, D7 |
| The repository holds an image of each Phase 1 game | D2, D3, D4 |
| Text reaches each game in UTF-8 | D2, D5 |

## Reuse

- The commit pin of the TinyMUX image follows `spikes/telnet-engine/servers/rhostmush/Dockerfile`, in `crates/mu-server/tests/games/tinymux/Dockerfile`.
- The custom manager follows the RhostMUSH manager of `renovate.json`.
- The pin test extends `pin_gaps` and `game_images_pin_their_releases` in `crates/mu-cli/tests/repo_config.rs`, and reads `renovate.json` with `serde_json`, as that file already does.
- The new scenario of `world-config` follows `built_in_type_that_extends_another` in `crates/mu-cli/tests/world_config.rs`.

## Invariants

- I1: `pennmush` and `rhostmush` set no `charset`, so they read and write the set of `tinymux`. Enforced: `crates/mu-core/src/world/types/pennmush.toml`, `crates/mu-core/src/world/types/rhostmush.toml`. Test: `character_set_of_the_tinymux_family` in `crates/mu-cli/tests/world_config.rs`.
- I2: Renovate reads the release of each game image. Enforced: `renovate.json`, `crates/mu-server/tests/games/tinymux/Dockerfile`. Test: `game_images_pin_their_releases` in `crates/mu-cli/tests/repo_config.rs`.

## Not covered

- A TinyMUX release before the fix on a host where `char` is unsigned. It logs the user in and answers nothing. The user sets `charset = "iso-8859-1"`. The follow-up issue #431 holds a warning.
- A game of the family that offers no CHARSET. It reads Latin-1, and mu writes UTF-8, so a character outside ASCII arrives wrong. Each of the three servers offers CHARSET in its source.
- PennMUSH and RhostMUSH in a live test. The repository has no live image of them. The spike transcripts, the reading of their sources and `charset_request_of_each_family` cover them. A PennMUSH build with no ICU, and a RhostMUSH player with no accent toggle, lose the characters outside ASCII. ISO-8859-1 loses the same characters there.
- The aarch64 failure on CI. The games workflow runs on x86-64, where the old tag also passes. A run of `mise run test:games` on an arm64 host covers it, and the tasks ask for one.
- The build of a later `master` commit. Each Renovate pull request runs the games workflow, which builds the image.
