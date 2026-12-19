---
status: accepted
date: 2026-12-10
area: records
scope: repo
---

# Snapshot and record schema

Format version 1 defines every record kind and field before the beta tag and freezes there, rather than adding kinds later or carrying an inner schema version. Users never see a migration for the initial kinds. The cost is that development vaults made before the tag may break, and a new kind after it needs format version 2.

## Decision

- The snapshot holds an authenticated `revision` counter and the records, as [vault-format.md](../vault-format.md#snapshot) specifies.
- The six kinds are `login`, `api_key`, `note`, `otp`, `passkey`, and `ssh_key`.
- Parsing is strict: unknown fields and kinds are errors.
- Record IDs are random, permanent, and never reused.
- Nothing chooses a winner by comparing timestamps.
- Secret fields are marked in code, so redaction is automatic.
- A limit that sample imports exceed is raised by pull request before the tag, and needs a new format version after it.

## Options considered

- **Freeze version 1 at the beta tag (chosen):** the schema is reviewed once, before data exists.
- **Define every kind now, OTP and passkey included (chosen with the first):** the whole schema is reviewed at once.
- **An inner schema version in the JSON:** reintroduces implicit interpretation of old bytes.

## Consequences

- Search decrypts and filters in memory, which is acceptable up to the 100,000-record limit.
- `revision` sits in the payload, so the envelope reveals nothing more.

## History

- 2026-12-10: decided as ADR-0005; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0005-record-schema.md).
- 2026-12-19: moved from ADR-0005 to this topic file (#135).
