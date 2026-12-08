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

`LayerFields` gets `match_kib: Option<u16>`. A function `check_match_kib` in `check.rs` refuses a value outside 8 to 32, with the message "must be from 8 to 32". `check_fields` and `MatchKib::new` both call it, as `check_fields` and `LineBreak::new` both call `check_line_break`. So the range has one copy. The merge takes the value of the highest layer, as for `columns`. The resolver gives `ResolvedWorld` the field `match_kib: MatchKib`, with `MatchKib::DEFAULT` of 8 and the source `default`. `FIELD_PATHS` of `mu-core` gets `match_kib` after `line_break`, and `value_of` in `crates/mu-cli/src/world.rs` gets its arm, after the arm of `columns`. Only `mu world show` lists this `FIELD_PATHS`. The configuration store and `mu config` list the client fields of `mu-config`, so they do not change.

`MatchKib` is a newtype in `crates/mu-core/src/world/mod.rs`, as `LineBreak` is. Its constructor refuses a value outside 8 to 32, so a `MatchKib` is always in range. `MatchKib::bytes` gives the count of bytes.

The session `Settings` get `match_kib` from the world in `crates/mu-core/src/portal.rs`, as they get `line_break`. A reload puts new settings in `pending`, and the session takes them at the next connect or disconnect. So a connected world gets a new `match_kib` at its next connect, as it gets new rules.

Rejected: a field of each rule. One value for the world is simpler, and the owner asked for one setting. Rejected: a table such as `[matching]`. A table for one field adds a level with no gain.

### D2: The cut is on the plain text

`route` takes the `MatchKib` of the world as a new argument. It cuts the plain text with `str::floor_char_boundary`, which is stable on the pinned toolchain. The cut text is a slice of the plain text, so the cut copies nothing. `pattern` and `until` both see the cut text. The event keeps the whole line, because `route` returns only streams and errors.

The cut is on the plain text, after the color codes go. So a line with many color codes does not lose words that the screen shows.

### D3: A private guard runs each match

Each call of `captures` or `is_match` in `route` goes through one generic method of a private trait `Guard`:

```rust
trait Guard {
    fn run<T>(&mut self, rule: &str, f: impl FnOnce() -> Result<T, fancy_regex::Error>) -> Timed<T>;
}

enum Ran<T> {
    Done(T),
    Failed(fancy_regex::Error),
    Panicked(String),
}

struct Timed<T> {
    ran: Ran<T>,
    took: Duration,
}
```

Each outcome carries the time of the match, so a slow failure is slow too. `Watch`, the guard of production, reads `Instant::now()` before and after `f`, and runs `f` inside `catch_unwind(f)`. The trait asks that `f` be `UnwindSafe`. Each closure of `route` reads only a `fancy_regex::Regex`, which is `RefUnwindSafe`, and the text, so the compiler checks it and no `AssertUnwindSafe` is needed. On a panic, it keeps the payload text of a `&str` or a `String` payload. The public `route` uses `Watch`. A `route_with` that takes any `Guard` holds the logic. The unit tests give it a guard that reports a rule as slow, failed or panicked on purpose.

The trait is private to `rules.rs`. It is not a seam between crates, so the part "Seams" of the Contributing page for the workspace does not apply. The tests of `Watch` stand in for contract tests: a closure that panics gives `Panicked`, a closure that returns an error gives `Failed`, and a closure that returns gives `Done`.

Rejected: a test-only matcher inside `Rule`. That puts code for tests into a production type. Rejected: a slow limit of zero for each test. Then every rule of a test is slow, and no test can show one slow rule beside a fast one.

### D4: What each outcome does

`route_with` acts on each `Ran`. Then, if the match took more than 250 ms, it also turns the rule off and reports `SlowRule`. A `Panicked` rule is already off, so it gets no `SlowRule`.

