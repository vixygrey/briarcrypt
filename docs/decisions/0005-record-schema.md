# Snapshot and record schema for version 1

Status: Accepted Date: 2026-12-10 Issue: [#11](https://github.com/vixygrey/briarcrypt/issues/11) Requirements: 2.6, 2.9, 4.1 to 4.10, 5, 10.1, 10.9, 11.1, 13.1, 13.13, 22 Extends: [ADR 0001](0001-encrypted-vault-format.md)

## Context

ADR 0001 fixes the envelope and says the initial snapshot is `{"records":[]}`, with record schemas defined as features land.
It also says no v1 implementation may write a new-format record while keeping the v1 version number.
Taken together, this means the v1 record schema must be complete before any vault in the wild contains records, or every added kind would force a version bump.

No released vault exists yet.
The first beta (issue #23) is the first time users hold real data.

## Options considered

1. **Freeze v1 at the beta tag and define the full schema before it.**
   Developer vaults made before the tag may break.
   Users never see a migration for the initial kinds.
2. **Add an inner schema version field inside the JSON.**
   Allows kinds to be added without bumping the envelope version.
   This reintroduces implicit interpretation of old bytes, which ADR 0001 rejects.
3. **Define every kind now, including OTP and passkey, even before they are implemented.**
   Same as option 1, with the schema reviewed at once.

## Decision

Use options 1 and 3.
Version 1 stays open until the beta tag.
Before that tag, the schema may change and developer vaults are disposable.
At the tag, version 1 is frozen and the golden vector test files are committed (design: Testing Strategy).

The snapshot is:

```json
{ "revision": 0, "records": [ /* Secret_Record */ ] }
```

- `revision` is an unsigned 64-bit counter incremented by one on every publication.
  It is authenticated with the payload.
  Sync (ADR 0013) uses it to detect rollback relative to the revision in the local sync base file.
  Wrapping rotation also increments it.
- Each record has `id` (32 lowercase hex characters from 16 random bytes), `kind` (`login`, `api_key`, `note`, `otp`, `passkey`, or `ssh_key`), `name`, `tags`, `description`, `notes`, `custom_fields`, `created_at`, `updated_at`, `expires_at`, and `data`, as listed in the design's Data Models.
- **Record ID stability:** a record's 16-byte `id` is generated once at creation from the OS RNG, never changes, is never reused after deletion, is not secret, and may be exposed as an external identifier (for example as a 16-byte KDBX entry UUID in [ADR 0016](0016-kdbx-export-and-sync-target.md)).
- **Separate `description` and `notes`:** `description` is a short summary capped at 4,096 bytes.
  `notes` is an optional string up to 64 KiB (65,536 bytes) on every record so imported item notes and KDBX `Notes` fields round-trip without colliding with `description`.
  On `note` records, the primary note content lives in `data.body` (up to 10 MiB) and `notes` must be empty (`""`), so there is only one note body field on a `note` record.
- **Custom fields (`custom_fields`):** a list of `{ "name": string, "value": string, "secret": bool }` on every record (at most 64 fields per record; `name` 1 to 256 bytes; `value` up to 64 KiB).
  Field names must be unique within a record (after Unicode NFC normalization).
  Entries with `"secret": true` are treated as secrets everywhere (redacted in logs and errors under Requirement 15.4, masked in the TUI, omitted in unrevealed JSON and list/search output).
- **Embedded OTP on `login` records:** `login` records carry an optional embedded `otp` object with the same shape as `otp.data` (`seed`, `algorithm`, `digits`, `kind`, `period` or `counter`, `issuer`, `account`).
  Requirement 10 and [ADR 0009](0009-otp-support.md) apply equally to standalone `otp` records and a `login` record's embedded `otp`.
- **Password history (`password_history`) on `login` and `api_key` records:** both `login` and `api_key` records carry a bounded list of `{ "value": string, "changed_at": RFC 3339 UTC }`, newest first, with at most 20 entries.
  `value` is a secret string (redacted under Requirement 15.4).
  Editing `login.password` or `api_key.token` automatically prepends the previous value and timestamp (trimming beyond 20 entries), and imports and KDBX round trips preserve existing history up to 20 entries.
- **`ssh_key` records:** carry `private_key` (secret string, up to 64 KiB), `public_key` (string, up to 16 KiB), `key_type` (1 to 128 bytes), `fingerprint` (1 to 256 bytes), and optional `passphrase` (secret string, up to 64 KiB).
- **Group tag convention:** a KDBX group path maps to a tag with the reserved prefix `group:` (for example `group:Work/Email`).
  At most one `group:` tag is permitted per record, and the path after `group:` must be non-empty.
  Records without a `group:` tag map to the root group.
- **Provider import mapping ([ADR 0012](0012-import-adapters.md)):** the import adapters map provider custom fields into `custom_fields`, item notes on non-note records into `notes`, login and API-key value history into `password_history` (up to 20 entries), login-attached TOTP/HOTP seeds into `login.otp`, and SSH key items into `ssh_key` records instead of reporting them as unsupported.
- Parsing is strict.
  Unknown fields and unknown `kind` values are errors.
- Limits: `name` 1 to 256 bytes; each tag 1 to 64 bytes, at most 32 tags; `description` at most 4,096 bytes; `notes` at most 64 KiB (empty on `note` records); every other string field at most 64 KiB, except `note.body` at most 10 MiB; at most 100,000 records.
  The 64 MiB snapshot limit of ADR 0001 still applies to the whole.
- Timestamps are RFC 3339 in UTC with whole-second precision.
  `updated_at` is informational and comes from the local clock.
  Nothing, including sync merge (ADR 0013), may choose a winner by comparing it.
- Secret values are stored as UTF-8 strings.
  Binary secrets (OTP seed bytes, passkey private keys) are Base64 in the JSON, which Requirement 4.6 treats as exact bytes after decoding.
- `kind`-specific `data` fields are listed in the design.
  Fields that carry secrets are marked in code so redaction (Requirement 15.4) is automatic.
- In-memory search matches a query by case-insensitive substring comparison after Unicode NFC normalization across `name`, `tags`, `description`, `notes`, custom field `name`s (never secret values), `login.username`, `login.urls`, `api_key.service`, `otp.issuer`, `otp.account`, `passkey.rp_id`, `passkey.display_name`, and `ssh_key.fingerprint`.

## Consequences

The schema is reviewed once, before data exists.
Adding a new kind after the beta needs a format version 2 and a migration under ADR 0001.
Search by decrypting and filtering in memory is acceptable up to the record limit.
Putting `revision` in the payload keeps it out of the plaintext envelope, so the envelope still reveals only what ADR 0001 lists.

## Verification

Properties 1, 10, and 11 in the design.
A golden vector file for each kind.
A fuzz target on snapshot parsing.

## Revisiting limits

The limits are part of version 1, which stays open until the beta tag.
If sample exports checked under ADR 0012 exceed a limit, raise it by amending this ADR in a pull request before the tag.
After the tag, a change needs a new format version.
