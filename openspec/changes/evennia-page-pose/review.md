---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-11T14:55:02+00:00
head: 25b972acb6a4dd70aebd3c061943d6d0a730ae25
round: 3
next_id: 8
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-6 | verify | blocker | in-change | Task 3.2 is not done: apply.json lists it with done false, and it is not this review or the archive. | tasks.md > 3. Reviews and the whole check — "- [ ] 3.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, then tick task 3.2. |  |  | unmet-requirement |
| R-7 | verify | blocker | in-change | Task 3.3 is not done: apply.json lists it with done false, though the controller's run of mise run check exited 0. | tasks.md > 3. Reviews and the whole check — "- [ ] 3.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Run mise run check on the branch after the fixes of task 3.2, and tick task 3.3 when it exits 0. |  | severity? should-fix 0.67 | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-5 | suggestion | deferred | A proptest of the rewrite of ; over any text is extra assurance past the example lines; the plan review logged it. | https://github.com/seanb4t/mu-portal/issues/430 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 989fafdb64074d3281e8134715104c21c4fde4c4 | 86c340cdd8a5e326e7603c95654f783746078ccc2d8d3dca522c955f60472c53 | 44e1dea2a761 | changes-requested | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | db618121e70c9b67497446987b35cc9d4cb13b64 | 7343ce6b9ce970478d21e41164b09571fe9d1c4157ee0e4013d22f065500af68 | 94ed22f843dd | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 25b972acb6a4dd70aebd3c061943d6d0a730ae25 | cee2d748e417f69b66065427427369c3308bc69108a3a9a67620e740f2dec2b1 | 94ed22f843dd | changes-requested | 2 | 0 | 0 | 4 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The commands in their TinyMUX form reach each live game | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:10 — "local mark = page.mark and ":" or """; crates/mu-server/tests/live_games.rs:201 — "line: "p admin=;'s mux-page-5","; crates/mu-server/tests/live_games.rs:202 — "shows: "admin 's mux-page-5","; crates/mu-server/tests/live_games.rs:206 — "line: "w admin=mux-whisper-6","; crates/mu-server/tests/live_games.rs:345 — "event.kind == EventKind::Line && text.contains(shows) && !text.contains(line)"; crates/mu-server/tests/live_games.rs:159 — "shows: "You can't PM just yourself."," |  | 3 |
| A line that a script refuses reaches no live game | MET | crates/mu-core/src/world/types/evennia/mux-whisper.lua:10 — "return mu.refuse("Evennia has no pose in a whisper.")"; crates/mu-server/tests/live_games.rs:211 — "line: "w admin=:mux-refused-7","; crates/mu-server/tests/live_games.rs:363 — "assert_eq!(echoes, 1, "{}: one refusal\\n{}", game.family, watch.tail());"; crates/mu-server/tests/live_games.rs:367 — ".any(\|event\| visible(&event.text).contains(refused.mark)),"; crates/mu-server/tests/live_games.rs:381 — "assert_eq!(sent, None, "{family}: {text:?} has an input event");" |  | 3 |
| Evennia gets the page command it reads | MET | crates/mu-core/src/world/types/evennia/mux-page.lua:10 — "local mark = page.mark and ":" or """; crates/mu-core/src/world/types/evennia/mux-page.lua:11 — "return "page " .. mux.join(page.names, ",", false) .. " = " .. mark .. page.text"; crates/mu-core/src/lua/mux.lua:54 — "local mark = string.match(text, "^[:;]")"; crates/mu-cli/tests/world_input.rs:746 — "let lines = ["p Bob=;'s hat", "p Bob= ;'s hat", "p Bob=;s hat", "p Bob=;"];"; crates/mu-cli/tests/world_input.rs:753 — ""page Bob = :""; crates/mu-cli/tests/world_input.rs:736 — ""page Bob = hi; bye","; crates/mu-cli/tests/world_input.rs:53 — "assert_eq!((status, errors), (Some(0), Vec::new()));"; docs/src/content/docs/guides/configuration.md:406 — "\| `evennia` \| `mux-page` \| Writes `page`, the names with commas, ` = ` and the text. It changes the mark `;` to `:` \|" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The commands on TinyMUX | crates/mu-server/tests/live_games.rs: tinymux | covered | pass | 3 |
| The commands on AresMUSH | crates/mu-server/tests/live_games.rs: aresmush | covered | pass | 3 |
| The commands on Evennia | crates/mu-server/tests/live_games.rs: evennia | covered | pass | 3 |
| A refused whisper on Evennia reaches no game | crates/mu-server/tests/live_games.rs: evennia | covered | pass | 3 |
| Pages on Evennia | crates/mu-cli/tests/world_input.rs: pages_on_evennia | covered | pass | 3 |
| A pose with no space in a page on Evennia | crates/mu-cli/tests/world_input.rs: a_pose_with_no_space_in_a_page_on_evennia | covered | pass | 3 |
| The guide names the page of Evennia | review read of docs/src/content/docs/guides/configuration.md:406 | missing | not-run | 3 |

### Not run

- The guide names the page of Evennia: No test reads the guide, by the project rule in openspec/config.yaml that review alone covers documentation prose (design D3 says the same). This review read line 406 at head, and the row holds the THEN.

## Verification runs

- exit 0: `openspec validate evennia-page-pose --strict`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(/evennia|each_type/)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`
- exit 0: `mise run test:games`
- exit 0: `rg -n '^verdict:' openspec/changes/evennia-page-pose/review.md`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=pages_on_evennia)'`
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_pose_with_no_space_in_a_page_on_evennia)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=tinymux)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=aresmush)'`
- exit 0: `cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games -E 'test(=evennia)'`

