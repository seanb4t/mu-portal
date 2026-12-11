# Design

## Context

See proposal.md for the reason. The state of a quit lives in `Model::quit_arm` of `crates/mu-tui/src/model.rs`. Today `QuitArm::Key` arms only while texts wait for the server, and `QuitArm::Command` is the arm of `/quit`. The entry `quit` builds `Action::Quit`, and `act` in `crates/mu-tui/src/update.rs` decides between a quit and an arm. Each key, sequence and wheel step reaches `run_entry`, and the entry view runs the entry of its row through `run_entry` as well.

The model already has an injected clock. `run::step` sets `Model::now_ms` from its `clock` argument for each message, and the tests call `update_at` with a time. The alert bar shows a notice while `now - since < lasts`, and `Model::needs_tick` keeps a tick of one second while a notice with an end shows. So the screen redraws at most one second after a notice ends.

Another change (#425) edits `control_error` in `crates/mu-tui/src/run.rs` and `crates/mu-tui/tests/send.rs`. This design needs no edit of either file.

## Goals / Non-Goals

**Goals:**

- One place decides a quit by a key, so the journal catch-up of #416 can call it.
- The time of the window comes only from `Model::now_ms`. No test sleeps or reads the wall clock.

**Non-Goals:**

- No new timer. The tick of the alert bar redraws the screen after the hint ends.
- No change of the description of the entry `quit` or of its registry group.

## Decisions

### D1: The arm of a key holds the time and the name of its press

`QuitArm::Key` gets the fields `since_ms` and `key`, the name of the first press. The constant `QUIT_WINDOW_MS` is 2000. A method `Model::quit_armed` is true for a `Command` arm, or for a `Key` arm with `now_ms - since_ms < QUIT_WINDOW_MS`. If `quit_armed` is true, a press of a key of `quit` quits. Else the press arms the quit again with the time of now. An arm that ran out needs no timer to end, because the next press compares the times.

Alternative: a new `Timer` that clears the arm after 2 seconds. Rejected: it adds a variant that `run::ended` in `run.rs` must map, and the comparison at the press is enough.

### D2: The press marks the source of the entry `quit`

The model gets the field `press: Option<String>`. Before the dispatch, `on_input_key` sets it to the name of the key. In the branch `Next::Run`, it sets the name of the whole key sequence. After the dispatch, it clears the field. The two wheel paths of `on_mouse` set it to `wheel-up` or `wheel-down`. `run_entry` takes the value at its start with `Option::take`. For `Action::Quit`, a taken name runs `quit_key(model, name)`, and none runs `quit_command(model)`.

So the entry view, which runs its row inside the `run_entry` of `modal-run`, finds no name and quits at once, as `/quit` does. A command from the editor also finds no name. The reason is that `submit` runs inside the `run_entry` of the entry `send`, which took the name first.

`quit_key` is the one function that decides a quit by a key. The screen under the minimum reaches it through `run_key_entry`, as it does now. The catch-up mode of #416 can do the same.

Alternative: a variant `Action::QuitKey(String)`. Rejected: the registry builds the action from the argument of a command, and a key has no argument.

### D3: The hint is a short alert with no line

The model gets `Model::flash(level, text, lasts)`. It calls `place_notice` with the time `lasts`, and it adds no line to the notices output. `place_notice` takes the time as an argument, and `show_notice` passes the time of the level. The hint is a warning that lasts `QUIT_WINDOW_MS`. When an arm by a key ends by another key, `Model::disarm_quit` removes the alert whose `since` and text equal those of the arm. A newer notice that replaced the hint stays.

The text is `press <key> again to quit`, or `<count> not sent yet; press <key> again to quit and drop them` while texts wait. `<count>` comes from the existing `line_count`.

A press arms the quit, so it closes an open modal, as the warning does today. Arrange mode stays on.

### D4: Ctrl+D joins Ctrl+C in each default keymap

`Keymap::default`, `Keymap::modal`, `Keymap::completion` and `Keymap::arrange` in `crates/mu-tui/src/keymap.rs` bind `Chord::ctrl('d')` to `quit` next to Ctrl+C. The keys of an entry list in the order of binding, so the entry view shows `ctrl+c, ctrl+d`.

### D5: The row of a small screen shows the hint

`draw_too_small` in `crates/mu-tui/src/view.rs` shows `press <key> again to quit` while a `Key` arm is armed, or `<count> unsent; <key> again quits` while texts also wait. A `Command` arm with texts that wait keeps `<count> unsent; quit again drops them`. Else the row shows the size. The hint alert has an end. So the tick redraws the row after the arm runs out.

### D6: The arm of `/quit` stays as it is

If no text waits or a quit is armed, `quit_command` quits at once. Else it sets `QuitArm::Command` and shows the warning of today, which lasts 10 seconds and adds its line. `run_command` no longer turns a `Key` arm into a `Command` arm after `run_entry`, because `quit_command` sets the arm itself. A `Command` arm has no time, and a key of `quit` then quits.

### D7: The guides list Ctrl+D

The four tables of the part "Default keys" of `docs/src/content/docs/guides/client.md` get the row `ctrl+d` with `quit`. The key table of `guides/first-run.md` says that a quit needs two presses within 2 seconds. The text about the screen under the minimum says the same.

## Enforcement

| Rule | Enforced by |
|---|---|
| Two presses within 2 seconds quit, one press does not | Tests in `crates/mu-tui/tests/app.rs` and the property test of I1 in `crates/mu-tui/tests/update.rs`, with the time of `update_at` |
| The binary quits on two presses of Ctrl+C or Ctrl+D | Tests in `crates/mu-cli/tests/client.rs` on the built binary |
| The hint text, its time and its removal | Tests in `crates/mu-tui/tests/app.rs` |
| The default keys of each context | Tests in `crates/mu-tui/tests/update.rs`, `crates/mu-tui/tests/arrange.rs` and `crates/mu-tui/tests/app.rs` |
| The rows of the guides | Review alone. No test reads a documentation page |

## Risks / Trade-offs

- [Two Ctrl+C in one read of the terminal quit at once] → That is the wanted result of a double press. A test on the binary sends both bytes in one write.
- [A user who presses Ctrl+C by habit now sees a hint] → The hint goes after 2 seconds. It adds no line to the output.
- [The field `press` is state of one dispatch] → `run_entry` takes it. `on_input_key` clears it after the dispatch. So it cannot reach a later message.

## Requirement map

| Requirement | Decision |
|---|---|
| Ctrl+C quits the client only | D1, D2, D4 |
| The first press of a quit shows a hint | D2, D3 |
| Quit by command | D2, D6 |
| The alert bar goes after its time or a dismiss | D3 |
| The client needs a screen of 40 columns and 8 rows | D5 |
| A small screen shows the hint of a quit | D5 |
| Below the minimum only quit acts | D1, D2 |
| The default keys of the modal context | D3, D4 |
| The default keys of the completion context | D4 |
| The default keys of arrange mode | D3, D4 |
| A key that is not a next key ends the sequence | D2 |
| The detail area shows the selected entry | D4 |

## Reuse

- The window of the arm follows the times of the alert bar: `Shown::shows_at` in `crates/mu-tui/src/model.rs`.
- `Model::flash` follows `Model::hint` and `Model::place_notice` in `crates/mu-tui/src/model.rs`.
- The name of a key comes from `Chord::name` in `crates/mu-tui/src/keymap.rs`, and the name of a sequence from the `Display` of `Step` in `crates/mu-config/src/key.rs`.
- The new tests follow `quit_with_waiting_sends_asks_again` in `crates/mu-tui/tests/app.rs`, `no_input_acts_below_the_minimum` in `crates/mu-tui/tests/update.rs` and `ctrl_c_quits_client_only` in `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: Presses of a key of `quit` that are 2000 milliseconds or more apart never quit. Enforced: `crates/mu-tui/src/update.rs`. Test: `presses_apart_never_quit` in `crates/mu-tui/tests/update.rs`, a property test.
- I2: Each input other than a quit below the minimum does nothing. Ctrl+D joins Ctrl+C as a quit there. Enforced: `crates/mu-tui/src/update.rs`. Test: `no_input_acts_below_the_minimum` in `crates/mu-tui/tests/update.rs`, with Ctrl+D left out of its inputs.
- I3: The hint adds no line to any output. Enforced: `crates/mu-tui/src/model.rs`. Test: `the_hint_adds_no_line` in `crates/mu-tui/tests/app.rs`.

## Not covered

- The real time between two presses in a terminal. The tests on the binary send both bytes at once, and the window is tested with the clock of the model.
- A quit key that a layer binds to a wheel step, in arrange mode. Arrange mode binds no wheel step by default, and a layer that binds one gets two steps, as for a key. No test covers it.
- A jump back of the system clock between two presses. A press then compares a negative time, which counts as within the window. The system clock of the client is the same clock that the alert bar uses.
