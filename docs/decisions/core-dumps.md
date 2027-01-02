---
status: accepted
area: hygiene
scope: repo
---

# Core dumps

Briarcrypt disables core dumps in each of its processes at startup, rather than leaving them to the system or its parent. A dump of an unlocked process writes keys and decrypted records to disk in plaintext, where a crash handler may keep them. The cost is no dump to debug a crash from, so bug reports need steps to reproduce.

## Decision

- Each process, the CLI, TUI, clipboard watcher, or unlock agent, whichever binary or subcommand it runs as, disables its own dumps before reading a secret.
- On Linux, that is a zero soft and hard `RLIMIT_CORE` and `PR_SET_DUMPABLE` set to 0, because the kernel can pipe a dump to a handler such as `systemd-coredump` whatever the limit; on other platforms that have `RLIMIT_CORE`, the zero limit alone.
- If a supported call fails, the process exits with an input or output error (exit code 14) rather than run with dumps on.

## Options considered

- **Each process disables its own dumps (chosen):** no dump depends on how the system or a parent is set up.
- **Leave dumps to the system:** distributions that collect crash dumps by default keep the plaintext.
- **Disable them only in the unlock agent:** the agent holds a key longest, but the CLI, TUI, and watcher hold secrets too.

## Consequences

- Linux resets `PR_SET_DUMPABLE` when a process runs a new program, so no process relies on its parent's.
- The zero hard limit can't be raised again without privilege, and the child `briarcrypt exec` starts inherits it.

## History

- 2027-01-02: first recorded (#182).
