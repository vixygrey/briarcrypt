---
status: accepted
date: 2026-12-10
area: clipboard
scope: repo
---

# Clipboard clearing

A short-lived CLI clears what it copied through a detached watcher process, which compares a hash on macOS and owns the selection on Linux, rather than blocking the terminal or not clearing. When clearing can't be guaranteed, the CLI says so and a non-interactive copy is refused. The cost is a background process that briefly holds the secret on Linux.

## Decision

- The watcher gets its input over standard input, never argv, and outlives the terminal for at most the interval plus 5 seconds.
- It clears only what Briarcrypt copied, and on Linux it stops serving as soon as another application takes the selection.
- The concealed or transient marker is set where the platform supports one.
- Without a guaranteed clear, interactive copies ask for confirmation and non-interactive ones need `--allow-no-clear`.
- The TUI and the CLI share one `ClipboardBackend` trait.
- The platform details are in [design: Clipboard_Service](../design.md#clipboard_service); the macOS watcher waits, as [linux-first](linux-first.md) sets.

## Options considered

- **A detached watcher, plus concealed hints (chosen):** clears without holding the terminal.
- **Block the CLI until the deadline:** reliable, but holds the terminal for the whole interval.
- **Clear only in the TUI:** leaves the CLI with a gap the user must be told about every time.

## Consequences

- Clipboard history managers that ignore the hints keep their copies.

## History

- 2026-12-10: decided as ADR-0007; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0007-clipboard-clearing.md).
- 2026-12-16: amended by ADR-0020, now [Linux is the only MLP platform](linux-first.md).
- 2026-12-19: moved from ADR-0007 to this topic file (#135).
