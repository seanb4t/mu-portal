# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: How much of a line does a rule see? A pattern sees only the start of a longer line, so `$` cannot match at the real end of it.

**Answer:** 8 KiB by default. A world can set it from 8 to 32 KiB.

### Q2: If one match of a rule takes longer than a limit, the server turns that rule off until the world connects again. Which limit?

**Answer:** 250 ms.

### Q3: If the engine panics in the match of one rule, which rules does the server turn off until the world connects again?

**Answer:** That rule only. The other rules keep working.

### Q4: Does the change set `optimize(false)` of fancy-regex? Its documentation says that the flag is for differential testing and makes matches slower. The panic fix of 0.20.1 was in the VM, not in the optimizer.

**Answer:** No. The guard against a panic covers a panic from any part of the engine.
