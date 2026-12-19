---
status: accepted
date: 2026-12-10
area: sync
scope: repo
---

# Git sync

Optional, explicit sync commits the one encrypted vault file to a Git remote it treats as untrusted, and merges record by record against a local encrypted base, through the user's `git` executable. Conflicts are shown, never decided silently, and rollback is detected against a checkpoint. The cost is that Git history keeps every old encrypted generation, and sync needs `git`.

## Decision

- Only `vault.rsk` and a short README are pushed; the backup, lock, temporary files, base, and config never are.
- Every fetched snapshot is authenticated before it is read or merged, and a failure leaves the local vault unchanged.
- A three-way merge by record `id` against `vault.rsk.base` takes one-sided changes, and makes both-sided changes conflicts, except HOTP counters, which take the maximum.
- A lower `key_epoch` is refused, and a lower `revision` needs confirmation.
- `git` runs without a shell and never force-pushes; with sync off, Briarcrypt makes no Git or network call.
- Gitoxide replaces `git` once its adoption criteria hold.
- The rules are in [design: Sync_Engine](../design.md#sync_engine).

## Options considered

- **One blob, a three-way merge, and the `git` executable (chosen):** private, careful, and follows the user's Git setup.
- **Per-record files:** names and counts leak.
- **`gix` now:** its push and `ssh://` support aren't ready.

## Consequences

- The merge is the most intricate part of sync, so it is tested with generated histories.
- A machine without a base has no rollback checkpoint, and says so.

## History

- 2026-12-10: decided as ADR-0013; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0013-git-sync.md).
- 2026-12-10: amended by ADR-0015, now [Vault rekeying](vault-rekeying.md).
- 2026-12-19: moved from ADR-0013 to this topic file (#135).
