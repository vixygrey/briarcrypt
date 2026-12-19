---
status: accepted
date: 2026-12-10
area: format
scope: repo
---

# Encrypted vault format

A vault is one encrypted snapshot behind a strict binary envelope, rather than a database with a plaintext index or one encrypted file per record. Everything that names an account or holds a secret stays inside the ciphertext. The cost is that every edit rewrites the whole vault, and Git can't merge records by itself.

## Decision

- The file is a binary envelope and one authenticated XChaCha20-Poly1305 ciphertext of a UTF-8 JSON snapshot, laid out in [vault-format.md](../vault-format.md).
- The envelope reveals only the version, a random vault ID, the key epoch, slot types, KDF cost, approximate size, and that the file is a vault.
- Every header byte is authenticated before any JSON is parsed, and sizes and KDF costs are bounded before allocating or deriving.
- Readers dispatch on the explicit version; a change to persisted structure needs a new version and a migration.
- Version 1 stays open until the beta tag, and is frozen at it.

## Options considered

- **One encrypted snapshot (chosen):** confidentiality and metadata are easy to reason about.
- **SQLite with a plaintext index:** leaks names and metadata.
- **One encrypted file per record:** file names and record counts leak, and multi-record changes lose atomicity.

## Consequences

- Authenticated encryption detects tampering, not rollback to an older valid snapshot; a Git remote sees size, timing, and history.
- A compromised host, an unlocked process, clipboard history, or a weak master password guessed offline is out of scope ([threat model](../threat-model.md)).

## History

- 2026-12-10: decided as ADR-0001; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0001-encrypted-vault-format.md).
- 2026-12-10: amended by ADR-0010, now [Hardware credential unlock](hardware-unlock.md).
- 2026-12-10: amended by ADR-0015, now [Vault rekeying](vault-rekeying.md).
- 2026-12-19: moved from ADR-0001 to this topic file (#135).
