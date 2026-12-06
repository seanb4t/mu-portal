---
verdict: approve
phase: plan
reviewed_at: 2026-12-06T01:19:13+00:00
head: 71a1177d206a92e7fbad07b46adc1277c6d8c77f
round: 2
next_id: 20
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
| TLS for game connections with `tokio-rustls`, behind the transport seam | goal | A TLS world connects over TLS; The handshake names the host; The handshake prefers a post-quantum key exchange |
| A world with `tls = true` then connects | goal | A TLS world connects over TLS; Worlds connect at the start or on request |
| A world with `tls = true` connects over TLS 1.2 or TLS 1.3. The server uses `tokio-rustls` behind the existing `Transport` trait. The TCP connect and the TLS handshake share the existing connect time of 10 seconds. | what-changes | A TLS world connects over TLS |
| If the host is a DNS name, the server sends it as the server name (SNI). If the host is an IP address, the server sends no server name. | what-changes | The handshake names the host |
| The server trusts the root certificates of the system first. It uses `rustls-platform-verifier`, so macOS and Linux use their own trust stores. | what-changes | The roots of the system come first |
| Some certificates fail the roots only because of an unknown issuer, a certificate that signs itself, or the dates. For those, the server falls back to a pin. A pin is the SHA-256 fingerprint of the certificate, which the server keeps for the `host:port` of the game. | what-changes | The first certificate of a game is pinned; The name of a certificate matches the host; A new pin shows as a line of the world; A pinned game must show the pinned certificate |
| The server refuses each other certificate: a name that does not match, a revoked certificate, a bad signature, and a fingerprint that differs from the pin. A refused certificate ends the connect with a disconnect event that starts with `the connect failed:` and names the cause. A world does not reconnect after a refused certificate, with any reconnect mode. Other handshake failures, such as a reset or the timeout, count as a failed connect and reconnect under `backoff`. | what-changes | A refused certificate ends the connect; The name of a certificate matches the host; A pinned game must show the pinned certificate; A world reconnects after a drop; A TLS world connects over TLS |
| A new verb, `mu world forget-certificate <game>/<character>`, removes the pin of the `host:port` of that world. The next connect then pins the certificate again. The verb uses a new API call, `ForgetCertificate`. | what-changes | mu world forget-certificate removes a pin; forget-certificate refuses a world it cannot act on |
| The server keeps the pins in the file `certificates.toml` in the data directory of `mu`: `$XDG_DATA_HOME/mu`, else `~/.local/share/mu`. That is the default directory of the journal. | what-changes | The pins live in one file |
| The whole workspace moves from the `ring` crypto provider to `aws-lc-rs`, telemetry included. The default key exchange of `aws-lc-rs` prefers the hybrid post-quantum group `X25519MLKEM768`. If the game does not offer that group, it uses `X25519`. | what-changes | The handshake prefers a post-quantum key exchange |
| **BREAKING**: the requirement "A TLS world cannot connect yet" goes away, together with its error in `mu-core`. `Connect` on a world with `tls = true` no longer fails with `failed_precondition`. | what-changes | A TLS world connects over TLS; Worlds connect at the start or on request |
| A decision page in the documentation records the trust model and the crypto provider. | what-changes | none |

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
| 1 | plan | pass | 171bf0028471e1e9a0d94cf3899e564b60599bda | 86168729bf01c636ca278e2ac05031d710b22791d55cf55291d7d0a527d49d1f | 9b64ae57194a | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | fd1a7db9581694cee2c231d9fffb12a47b62d40ae964093e1083d7e4e7601ac2 | a12c07da053a | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"A decision page in the documentation records the trust model and the crypto provider."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The What Changes item for the decision page has no requirement in any delta spec. Only task 7.3 produces it. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The TLS transport wraps the TCP connect"],"The default key exchange groups of that provider put `X25519MLKEM768` first."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D1 says the default groups of the aws-lc-rs provider put X25519MLKEM768 first. That order needs the rustls default feature prefer-post-quantum, which the workspace's default-features = false drops and D9 does not add, so the client sends only an X25519 key share. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","docs/src/content/docs/decisions/telemetry.md",55] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D9 and task 1.6 treat the move to aws-lc-rs as a feature swap. The telemetry decision page that task 1.6 edits says ring was chosen because the aws-lc-sys license is outside deny.toml. No decision or task changes deny.toml, and `mise run check` runs cargo deny. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: A refused certificate is its own failure"],"That is the path of a failed read of the secret today."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D6 says a refused certificate takes the path of a failed secret read. At head that read fails inside connect() before any down() or disconnect event. A refused handshake arrives in on_connect, where Cause::ConnectFailed reconnects. D6 names no Cause and no mu.connection.end value, and the telemetry spec fixes that value set. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["clarify.md","Q2: The workspace uses the `ring` crypto provider. `ring` has no post-quantum key exchange, and `aws-lc-rs` prefers `X25519MLKEM768`. Which provider?"],"`aws-lc-rs` for the whole workspace, telemetry included."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | Clarify Q2 asks for aws-lc-rs across the whole workspace. D9 moves only rustls, tonic and opentelemetry-otlp. It leaves rcgen on its default ring feature, and with it rcgen turns on x509-parser's verify, which pulls ring. D10 then spreads rcgen to more test crates, and the cargo-metadata test of I6 can find ring. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"Its atomic write follows the writes of `crates/mu-server/src/store.rs`."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  | severity? blocker 0.64 | The Reuse section says the atomic write of FilePins follows the writes of store.rs. store.rs has no temporary file or rename. The atomic write is write_whole in crates/mu-server/src/write.rs, which syncs the file before the rename. A new copy can skip the sync and lose the crash promise of D5. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-cli/tests/support/mod.rs",35] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The mu-cli TLS tests start mu server with the test environment, which sets no XDG_DATA_HOME, so each pin lands in the real data directory of the developer. A port that a later run reuses with a new rcgen certificate then gets a changed-certificate refusal. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-tls/spec.md","Requirement: The pins live in one file"],"IF `XDG_DATA_HOME` is not set, empty or relative, THEN the directory SHALL be `mu` under `~/.local/share`."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The requirement names the edges of XDG_DATA_HOME that is empty or relative, and task 5.6 tests only an absolute XDG_DATA_HOME. A pins path built apart from xdg_base would pass the planned tests and write to a relative directory. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The store of the pins is a trait"],"It reuses the data directory that `crates/mu-cli/src/journal.rs` already resolves for `journal.db`, and passes the path to `HostBuilder::certificates`."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | D5 derives the pins directory from the directory that journal.rs resolves for journal.db, but that resolution gives no directory for --journal-kind memory and another directory for --journal-file. The spec puts the pins under XDG_DATA_HOME in every case, and no task tests either journal choice. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One verifier with a fallback to a pin"],"The signature of the handshake always goes through `rustls::crypto::verify_tls12_signature` and `verify_tls13_signature` with the algorithms of the provider."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | I1 covers both TLS versions, but task 4.5 names one signature check. rustls calls verify_tls12_signature and verify_tls13_signature apart, so a PinningVerifier that returns assertion() from the TLS 1.2 method passes the planned test. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["path","Cargo.lock",2969] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | rcgen 0.14.10 with default features depends on ring, and it stays a dev-dependency of mu-cli after task 1.3. The planned I6 test names no rule for dev edges. A test that counts any ring in the resolve fails after 1.3. A test that drops every non-normal edge misses ring that reaches mu through mu-fake-server, a normal dependency of mu-cli that gains TLS in task 1.5. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: The store never writes over a file that it cannot parse."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | I3 holds only on the syntax error `not toml [`. A file that is valid TOML but has the wrong shape, such as `pins = 1` or a pin that is not a string, is not tested. A lenient read (serde default, or skip of bad entries) would treat it as empty and write over it with the planned tests green. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The TLS transport"],"Make sure that each test fails with the fallback turned into a plain accept."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | Task 4.4 proves its tests by turning the fallback into a plain accept, but none of its three tests reaches the fallback. A trusted certificate passes the base and a revoked one is refused before the fallback, so the named mutation leaves all three green. The THEN 'no pin' needs the mutation that skips the roots. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The name check of the fallback"],"Otherwise the common name must equal the host, with no regard to ASCII case and with no wildcard."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The common-name rule is an equality with one tested side for a DNS host: common_name_only expects a connect. No test refuses a certificate with no SAN whose CN differs from a DNS host. Task 5.3's mutation also cannot fail common_name_only, which expects a connect with the name check removed. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The store of the pins is a trait"],"It writes a temporary file in the same directory and renames it over the old one."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | FilePins writes its own temp-file-and-rename, and the Reuse row points at store.rs, which has no such write. The helper write_whole in mu-server/src/write.rs already does it, with fsync and kept permissions. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"TLS for game connections with `tokio-rustls`, behind the transport seam. A world with `tls = true` then connects. No contract changes."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  | severity? should-fix 0.84 | The goal asks for TLS behind the transport seam with no contract changes, and the proposal says the existing Transport trait. D2 changes the return type of Transport::connect, a seam by the project's rules. The proposal's deviation section records only ForgetCertificate. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["dependency",["rustls-webpki@0.103.17","src/verify_cert.rs"],75] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | webpki checks the validity dates of the end certificate before the trust anchor and before the CRL. A certificate that is both revoked and expired therefore reports Expired, a fallback cause, and gets pinned. No scenario covers this, and Not covered does not list it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","3. The store of the pins"],"The contract covers a pin, a read, a forget, a forget with no pin, and two `host:port` keys that stay apart."] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The pins contract is an invariant over unbounded keys and fingerprints (round trip of pin then pin_of, idempotent forget, keys that stay apart, Fingerprint text round trip), and task 3.1 plans five fixed cases only. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-cli/src/journal.rs",82] | fixed | 71a1177d206a92e7fbad07b46adc1277c6d8c77f | 1 |  |  | The Reuse row for the data directory names journal.rs, but the only resolver there, default_journal, hard-codes the file name journal.db. A second path for certificates.toml would copy the XDG_DATA_HOME then HOME logic. |
