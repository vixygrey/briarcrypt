---
status: accepted
date: 2026-12-16
area: platform
scope: repo
---

# Linux is the only MLP platform

The MLP supports Linux only, and CI runs on Linux only, while the macOS code that exists stays, marked untested. Development is on Linux, and a password manager shouldn't claim a platform nobody checks. The cost is that the macOS code can break unnoticed, and supporting macOS later needs a new decision.

## Decision

- macOS, like Windows, is a later decision.
- The macOS clipboard watcher and the macOS hardware check aren't part of the MLP; their designs stand for when macOS is taken up.
- The README says the macOS code isn't tested, and that directory flushes there may not reach the disk ([#66](https://github.com/vixygrey/briarcrypt/issues/66)).

## Options considered

- **Linux only, keeping the macOS code (chosen):** one platform to build, test, and document.
- **Linux only, deleting the macOS code:** nothing untested is left, but the work is redone if macOS returns.
- **Keep macOS, tested only in CI:** a second job on every pull request, and CI can't check hardware keys or the desktop.

## Consequences

- Taking macOS up again needs this record changed, the CI job back, and #66 fixed.

## History

- 2026-12-16: decided as ADR-0020; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0020-linux-first.md).
- 2026-12-19: moved from ADR-0020 to this topic file (#135).
