---
verdict: approve
phase: plan
reviewed_at: 2026-12-08T16:19:43+00:00
head: 612eba7cb88cced2d182167a096aa2aa471b0db4
round: 2
next_id: 12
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
| 1: closed | goal | A TLS close without close_notify is a close |
| 2: yes | goal | A host that TLS cannot name refuses the connect; A world reconnects after a drop |
| proceed with the propose, review, and move right to PR unless a blocking question you need my input on is required. make sure to highlight any other changes to design | goal | none |
| A TLS game can drop the TCP connection without a TLS `close_notify`. The server now ends that connection as a close, the same as for a plain TCP game. | what-changes | A TLS close without close_notify is a close |
| A TLS world can have a `host` that is not a valid TLS server name, such as `bad host`. Its connect now fails once and does not reconnect, with any reconnect mode. | what-changes | A host that TLS cannot name refuses the connect; A world reconnects after a drop |
| The marker for "a connect that only the user can fix" now covers this host error as well as a refused certificate. | what-changes | A host that TLS cannot name refuses the connect; A world reconnects after a drop |
| The fallback name check compares a common name with the host as an address or as a name, not as text. | what-changes | A common name matches by address or by name |
| In the name check, `webpki` can fail to read a certificate. The refusal now says that the certificate does not parse, and gives the error of `webpki`. | what-changes | A refusal of the name check names what it cannot read |
| A common name that the server cannot read as text, such as a `BMPString`, is now named in the refusal as `a common name that the server cannot read`. | what-changes | A refusal of the name check names what it cannot read |
| The configuration error for a bad `tls.pin` now shows the bad value. | what-changes | A pin has the form of a fingerprint |
| `Transport` gets a contract test suite, as the Seams rule of the Contributing pages asks. | what-changes | none |
| The world struct `mu_core::Tls` becomes `mu_core::TlsSettings`, so that it no longer differs from the module `mu_core::tls` only in case. | what-changes | none |
| The flaky TLS tests wait for the handshake count that they expect, through a new `ScriptedGame::wait_for_handshakes`. | what-changes | none |
| The fake game gets a script step that drops the TCP connection without a TLS `close_notify`. | what-changes | A TLS close without close_notify is a close |
| The new form of the root `Cargo.toml` stays. | what-changes | none |
| The host test helper that waits for a successful connect stays where it is. | what-changes | none |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-2 | blocker | accepted | The process part of the goal is a workflow direction. Tasks 6.1 to 6.3 and the Workflow follow-up carry it, and no requirement can hold it. |  |
| R-3 | blocker | accepted | Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  |
| R-4 | blocker | accepted | Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  |
| R-5 | blocker | accepted | Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  |
| R-6 | blocker | accepted | Scope notes decided with no file change, as D10 records. Nothing is left to build. |  |
| R-7 | blocker | accepted | Scope notes decided with no file change, as D10 records. Nothing is left to build. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | dd4f56e9c63b11eba446e19e717f2d3550068fd5 | c5758f02766ba50d813e78a042675043a7e569ed20cc6eefdb0bac5e06ea63b8 | 80ff32b7510d | changes-requested | 11 | 0 | 0 | 0 |  |
| 2 | plan | check | 612eba7cb88cced2d182167a096aa2aa471b0db4 | 430032ef961105b48b93499baa7271b15b4f3ea4e545130c7b90f1561f5a515a | 80ff32b7510d | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: A refusal of the name check names what it cannot read"],"IF the name check cannot read a certificate, THEN the refusal SHALL say that the certificate does not parse and give the cause."] | fixed | 025935b287f2e2919c70a033be99be200817224d | 1 |  | severity? should-fix 0.76 | pap-1: The requirement asks for the cause on every certificate that the name check cannot read, but D4 adds a cause only on the webpki branch. The two x509-parser branches of check_name keep a refusal with no cause.; ped-1: The requirement asks every unreadable-certificate refusal to give the cause. D4 enforces that only on the webpki path. The x509-parser failure at the top of check_name still refuses with no cause, and it is reachable through the macOS fallback. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"proceed with the propose, review, and move right to PR unless a blocking question you need my input on is required. make sure to highlight any other changes to design"] | accepted | ticket: none; reason: The process part of the goal is a workflow direction. Tasks 6.1 to 6.3 and the Workflow follow-up carry it, and no requirement can hold it. |  | operator override | severity? note 0.86 | The process part of the goal names no requirement. It asks for a workflow, not a behaviour. Tasks 6.1 to 6.3 and the Workflow follow-up of tasks.md carry it, and proposal.md lists the design decisions for the owner. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`Transport` gets a contract test suite, as the Seams rule of the Contributing pages asks."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? suggestion 0.69 | The contract suite of Transport names no requirement. D6 and tasks 3.1 and 3.2 carry it as tests. The specs instruction keeps internal names out of specs, so a requirement for it may not fit. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The world struct `mu_core::Tls` becomes `mu_core::TlsSettings`, so that it no longer differs from the module `mu_core::tls` only in case."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? note 0.77 | The rename of the world struct names no requirement. D8 and task 1.2 carry it. It changes no observable behaviour, which the specs instruction keeps out of specs. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The flaky TLS tests wait for the handshake count that they expect, through a new `ScriptedGame::wait_for_handshakes`."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? note 0.84 | The fix of the flaky handshake tests names no requirement. D9 and task 2.2 carry it. It is a test fix with no observable behaviour. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The new form of the root `Cargo.toml` stays."] | accepted | ticket: none; reason: Scope notes decided with no file change, as D10 records. Nothing is left to build. |  | operator override | severity? note 0.78 | The scope note on the form of Cargo.toml names no requirement. D10 records that no file changes, so nothing is left to build. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The host test helper that waits for a successful connect stays where it is."] | accepted | ticket: none; reason: Scope notes decided with no file change, as D10 records. Nothing is left to build. |  | operator override | severity? note 0.90 | The scope note on the host test helper names no requirement. D10 records that no file changes, so nothing is left to build. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: A refusal of the name check names what it cannot read"],"the refusal SHALL say that the certificate does not parse and give the cause"] | fixed | 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | When the subject alternative names do not parse, check_name refuses with 'the names of the certificate do not parse'. That text does not say that the certificate does not parse and gives no cause, and no task changes this branch. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-tls/spec.md","Scenario: A host with a space"],"**THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: bad host:` and contains `not a valid server name`"] | fixed | 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | Task 4.2 names bad_host_does_not_reconnect as the proof of 'A host with a space', but the only failure it requires is on the reconnect. Nothing asserts that the event text starts with 'the connect failed: bad host:'. The mu-core test checks only the io::Error text, so a lost host:port or prefix would still pass. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: One marker for a connect that only the user can fix"],"The error of `with_safe_default_protocol_versions` also becomes `Refused`, because a reconnect cannot fix a bad crypto provider either."] | fixed | 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | D2 also makes the protocol-version error of the client configuration a Refused, which stops the reconnect. No requirement or scenario states this, and the proposal does not list it, although the goal asks to highlight other design changes. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-tls/spec.md","Requirement: A common name matches by address or by name"],"a common name SHALL match an IP address `host` when it is the text of the same address, in any form that the standard text of IP addresses allows"] | fixed | 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | D3's address match ranges over every IPv4 and IPv6 address and every text form of each, and the plan tests three fixed examples. |
