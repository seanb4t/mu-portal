---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-08T16:18:42+00:00
head: dd4f56e9c63b11eba446e19e717f2d3550068fd5
round: 1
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
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: The requirement asks for the cause on every certificate that the name check cannot read, but D4 adds a cause only on the webpki branch. The two x509-parser branches of check_name keep a refusal with no cause.; ped-1: The requirement asks every unreadable-certificate refusal to give the cause. D4 enforces that only on the webpki path. The x509-parser failure at the top of check_name still refuses with no cause, and it is reachable through the macOS fallback. | specs/world-tls/spec.md > Requirement: A refusal of the name check names what it cannot read — "IF the name check cannot read a certificate, THEN the refusal SHALL say that the certificate does not parse and give the" | pap-1: Add to D4 that the two x509-parser failures of check_name also say that the certificate does not parse and append the error of x509-parser, or narrow the requirement to the webpki read.; ped-1: Extend D4 and task 4.4 to carry the x509-parser error into the refusal at tls.rs:540-541. Add a check_name unit test in crates/mu-core/src/tls.rs on bytes that X509Certificate::from_der rejects, such as a truncated DER. It asserts 'the certificate does not parse: ' followed by a non-empty cause. Run it in the 4.4 Verify command. |  | severity? should-fix 0.76 | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The process part of the goal names no requirement. It asks for a workflow, not a behaviour. Tasks 6.1 to 6.3 and the Workflow follow-up of tasks.md carry it, and proposal.md lists the design decisions for the owner. | .openspec.yaml > goal — "proceed with the propose, review, and move right to PR unless a blocking question you need my input on is required. make" | Accept the row as a process direction that no requirement can hold. Its carriers are tasks 6.1 to 6.3 and the Workflow follow-up. |  | severity? note 0.86 | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | The contract suite of Transport names no requirement. D6 and tasks 3.1 and 3.2 carry it as tests. The specs instruction keeps internal names out of specs, so a requirement for it may not fit. | proposal.md > What Changes — "`Transport` gets a contract test suite, as the Seams rule of the Contributing pages asks." | Accept the row as structure that D6 carries, or add a requirement whose scenario a test of the repository decides. |  | severity? suggestion 0.69 | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | The rename of the world struct names no requirement. D8 and task 1.2 carry it. It changes no observable behaviour, which the specs instruction keeps out of specs. | proposal.md > What Changes — "The world struct `mu_core::Tls` becomes `mu_core::TlsSettings`, so that it no longer differs from the module `mu_core::t" | Accept the row as a rename that D8 and task 1.2 carry. It needs no requirement. |  | severity? note 0.77 | unmet-requirement |
| R-5 | plan-approach | blocker | in-change | The fix of the flaky handshake tests names no requirement. D9 and task 2.2 carry it. It is a test fix with no observable behaviour. | proposal.md > What Changes — "The flaky TLS tests wait for the handshake count that they expect, through a new `ScriptedGame::wait_for_handshakes`." | Accept the row as a test fix that D9 and task 2.2 carry. It needs no requirement. |  | severity? note 0.84 | unmet-requirement |
| R-6 | plan-approach | blocker | in-change | The scope note on the form of Cargo.toml names no requirement. D10 records that no file changes, so nothing is left to build. | proposal.md > What Changes — "The new form of the root `Cargo.toml` stays." | Accept the row as a decision with no file change, as D10 records. |  | severity? note 0.78 | unmet-requirement |
| R-7 | plan-approach | blocker | in-change | The scope note on the host test helper names no requirement. D10 records that no file changes, so nothing is left to build. | proposal.md > What Changes — "The host test helper that waits for a successful connect stays where it is." | Accept the row as a decision with no file change, as D10 records. |  | severity? note 0.90 | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | When the subject alternative names do not parse, check_name refuses with 'the names of the certificate do not parse'. That text does not say that the certificate does not parse and gives no cause, and no task changes this branch. | specs/world-tls/spec.md > Requirement: A refusal of the name check names what it cannot read — "the refusal SHALL say that the certificate does not parse and give the cause" | In D4 and task 4.4, have the SAN-parse branch at tls.rs:546 refuse with 'the certificate does not parse: <error of x509-parser>'. Add a unit test in crates/mu-core/src/tls.rs with a certificate whose SAN extension holds malformed bytes (an rcgen CustomExtension with the SAN OID). It asserts 'does not parse' and the absence of 'the certificate is for'. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | Task 4.2 names bad_host_does_not_reconnect as the proof of 'A host with a space', but the only failure it requires is on the reconnect. Nothing asserts that the event text starts with 'the connect failed: bad host:'. The mu-core test checks only the io::Error text, so a lost host:port or prefix would still pass. | specs/world-tls/spec.md > Scenario: A host with a space — "**THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: bad host:` and" | In task 4.2, have bad_host_does_not_reconnect in crates/mu-cli/tests/tls.rs read the event through the helper refused(). It asserts that the text starts with 'the connect failed: bad host:' and contains 'not a valid server name'. Then it asserts the state disconnected and, as in no_reconnect_after_refusal, that no second disconnect event comes within reconnect.initial plus one second. |  |  | false-test |
| R-10 | plan-approach | suggestion | in-change | D2 also makes the protocol-version error of the client configuration a Refused, which stops the reconnect. No requirement or scenario states this, and the proposal does not list it, although the goal asks to highlight other design changes. | design.md > D2: One marker for a connect that only the user can fix — "The error of `with_safe_default_protocol_versions` also becomes `Refused`, because a reconnect cannot fix a bad crypto p" | Name this refusal in What Changes of proposal.md so that the owner sees it, or leave the protocol-version error as it is now. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | D3's address match ranges over every IPv4 and IPv6 address and every text form of each, and the plan tests three fixed examples. | specs/world-tls/spec.md > Requirement: A common name matches by address or by name — "a common name SHALL match an IP address `host` when it is the text of the same address, in any form that the standard te" | Split the common-name compare of check_name into a pure function. Add a proptest beside fingerprint_text_parses_back in crates/mu-core/src/tls.rs that covers any Ipv6Addr and Ipv4Addr. It checks that the compressed, fully expanded and upper-case forms of an address match the host a.to_string(). It also checks that a different address b never matches. |  |  |  |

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

