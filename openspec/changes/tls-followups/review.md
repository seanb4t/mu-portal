---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-08T16:33:30+00:00
head: 867aa41b89ce612f25c1cefa3744cba27df645d0
round: 3
next_id: 17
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
| R-12 | verify | blocker | in-change | Task 6.2 is not done: the suite review of the branch has not run, and apply.json lists it as open. | tasks.md > 6. Reviews and the whole check — "- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch, fix or triage each blocker and major finding, run mise run check, and tick 6.2. |  |  | unmet-requirement |
| R-13 | verify | blocker | in-change | Task 6.3 is not done: mise run check has no recorded pass on the branch, and apply.json lists it as open. | tasks.md > 6. Reviews and the whole check — "- [ ] 6.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`." | Run mise run check on the branch, and tick 6.3 when it exits 0. |  | severity? should-fix 0.65 | unmet-requirement |
| R-14 | verify | blocker | in-change | Task 6.2 is not done: apply.json lists it with done false. | tasks.md > 6. Reviews and the whole check — "6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding." | Run /sb:suite-review on the branch after this review passes, triage its blockers and major findings, run mise run check, and tick 6.2. |  |  | unmet-requirement |
| R-15 | verify | blocker | in-change | Task 6.3 is not done: apply.json lists it with done false. | tasks.md > 6. Reviews and the whole check — "6.3 Run `mise run check` on the branch. Make sure that it passes." | Run mise run check on the branch, make sure it exits 0, and tick 6.3. |  | severity? should-fix 0.64 | unmet-requirement |
| R-16 | verify | blocker | in-change | the requirement 'A world reconnects after a drop' is PARTIAL: The code at head produces the THEN of all five scenarios, and each has a test that asserts it. Only 'A TLS host that is not a valid server name' has a passing verification run (run 9, bad_host_does_not_reconnect). The test of the new scenario 'A refused certificate' is no_reconnect_after_refusal in crates/mu-cli/tests/tls.rs, and its name does not match the filter test(/does_not_reconnect/) of task 4.2, so no run ran it. The tests of the three older scenarios (game_close_reconnects, player_disconnect_does_not_reconnect, reconnect_off_stays_disconnected in crates/mu-cli/tests/connection.rs) have no run either, because mise run check (task 6.3) is open. Fix: rename no_reconnect_after_refusal to refused_certificate_does_not_reconnect, or add that test as task 4.2 asks, and record a passing run of those four tests. | review > requirement — "A world reconnects after a drop" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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
| 3 | implementation | pass | 867aa41b89ce612f25c1cefa3744cba27df645d0 | a0c78b707ddbe11db8ab41683d1ecc49922d2086521133ddc8fc39162e8cc6d7 | 80ff32b7510d | changes-requested | 5 | 0 | 0 | 5 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A world reconnects after a drop | PARTIAL | crates/mu-core/src/tls.rs:192 — "io::Error::other(Refused(format!("; crates/mu-core/src/session.rs:1123 — "let refused = matches!(error.get_ref(), Some(inner) if inner.is::<Refused>());"; crates/mu-core/src/connection.rs:83 — "!matches!(self, Self::Requested(_) \| Self::Journal \| Self::Refused)"; crates/mu-cli/tests/tls.rs:469 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/tls.rs:442 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-cli/tests/connection.rs:167 — "assert_state(&session, WorldState::WORLD_STATE_RECONNECTING).await;" | The code at head produces the THEN of all five scenarios, and each has a test that asserts it. Only 'A TLS host that is not a valid server name' has a passing verification run (run 9, bad_host_does_not_reconnect). The test of the new scenario 'A refused certificate' is no_reconnect_after_refusal in crates/mu-cli/tests/tls.rs, and its name does not match the filter test(/does_not_reconnect/) of task 4.2, so no run ran it. The tests of the three older scenarios (game_close_reconnects, player_disconnect_does_not_reconnect, reconnect_off_stays_disconnected in crates/mu-cli/tests/connection.rs) have no run either, because mise run check (task 6.3) is open. Fix: rename no_reconnect_after_refusal to refused_certificate_does_not_reconnect, or add that test as task 4.2 asks, and record a passing run of those four tests. | 3 |
| A TLS close without close_notify is a close | MET | crates/mu-core/src/tls.rs:248 — "Poll::Ready(Err(error)) if error.kind() == io::ErrorKind::UnexpectedEof => {"; crates/mu-core/src/tls.rs:217 — "Ok(stream) => Ok(Box::new(CloseNotifyOptional {"; crates/mu-fake-server/src/scripted.rs:430 — "Step::Drop => {"; crates/mu-cli/tests/tls.rs:118 — "assert_eq!(end.text, "the game closed the connection");"; crates/mu-cli/tests/telemetry_engine.rs:733 — "assert_eq!((end.as_deref(), is_error), (Some("closed"), false));"; crates/mu-fake-server/src/contract.rs:93 — "assert_eq!((first, second, bytes), (Ok(5), Ok(0), b"hello".to_vec()));"; crates/mu-fake-server/src/scripted.rs:741 — "assert_eq!(end, Err(io::ErrorKind::UnexpectedEof));" |  | 3 |
| A host that TLS cannot name refuses the connect | MET | crates/mu-core/src/tls.rs:191 — "let server_name = ServerName::try_from(self.host.clone()).map_err(\|error\| {"; crates/mu-core/src/tls.rs:193 — ""{key}: the host is not a valid server name for TLS: {error}""; crates/mu-core/src/session.rs:1123 — "let refused = matches!(error.get_ref(), Some(inner) if inner.is::<Refused>());"; crates/mu-cli/tests/tls.rs:464 — "first.text.starts_with("the connect failed: bad host:")"; crates/mu-cli/tests/tls.rs:469 — "assert_state(&session, WorldState::WORLD_STATE_DISCONNECTED).await;"; crates/mu-core/tests/tls.rs:340 — ".is_some_and(\|text\| text.starts_with("bad host:4201: ")" |  | 3 |
| A common name matches by address or by name | MET | crates/mu-core/src/tls.rs:671 — "ServerName::IpAddress(address) => name"; crates/mu-core/src/tls.rs:677 — "name.eq_ignore_ascii_case(&dns[..bare(dns)])"; crates/mu-core/src/tls.rs:814 — "assert_eq!(check(&common_name_only("0:0:0:0:0:0:0:1"), "::1"), Ok(()));"; crates/mu-core/src/tls.rs:819 — "assert_eq!(check(&common_name_only("localhost"), "localhost."), Ok(()));"; crates/mu-core/src/tls.rs:829 — "assert!(check(&common_name_only("::2"), "::1").is_err());"; crates/mu-core/src/tls.rs:858 — "prop_assert_eq!(common_name_matches(&other.to_string(), &host), other == v6);"; crates/mu-cli/tests/tls.rs:393 — "connected(&mut session, "alpha/aria").await;" |  | 3 |
| A refusal of the name check names what it cannot read | MET | crates/mu-core/src/tls.rs:602 — "X509Certificate::from_der(end_entity).map_err(\|error\| format!("{NOT_PARSED}: {error}"))?;"; crates/mu-core/src/tls.rs:606 — "Err(error) => return Err(format!("{NOT_PARSED}: {error}")),"; crates/mu-core/src/tls.rs:627 — ".map_err(\|error\| format!("{NOT_PARSED}: {error}"))?"; crates/mu-core/src/tls.rs:653 — "names.push("a common name that the server cannot read".to_owned());"; crates/mu-core/src/tls.rs:874 — "assert!(does_not_parse(&error), "{error}");"; crates/mu-core/src/tls.rs:809 — "&& !error.contains("the certificate is for")"; crates/mu-cli/tests/tls.rs:406 — "text.contains("a common name that the server cannot read"),"; crates/mu-cli/tests/tls.rs:249 — "assert!(text.starts_with("the connect failed:"), "{text}");" |  | 3 |
| A pin has the form of a fingerprint | MET | crates/mu-core/src/tls.rs:73 — ""{:?} is not a SHA-256 fingerprint: 32 hex pairs joined by `:`","; crates/mu-core/src/tls.rs:78 — "f.write_str(". Keep only the text after the last `=`")?;"; crates/mu-cli/tests/world_config.rs:441 — "fails_naming(&config.list(), &["games/alpha.toml", "tls.pin"]);"; crates/mu-cli/tests/world_config.rs:447 — "fails_naming(&config.list(), &["\\"AB:CD\\""]);"; crates/mu-cli/tests/world_config.rs:461 — ""Keep only the text after the last `=`","; crates/mu-cli/tests/support/mod.rs:191 — "assert_eq!(output.status.code(), Some(1), "stderr: {error}");" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The game closes the connection | crates/mu-cli/tests/connection.rs: game_close_reconnects | covered | pass | 3 |
| The player disconnects | crates/mu-cli/tests/connection.rs: player_disconnect_does_not_reconnect | covered | pass | 3 |
| Reconnect off | crates/mu-cli/tests/connection.rs: reconnect_off_stays_disconnected | covered | pass | 3 |
| A refused certificate | crates/mu-cli/tests/tls.rs: no_reconnect_after_refusal | covered | pass | 3 |
| A TLS host that is not a valid server name | crates/mu-cli/tests/tls.rs: bad_host_does_not_reconnect | covered | pass | 3 |
| A game that drops the connection | crates/mu-cli/tests/tls.rs: a_game_that_drops_the_connection | covered | pass | 3 |
| The span of a dropped connection | crates/mu-cli/tests/telemetry_engine.rs: tls_drop_span_is_closed | covered | pass | 3 |
| A host with a space | crates/mu-cli/tests/tls.rs: bad_host_does_not_reconnect | covered | pass | 3 |
| An IPv6 address in its long form | crates/mu-core/src/tls.rs: tests::ipv6_common_name_in_long_form | covered | pass | 3 |
| A common name with a final dot | crates/mu-cli/tests/tls.rs: common_name_with_a_final_dot | covered | pass | 3 |
| A host with a final dot | crates/mu-core/src/tls.rs: tests::host_with_a_final_dot | covered | pass | 3 |
| Another address | crates/mu-core/src/tls.rs: tests::another_address_is_refused | covered | pass | 3 |
| A certificate that the check cannot read | crates/mu-core/src/tls.rs: tests::unreadable_certificate_does_not_parse | covered | pass | 3 |
| A common name in a form the server cannot read | crates/mu-cli/tests/tls.rs: unreadable_common_name_is_named | covered | pass | 3 |
| A short pin | crates/mu-cli/tests/world_config.rs: a_short_pin | covered | pass | 3 |
| The bad value is shown | crates/mu-cli/tests/world_config.rs: pin_error_shows_the_bad_value | covered | pass | 3 |
| A pin with the prefix of openssl | crates/mu-cli/tests/world_config.rs: pin_with_the_openssl_prefix | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate tls-followups --strict`
- exit 0: `cargo nextest run -p mu-core --test world_config --locked`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/refus/)'`
- exit 0: `cargo nextest run -p mu-fake-server --lib --locked -E 'test(=scripted::tests::drop_over_tls_sends_no_close_notify)'`
- exit 0: `for i in $(seq 30); do cargo nextest run -p mu-cli --test tls --locked -E 'test(=ip_address_sends_no_name) | test(=dns_name_is_sent)' || exit 1; done`
- exit 0: `cargo nextest run -p mu-fake-server --lib --locked -E 'test(/contract/)'`
- exit 0: `cargo nextest run -p mu-core --test transport_contract --locked`
- exit 0: `cargo nextest run -p mu-cli --test tls --test telemetry_engine --locked -E 'test(=a_game_that_drops_the_connection) | test(=tls_drop_span_is_closed)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(/does_not_reconnect/)'`
- exit 0: `cargo nextest run -p mu-core --test tls --locked -E 'test(=bad_host_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/common_name|final_dot|another_address|any_address/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_with_a_final_dot)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/does_not_parse|do_not_parse/)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=unreadable_common_name_is_named)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(/pin/)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::pin_error_shows_the_value)'`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=game_close_reconnects)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=player_disconnect_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test connection --locked -E 'test(=reconnect_off_stays_disconnected)'`
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=tls_drop_span_is_closed)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=a_game_that_drops_the_connection)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=bad_host_does_not_reconnect)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=common_name_with_a_final_dot)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=no_reconnect_after_refusal)'`
- exit 0: `cargo nextest run -p mu-cli --test tls --locked -E 'test(=unreadable_common_name_is_named)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_short_pin)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_error_shows_the_bad_value)'`
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=pin_with_the_openssl_prefix)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::another_address_is_refused)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::host_with_a_final_dot)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::ipv6_common_name_in_long_form)'`
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=tls::tests::unreadable_certificate_does_not_parse)'`

