# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. It is the text of the issue #58.

## Questions

### Q1: Many MU servers use self-signed or expired certificates. Which certificates does a world with `tls = true` trust?

**Answer:** The roots of the system, then a pin on first use, and the name of the certificate must match the host also for a self-signed or expired certificate. The requester chose the pin on first use and added the match of the host name.

### Q2: The workspace uses the `ring` crypto provider. `ring` has no post-quantum key exchange, and `aws-lc-rs` prefers `X25519MLKEM768`. Which provider?

**Answer:** `aws-lc-rs` for the whole workspace, telemetry included.

### Q3: After a failed handshake, does a world with `reconnect.mode = "backoff"` try again?

**Answer:** Not after a certificate that the server refuses. Other handshake failures, such as a reset or a timeout, count as a failed connect and reconnect under backoff.

### Q4: At the first use of a certificate that the roots reject but whose name matches the host, how does the pin happen?

**Answer:** The server pins the certificate with no question and shows a notice with its fingerprint, as `accept-new` of SSH does. No API change for this part.

### Q5: A pinned game later shows a different certificate that the roots also reject. How does the owner accept the new certificate?

**Answer:** A CLI verb forgets the pin, and the next connect pins again. The verb uses one new API call.
