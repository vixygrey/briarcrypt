---
status: accepted
area: interface
scope: repo
---

# Interface conventions

Briarcrypt's CLI and TUI act only on a record the user names unambiguously, never change the vault when none matches, and hand the terminal back as they found it, rather than guessing. With secrets, a wrong guess prints the wrong one. The cost is typing a full ID when selectors collide, and shell completion that never offers record names.

## Decision

- A full 32-character hex ID wins outright; otherwise, hex ID prefixes of at least four characters and case-insensitive names are matched together.
- More than one matching record is a conflict listing each one's ID, kind, name, and modification time, never a secret; no match is a not-found error.
- Completions and the manual page are generated statically from the command definitions; completion never unlocks the vault or offers a record's name, tag, or ID.
- The TUI's record operations all work from the keyboard alone; it restores the terminal's prior mode after a normal exit or a panic, and redraws on a resize without losing unsaved input.

## Options considered

- **An exact ID, else a unique match among prefixes and names (chosen):** a short selector works, and never picks a record silently.
- **ID prefix first, then name:** a hex-character name such as `cafe` resolved to another record's ID, printing its secret (#61).
- **Record names in shell completion:** faster, but the completion hook would need the vault unlocked, or names in plaintext outside it.

## Consequences

- A full ID is unique within a vault, so selecting by it never conflicts.

## History

- 2027-01-02: first recorded (#182).
