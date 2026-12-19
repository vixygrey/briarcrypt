---
status: accepted
date: 2026-12-10
area: persistence
scope: repo
---

# Atomic vault updates

Every change publishes a complete encrypted vault through a lock, an encrypted backup of the previous generation, an fsynced temporary file, and an atomic rename. A crash leaves either the old or the new vault, never a torn one, and success is reported only after durable publication. The cost is an extra encrypted copy and a full rewrite per change.

## Decision

- One owner-only advisory `vault.lock` serializes every writer, including migration, rekeying, and sync.
- Under the lock, the current snapshot is authenticated before any backup or write; edits check the caller's view of the record and abort on a conflict rather than overwrite.
- No plaintext temporary file or log is ever written.
- Restoring `vault.rsk.bak` is always the user's explicit choice, after authenticating it.
- The directory, files, and publication order are in [vault-format.md](../vault-format.md#vault-directory) and [design: Publication rules](../design.md#publication-rules).

## Options considered

- **Encrypted backup, temporary file, and rename (chosen):** a known previous generation survives a damaged new one.
- **In-place writes:** a crash can tear or truncate the vault.
- **A plaintext write-ahead log, or a primary, backup, primary rename:** the first exposes secrets, and a crash in the second can leave no primary.

## Consequences

- Durability depends on honest storage and working `fsync`; network filesystems aren't supported.
- This doesn't defeat a local attacker rolling the vault back, faulty hardware, or copies kept in Git history.

## History

- 2026-12-10: decided as ADR-0003; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0003-atomic-vault-updates.md).
- 2026-12-19: moved from ADR-0003 to this topic file (#135).
