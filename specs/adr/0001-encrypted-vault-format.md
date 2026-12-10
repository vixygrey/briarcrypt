# Encrypted vault format and metadata boundary

Status: Accepted for issue #9. The envelope layout table is replaced by the multi-slot layout of [ADR 0010](0010-hardware-unlock.md). Extended by [ADR 0005](0005-record-schema.md) (record schema, authenticated `revision`, and the rule that version 1 stays open until the beta tag) and [ADR 0013](0013-git-sync.md) (sync). See [requirements](../requirements.md) and [design](../design.md). Cryptographic details are in [ADR 0002](0002-password-key-wrapping.md); durable writes are in [ADR 0003](0003-atomic-vault-updates.md).

## Decision

Version 1 is one opaque, encrypted snapshot per vault. The file is a strict binary envelope followed by one authenticated ciphertext containing a UTF-8 JSON document. A vault starts with an empty document, `{"records":[]}`. Future record schemas are defined as features land; changes to persisted structure require a versioned migration, not an implicit interpretation of old bytes. JSON is an internal serialization format, not an unencrypted export.

The v1 envelope uses the following exact order and fixed-width little-endian integers:

| Field                                  |            Size | Purpose                                            |
| -------------------------------------- | --------------: | -------------------------------------------------- |
| Magic `RUSKEY\0`                       |         7 bytes | File identification                                |
| Format version                         |   2 bytes (`1`) | Parsing and migration boundary                     |
| Vault ID                               |        16 bytes | Random identifier, not a user-supplied name        |
| Argon2id salt                          |        16 bytes | Unique random salt per password-wrapping operation |
| Argon2id memory KiB, iterations, lanes |     3 × 4 bytes | Parameters for deriving the password wrapping key  |
| Key-wrap nonce                         |        24 bytes | Random nonce for XChaCha20-Poly1305                |
| Wrapped data-encryption key            |        48 bytes | 32-byte key plus 16-byte authentication tag        |
| Payload nonce                          |        24 bytes | Independent random XChaCha20-Poly1305 nonce        |
| Payload ciphertext length              |         8 bytes | Length including 16-byte authentication tag        |
| Payload ciphertext                     | Declared length | Encrypted JSON snapshot and tag                    |

No trailing bytes, truncated fields, unexpected versions, or lengths beyond the documented vault size limit are accepted. Implementations must bound both file size and Argon2id parameters before allocating or deriving; the initial maximum plaintext snapshot size is 64 MiB. All envelope bytes preceding the payload ciphertext are authenticated as payload associated data, including length and wrapped-key bytes. Key wrapping separately authenticates its version, vault ID, salt, and Argon2id parameters as associated data (ADR 0002). An authenticated but unsupported version is still rejected. Rewrapping the key changes the envelope, so v1 rewrites the payload with a fresh nonce and reauthenticates the complete header.

Everything that can identify an account or reveal a secret belongs inside the encrypted JSON: names, URLs, usernames, tags, notes, expiration times, OTP seeds, passkey-related private material, and application settings. The envelope reveals only its version, random ID, KDF cost, approximate payload size, and the fact that it is a Ruskey vault. File paths and Git commit metadata are outside this protection; callers must not encode account names in vault filenames. The local application decrypts to search; no plaintext index is stored on disk.

## Versioning and migration

Readers dispatch on the explicit version and never guess a schema from ciphertext. A future writer must read and authenticate the complete old snapshot, validate it, migrate in memory, and atomically publish a fully encrypted snapshot in the new version. Unsupported versions are read errors, not automatic downgrades. Migration retains a locally encrypted previous generation as described in ADR 0003. No v1 implementation may write a new-format record while keeping the v1 version number.

## Tradeoffs and threat boundary

A single snapshot makes encryption and metadata confidentiality easy to reason about, but every edit rewrites the vault and Git cannot merge individual records mechanically. The Git sync ADR (#19) must define conflict handling; a conflict must not silently choose a winner. We reject SQLite with a plaintext index (metadata leaks) and per-record encrypted files (filenames and record counts leak, and atomic multi-record changes are harder). A future encrypted index or chunked format requires a new version and ADR.

Authenticated encryption detects modification, not rollback to a valid older encrypted snapshot. A malicious Git remote can also observe ciphertext size, commit timing, and history; without an independent trusted checkpoint, Ruskey cannot prove freshness. This design does not protect against a compromised operating system, unlocked process, clipboard history, or a stolen low-entropy master password subjected to offline guessing.