## Judge

judge: 22 questions, 0.001 USD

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

- plan-approach: pap-3 to pap-8 follow the rule that each intent entry with no requirement is an unaddressed blocker. Each item is a process direction, internal structure, a test fix or a scope note with no file change. The specs instruction keeps such items out of specs, so the likely disposition of each is accepted. pap-1 is the one blocker that changes the built behaviour.
- plan-approach: Proposal Impact names users of the struct Tls in mu-server, but no file of crates/mu-server names it at head. Task 1.2 lists the correct files.
- plan-approach: Checked in the locked sources: rustls 0.23.48 gives UnexpectedEof when no close_notify comes, and tokio-rustls 0.26.6 passes it through. x509-parser 0.18.1 as_str reads only the four string forms that the Context names. rustls-webpki 0.103.17 EndEntityCert::try_from refuses an unknown critical extension. rcgen 0.14.11 has DnValue::BmpString and set_criticality.
- plan-approach: Checked at head: the session maps a read of 0 bytes to Cause::Closed with the text of the requirement, Cause::Closed ends the span with closed and no error, Cause::Refused does not reconnect, and the configuration accepts a host with a space.
- plan-edges: I1: A read of the TLS stream never gives an error for a missing close_notify \| enforced at crates/mu-core/src/tls.rs (planned wrapper of D1) \| boundary test drop_reads_as_end for TlsTransport, red-checked by task 3.2.
- plan-edges: I2: A connect error that carries Refused as the direct inner error never starts a reconnect wait \| enforced at crates/mu-core/src/session.rs:1124 and Cause::reconnects in crates/mu-core/src/connection.rs \| boundary test cause_map, bad_host_does_not_reconnect, no_reconnect_after_refusal.
- plan-edges: I3: The name check never accepts a certificate that webpki cannot read on the SAN path \| enforced at crates/mu-core/src/tls.rs:561 (already is_ok_and) \| boundary test unreadable_certificate_does_not_parse. rustls-webpki 0.103.17 EndEntityCert::try_from uses UnknownExtensionPolicy::Strict, so an unknown critical extension does fail it, as D4 assumes.
- plan-edges: I4: A pin error shows the text that did not parse \| enforced at FingerprintError in crates/mu-core/src/tls.rs \| boundary test pin_error_shows_the_value, pin_error_shows_the_bad_value, pin_with_the_openssl_prefix.
- plan-edges: I5: A common name matches an IP host only when it parses to the same IpAddr \| enforced at check_name (planned D3) \| boundary test ipv6_common_name_in_long_form and another_address_is_refused, both sides of the equality.
- plan-edges: I6: A DNS common name and host match with no regard to case and one final dot on either side \| enforced at check_name (planned D3) \| boundary test host_with_a_final_dot and common_name_with_a_final_dot. rustls-pki-types 1.16.0 validate() accepts one trailing dot, so ServerName::try_from("localhost.") is a DnsName.
- plan-edges: I7: A TLS host that is not a ServerName fails before the TCP connect, with Refused \| enforced at TlsTransport::open (planned D2) \| boundary test bad_host_is_refused, and bad_host_does_not_reconnect fails if the order is swapped, because the DNS error of 'bad host' would be a plain io::Error.
- plan-edges: No enforcement point is a runnable script. All are Rust code, so no edge probe was run.
- plan-edges: x509-parser 0.18.1 AttributeTypeAndValue::as_str reads only NumericString, PrintableString, UTF8String and IA5String, so the BMPString scenario does reach the unreadable-name count as D4 assumes. rcgen 0.14.11 has BmpString.
- plan-edges: D1 says that each later read after the end also gives 0 bytes. The planned drop_reads_as_end reads once. The session stops reading after Ok(0), so no consumer depends on it today. A second read in the contract case would pin it.
- plan-edges: D7: Step::Drop must abort the reader task as Step::Close does, because tokio::io::split keeps the socket open while the ReadHalf lives. It also has no flush before the drop, so 'hello' depends on tokio-rustls flushing inside poll_write.
- plan-edges: The design's Reuse section has tls_drop_span_is_closed follow lost_connection_span_is_error, which uses run_paused. A real TLS socket under a paused clock lets the 10-second connect timeout auto-advance, so the new test needs run rather than run_paused.
- plan-edges: The scenario 'A refused certificate' of world-connection is already proven by no_reconnect_after_refusal in crates/mu-cli/tests/tls.rs, which asserts the state disconnected and one accepted connection.
- plan-fit: Each Reuse row names the closest pattern: journal_contract! for the Transport suite, wait_for_connects for wait_for_handshakes, CertificateRefused for Refused. D6 explains why the suite sits in mu-fake-server and not beside the trait.
- plan-fit: wait_for_handshakes will be a third copy of the subscribe-and-wait_for shape beside wait_for_connects and wait_for_refused. Each reads a different watch channel and the copies are three lines, so this is not a finding.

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
