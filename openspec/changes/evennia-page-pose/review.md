---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-11T14:34:27+00:00
head: 989fafdb64074d3281e8134715104c21c4fde4c4
round: 1
next_id: 6
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| On Evennia, send a page with a pose with no space (`;`) as a pose (`:`), not a refusal. | goal | Evennia gets the page command it reads; The commands in their TinyMUX form reach each live game |
| A pose in a whisper on Evennia stays refused. | goal | A line that a script refuses reaches no live game |
| The Evennia script `mux-page` sends the mark `;` as `:`, and refuses no page. The game gets `page`, a space, the names with commas, ` = `, `:` and the text. | what-changes | Evennia gets the page command it reads |
| This holds for each text after `;`, not only for a text that starts with `'`, `,` or `:`. Evennia reads no `;` in a page, so the mark `;` has no other meaning there. | what-changes | Evennia gets the page command it reads |
| The live test of Evennia sends a page with `;` as one of its commands, and checks that the game shows it. The refusal that the live test checks becomes a pose in a whisper, which Evennia still refuses. | what-changes | The commands in their TinyMUX form reach each live game; A line that a script refuses reaches no live game |
| **BREAKING** The `live-games` requirement "The commands in their TinyMUX form work on each live game" goes. Two new requirements replace it, as the part "Capabilities" says. No user of `mu` sees this, because the requirement is about the live tests. | what-changes | The commands in their TinyMUX form reach each live game; A line that a script refuses reaches no live game |
| The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the mark `;` to `:`. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | The What Changes item for the guide row of mux-page of evennia has no requirement. D3 and task 1.3 build it, but no delta requirement or scenario states what the guide holds. | proposal.md > What Changes — "The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the m" | Add one sentence to the requirement "Evennia gets the page command it reads" (or a small requirement) saying that the row of `mux-page` of `evennia` in the table of built-in scripts of `guides/configuration.md` states that it changes `;` to `:`. D3 already notes that review enforces it. Or move the item out of What Changes into Impact. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | The rewrite of `;` holds 'whatever text follows it', and no task tests the empty text: `p Bob=;` is not in the planned test, so a script that refuses or passes `;` with no text passes. | specs/mux-commands/spec.md > Requirement: Evennia gets the page command it reads — "IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it." | In task 1.2, add the line `p Bob=;` to `a_pose_with_no_space_in_a_page_on_evennia` and to the scenario, expecting `page Bob = :` on stdout and an empty stderr, or list the empty text under Not covered of design.md. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | I3 has no test of the other side of the mark: no Evennia page test holds `;` after the first character, so a rewrite of every `;` in the text passes `pages_on_evennia` and the new test. | design.md > Invariants — "I3: A page with no mark or with `:` reaches Evennia as before." | In task 1.2, add a line such as `p Bob=hi; bye` expecting `page Bob = hi; bye`, and `p Bob=:a;b` expecting `page Bob = :a;b`, to the Evennia page test, with the command of task 1.2. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | The THEN 'no line from the game before it holds the first text' needs Evennia to show a whisper to the sender; no task or command proves it does, so the negative check can pass with the whisper delivered. | specs/live-games/spec.md > Scenario: A refused whisper on Evennia reaches no game — "**AND** no line from the game before it holds the first text" | In task 2.1, add to `EVENNIA.commands` a plain whisper such as `w admin=mux-whisper-5` whose `shows` is its text, so the live run proves that Evennia shows a whisper to admin; and in task 1.1, read the whisper command in `evennia/commands/default/general.py` of 6.1.0. Renumber the marks. |  |  | false-test |
| R-5 | plan-edges | suggestion | in-change | I1 and the `;` rewrite hold over any text, an unbounded domain that three example lines sample. | design.md > D1: `mux-page` of Evennia sends `;` as `:` before each text — "The rewrite holds whatever text follows `;`." | Add a proptest in `crates/mu-cli/tests/world_input.rs`, after `crates/mu-cli/tests/cli.rs:159`: for texts with no line break, one `mu world input` run on `p Bob=;<text>` lines yields `page Bob = :<text>` and an empty stderr. Run it with the command of task 1.2. |  |  |  |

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

## Judge