## Dropped

None.

## Lens notes

- verify: Task 3.1 is open, and is this review, so it gets no open-task finding.
- verify: The open-task findings ver-1 and ver-2 are change-wide; batch 1 raises them.
- verify: The live tests are ignored by default and need Docker; the controller's runs of the evennia live test and mise run test:games both exited 0, and the games profile of .config/nextest.toml sets no retries.
- verify: D2 matches the code: EVENNIA.commands adds p admin=;'s mux-page-5 and w admin=mux-whisper-6, and refused is w admin=:mux-refused-7 with :mux-pose-8 after it. The Refused struct and its check are unchanged.
- verify: Prior row R-4 holds as fixed: the command w admin=mux-whisper-6 proves Evennia shows a whisper to its sender before the negative check of mux-refused-7.
- verify: unlisted-edge: a page whose text after `;` starts with `:`, such as `p Bob=;:x`, reaches Evennia as `page Bob = ::x`. Evennia strips each leading `:`, so the player sees `admin x`. The requirement holds (the game gets `:` in place of `;`), and mux-pose already treats `;:` the same way, so this is no blocker.
- verify: Invariants I1 and I3 are enforced at crates/mu-core/src/world/types/evennia/mux-page.lua:10-11, and their tests exist in crates/mu-cli/tests/world_input.rs (a_pose_with_no_space_in_a_page_on_evennia at 745, pages_on_evennia at 722, a_long_line_on_each_type at 804).
- verify: Tasks 3.2 and 3.3 are open in apply.json. This batch leaves the change-wide open-task findings to batch 1, which owns the rows that belong to no requirement. Task 3.1 is this review and is exempt.
- verify: The requirement is graded MET although its guide scenario has no test: the project rule forbids a test that reads documentation prose, so a PARTIAL grade would ask for a fix the project does not allow.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the mark `;` to `:`."] | resolved | resolved in round 3 from fixed cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The What Changes item for the guide row of mux-page of evennia has no requirement. D3 and task 1.3 build it, but no delta requirement or scenario states what the guide holds. |
| R-2 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets the page command it reads"],"IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it."] | resolved | resolved in round 3 from fixed cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The rewrite of `;` holds 'whatever text follows it', and no task tests the empty text: `p Bob=;` is not in the planned test, so a script that refuses or passes `;` with no text passes. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A page with no mark or with `:` reaches Evennia as before."] | resolved | resolved in round 3 from fixed cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | I3 has no test of the other side of the mark: no Evennia page test holds `;` after the first character, so a rewrite of every `;` in the text passes `pages_on_evennia` and the new test. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: A refused whisper on Evennia reaches no game"],"**AND** no line from the game before it holds the first text"] | resolved | resolved in round 3 from fixed cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The THEN 'no line from the game before it holds the first text' needs Evennia to show a whisper to the sender; no task or command proves it does, so the negative check can pass with the whisper delivered. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: `mux-page` of Evennia sends `;` as `:` before each text"],"The rewrite holds whatever text follows `;`."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/430; reason: A proptest of the rewrite of ; over any text is extra assurance past the example lines; the plan review logged it. |  |  |  | I1 and the `;` rewrite hold over any text, an unbounded domain that three example lines sample. |
| R-6 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. Reviews and the whole check"],"- [ ] 3.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | e08d4ac075928acda2dc23e77de121a8b0277666 | 3 |  |  | Task 3.2 is not done: apply.json lists it with done false, and it is not this review or the archive. |
| R-7 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","3. Reviews and the whole check"],"- [ ] 3.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | e08d4ac075928acda2dc23e77de121a8b0277666 | 3 |  | severity? should-fix 0.67 | Task 3.3 is not done: apply.json lists it with done false, though the controller's run of mise run check exited 0. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/world_input.rs | 6a90373e3d19d3ee359af7d2fa4836464223a529 |
| crates/mu-core/src/world/types/evennia/mux-page.lua | 7b3eae8d6b4fe5ea6c8bdcc7d4dbc75dbdb65ed0 |
| crates/mu-server/tests/live_games.rs | 47f3c25c7b5b55ef1cdba5dcd8099af844de6cb1 |
| docs/src/content/docs/guides/configuration.md | 307ba70316a68c890c5d0a7ddb230824b28403e7 |
| openspec/changes/evennia-page-pose/.openspec.yaml | a6d1fcf0d57fbab6723fa4b0e48df245da24515c |
| openspec/changes/evennia-page-pose/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/evennia-page-pose/design.md | aabe21fe1da92c74a447334a560a3fbe771adfad |
| openspec/changes/evennia-page-pose/proposal.md | b26c4f8e2c932b608d9f4c9451703d1af76fc8a4 |
| openspec/changes/evennia-page-pose/specs/live-games/spec.md | 49680b13a2845e75d9f61426f4fc2d075579fe03 |
| openspec/changes/evennia-page-pose/specs/mux-commands/spec.md | 90d1582dd9be27e77444ad983eb8a8e116e084db |
| openspec/changes/evennia-page-pose/tasks.md | sha256:a824746e6bea2b26a77162dc2b659c29d752d2babdea7ace0275679d48e05c32 |
| openspec/review.json | absent |

## Plan review (2026-12-11)

Verdict approve at head db618121e70c9b67497446987b35cc9d4cb13b64.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
