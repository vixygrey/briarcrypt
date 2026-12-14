# KDBX export and sync target

Status: Proposed Issue: [#37](https://github.com/vixygrey/briarcrypt/issues/37) (post-MLP) Requirements: 13.1, 19.1, 22 Related: [ADR 0001](0001-encrypted-vault-format.md), [ADR 0002](0002-password-key-wrapping.md), [ADR 0003](0003-atomic-vault-updates.md), [ADR 0004](0004-crate-structure-and-dependencies.md), [ADR 0005](0005-record-schema.md), [ADR 0013](0013-git-sync.md)

## Context

Briarcrypt has no mobile app, and the [vision](../vision.md) lists mobile apps as a non-goal.
Users still need their logins on a phone with autofill.
Building a native Android or iOS app (autofill service, Credential Manager provider, biometric unlock, and a Git client) is a second product.

The KeePass ecosystem already has mature mobile and desktop clients.
KeePassDX on Android offers autofill, biometric unlock, HOTP and TOTP, and passkey management, and reads KDBX 4 files encrypted with ChaCha20 and Argon2id.
Keepass2Android, KeePassXC (desktop), and Strongbox (iOS) read the same format.
KDBX 4 keeps entry titles, URLs, custom fields, and notes inside the ciphertext, which matches Briarcrypt's metadata boundary ([ADR 0001](0001-encrypted-vault-format.md)) far better than the per-file layout of `pass`.

The version 1 record schema in [ADR 0005](0005-record-schema.md) is frozen at the beta tag with the fields needed for a one-to-one mapping to KDBX entries (stable 16-byte record IDs, separate `notes` and `description`, `custom_fields`, embedded `login.otp`, `password_history` on `login` and `api_key`, and the `group:` tag convention), so adding the KDBX bridge after the MLP needs no format version 2.

## Options considered

1. **Build a Briarcrypt mobile app.**
   Rejected: too large, and it reverses a stated non-goal.
2. **Write a `pass`-compatible store.**
   Rejected: one GPG file per entry exposes names and record counts, which ADR 0001 rejects.
3. **Implement the Bitwarden server API.**
   Rejected: Vaultwarden already covers that model, and the API is large and changes outside Briarcrypt's control.
4. **Adopt KDBX as Briarcrypt's native format.**
   Rejected: it gives up the multi-slot envelope, key-commitment rules, and rollback checkpoint that Briarcrypt controls.
5. **Keep Briarcrypt's format as the primary vault and add KDBX 4 as a post-MLP export and two-way sync target.** _(chosen)_

## Decision (proposed)

Use option 5, delivered in two stages after the beta release.

### Non-goals

- A Briarcrypt mobile app or browser extension.
- Making KDBX the primary or only storage format.
- Network transport for the KDBX file.
  The user chooses how the file travels (Syncthing, a file share, or USB); Briarcrypt reads and writes a local path.
- KDBX 3.1 or older formats, KDB, key files, challenge-response composite keys, and binary attachments in the first version of the bridge.

### Stage 1: one-way encrypted export (`briarcrypt export kdbx <path>`)

- Writes a KDBX 4 file containing every `Secret_Record` that has a mapping, without modifying the Vault (Requirement 22.1).
- Reads `Export_Password` from a non-echoing terminal prompt, standard input, or an inherited file descriptor, never from a command-line argument (Requirement 22.2), and enforces the single-stdin rule of [ADR 0006](0006-cli-input-sessions-and-config.md).
- Encrypts the KDBX 4 outer layer with ChaCha20 and derives the composite key with Argon2id using parameters no lower than the creation defaults in [ADR 0002](0002-password-key-wrapping.md) (65,536 KiB, 3 iterations, 1 lane).
  Protects every secret field in the inner XML stream with KDBX inner protected-stream encryption (ChaCha20) (Requirement 22.3).
- Writes the target file through the atomic pattern of [ADR 0003](0003-atomic-vault-updates.md): an exclusively created temporary file in the target directory with mode 0600, `fsync`, rename over `<path>`, and directory `fsync`, with no plaintext temporary file (Requirements 22.4, 22.5).
  The target path lives outside `Vault_Directory` and does not use `vault.lock`.
- Replaces an existing target file only if it authenticates under `Export_Password` and carries Briarcrypt's vault marker matching this vault's 16-byte Vault ID; otherwise refuses unless `--replace` is given (Requirement 22.6).
- Uses each record's 16-byte `id` directly as its KDBX entry UUID (Requirement 22.7, [ADR 0005](0005-record-schema.md)).
- Reports any record kind or field with no KDBX mapping by count and name only, never by value (Requirement 22.8).
- After export, states that the KDBX file is a second copy of the secrets, that edits made in other apps are not read back in Stage 1, and that deleting a record in Briarcrypt does not remove it from copies already synced to other devices (Requirement 22.9).

### Field and group mapping

Confirm exact attribute names against current KeePassXC and KeePassDX releases before accepting this ADR:

| Briarcrypt | KDBX 4 entry |
| --- | --- |
| `id` (16 bytes) | Entry UUID |
| `name` | `Title` |
| `login.username` | `UserName` |
| `login.password` | `Password` (protected) |
| `login.urls[0]` | `URL` |
| `login.urls[1..]` | Additional URL string fields (`KP2A_URL_1`, `URL_1`, or current KeePassXC/KeePassDX convention) |
| `api_key.token` | `Password` (protected), with `api_key.service` in a custom field |
| `notes` (or `note.body` on `note` records) | `Notes` |
| `description` | Custom string field `briarcrypt:description` when non-empty |
| `tags` | Entry tags; a single `group:<path>` tag maps to the KDBX group hierarchy (root group when absent) |
| `custom_fields` | Custom string fields, protected when `secret` is `true` |
| `login.otp` or standalone `otp` | `otp` protected string field holding the serialized `otpauth://` URI |
| `password_history` (`login` and `api_key`) | Entry `<History>` records |
| `created_at`, `updated_at` | `Times/CreationTime`, `Times/LastModificationTime` |
| `expires_at` | `Times/ExpiryTime` with `Times/Expires = true` |
| `passkey`, `ssh_key` | Mapped to documented KeePassXC attributes if stable when this ADR is accepted; otherwise reported as unsupported by kind and count |

### Stage 2: reading changes back (`briarcrypt import kdbx <path>`)

- Authenticates the KDBX 4 file with `Export_Password` before reading any entry; authentication failure leaves the Vault unchanged (Requirement 22.10).
- Performs a three-way merge by entry UUID against `KDBX_Base` (the local encrypted record of the Vault state at the last KDBX export or merge for that target), following the conflict rules of [ADR 0013](0013-git-sync.md): a change on one side takes that side; a change on both sides, or a change on one and a deletion on the other, is a conflict the user resolves; timestamps never pick a winner (Requirement 22.11).
- Detects KDBX-side deletions from the KDBX `<DeletedObjects>` list when present and from absence relative to `KDBX_Base` otherwise.
  If no `KDBX_Base` exists yet, differing entries are reported as conflicts and no record is deleted (Requirement 22.12).
- Validates all imported and merged records under Requirement 4.4 before writing, supports `--dry-run`, publishes the merged Vault through the Requirement 3 lock and atomic path, and then rewrites the KDBX file and updates `KDBX_Base` (Requirement 22.13).
- Stores `KDBX_Base` in `Vault_Directory` encrypted under the Vault's DEK with mode 0600, written under `vault.lock` and never transferred by Git sync (Requirement 22.14).
- Reports any KDBX data that Briarcrypt cannot represent (such as binary attachments, unknown XML elements, or auto-type rules) by name and preserves it intact when rewriting the KDBX file (Requirement 22.15).

### Architecture and dependencies

- `KDBX_Bridge` lives in `briarcrypt-core` with no terminal dependency.
- Evaluate the Rust `keepass` crate (or a dedicated KDBX 4 codec in `briarcrypt-core` using existing RustCrypto primitives) under [ADR 0004](0004-crate-structure-and-dependencies.md), because KDBX parsing processes untrusted input and handles key material.

## Consequences

Users get mobile autofill and cross-client portability through existing KeePass apps without bloating the MLP or adding a format migration later.
The exported KDBX file is a separate encrypted copy whose confidentiality depends on `Export_Password` and on the KeePass client that opens it; the threat model must add the KDBX file as an asset and document its limits when this ADR is accepted.

## Verification

- Property tests: export followed by read-back returns equal records for all mapped fields; no secret string appears in plaintext in the KDBX file; unauthenticated KDBX files leave the Vault untouched; Stage 2 three-way merge never silently picks a winner on conflicting edits.
- Interoperability test in CI opening a Briarcrypt-exported KDBX 4 file with `keepassxc-cli`, plus a manual checklist with KeePassDX.
- Fuzz target on the KDBX 4 reader.

## Open questions

1. Should the vault marker inside the KDBX database store the 16-byte Vault ID in `<CustomData>` so `export kdbx` can recognize files it wrote for this vault?
2. Should Stage 2 preserve unrepresentable KDBX entry data (attachments, auto-type rules) by retaining opaque entry XML in `KDBX_Base`, or refuse to overwrite entries carrying unrepresentable data unless confirmed?
3. Should a vault support multiple KDBX targets (one `KDBX_Base` per target ID) so a user can keep separate phone and desktop exports?
4. Should `export kdbx` support filtering by tag (`--tag mobile`) so a phone database carries only selected records?
5. Should `export kdbx` always prompt for a distinct `Export_Password` by default to isolate phone compromise from the primary Master_Password?