| Outcome | The line | The rule | The error, once for each rule and kind until a connect |
|---|---|---|---|
| `Done` | The result counts | Stays on | None |
| `Failed` with `BacktrackLimitExceeded` | No match | Stays on | `SlowMatch`, the text of today |
| `Failed` with any other error | No match | Stays on | `EngineError`: "rule <id>: the engine failed, so the match counts as no match: <error>" |
| `Panicked` | No match | Off | `Panicked`: "rule <id>: the match panicked, so the rule is off until the world connects again: <payload>" |

The text of `SlowRule` is "rule <id>: one match took more than 250 ms, so the rule is off until the world connects again". So a slow match can give two errors on its line. A slow `Failed` gives its own error and `SlowRule`. A slow match with a bad name gives `SlowRule` and `BadName`, and the line goes to `main`. A slow match with no match lets the next rule try the line.

`RuleState` gets a set `off` of rule ids. `route_with` skips each rule in `off`. A capture whose rule goes off ends at that line, and the line keeps the streams of the capture. A slow match of `pattern` that matches still gives its streams, but it starts no capture, because its rule is off. `reset`, at each connect and disconnect, clears `off`, as it clears the reported errors.

The limit is the constant `SLOW_MATCH`, 250 ms. The test is `took > SLOW_MATCH`, so a match of exactly 250 ms is not slow.

Rejected: turn a rule off after an error of the engine. The backtrack limit already counts as no match and keeps the rule. An error of the engine is as cheap, so it keeps the rule too.

### D5: The word "backtracks"

The comment of `BACKTRACK_LIMIT` in `rules.rs` says "backtracks" in place of "steps". The guide `guides/configuration.md` says the same, and describes `match_kib`, the slow rule, the error of the engine and the panic. The archived design of `spawns` keeps its text, because an archive is a record.

### D6: The telemetry names the kind of each script error

`script_error` in `crates/mu-core/src/session.rs` takes a kind, and puts it in the attribute `mu.script.error.kind` of `mu.script.errors`. A rule error gives `ErrorKind::name`: `bad-name`, `slow-match`, `slow-rule`, `engine-error` or `panicked`. A dropped command gives `depth`, `rate` or `line-break`. The set of values is closed and small, so the attribute adds few series. Each script error gets a kind, so no data point of the counter lacks the attribute.

Rejected: a `tracing::warn!` line for each rule error. A line in the log of the server is easy to miss, and an operator who watches the metrics would still not see a panic.

## Risks / Trade-offs

- [The first slow match of a rule still holds the session until it ends] → The cut bounds its cost. The backtrack limit bounds the count of backtracks. The rule is then off, so the cost comes at most once for each connect.
- [A busy machine makes a fast rule slow once] → The limit of 250 ms is far above the microseconds of a normal match. A connect turns the rule on again.
- [A real match at the backtrack limit takes about 100 ms in a debug build, so a busy test runner can pass 250 ms] → The unit tests of the backtrack limit run the real engine through a test guard that reports no time. The journal test asserts only the first error of its line.
- [A pattern with `$` misses on a line longer than `match_kib`] → The guide states it. The owner can set `match_kib` up to 32.
- [The engine leaves its scratch space in a bad state after a panic] → `fancy_regex::Regex` is `RefUnwindSafe`, so the library states that a panic leaves it sound. The rule is off after a panic, and its regex runs again after the next connect. The fake worlds of `mu server` share the compiled global rules, so another fake world can run the same regex before then.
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
| A pattern has the full syntax of fancy-regex | D2 |
| A slow match counts as no match | D4 |
| A script error names its kind | D6 |
| Metrics of the worlds | D6 |

## Reuse

