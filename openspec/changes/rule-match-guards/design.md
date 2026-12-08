# Design

## Context

`RuleState::route` in `crates/mu-core/src/rules.rs` runs each rule on the plain text of a line. The session of a world calls it in `on_bytes` of `crates/mu-core/src/session.rs`, inside the one task of that world. `mu world match` calls it in `run_match` of `crates/mu-cli/src/world.rs`. A line is at most `MAX_LINE`, 64 KiB, by `crates/mu-core/src/framer.rs`.

fancy-regex 0.21 counts backtracks for one search, for all its start positions together. Each backtrack can scan much of the text, for example in a lookahead or a part that it hands to `regex-automata`. So the cost of one match grows with the length of the line, below the limit. The engine has no timeout. A runtime error is `Error::RuntimeError` with `StackOverflow`, `BacktrackLimitExceeded` or `InnerError`, and the enums are `#[non_exhaustive]`. The Display text of `StackOverflow` is "Max stack size exceeded for backtracking". No profile of the workspace sets `panic = "abort"`, so `catch_unwind` catches a panic. Tokio ends a task that panics, and nothing restarts the session of the world.

## Goals / Non-Goals

**Goals:**

- Bound the text of each match, so that the cost of one match does not grow with a long line.
- Pay for a slow or broken rule at most once for each connect.
- Keep the one call `route` for the session and for `mu world match`.

**Non-Goals:**

- Stop a match in the middle. The engine offers no way to do that.
- Move a match to another thread. A thread cannot be stopped either, and a world handles its lines in order.

## Decisions

### D1: `match_kib` is a field of the world, in a newtype

`LayerFields` gets `match_kib: Option<u16>`. `check_fields` refuses a value outside 8 to 32, with the message "must be from 8 to 32". The merge takes the value of the highest layer, as for `columns`. The resolver gives `ResolvedWorld` the field `match_kib: MatchKib`, with `MatchKib::DEFAULT` of 8 and the source `default`. `FIELD_PATHS` gets `match_kib` after `line_break`, so `mu world show`, the configuration store and `mu config` list it.

`MatchKib` is a newtype in `crates/mu-core/src/world/mod.rs`, as `LineBreak` is. Its constructor refuses a value outside 8 to 32, so a `MatchKib` is always in range. `MatchKib::bytes` gives the count of bytes.

The session `Settings` get `match_kib` from the world in `crates/mu-core/src/portal.rs`, as they get `line_break`. A reload gives the new value to the next line.

Rejected: a field of each rule. One value for the world is simpler, and the owner asked for one setting. Rejected: a table such as `[matching]`. A table for one field adds a level with no gain.

### D2: The cut is on the plain text

`route` takes the `MatchKib` of the world as a new argument. It cuts the plain text with `str::floor_char_boundary`, which is stable on the pinned toolchain. The cut text is a slice of the plain text, so the cut copies nothing. `pattern` and `until` both see the cut text. The event keeps the whole line, because `route` returns only streams and errors.

The cut is on the plain text, after the color codes go. So a line with many color codes does not lose words that the screen shows.

### D3: A private guard runs each match

Each call of `captures` or `is_match` in `route` goes through one generic method of a private trait `Guard`:

```rust
trait Guard {
    fn run<T>(&mut self, rule: &str, f: impl FnOnce() -> Result<T, fancy_regex::Error>) -> Ran<T>;
}

enum Ran<T> {
    Done(T, Duration),
    Failed(fancy_regex::Error),
    Panicked(String),
}
```

`Watch`, the guard of production, reads `Instant::now()` before and after `f`, and runs `f` inside `catch_unwind(AssertUnwindSafe(f))`. On a panic, it keeps the payload text of a `&str` or a `String` payload. The public `route` uses `Watch`. A `route_with` that takes any `Guard` holds the logic. The unit tests give it a guard that reports a rule as slow, failed or panicked on purpose.

The trait is private to `rules.rs`. It is not a seam between crates, so the part "Seams" of the Contributing page for the workspace does not apply. The tests of `Watch` stand in for contract tests: a closure that panics gives `Panicked`, a closure that returns an error gives `Failed`, and a closure that returns gives `Done`.

Rejected: a test-only matcher inside `Rule`. That puts code for tests into a production type. Rejected: a slow limit of zero for each test. Then every rule of a test is slow, and no test can show one slow rule beside a fast one.

### D4: What each outcome does

`route_with` acts on each `Ran`:

