# Proposal

## Why

The GitHub issue #413 tracks this change, and the change closes it. The built-in type `tinymux` sets `charset = "iso-8859-1"`. The telnet framer accepts a CHARSET request only for its own character set. So a world of `tinymux`, `pennmush` or `rhostmush` refuses the UTF-8 that the game offers, and each character outside ISO-8859-1 is lost. The Phase 1 acceptance night (#340) found it on a TinyMUX game, where another client got UTF-8 from the same game.

The sources of the three servers decide the new value:

- TinyMUX offers UTF-8 first in its CHARSET request and reads UTF-8 after an accept. Without CHARSET it reads only ASCII, CP437, Latin-1 or Latin-2 (`mux/src/net.cpp`, `default_charset_nametab`).
- PennMUSH `188p0` offers UTF-8 first and converts each direction after an accept (`src/bsd.c`, `telnet_charset_sb`).
- RhostMUSH offers only UTF-8 in its CHARSET request (`src/telnet_io.c`). Today mu refuses it.

## What Changes

- **BREAKING**: The built-in type `tinymux` sets `charset = "utf-8"`. The types `pennmush` and `rhostmush` get the value from `tinymux` and set no `charset` of their own.
- The live TinyMUX image builds from a commit of the TinyMUX `master` branch, not from the tag `Build-2.14.0.11`. On a host where `char` is unsigned, such as Linux on aarch64, TinyMUX releases up to that tag stop reading input after an accept of UTF-8. The fix is on `master` and in no tag yet. The image of the live tests on an Apple Silicon Mac is such a host.
- `renovate.json` gets a custom manager that moves the TinyMUX commit along `master`, as it does for the RhostMUSH commit of the telnet spike.
- **BREAKING**: The live TinyMUX test expects the text `café ✓ 日本 😀` back, not `café ? ?? ?`. The requirement "Text reaches each game in UTF-8" of `live-games` replaces "Text reaches the game in the character set of its type".

The configuration guide and two decision pages also change, as D6 of design.md says. They state the new character set, the cause of the TinyMUX stall and the way out for an older TinyMUX on an ARM host. No requirement holds them, because no test reads the prose of a page. Review alone checks them.

Not in this change:

- The telnet framer. A CHARSET answer still does not change its character set (owner decision on #413, option A).
- A warning for a `tinymux` world in UTF-8 that is silent after its login. The follow-up issue #431 holds it.
- The `[keepalive]` tables of the type files. #412 and #426 redesign them.
- The Dockerfiles of the telnet spike. They record the spike.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-config`: the built-in type `tinymux` sets `charset = "utf-8"`. The scenarios that show the character set of `tinymux`, `pennmush` and `rhostmush` show `utf-8`.
- `live-games`: TinyMUX gets UTF-8 text back, so a new requirement replaces the one on the character set of each type. The TinyMUX image pins a commit of `master` that a custom manager of `renovate.json` reads, in place of a release with a Renovate comment.

## Choices the owner will notice

- If the game offers UTF-8, each world of `tinymux`, `pennmush` or `rhostmush` with no `charset` of its own now accepts it. A game file that sets `charset = "iso-8859-1"` keeps it.
- A TinyMUX game on a host where `char` is unsigned, with a release before the fix, logs the user in and then answers nothing. The user must set `charset = "iso-8859-1"`. mu does not detect it in this change (#431).
- A TinyMUX game that offers no CHARSET reads Latin-1, while mu writes UTF-8. TinyMUX always offers CHARSET, so no tested game does this.
- The live TinyMUX image follows `master`. Each new commit on `master` can bring a Renovate pull request. If a change on `master` breaks the build, the games workflow of that pull request fails.
- PennMUSH and RhostMUSH get no live test, as before. The telnet spike ran both after a UTF-8 accept. PennMUSH sent each character outside ASCII as `?`, and RhostMUSH sent `café ✓` as `cafe ?`. Their sources show that ISO-8859-1 gives the same result. PennMUSH without ICU checks each input byte with `isprint()` in the C locale on both paths. RhostMUSH strips accents for a player with no accent toggle in both modes. So UTF-8 loses nothing that ISO-8859-1 keeps on these servers.
- Untested on CI: the aarch64 failure. The games workflow runs on x86-64, where the old tag also passes. Only a run of `mise run test:games` on an ARM host shows the fix.

## Where this differs from the convention of the field

- TinyMUX itself defaults to Latin-1 for a client that does not negotiate. mu negotiates, so it gets UTF-8 from each of the three servers.
- A live test image that follows a branch differs from the other game images, which pin a release. RhostMUSH has no tags, so its spike image already follows `master` the same way.
