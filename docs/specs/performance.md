---
spec: performance
type: performance
sources: [the maintainer]
paths: [benches/**]
anchored: false
---

# Performance measurement

Requirements for measuring and reviewing performance, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Routine operations should feel instant, and measurements must show it.

## Requirements

- **PERF-1:** The project MUST include benchmarks for vault unlock, list, search, add, and save at 100, 1,000, and 10,000 records.
  Check: inspection shows the `criterion` benchmarks cover each operation at each of the three sizes.
  Why: [performance-measurement](../decisions/performance-measurement.md)
- **PERF-2:** The project MUST report key-derivation time separately from all other operation time.
  Check: demonstration: a benchmark run's output and the published results give key-derivation time as its own figure.
  Why: [performance-measurement](../decisions/performance-measurement.md)
- **PERF-3:** The project MUST publish benchmark results and the machine used for them in its documentation before the beta release.
  Check: inspection shows the benchmark documentation holds the results and the machine, reviewed in the beta release checklist.
  Why: [performance-measurement](../decisions/performance-measurement.md)
- **PERF-4:** If a benchmark regresses by more than the threshold chosen in the benchmark documentation, the project MUST flag it for review before release.
  Check: inspection shows the benchmark documentation names the threshold, and the release checklist compares results against it.
  Why: [performance-measurement](../decisions/performance-measurement.md)

## Non-goals

- Setting performance targets; this spec requires measurement and review, not a fixed speed.

## Related decisions

- [Performance measurement](../decisions/performance-measurement.md)

## History

- 2027-01-01: first recorded, with PERF-1 to PERF-4 moved from [build](build.md)'s BUILD-1 to BUILD-4 (#144).
