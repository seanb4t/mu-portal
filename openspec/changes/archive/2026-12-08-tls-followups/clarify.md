# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: When a TLS game drops the TCP connection without a `close_notify`, does the session report a close, the same as plain TCP, or a lost connection?

**Answer:** A close. The requester answered "1: closed".

### Q2: Does a connect error that a reconnect cannot fix, such as a host that is not a valid TLS server name, stop the reconnect loop?

**Answer:** Yes. The requester answered "2: yes".
