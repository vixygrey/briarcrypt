# Snapshot and record schema for version 1

Status: Accepted
Date: 2026-12-10
Issue: [#11](https://github.com/vixygrey/ruskey/issues/11)
Requirements: 2.6, 2.9, 4.1 to 4.6, 5, 10.1, 11.1
Extends: [ADR 0001](0001-encrypted-vault-format.md)

## Context

ADR 0001 fixes the envelope and says the initial snapshot is `{"records":[]}`, with record schemas defined as features land. It also says no v1 implementation may write a new-format record while keeping the v1 version number. Taken together, this means the v1 record schema must be complete before any vault in the wild contains records, or every added kind would force a version bump.

No released vault exists yet. The first beta (issue #23) is the first time users hold real data.

## Options considered

1. **Freeze v1 at the beta tag and define the full schema before it.** Developer vaults made before the tag may break. Users never see a migration for the initial kinds.
2. **Add an inner schema version field inside the JSON.** Allows kinds to be added without bumping the envelope version. This reintroduces implicit interpretation of old bytes, which ADR 0001 rejects.
3. **Define every kind now, including OTP and passkey, even before they are implemented.** Same as option 1, with the schema reviewed at once.

## Decision

Use options 1 and 3. Version 1 stays open until the beta tag. Before that tag, the schema may change and developer vaults are disposable. At the tag, version 1 is frozen and the golden vector test files are committed (design: Testing Strategy).

The snapshot is:

```json
{ "revision": 0, "records": [ /* Secret_Record */ ] }
```

- `revision` is an unsigned 64-bit counter incremented by one on every publication. It is authenticated with the payload. Sync (ADR 0013) uses it to detect rollback relative to the revision in the local sync base file. Wrapping rotation also increments it.
- Each record has `id` (32 lowercase hex characters from 16 random bytes), `kind`, `name`, `tags`, `description`, `created_at`, `updated_at`, `expires_at`, and `data`, as listed in the design's Data Models.
- Parsing is strict. Unknown fields and unknown `kind` values are errors.
- Limits: `name` 1 to 256 bytes; each tag 1 to 64 bytes, at most 32 tags; `description` at most 4,096 bytes; every other string field at most 64 KiB, except `note.body` at most 10 MiB; at most 100,000 records. The 64 MiB snapshot limit of ADR 0001 still applies to the whole.
- Timestamps are RFC 3339 in UTC with whole-second precision. `updated_at` is informational and comes from the local clock. Nothing, including sync merge (ADR 0013), may choose a winner by comparing it.
- Secret values are stored as UTF-8 strings. Binary secrets (OTP seed bytes, passkey private keys) are Base64 in the JSON, which Requirement 4.6 treats as exact bytes after decoding.
- `kind`-specific `data` fields are listed in the design. Fields that carry secrets are marked in code so redaction (Requirement 15.4) is automatic.

## Consequences

The schema is reviewed once, before data exists. Adding a new kind after the beta needs a format version 2 and a migration under ADR 0001. Search by decrypting and filtering in memory is acceptable up to the record limit. Putting `revision` in the payload keeps it out of the plaintext envelope, so the envelope still reveals only what ADR 0001 lists.

## Verification

Properties 1, 10, and 11 in the design. A golden vector file for each kind. A fuzz target on snapshot parsing.

## Revisiting limits

The limits are part of version 1, which stays open until the beta tag. If sample exports checked under ADR 0012 exceed a limit, raise it by amending this ADR in a pull request before the tag. After the tag, a change needs a new format version.