| Outcome | The line | The rule | The error, once for each rule and kind until a connect |
|---|---|---|---|
| `Done` in 250 ms or less | The result counts | Stays on | None |
| `Done` in more than 250 ms | The result counts | Off | `SlowRule`: "rule <id>: one match took more than 250 ms, so the rule is off until the world connects again" |
| `Failed` with `BacktrackLimitExceeded` | No match | Stays on | `SlowMatch`, the text of today |
| `Failed` with any other error | No match | Stays on | `EngineError`: "rule <id>: the engine failed, so the match counts as no match: <error>" |
| `Panicked` | No match | Off | `Panicked`: "rule <id>: the match panicked, so the rule is off until the world connects again: <payload>" |

`RuleState` gets a set `off` of rule ids. `route_with` skips each rule in `off`. A capture whose rule goes off ends at that line, and the line keeps the streams of the capture. A slow match of `pattern` that matches still gives its streams, but it starts no capture, because its rule is off. `reset`, at each connect and disconnect, clears `off`, as it clears the reported errors.

The limit is the constant `SLOW_MATCH`, 250 ms. A `Done` that takes exactly 250 ms is not slow.

Rejected: turn a rule off after an error of the engine. The backtrack limit already counts as no match and keeps the rule. An error of the engine is as cheap, so it keeps the rule too.

### D5: The word "backtracks"

The comment of `BACKTRACK_LIMIT` in `rules.rs` says "backtracks" in place of "steps". The guide `guides/configuration.md` says the same, and describes `match_kib`, the slow rule, the error of the engine and the panic. The archived design of `spawns` keeps its text, because an archive is a record.

## Risks / Trade-offs

- [The first slow match of a rule still holds the session until it ends] → The cut bounds its cost. The backtrack limit bounds the count of backtracks. The rule is then off, so the cost comes at most once for each connect.
- [A busy machine makes a fast rule slow once] → The limit of 250 ms is far above the microseconds of a normal match. A connect turns the rule on again.
- [A pattern with `$` misses on a line longer than `match_kib`] → The guide states it. The owner can set `match_kib` up to 32.
- [The engine leaves its scratch space in a bad state after a panic] → The rule is off after a panic. So its regex does not run again until a connect. Each rule has its own regex.
- [The default panic hook prints the panic on the stderr of the server] → The owner chose to keep it. The script error in the journal names the rule.

## Requirement map

| Requirement | Decision |
|---|---|
| A rule sees the start of a long line | D1, D2 |
| A slow rule is off until the world connects again | D3, D4 |
| An error of the engine counts as no match | D3, D4 |
| A panic in a match turns the rule off | D3, D4 |
| Each value is in its range | D1 |
| A line rule sees 8 KiB by default | D1 |

## Reuse

- `MatchKib` follows `LineBreak` in `crates/mu-core/src/world/mod.rs`.
- The check of `match_kib` follows the checks of `columns` and `rows` in `crates/mu-core/src/world/check.rs`.
- The merge and the default follow `columns` in `crates/mu-core/src/world/merge.rs` and `crates/mu-core/src/world/resolve.rs`.
- The field in the layer follows `line_break` in `crates/mu-core/src/world/layer.rs`.
- The session setting follows `line_break` in `crates/mu-core/src/portal.rs` and `crates/mu-core/src/session.rs`.
- `Watch` follows the `catch_unwind(AssertUnwindSafe(..))` of `helper` in `crates/mu-cli/src/telemetry/pipeline.rs`.
- The errors reported once follow `RuleState::report` in `crates/mu-core/src/rules.rs`.
- The tests of `mu world match` follow `crates/mu-cli/tests/world_config.rs`.

## Invariants

- I1: A `MatchKib` holds a value from 8 to 32. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `match_kib_out_of_range_is_refused` in `crates/mu-core/src/world/check.rs`.
- I2: The text that a rule sees is a prefix of the plain text, at most `match_kib` KiB, and ends at a character boundary. Enforced: `crates/mu-core/src/rules.rs`. Test: the proptest `the_cut_is_a_prefix_on_a_boundary` in `crates/mu-core/src/rules.rs`.
- I3: A panic of a match never leaves `route`. Enforced: `crates/mu-core/src/rules.rs`. Test: `watch_catches_a_panic` in `crates/mu-core/src/rules.rs`.
- I4: A rule that is off runs no match until `reset`. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_rule_that_is_off_runs_no_match` in `crates/mu-core/src/rules.rs`, with a guard that counts its calls.
- I5: Each rule reports each kind of error at most once until `reset`. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_rule_reports_each_kind_once` in `crates/mu-core/src/rules.rs`, extended with the new kinds.

## Not covered

- A match that the engine never ends. The backtrack limit ends each match, and no test can wait for one that does not end.
- A real panic and a real stack overflow of fancy-regex. No known pattern of 0.21 makes one, so the tests use a guard.
- A real match of more than 250 ms. A test of time on a shared runner is not stable, so the tests use a guard.
- A panic inside a hook or a script. They run before the rules, and this change does not touch them.
- A rule that a reload changes while it is off. It stays off until a connect, as the proposal states.
