# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: A reload finds that a world with an open session is no longer in the configuration. What happens?

**Answer:** Keep it until it closes. The session stays up. The world leaves the list when it disconnects, and it does not reconnect.

### Q2: A world with an open session changed. When do the new settings apply?

**Answer:** Any next connect, which includes an automatic reconnect after a drop.

### Q3: A reload turns `autoconnect` on for an existing world that is disconnected. Does the reload connect it?

**Answer:** Yes.

### Q4: Does `mu config reload` also apply changes to `server.toml`?

**Answer:** First "Both". The owner then saw that `server.toml` holds only `[telemetry]`, and answered Q5.

### Q5: A live reload of `server.toml` means a swap of the telemetry exporters. Is it part of this change?

**Answer:** No. It is a separate issue, #269.