judge: 10 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: D1 meets the requirement on all three scenario lines: mux.page drops the spaces after `=` and takes `;` as the mark (crates/mu-core/src/lua/mux.lua:53-57), so writing `:` in its place gives `page Bob = :'s hat`, `page Bob = :'s hat` and `page Bob = :s hat`.
- plan-approach: D2 meets both live-games requirements without changing the code: the Command check (live_games.rs:335) needs the shown text and not the sent line, and the Refused check (live_games.rs:342-361) only needs a refused line, a mark, a reason and a next command.
- plan-approach: Task 1.1 will check the form `admin 's` that the game shows against Evennia 6.1.0, the version the Dockerfile pins in its ARG at line 5. I did not read the Evennia source.
- plan-approach: The claim that OpenSpec cannot drop a scenario of a MODIFIED requirement agrees with .agents/skills/openspec-sync-specs/SKILL.md:257, so the REMOVED and ADDED split is not a false rejection.
- plan-approach: I raise pap-1 because the intent-map rule says every part with no requirement is a blocker. D3 and task 1.3 produce the guide row, and this project states the contents of guides in requirements (client-config), so the fix is small.
- plan-edges: I1: The scripts of `evennia` refuse no page \| enforced at crates/mu-core/src/world/types/evennia/mux-page.lua (task 1.2) \| boundary test a_pose_with_no_space_in_a_page_on_evennia, without the empty text (ped-1)
- plan-edges: I2: The scripts of `evennia` refuse each whisper with a mark \| enforced at crates/mu-core/src/world/types/evennia/mux-whisper.lua (unchanged) \| boundary test a_pose_in_a_whisper_on_evennia (`:`, `;'s`, spaces around `=`)
- plan-edges: I3: A page with no mark or with `:` reaches Evennia as before \| enforced at mux-page.lua \| boundary test pages_on_evennia and a_long_line_on_each_type (maximum); no `;` inside the text (ped-2)
- plan-edges: I4: The mark `;` becomes `:` whatever text follows it \| enforced at mux-page.lua \| boundary test none for the empty text (ped-1); `;s hat` covers the non-joined side against the rejected limit of D1
- plan-edges: I5: A refused line gives one echo event and reaches no game, and the next line reaches it \| enforced at crates/mu-server/tests/live_games.rs commands() lines 342-361 \| boundary test evennia live run; the negative check is unproven for a whisper (ped-3)
- plan-edges: I6: Each live line holds a text that no other line holds \| enforced at review alone (live_games.rs:343 only checks the mark is in the refused line) \| boundary test none; the planned marks mux-page-5, mux-refused-6, mux-pose-7 are unique
- plan-edges: No enforcement script was probed: the worktree has no built `mu` binary and no Luau runtime, so the probes were by reading mux.lua and the scripts.
- plan-edges: The BREAKING removal of the live-games requirement has its migration in the two ADDED requirements, whose scenarios keep each check of the removed one; no breaking-unproven finding.
- plan-edges: Task 2.1 sets `shows` to the form the game shows; its guard that the assert fails when `;` is sent as `;` keeps it from a mid-range check, but the THEN names `admin 's`, so a different form needs the scenario changed too.
- plan-edges: No other repository user of the removed refusal text exists outside the archive, live_games.rs and the guide row that task 1.3 edits; no weakened finding.
- plan-fit: Each row of Reuse names the closest pattern: mux-pose.lua, mux-whisper.lua and the Command and Refused values of live_games.rs.
- plan-fit: The design names why it does not copy the mux-pose limit to ', and : (D1 Rejected), so the deviation is justified.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the mark `;` to `:`."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The What Changes item for the guide row of mux-page of evennia has no requirement. D3 and task 1.3 build it, but no delta requirement or scenario states what the guide holds. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets the page command it reads"],"IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The rewrite of `;` holds 'whatever text follows it', and no task tests the empty text: `p Bob=;` is not in the planned test, so a script that refuses or passes `;` with no text passes. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A page with no mark or with `:` reaches Evennia as before."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | I3 has no test of the other side of the mark: no Evennia page test holds `;` after the first character, so a rewrite of every `;` in the text passes `pages_on_evennia` and the new test. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: A refused whisper on Evennia reaches no game"],"**AND** no line from the game before it holds the first text"] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The THEN 'no line from the game before it holds the first text' needs Evennia to show a whisper to the sender; no task or command proves it does, so the negative check can pass with the whisper delivered. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: `mux-page` of Evennia sends `;` as `:` before each text"],"The rewrite holds whatever text follows `;`."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/430; reason: A proptest of the rewrite of ; over any text is extra assurance past the example lines; the plan review logged it. |  |  |  | I1 and the `;` rewrite hold over any text, an unbounded domain that three example lines sample. |
