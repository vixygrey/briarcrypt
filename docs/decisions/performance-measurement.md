---
status: accepted
area: performance
scope: repo
---

# Performance measurement

Briarcrypt measures unlock, list, search, add, and save at three vault sizes, with key derivation reported alone, and reviews regressions before release, rather than promising fixed speeds. Key derivation is slow by design and dwarfs every other cost, and whole-vault rewrites and in-memory search grow with the vault. The cost is a benchmark suite to maintain, measured on one machine.

## Decision

- `criterion` benchmarks run each of the five operations at 100, 1,000, and 10,000 records.
- Key-derivation time is its own figure, apart from every other operation's time.
- The benchmark documentation publishes the results and the machine that produced them before the beta release, and names a regression threshold.
- The release checklist compares each release's results against the threshold, and flags a regression past it for review before the release ships.

## Options considered

- **Measure, publish, and review regressions (chosen):** shows routine use is quick without a number chosen before any measurement.
- **Fixed speed targets:** a number with no measurement behind it, tied to hardware the user may not have.
- **Fail CI on a regression:** timings on shared CI runners vary between runs, so the check would fail on noise.

## Consequences

- The threshold and the machine are chosen when the benchmarks land (#22).

## History

- 2027-01-02: first recorded (#182).
