# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: What does a session do when an append fails: stop the world, log and go on, or stop the server?

**Answer:** Go into an exponential backoff for no more than 5 minutes, then disconnect and log an error.

### Q2: What is the role of the memory journal once a journal on disk exists?

**Answer:** Tests, with a hard limit on its size, as a ring buffer.

### Q3: Does `Journal::append` stay synchronous and fallible, or become async?

**Answer:** Synchronous and fallible.

### Q4: What does a `Subscribe` from a number that the ring buffer dropped do: start at the oldest kept event, or refuse with a code?

**Answer:** Start at the oldest kept event.

### Q5: What is the hard limit of the memory journal?

**Answer:** 100,000 events.
