# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The same request gave the signing identifier and its reason, and proposal.md records them.

## Questions

### Q1: Which builds of mu get the signature, and where does the signed binary go: one task with its own path, `target/debug/mu` in place after the build and the checks, or each link of cargo?

**Answer:** One task with its own path. `mise run build` builds mu, signs a copy and puts it at `target/local/mu`. The tests and `mise run check` do not sign. The owner chose it on 2026-12-12, after a trial showed that each later cargo command puts the unsigned file back at `target/debug/mu`.

### Q2: Does the Keychain keep the access for a build with an "Apple Development" certificate, or does it need "Developer ID Application"? (From #420)

**Answer:** Both kinds keep the access across rebuilds. Only "Developer ID Application" also keeps it across the switch to a released build. Claude answered it from TN3127 of Apple and from the published source of the Security framework. design.md D3 gives the evidence.

### Q3: Do the tests that use the Keychain in memory need the signature at all? (From #420)

**Answer:** No. Claude answered it from the code. The tests of the `mu` binary set `MU_KEYCHAIN=memory` and use no Keychain of macOS. Two unit tests in `crates/mu-server/src/secrets/keychain.rs` use the login Keychain. Each of them makes, reads and deletes its item in one process, so an ad hoc signature is enough. They pass on the macOS runner of CI with no identity.
