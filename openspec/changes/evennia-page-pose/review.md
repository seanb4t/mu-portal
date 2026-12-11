---
verdict: approve
phase: plan
reviewed_at: 2026-12-11T14:46:45+00:00
head: db618121e70c9b67497446987b35cc9d4cb13b64
round: 2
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

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The table of the built-in scripts in the guide `guides/configuration.md` says that `mux-page` of `evennia` changes the mark `;` to `:`."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The What Changes item for the guide row of mux-page of evennia has no requirement. D3 and task 1.3 build it, but no delta requirement or scenario states what the guide holds. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/mux-commands/spec.md","Requirement: Evennia gets the page command it reads"],"IF the mark is `;`, THEN the game SHALL get `:` in its place, whatever text follows it."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The rewrite of `;` holds 'whatever text follows it', and no task tests the empty text: `p Bob=;` is not in the planned test, so a script that refuses or passes `;` with no text passes. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A page with no mark or with `:` reaches Evennia as before."] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | I3 has no test of the other side of the mark: no Evennia page test holds `;` after the first character, so a rewrite of every `;` in the text passes `pages_on_evennia` and the new test. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Scenario: A refused whisper on Evennia reaches no game"],"**AND** no line from the game before it holds the first text"] | fixed | cf51d59fb9a37dcc4c66781f088baf4c00f478e4 | 1 |  |  | The THEN 'no line from the game before it holds the first text' needs Evennia to show a whisper to the sender; no task or command proves it does, so the negative check can pass with the whisper delivered. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: `mux-page` of Evennia sends `;` as `:` before each text"],"The rewrite holds whatever text follows `;`."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/430; reason: A proptest of the rewrite of ; over any text is extra assurance past the example lines; the plan review logged it. |  |  |  | I1 and the `;` rewrite hold over any text, an unbounded domain that three example lines sample. |
