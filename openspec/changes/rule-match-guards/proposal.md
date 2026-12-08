# Proposal

## Why

A line rule runs inside the session task of its world. So one slow or broken match stalls that world during play. The backtrack limit of fancy-regex counts backtracks, not the work of each one. So one match on a line of 64 KiB can take seconds below the limit. Every other runtime error of the engine, such as a stack overflow, is reported as the backtrack limit. Nothing catches a panic of the engine, so a panic ends the session task, and the world stops with no event. The GitHub issue #339 tracks this change, and the change closes it.

## What Changes

- A rule sees only the first `match_kib` KiB of the text of a line, cut at a character boundary. `match_kib` is a new field of a world, from 8 to 32, and the default is 8. `pattern` and `until` both see the cut text. The line itself is not cut: the journal and the client get all of it.
- The server measures each match of a rule. If one match takes more than 250 ms, the server turns that rule off until the world connects again. It records one script error that names the rule. This holds for each result of the match: a match, no match, the backtrack limit or another error of the engine. The result of the slow match stands for its line.
- A runtime error of the engine other than the backtrack limit counts as no match, as a slow match does. The server records one script error that names the rule and the error of the engine. The text no longer calls it the backtrack limit.
- If the engine panics during a match, the server catches the panic. The match counts as no match. The server turns that rule off until the world connects again, and records one script error that names the rule. The session goes on.
- A capture whose `until` is slow or panics ends at that line. The line keeps the streams of the capture.
- `mu world match` applies the same cap, limit and guards, and prints each error on stderr.
- The telemetry counter `mu.script.errors` gets the attribute `mu.script.error.kind`. It names the kind of each script error, so a panic or a slow rule is not hidden among the bad stream names.

## Choices the owner will notice

- The new field `match_kib`: 8 to 32, default 8. Each layer can set it. `mu world show` names its source. If no layer sets it, the source is `default`.
- A pattern does not see the text after the cut. On a longer line, `$` matches at the cut, not at the real end, and a word after the cut does not match.
- The limit of 250 ms is fixed. No field sets it. A match of exactly 250 ms is not slow.
- A reload gives a new `match_kib` to a connected world at its next connect, as it does for the rules.
- A slow match that gives a bad stream name records two script errors on its line: the slow rule and the bad name.
- A rule that is off stays off until the world connects again. A reload of the configuration does not turn it back on. This is also true when the reload changes the pattern. A connect after a drop turns it on again.
- The texts of the new script errors: a slow rule, an error of the engine, and a panic. Each one names the rule.
- A panic of the engine still prints its message on the stderr of the server, through the default panic hook of Rust.
- `optimize(false)` of fancy-regex is not set, as the owner chose.
- Untested: a real panic or a real stack overflow of fancy-regex. Tests give the guard a match that panics or that returns a stack overflow on purpose.
- Untested: a real match that takes more than 250 ms. Tests give the guard a match that reports its time on purpose.

## Where this differs from the convention of the field

- Editors and MUD clients with regex triggers, such as TinyFugue and Mudlet, match the whole line. This server matches only the first `match_kib` KiB.
- Most regex hosts stop a slow match with a step limit or a timeout inside the engine. fancy-regex has no timeout, so this server stops nothing in the middle of a match. It measures each match after it ends, and turns off a rule that was slow once.

## What is not in this change

- A timeout that stops a match in the middle. The first slow match of a rule still runs to its end or to the backtrack limit.
- A change to the backtrack limit, which stays at 1,000,000 backtracks.
- A guard for hooks and scripts. A panic of Lua or a slow script is out of scope.
- A field to set the limit of 250 ms.
- A way to turn a rule that is off back on without a connect.
- An edit of the archived design of `spawns`, which also says "steps". An archive is a record, and the main spec does not use the word.
- The other items of #206.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `line-rules`: a rule sees at most `match_kib` KiB of a line. A slow rule, an error of the engine and a panic each count as no match, with one script error. A slow rule or a rule that panics is off until the world connects again.
- `world-config`: the new field `match_kib`, its range and its default.
- `telemetry`: the attribute `mu.script.error.kind` of `mu.script.errors`.

## Impact

- `crates/mu-core/src/rules.rs`: the cut of the text, the timing, the guard against a panic, the kinds of errors, and the rules that are off.
- `crates/mu-core/src/world/`: the field `match_kib` in the layer, the check, the merge, the resolve and `FIELD_PATHS`.
- `crates/mu-core/src/portal.rs` and `crates/mu-core/src/session.rs`: the session settings carry `match_kib`, and the call of `route` passes it.
- `crates/mu-cli/src/world.rs`: `run_match` passes `match_kib` to `route`, and `value_of` gives its value to `mu world show`.
- The comment of the backtrack limit in `rules.rs` and the guide say "backtracks", not "steps". This edit changes no behavior.
- The guide `guides/configuration.md`: the field, the cut, the slow rule and the panic.
- `crates/mu-core/src/session.rs` and the decision page `decisions/telemetry.md`: the kind of each script error in the telemetry.
- No change to the API, the journal or the client.