## Dropped

None.

## Lens notes

- verify: D2 holds at head: TlsTransport::open maps ServerName::try_from and with_safe_default_protocol_versions errors to io::Error::other(Refused(..)) before the TCP connect, and the session downcasts the direct inner error to Refused (crates/mu-core/src/tls.rs 191-208, crates/mu-core/src/session.rs 1123).
- verify: I2 holds: Cause::reconnects returns false for Cause::Refused (crates/mu-core/src/connection.rs 83), after_drop returns Rest for it (crates/mu-core/src/session.rs 895), and the tests cause_map and bad_host_does_not_reconnect exist.
- verify: Task 4.2 asks bad_host_does_not_reconnect to read the event through the helper refused. The test calls connect and kind directly, which is the same read, so it has no effect on the grade.
- verify: Task 6.1 is open, but its only step is this review, so it gets no open-task finding.
- verify: Tasks 6.2 and 6.3 are in the final task group, which the workflow runs after this review passes. They are raised because the exception covers only the task of this review (6.1).
- verify: D5 gives the pin message with ':' and '=' in single quotes. FingerprintError::fmt in crates/mu-core/src/tls.rs writes them in backticks. No scenario names the quote marks, so this is cosmetic.
- verify: The x509-parser branches of check_name now give 'the certificate does not parse: <cause>' (tls.rs lines 601-606), so the defects of R-1 and R-8 are gone. bad_host_does_not_reconnect asserts the prefix 'the connect failed: bad host:', so R-9 is gone. any_address_form_matches covers R-11.
- verify: Every scenario test of this batch ran in a passed verification run: runs 8, 9, 11, 13, 14 and 15 of verification-runs.txt. The runs were on macOS. The live refusal path of unreadable_common_name_is_named depends on the base verifier falling back, which differs between macOS and Linux; no Linux run is recorded.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: A refusal of the name check names what it cannot read"],"IF the name check cannot read a certificate, THEN the refusal SHALL say that the certificate does not parse and give the cause."] | resolved | resolved in round 3 from fixed 025935b287f2e2919c70a033be99be200817224d | 1 |  | severity? should-fix 0.76 | pap-1: The requirement asks for the cause on every certificate that the name check cannot read, but D4 adds a cause only on the webpki branch. The two x509-parser branches of check_name keep a refusal with no cause.; ped-1: The requirement asks every unreadable-certificate refusal to give the cause. D4 enforces that only on the webpki path. The x509-parser failure at the top of check_name still refuses with no cause, and it is reachable through the macOS fallback. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"proceed with the propose, review, and move right to PR unless a blocking question you need my input on is required. make sure to highlight any other changes to design"] | accepted | ticket: none; reason: The process part of the goal is a workflow direction. Tasks 6.1 to 6.3 and the Workflow follow-up carry it, and no requirement can hold it. |  | operator override | severity? note 0.86 | The process part of the goal names no requirement. It asks for a workflow, not a behaviour. Tasks 6.1 to 6.3 and the Workflow follow-up of tasks.md carry it, and proposal.md lists the design decisions for the owner. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`Transport` gets a contract test suite, as the Seams rule of the Contributing pages asks."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? suggestion 0.69 | The contract suite of Transport names no requirement. D6 and tasks 3.1 and 3.2 carry it as tests. The specs instruction keeps internal names out of specs, so a requirement for it may not fit. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The world struct `mu_core::Tls` becomes `mu_core::TlsSettings`, so that it no longer differs from the module `mu_core::tls` only in case."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? note 0.77 | The rename of the world struct names no requirement. D8 and task 1.2 carry it. It changes no observable behaviour, which the specs instruction keeps out of specs. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The flaky TLS tests wait for the handshake count that they expect, through a new `ScriptedGame::wait_for_handshakes`."] | accepted | ticket: none; reason: Internal structure and a test fix with no observable behavior. D6, D8 and D9 with tasks 1.2, 2.2, 3.1 and 3.2 carry them, and the specs instruction keeps internal names out of specs. |  | operator override | severity? note 0.84 | The fix of the flaky handshake tests names no requirement. D9 and task 2.2 carry it. It is a test fix with no observable behaviour. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The new form of the root `Cargo.toml` stays."] | accepted | ticket: none; reason: Scope notes decided with no file change, as D10 records. Nothing is left to build. |  | operator override | severity? note 0.78 | The scope note on the form of Cargo.toml names no requirement. D10 records that no file changes, so nothing is left to build. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The host test helper that waits for a successful connect stays where it is."] | accepted | ticket: none; reason: Scope notes decided with no file change, as D10 records. Nothing is left to build. |  | operator override | severity? note 0.90 | The scope note on the host test helper names no requirement. D10 records that no file changes, so nothing is left to build. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: A refusal of the name check names what it cannot read"],"the refusal SHALL say that the certificate does not parse and give the cause"] | resolved | resolved in round 3 from fixed 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | When the subject alternative names do not parse, check_name refuses with 'the names of the certificate do not parse'. That text does not say that the certificate does not parse and gives no cause, and no task changes this branch. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/world-tls/spec.md","Scenario: A host with a space"],"**THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: bad host:` and contains `not a valid server name`"] | resolved | resolved in round 3 from fixed 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | Task 4.2 names bad_host_does_not_reconnect as the proof of 'A host with a space', but the only failure it requires is on the reconnect. Nothing asserts that the event text starts with 'the connect failed: bad host:'. The mu-core test checks only the io::Error text, so a lost host:port or prefix would still pass. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D2: One marker for a connect that only the user can fix"],"The error of `with_safe_default_protocol_versions` also becomes `Refused`, because a reconnect cannot fix a bad crypto provider either."] | resolved | resolved in round 3 from fixed 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | D2 also makes the protocol-version error of the client configuration a Refused, which stops the reconnect. No requirement or scenario states this, and the proposal does not list it, although the goal asks to highlight other design changes. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/world-tls/spec.md","Requirement: A common name matches by address or by name"],"a common name SHALL match an IP address `host` when it is the text of the same address, in any form that the standard text of IP addresses allows"] | resolved | resolved in round 3 from fixed 025935b287f2e2919c70a033be99be200817224d | 1 |  |  | D3's address match ranges over every IPv4 and IPv6 address and every text form of each, and the plan tests three fixed examples. |
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"- [ ] 6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 80e46c2362c1385174b05b66a261b08b5b0b976c | 3 |  |  | Task 6.2 is not done: the suite review of the branch has not run, and apply.json lists it as open. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"- [ ] 6.3 Run `mise run check` on the branch. Make sure that it passes. Verify with `mise run check`."] | fixed | 80e46c2362c1385174b05b66a261b08b5b0b976c | 3 |  | severity? should-fix 0.65 | Task 6.3 is not done: mise run check has no recorded pass on the branch, and apply.json lists it as open. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"6.2 Run `/sb:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 80e46c2362c1385174b05b66a261b08b5b0b976c | 3 |  |  | Task 6.2 is not done: apply.json lists it with done false. |
| R-15 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","6. Reviews and the whole check"],"6.3 Run `mise run check` on the branch. Make sure that it passes."] | fixed | 80e46c2362c1385174b05b66a261b08b5b0b976c | 3 |  | severity? should-fix 0.64 | Task 6.3 is not done: apply.json lists it with done false. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A world reconnects after a drop"] | fixed | 7324d880140ddc2ea4d629e15370d4b07319c03e | 3 |  |  | the requirement 'A world reconnects after a drop' is PARTIAL: The code at head produces the THEN of all five scenarios, and each has a test that asserts it. Only 'A TLS host that is not a valid server name' has a passing verification run (run 9, bad_host_does_not_reconnect). The test of the new scenario 'A refused certificate' is no_reconnect_after_refusal in crates/mu-cli/tests/tls.rs, and its name does not match the filter test(/does_not_reconnect/) of task 4.2, so no run ran it. The tests of the three older scenarios (game_close_reconnects, player_disconnect_does_not_reconnect, reconnect_off_stays_disconnected in crates/mu-cli/tests/connection.rs) have no run either, because mise run check (task 6.3) is open. Fix: rename no_reconnect_after_refusal to refused_certificate_does_not_reconnect, or add that test as task 4.2 asks, and record a passing run of those four tests. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/src/world.rs | 73912dfb9fa66190b366af4c338c77c47b459a7c |
| crates/mu-cli/tests/telemetry_engine.rs | 87eca757a3bd1f9d2dec1a9d5b2db71ef4f3b0d3 |
| crates/mu-cli/tests/tls.rs | 9232d52cdb8dc1d8c61d81999841eb6f90511003 |
| crates/mu-cli/tests/world_config.rs | a95000e03bc61059547fa1e26613ad5612776c36 |
| crates/mu-core/Cargo.toml | 714e2f83d83a42af5d10727c53e81ff9de4b6454 |
| crates/mu-core/src/connection.rs | 9460bc25a037a74e20db5bd27fbadbc161e7bbaa |
| crates/mu-core/src/lib.rs | 0171e857648ab4649d4e1dd1eb00fe31e788ce27 |
| crates/mu-core/src/session.rs | 5819e733be35741a52d1070593c39304763a9969 |
| crates/mu-core/src/tls.rs | 9f0d0eecf13e5c37ab43dfe20f85fd3e5ab5face |
| crates/mu-core/src/transport.rs | 85d0caa9c2acb41743f24b439b1353a92660812e |
| crates/mu-core/src/world/mod.rs | 8717a138a9f3e2778301c56e9b9099df05ec31d7 |
| crates/mu-core/src/world/resolve.rs | 753771ad13464ee62b2bc47c54f28a190b85542e |
| crates/mu-core/tests/connection.rs | 1e423df25f439dab29e2f2ada38153b86e4052cc |
| crates/mu-core/tests/tls.rs | 2157dc908c15f35355294411c06d4b75b566e927 |
| crates/mu-core/tests/transport_contract.rs | 77dd9ca91e36d834bc7487ef92b80cfd18f34afc |
| crates/mu-core/tests/world_config.rs | 5fe9a12cb4f469666e09adf03eca479e2cf843ff |
| crates/mu-fake-server/Cargo.toml | 07f0421b4d015b1d08470385065230ef6a391519 |
| crates/mu-fake-server/src/contract.rs | d7ddcfd8a8f558eea2dfec1a7b6b8a98deead311 |
| crates/mu-fake-server/src/lib.rs | 755d0c1d837eb794fd8f346bc15197bceac15605 |
| crates/mu-fake-server/src/scripted.rs | c44d1f5d5a75dbb9ab092a21bdfba73a5a485688 |
| docs/src/content/docs/decisions/tls.md | 5427eacff7c92e7a35863079dd190472a163c4af |
| docs/src/content/docs/guides/configuration.md | 05e3431661978a2282649b815495240473ccdcad |
| openspec/changes/tls-followups/.openspec.yaml | 811881035304d14ad98bba6151ea11af3d17c924 |
| openspec/changes/tls-followups/clarify.md | bad5bb67d86e7ea03634e57ed8ff12719c101b3b |
| openspec/changes/tls-followups/design.md | 095887479f19dc4d1c4edf115df32ce7a5775175 |
| openspec/changes/tls-followups/proposal.md | 2d15d15a5531f108eec8128b16402a4e2e69048b |
| openspec/changes/tls-followups/specs/world-connection/spec.md | 7dad36729d292804b1dfff6b3a912956d66466eb |
| openspec/changes/tls-followups/specs/world-tls/spec.md | 9fccd0253180433c01ee487641f72fcecc4a4e18 |
| openspec/changes/tls-followups/tasks.md | sha256:4c97db43b7575bee5a7f150dfd4f6d11657806bfe1506fa823125ee9fef1d9f1 |
| openspec/review.json | absent |

## Plan review (2026-12-08)

Verdict approve at head 612eba7cb88cced2d182167a096aa2aa471b0db4.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