- `MatchKib` follows `LineBreak` in `crates/mu-core/src/world/mod.rs`, and `check_match_kib` follows `check_line_break` in `crates/mu-core/src/world/check.rs`.
- The arm of `match_kib` in `value_of` follows the arm of `columns` in `crates/mu-cli/src/world.rs`.
- The check of `match_kib` follows the checks of `columns` and `rows` in `crates/mu-core/src/world/check.rs`.
- The merge and the default follow `columns` in `crates/mu-core/src/world/merge.rs` and `crates/mu-core/src/world/resolve.rs`.
- The field in the layer follows `line_break` in `crates/mu-core/src/world/layer.rs`.
- The session setting follows `line_break` in `crates/mu-core/src/portal.rs` and `crates/mu-core/src/session.rs`.
- `Watch` follows the `catch_unwind(AssertUnwindSafe(..))` of `helper` in `crates/mu-cli/src/telemetry/pipeline.rs`.
- The errors reported once follow `RuleState::report` in `crates/mu-core/src/rules.rs`.
- The attribute `mu.script.error.kind` follows `mu.drop.reason` of `mu.commands.dropped` in `crates/mu-core/src/session.rs`.
- The tests of `mu world match` follow `crates/mu-cli/tests/world_config.rs`.
- The session test of the cut follows `a_hook_sets_the_streams` in `crates/mu-core/tests/scripts.rs`, and `world_with_rules` in `crates/mu-core/tests/support/mod.rs` reads its `match_kib`.
- The proptest of the guard follows `a_capture_never_holds_more_than_its_lines` in `crates/mu-core/src/rules.rs`.

## Invariants

- I1: A `MatchKib` holds a value from 8 to 32. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `match_kib_new_takes_8_to_32` in `crates/mu-core/src/world/mod.rs`, for 7, 8, 32 and 33.
- I2: The text that a rule sees is the longest prefix of the plain text that is at most `match_kib` KiB and ends at a character boundary. Enforced: `crates/mu-core/src/rules.rs`. Test: the proptest `the_cut_is_a_prefix_on_a_boundary` in `crates/mu-core/src/rules.rs`.
- I3: A panic of a match never leaves `route`, and its error names the panic. Enforced: `crates/mu-core/src/rules.rs`. Test: `watch_catches_a_panic`, `watch_keeps_the_text_of_a_formatted_panic` and `watch_names_a_panic_with_no_text` in `crates/mu-core/src/rules.rs`.
- I4: A rule that is off runs no match until `reset`. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_rule_that_is_off_runs_no_match`, and the proptest `off_and_once_hold_for_any_sequence`, in `crates/mu-core/src/rules.rs`.
- I5: Each rule reports each kind of error at most once until `reset`. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_rule_reports_each_kind_once`, extended with the new kinds, and the proptest `off_and_once_hold_for_any_sequence`, in `crates/mu-core/src/rules.rs`.
- I6: Each match of more than 250 ms turns its rule off, whatever its result, and a match of exactly 250 ms does not. Enforced: `crates/mu-core/src/rules.rs`. A panic gets no `SlowRule`. Test: `a_slow_backtrack_limit_turns_the_rule_off`, `a_slow_engine_error_turns_the_rule_off`, `a_slow_panic_gets_no_slow_rule`, `the_slow_limit_is_above_250_ms` and `watch_measures_a_match` in `crates/mu-core/src/rules.rs`.
- I7: The session routes with the `match_kib` of its world. Enforced: `crates/mu-core/src/session.rs`. Test: `a_wider_cut_in_the_session` in `crates/mu-core/tests/scripts.rs`.
- I8: Each point of `mu.script.errors` carries `mu.script.error.kind`. Enforced: `crates/mu-core/src/session.rs`. Test: `command_past_the_depth_limit`, `command_over_the_rate`, `hook_line_break_names_its_kind` and `rule_error_names_its_kind` in `crates/mu-cli/tests/telemetry_engine.rs`, and `each_kind_has_its_name` in `crates/mu-core/src/rules.rs`.

## Not covered

- A match that the engine never ends. The backtrack limit ends each match, and no test can wait for one that does not end.
- A real panic and a real stack overflow of fancy-regex. No known pattern of 0.21 makes one, so the tests use a guard.
- A real match of more than 250 ms. A test of time on a shared runner is not stable, so the tests use a guard.
- A panic inside a hook or a script. They run before the rules, and this change does not touch them.
- A rule that a reload changes while it is off. It stays off until a connect, as the proposal states.
