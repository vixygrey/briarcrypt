---
status: proposed
area: kdbx
scope: repo
---

# KDBX export and sync target

After the MLP, Briarcrypt exports an encrypted KDBX 4 file and merges changes back from it against a local encrypted base, keeping its own format as the primary vault. Users get mobile autofill and portability through existing KeePass apps. The cost is a second encrypted copy whose safety depends on its export password and the KeePass client that opens it.

## Decision

- Export is encrypted only, written atomically with no plaintext temporary file, and its password is never an argument.
- Each record's `id` is its KDBX entry UUID, and `group:` tags map to KDBX groups.
- Reading changes back is a three-way merge by entry UUID against a DEK-encrypted `KDBX_Base`, with conflicts shown and timestamps never picking a winner.
- KDBX parsing handles untrusted input and key material, so its library passes the [dependency rules](crate-structure-and-dependencies.md) first.
- The proposed design is in [design: KDBX_Bridge](../design/kdbx.md#kdbx_bridge-post-mlp).

## Options considered

- **KDBX 4 as a post-MLP export and sync target (chosen):** reuses existing mobile apps without a format migration.
- **KDBX as the native format:** gives up the slot list, key commitment, and rollback checkpoint.
- **A mobile app, a `pass` store, or the Bitwarden server API:** too large, leaks names, or follows an API outside Briarcrypt's control.

## Consequences

- The threat model adds the KDBX file as an asset when this is accepted.

## History

- 2026-12-14: first recorded, from [ADR-0016](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0016-kdbx-export-and-sync-target.md), as a proposal (#105).
- 2026-12-19: moved from ADR-0016 to this topic file (#135).
