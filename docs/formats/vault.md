# Vault format, version 1

The persisted format of a Briarcrypt vault: its directory, the envelope, the wrapping slots, key derivation and wrapping, the payload, and the snapshot inside it.
Code, tests, and golden vectors are checked against this document, and the [decision records](../decisions/README.md) say why it is this way: [encrypted-vault-format](../decisions/encrypted-vault-format.md), [password-key-wrapping](../decisions/password-key-wrapping.md), [hardware-unlock](../decisions/hardware-unlock.md), [vault-rekeying](../decisions/vault-rekeying.md), [record-schema](../decisions/record-schema.md), [atomic-vault-updates](../decisions/atomic-vault-updates.md), [git-sync](../decisions/git-sync.md), and [offline-recovery-key](../decisions/offline-recovery-key.md).

## Status of version 1

Version 1 stays open until the beta tag.
Before the tag, this format may change by pull request, and development vaults are disposable.
At the tag, version 1 is frozen and the golden vector files are committed ([design: Testing Strategy](../design/testing.md#testing-strategy)).
After it, any change to persisted structure needs a new format version and a migration (see [Versioning and migration](#versioning-and-migration)).

## Vault directory

A vault is a user-selected local directory, created with owner-only access (0700 on Unix).
Every file in it has owner-only access (0600), and symlinks or unexpected file types at these paths are refused.
The directory must be on a local filesystem with same-directory atomic rename and working file and directory synchronization; network filesystems are outside the durability promise.

| File | Contents |
| :--- | :--- |
| `vault.rsk` | The active encrypted vault file |
| `vault.rsk.bak` | The previous authenticated generation, encrypted |
| `vault.rsk.base` | The last snapshot synced, a complete encrypted vault file; local only, never pushed |
| `vault.lock` | The exclusive advisory lock every writer holds |
| Temporary files | Unpredictable same-directory names, opened exclusively, holding encrypted bytes only |

No plaintext is ever written to the directory, and only `vault.rsk` is ever pushed by Git sync.
How files are published is in [design: Publication sequence](../design/architecture.md#publication-sequence-every-change).

## Envelope

Fixed-width little-endian integers, in this exact order:

| Field                     |            Size | Purpose                                             |
| ------------------------- | --------------: | --------------------------------------------------- |
| Magic `RUSKEY\0`          |         7 bytes | File identification                                 |
| Format version            |   2 bytes (`1`) | Parsing and migration boundary                      |
| Vault ID                  |        16 bytes | Random identifier                                   |
| Key epoch (`key_epoch`)   | 4 bytes (`>=1`) | Unsigned 32-bit DEK generation counter |
| Slot count                | 1 byte (1 to 8) | Number of wrapping slots                            |
| Slots                     |        variable | Each is: type (1 byte), body length (2 bytes), body |
| Payload nonce             |        24 bytes | Independent random XChaCha20-Poly1305 nonce         |
| Payload ciphertext length |         8 bytes | Including the 16-byte tag                           |
| Payload ciphertext        | declared length | Encrypted JSON snapshot and tag                     |

Rules:

- `key_epoch` is `1` at vault creation, increases by 1 on each `rekey`, and is never `0`.
- Exactly one password slot (type 1), and it is slot index 0.
  Following slot 0, the list may contain zero to seven additional slots of type 2 (hardware slot, in enrollment order) and at most one reserved type 3 slot (post-MLP offline recovery key, 120-byte body, specified [below](#recovery-slot-type-3-reserved)), up to 8 slots in total.
  Any other count, order, duplicate type 1 or type 3, or unknown type is a format error.
- The whole header before the payload ciphertext (everything through the payload length) must be at most 16 KiB, and is bounded before allocation.
- Every byte of the header through the payload ciphertext length is associated data of the payload, with the prefix `ruskey-vault-v1`.
  A tampered slot that is never used still fails authentication.

**Password slot (type 1, body exactly 132 bytes):** Argon2id salt (16), memory KiB (4), iterations (4), lanes (4), key commitment (32), wrap nonce (24), wrapped DEK (48).
Its key derivation and wrapping are [below](#password-slot-key-derivation).

**Hardware slot (type 2, body 139 bytes plus the credential ID length):** flags (1; bit 0 means user verification required), credential ID length (2), credential ID (1 to 1,024 bytes), hmac-secret salt (32), key commitment (32), wrap nonce (24), wrapped DEK (48).

**Wrap associated data (every slot):** ASCII `ruskey-wrap-v1`, format version, vault ID, `key_epoch`, slot type, and all slot body bytes that precede the wrap nonce (including the 32-byte key commitment).

**Hardware key-encryption key and commitment:** From the 32-byte FIDO2 `hmac-secret` output, derive two 32-byte values using HKDF-SHA256 with the 32-byte `hmac-secret` salt as the HKDF salt: a 32-byte wrapping key (`info = "ruskey-fido2-wrap-v1" || vault_id || key_epoch || credential_id`) and a 32-byte key commitment (`info = "ruskey-fido2-commit-v1" || vault_id || key_epoch || credential_id`).
The commitment is verified in constant time before unwrapping the DEK with XChaCha20-Poly1305 under a fresh nonce.

No trailing bytes, truncated fields, unexpected versions, or lengths beyond the size limits are accepted.
Implementations bound both the file size and the Argon2id parameters before allocating or deriving; the maximum plaintext snapshot is 64 MiB.
An authenticated but unsupported version is still rejected.
Changing any slot changes the header, so every write encrypts the payload again under a fresh nonce and authenticates the complete header.

### Recovery slot (type 3, reserved)

Nothing in the MLP writes a type 3 slot; the layout is reserved so the opt-in recovery key can ship after the beta without a format version 2.

- **Body, exactly 120 bytes:** recovery salt (16), key commitment (32), wrap nonce (24), wrapped DEK (48: the 32-byte DEK and the 16-byte Poly1305 tag).
- At most one type 3 slot, after the password slot, within the total of 8.
- From the 32-byte raw recovery key, with the recovery salt as the HKDF salt, HKDF-SHA256 derives a 32-byte wrapping key (`info = "ruskey-recovery-wrap-v1" || vault_id || key_epoch || slot_type`) and a 32-byte key commitment (`info = "ruskey-recovery-commit-v1" || vault_id || key_epoch || slot_type`), verified in constant time before AEAD decryption.
- Its wrap associated data follows the rule for every slot.

Slot types beyond 1, 2, and 3 need a decision before the beta tag, or a new format version after it.

## Password slot key derivation

- The master password is normalized to Unicode NFC, and one containing a NUL byte (`\0`) is rejected, so canonically equivalent input on Linux and macOS gives identical UTF-8 bytes.
- The master password is at most 4,096 UTF-8 bytes both as entered and after normalization, and the core rejects anything longer before strength estimation or Argon2id.
- Argon2id version 0x13 derives a 32-byte key from the normalized UTF-8 bytes and a fresh random 16-byte salt.
- New vaults use 65,536 KiB of memory, 3 iterations, and 1 lane.
  Stored costs below those minimums, above 1,048,576 KiB, 10 iterations, or 4 lanes, or invalid Argon2 combinations are rejected before deriving, and recorded parameters are never silently reduced.
  `passwd` and `rekey` may raise them within the bounds.
- XChaCha20-Poly1305 isn't key-committing, so HKDF-SHA256, with the Argon2id salt as the HKDF salt, derives two keys from the Argon2id output: a 32-byte wrapping key (`info = "ruskey-slot-wrap-v1" || vault_id || key_epoch || slot_type`) and a 32-byte key commitment (`info = "ruskey-slot-commit-v1" || vault_id || key_epoch || slot_type`).
  The commitment is stored in the slot and verified in constant time before AEAD decryption, which prevents partitioning-oracle attacks in which one crafted file decrypts under several candidate passwords.
- The DEK is wrapped with XChaCha20-Poly1305 under the wrapping key and a fresh 24-byte nonce, with the wrap associated data above.

## Data-encryption key and payload

- Each vault has a 32-byte data-encryption key (DEK) from the operating system's cryptographic RNG, stored only wrapped; the password and wrapping keys are never stored.
- The payload is the snapshot as UTF-8 JSON, encrypted with XChaCha20-Poly1305 under the DEK and a fresh random 24-byte nonce on every complete rewrite.
- Its associated data is ASCII `ruskey-vault-v1` followed by every envelope byte through the payload ciphertext length.
- Authentication succeeds before any JSON is parsed or any secret exposed.
- A wrong password, a key-commitment mismatch, corrupted wrapping metadata, and a failed payload authentication all give the same `UnlockFailure`.
- `key_epoch` names the DEK's generation: `passwd`, enrolling, and removing a slot keep the DEK and `key_epoch`; `rekey` draws a fresh DEK, adds 1 to `key_epoch` (failing rather than overflow `u32::MAX`), and keeps only a new password slot ([vault-rekeying](../decisions/vault-rekeying.md)).

## Snapshot

```json
{ "revision": 0, "records": [ /* Secret_Record */ ] }
```

A new vault holds `{"revision":0,"records":[]}`.
Each field below is part of version 1, and parsing is strict: unknown fields and unknown `kind` values are errors.

- **`revision`:** an unsigned 64-bit counter, increased by one on every publication, wrapping rotation included, and authenticated with the payload. Sync uses it to detect rollback against `vault.rsk.base`.
- **Records** have `id`, `kind` (`login`, `api_key`, `note`, `otp`, `passkey`, or `ssh_key`), `name`, `tags`, `description`, `notes`, `custom_fields`, `created_at`, `updated_at`, `expires_at`, and `data`, whose fields by kind are in the table below.
- **`id`:** 32 lowercase hex characters from 16 random bytes, generated once at creation from the OS RNG, never changed, never reused after deletion, not secret, and usable as an external identifier, such as a KDBX entry UUID.
- **`description` and `notes`:** `description` is a short summary of at most 4,096 bytes; `notes` is an optional string of at most 64 KiB (65,536 bytes) on every record. On `note` records the content is `data.body` (at most 10 MiB) and `notes` is `""`.
- **`custom_fields`:** a list of `{ "name": string, "value": string, "secret": bool }`, at most 64 per record, `name` 1 to 256 bytes and unique within the record after NFC normalization, `value` at most 64 KiB. A `"secret": true` field is a secret everywhere: redacted in logs and errors, masked in the TUI, and omitted from unrevealed JSON and list and search output.
- **Embedded OTP:** a `login` record may carry an `otp` object shaped like `otp` records' `data` (`seed`, `algorithm`, `digits`, `kind`, `period` or `counter`, `issuer`, `account`), under the same rules.
- **`password_history`:** `login` and `api_key` records carry up to 20 `{ "value": string, "changed_at": RFC 3339 UTC }` entries, newest first; `value` is secret. Editing `login.password` or `api_key.token` prepends the previous value, trimming beyond 20, and imports and KDBX round trips keep existing history up to 20.
- **`ssh_key`:** `private_key` (secret, at most 64 KiB), `public_key` (at most 16 KiB), `key_type` (1 to 128 bytes), `fingerprint` (1 to 256 bytes), and an optional secret `passphrase` (at most 64 KiB).
- **Group tags:** a tag `group:<path>` holds a KDBX group path, such as `group:Work/Email`; at most one per record, with a non-empty path. A record without one belongs to the root group.
- **Limits:** `name` 1 to 256 bytes; each tag 1 to 64 bytes, at most 32 tags; every other string at most 64 KiB, except `note.body`; at most 100,000 records; and the whole snapshot at most 64 MiB.
- **Timestamps** are RFC 3339 in UTC, to the whole second. `updated_at` is informational, from the local clock, and nothing, sync merge included, chooses a winner by comparing it.
- **Secrets** are UTF-8 strings; binary secrets, such as OTP seeds and passkey private keys, are Base64 and mean exactly the decoded bytes.

A record, with each field's bounds:

```json
{
  "revision": 0,
  "records": [
    {
      "id": "32 lowercase hex chars (16 random bytes)",
      "kind": "login | api_key | note | otp | passkey | ssh_key",
      "name": "string, 1..=256 bytes",
      "tags": ["string, 1..=64 bytes, at most 32; at most one group:<path> tag"],
      "description": "string, at most 4096 bytes",
      "notes": "string, at most 65536 bytes (64 KiB); empty on note records",
      "custom_fields": [
        { "name": "string, 1..=256 bytes, unique within record", "value": "string, at most 64 KiB", "secret": true }
      ],
      "created_at": "RFC 3339 UTC",
      "updated_at": "RFC 3339 UTC",
      "expires_at": "RFC 3339 UTC or null",
      "data": {}
    }
  ]
}
```

`data` by kind:

| Kind      | Fields                                                                                                                          |
| --------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `login`   | `username`, `password`, `urls[]`, optional `otp` (same fields as `otp`), `password_history[]` (`{value, changed_at}`, up to 20) |
| `api_key` | `token`, `service`, `password_history[]` (`{value, changed_at}`, up to 20)                                                      |
| `note`    | `body` (up to 10 MiB; common `notes` field is empty)                                                                            |
| `otp`     | `seed` (bytes, Base32 in the URI), `algorithm`, `digits`, `kind` (`totp` or `hotp`), `period` or `counter`, `issuer`, `account` |
| `passkey` | `rp_id`, `user_handle`, `credential_id`, `display_name`, `private_key`                                                          |
| `ssh_key` | `private_key`, `public_key`, `key_type`, `fingerprint`, optional `passphrase`                                                   |

## What the envelope reveals

Everything that can identify an account or reveal a secret is inside the encrypted JSON: names, URLs, usernames, tags, notes, custom fields, expiration times, OTP seeds, passkey private material, SSH keys, and settings.
The envelope reveals only its version, random ID, key epoch, slot types, the KDF cost, the approximate payload size, and that it is a Briarcrypt vault.
File paths and Git commit metadata are outside this protection, so vault file names never name accounts, and no plaintext index is stored.

## Versioning and migration

Readers dispatch on the explicit version and never guess a schema from ciphertext.
A writer of a new version reads and authenticates the complete old snapshot, validates it, migrates it in memory, and publishes a fully encrypted snapshot in the new version atomically, keeping the previous generation in `vault.rsk.bak`.
Unsupported versions are read errors, never automatic downgrades, and no implementation writes a new-format record under version 1.
