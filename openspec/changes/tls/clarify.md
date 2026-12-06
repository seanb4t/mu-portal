# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. It is the text of the issue #58.

## Questions

### Q1: Many MU servers use self-signed or expired certificates. Which certificates does a world with TLS on trust?

**Answer:** With no pin, only a certificate that the roots of the system trust. With a pin, only the certificate whose SHA-256 fingerprint is the pin. The name of the certificate must match the host in both cases. The requester first chose a pin on first use. After the first implementation, the requester replaced it with a pin that the owner writes in the configuration. The server then keeps no state of its own and writes no file.

### Q2: The workspace uses the `ring` crypto provider. `ring` has no post-quantum key exchange, and `aws-lc-rs` prefers `X25519MLKEM768`. Which provider?

**Answer:** `aws-lc-rs` for the whole workspace, telemetry included.

### Q3: After a failed handshake, does a world with `reconnect.mode = "backoff"` try again?

**Answer:** Not after a certificate that the server refuses. Other handshake failures, such as a reset or a timeout, count as a failed connect and reconnect under backoff.

### Q4: The roots reject the certificate of a game, and the world has no pin. What happens?

**Answer:** The server refuses the certificate. The disconnect event shows its fingerprint and the line that pins it, so that the owner can compare the fingerprint and add the line.

### Q5: A pinned game later shows a different certificate. How does the owner accept the new certificate?

**Answer:** The owner changes `pin` in the configuration and runs `mu config reload`. No verb and no API call are needed.

### Q6: Where does TLS live in the configuration of a world?

**Answer:** In a table `tls` with the fields `enabled` and `pin`, in place of the boolean `tls`. The table leaves room for later fields. The project has no release, so the boolean form goes away with no alias.
