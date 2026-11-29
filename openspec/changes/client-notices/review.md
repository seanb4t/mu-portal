---
verdict: approve
phase: plan
reviewed_at: 2026-11-29T03:33:48+00:00
head: f2d375548faaeb67b43d40cb750a505892a50d73
round: 2
next_id: 17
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
| Notices need a real UX, not `-- ` lines in the output (#218). | goal | No line has the mark of a notice; A notice has a level; An info notice shows in the statusline; A warning or an error shows in the strip; The strip goes after its time or a dismiss; The strip and the statusline notice do not come back; The segment notice; The segments of the statusline; No world in focus |
| Help needs a real UX, not `-- ` lines in the output (#218). | goal | A reply shows only in the notices output; One registry names each entry; Quit by command; No line has the mark of a notice |
| Each notice should have a theme, possibly an emoji leader, that is readily identifiable. | goal | Each kind of line has a leader and a style; An empty leader shows the text alone; Each part of the chrome has a style; The built-in styles of the notice parts; The theme table sets each field of a style; The leader of a part |
| Leave ascii art/primary 'chrome' behind. | goal | No line has the mark of a notice; Lines show their source; Each kind of line has a leader and a style |
| **BREAKING** The mark `-- ` goes away. Each notice of the client has a level: info, warning or error. An event of the system or a credential from the server is a system line. Each of the four kinds shows with a leader glyph and the style of its own part of the theme. The text follows the leader after one space. | what-changes | A notice has a level; Each kind of line has a leader and a style; An empty leader shows the text alone; No line has the mark of a notice; Lines show their source; One registry names each entry; Each front end runs an entry the same way; A bad command keeps its text; Connect and disconnect a world; Quit by command; Enter sends the input to the world in focus; Ctrl+C quits the client only; A refused text stops the sends after it; Alt+R joins the lines in place; The top row shows the first list; An output shows the lines of its id; One output is the main output; A line stays in the output where it arrived; The built-in layouts; The client checks the layout that it gets; A stream with no output gets one notice; A layout always keeps main and the notices; The place command puts a block on the screen; The pane commands hide and resize a block; The plan commands list and edit the lines; A change keeps the other lines of the plan; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; The layout here command sets the layout of one world |
| Four new parts of the theme: `notice-info`, `notice-warning`, `notice-error` and `system`. Each has a style, as the other parts do, and a new field `leader`, the text in front of each line of that kind. Only these four parts take `leader`. | what-changes | Each part of the chrome has a style; The built-in styles of the notice parts; The theme table sets each field of a style; The leader of a part |
| The stream `notices` stays the log of each notice. The journal keeps it, a Reset replays it, and a layout can route it, as now. | what-changes | The strip and the statusline notice do not come back; An output shows the lines of its id; A line stays in the output where it arrived |
| A display layer on top of the stream, chosen by the level: | what-changes | An info notice shows in the statusline; A warning or an error shows in the strip; A reply shows only in the notices output |
| An info notice shows in a new statusline segment, `notice`, for 5 seconds. An info notice that answers a command of the user, such as the lines of `/layout list`, is a reply. A reply shows only in the notices output. | what-changes | An info notice shows in the statusline; A reply shows only in the notices output; The segment notice |
| A warning or an error shows in a strip of one row over the top row of `main`. The strip does not push the panes down. A warning goes after 10 seconds. An error stays until the user dismisses it. | what-changes | A warning or an error shows in the strip; The strip goes after its time or a dismiss |
| Each level shows in the notices output, with its leader and its style. | what-changes | Each kind of line has a leader and a style; A reply shows only in the notices output; An info notice shows in the statusline; The strip goes after its time or a dismiss |
| A new entry, `notice-dismiss`, bound to Esc by default. It removes the strip. | what-changes | The strip goes after its time or a dismiss |
| The segment `notice` is in the default left side of the statusline, after `state`. | what-changes | The segments of the statusline; The segment notice; No world in focus |
| A notice of a bad layer from the server is a warning. | what-changes | A notice has a level |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0b82e9b604ccd7e289cb08c892d0c8832790bf04 | ea1c501c2840f2b883e0e7e1337856de1c5b29e50cce27aff41df4621a219f18 | 3fc027c3a59d | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | f2d375548faaeb67b43d40cb750a505892a50d73 | 7a027a5b13e397267227df69c21555f54d2d7804c30cb832ef0e1ed019f112a9 | e0ed301c991e | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: An info notice shows in the statusline"],"It SHALL show with its leader and the style of `notice-info`."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.76 | D7 draws the segment notice as plain text in the style of the statusline, but the requirement asks for the style of notice-info. No scenario checks that style, so no test forces it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-notices/spec.md","Requirement: The strip and the statusline notice do not come back"],"A Reset SHALL replay the kept notices into the outputs, with the level, the leader and the style that each had."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The requirement replays each kept notice with the leader and style it had. D1 replays it with the theme at the time of the Reset, and refuses the old leader as its rejected alternative. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A channel with no output"],"the pane of `main` shows one warning line that contains `chan-public` and `alpha/aria`"] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.74 | The scenario A channel with no output needs a warning line. Its call site bypasses Model::notice and Model::hint of D1. D2 has no row for it, and the rule of the requirement does not clearly make it a warning. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A use behind an entry"],"the screen shows a warning line that contains `/layout here`"] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.69 | The scenario A use behind an entry needs a warning line, but /layout use is not refused: it sends its effect. So the rule of the requirement makes the notice info. D2 has no row for it. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-theme/spec.md","Scenario: A leader of the user"],"**THEN** the pane of `main` shows a line that starts with `!! ` and contains `unknown command`"] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.73 | The scenario 'A leader of the user' has no planned test: tasks 2.1 and 2.2 cover its requirement but name only the refusal tests and four_wide_graphemes, none of which draws a user leader on the screen. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",683] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | scope? deviates-design 0.64 | The main-spec scenario 'A place command with the scope' still requires the mark after the owner prefix. The delta of client-layout does not modify its requirement, and no task rewrites its test, so after D3 the test fails or the spec keeps the mark. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["path","openspec/specs/client-layout/spec.md",723] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  | severity? should-fix 0.66 | The main-spec scenario 'A notice in an output of all worlds' still requires `client: -- `. The delta does not modify its requirement and no task rewrites its test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I4: A Reset shows no notice in the strip or the statusline."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I4 says a Reset shows no notice in the strip, but the Reset path itself makes a new hint when sends wait (return_waiting). D2 lists no level for it; as the return of refused sends it reads as a warning, and by D5 a warning sets the strip. No planned test pins which rule wins for that edge. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A `Shown` holds the level, the full text and the `now_ms` of its arrival."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s and 10 s times count from Model::now_ms at arrival, but now_ms only moves on Msg::Clock at start and Msg::Tick, and no tick runs while no time segment and no flash or strip shows. A warning that comes after a quiet minute gets a stale `since` and leaves the strip at the first tick, within 1 s. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"`flash` shows while `now_ms - since < 5000`."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 5 s rule of the statusline notice has only its outer edge tested (gone at 5000). No test asserts it still shows at 4999, so a notice that goes after 1 s passes a_rewritten_plan and the_notice_goes_after_5_seconds. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: The strip and the statusline notice are state of the model"],"A warning in `strip` shows while `now_ms - since < 10000`, and an error shows until a dismiss."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The 10 s rule of a warning has only its outer edge tested (gone at 10000). No test asserts the strip still shows at 9999, so a strip that goes early passes. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader of more than 4 graphemes, by `unicode-segmentation`"] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The grapheme limit has edges that do not tell graphemes from chars: 'abcde' is 5 of each and the four blue circles are 4 of each. A check by chars().count() passes both, and would refuse a leader of 4 flags or 4 skin-tone emoji (8 chars, 4 graphemes). |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"The server refuses it, and the client cleans the leader of a reply."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I2 names a_leader_of_a_reply_is_cleaned, but a reply with a control character in a leader never reaches a clean: the client reads the reply with Theme::from_reply, which runs Style::set, which D4 makes refuse it. The test cannot pass the edge value to the clean that it names. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: No line that the client adds starts with `-- `. Enforced: `crates/mu-tui/src/text.rs`. Test: `no_line_has_the_mark` in `crates/mu-tui/tests/app.rs`."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | I1 and the scenario 'No mark' check that a line starts with `-- `. In a pane of all worlds each line starts with its owner prefix, so a line `client: -- x` passes the check; no_line_has_the_mark cannot catch the mark where ped-2 and ped-3 show it stays. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Migration Plan"],"None. The rule a6n6mqwf1n holds: no release exists, so the change has no migration."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | The Migration Plan cites a rule id that no file of the repository holds at head. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The theme gets four parts and the field `leader`"],"It refuses a leader that is not a string, and one with a control character."] | fixed | f2d375548faaeb67b43d40cb750a505892a50d73 | 1 |  |  | D4 refuses a leader with a control character but names no check. mu-config already has a control-character test in filter.rs. |
