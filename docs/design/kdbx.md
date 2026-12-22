---
status: planned
decisions: [kdbx-export-and-sync-target]
areas: [kdbx]
---

# KDBX_Bridge (post-MLP)

> **Target design, not built:** #37.

Specified in [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md) and KDBX-1 to KDBX-15.
It lives in `briarcrypt-core` with no terminal dependency.
Stage 1 (`briarcrypt export kdbx <path>`) writes an encrypted KDBX 4 file (ChaCha20, Argon2id at or above [password-key-wrapping](../decisions/password-key-wrapping.md) defaults, inner protected stream for secrets) through an exclusive temporary file and atomic rename, using each record's 16-byte `id` as the entry UUID and mapping `group:<path>` tags to KDBX groups.
Stage 2 (`briarcrypt import kdbx <path>`) authenticates the KDBX file with `Export_Password`, performs a three-way merge by entry UUID against a local DEK-encrypted `KDBX_Base` file in `Vault_Directory`, publishes through `Vault_Service::apply`, and rewrites the KDBX file while preserving unrepresentable KDBX data.

## Proposed design

Not yet accepted; it changes as the proposal does.

Use option 5, delivered in two stages after the beta release.

### Non-goals

- A Briarcrypt mobile app or browser extension.
- Making KDBX the primary or only storage format.
- Network transport for the KDBX file.
  The user chooses how the file travels (Syncthing, a file share, or USB); Briarcrypt reads and writes a local path.
- KDBX 3.1 or older formats, KDB, key files, challenge-response composite keys, and binary attachments in the first version of the bridge.

### Stage 1: one-way encrypted export (`briarcrypt export kdbx <path>`)

- Writes a KDBX 4 file containing every `Secret_Record` that has a mapping, without modifying the Vault (KDBX-1).
- Reads `Export_Password` from a non-echoing terminal prompt, standard input, or an inherited file descriptor, never from a command-line argument (KDBX-2), and enforces the single-stdin rule of [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md).
- Encrypts the KDBX 4 outer layer with ChaCha20 and derives the composite key with Argon2id using parameters no lower than the creation defaults in [password-key-wrapping](../decisions/password-key-wrapping.md) (65,536 KiB, 3 iterations, 1 lane).
  Protects every secret field in the inner XML stream with KDBX inner protected-stream encryption (ChaCha20) (KDBX-3).
- Writes the target file through the atomic pattern of [atomic-vault-updates](../decisions/atomic-vault-updates.md): an exclusively created temporary file in the target directory with mode 0600, `fsync`, rename over `<path>`, and directory `fsync`, with no plaintext temporary file (KDBX-4, KDBX-5).
  The target path lives outside `Vault_Directory` and does not use `vault.lock`.
- Replaces an existing target file only if it authenticates under `Export_Password` and carries Briarcrypt's vault marker matching this vault's 16-byte Vault ID; otherwise refuses unless `--replace` is given (KDBX-6).
- Uses each record's 16-byte `id` directly as its KDBX entry UUID (KDBX-7, [record-schema](../decisions/record-schema.md)).
- Reports any record kind or field with no KDBX mapping by count and name only, never by value (KDBX-8).
- After export, states that the KDBX file is a second copy of the secrets, that edits made in other apps are not read back in Stage 1, and that deleting a record in Briarcrypt does not remove it from copies already synced to other devices (KDBX-9).

### Field and group mapping

Confirm exact attribute names against current KeePassXC and KeePassDX releases before accepting [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md):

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
| `passkey`, `ssh_key` | Mapped to documented KeePassXC attributes if stable when the proposal is accepted; otherwise reported as unsupported by kind and count |

### Stage 2: reading changes back (`briarcrypt import kdbx <path>`)

- Authenticates the KDBX 4 file with `Export_Password` before reading any entry; authentication failure leaves the Vault unchanged (KDBX-10).
- Performs a three-way merge by entry UUID against `KDBX_Base` (the local encrypted record of the Vault state at the last KDBX export or merge for that target), following the conflict rules of [git-sync](../decisions/git-sync.md): a change on one side takes that side; a change on both sides, or a change on one and a deletion on the other, is a conflict the user resolves; timestamps never pick a winner (KDBX-11).
- Detects KDBX-side deletions from the KDBX `<DeletedObjects>` list when present and from absence relative to `KDBX_Base` otherwise.
  If no `KDBX_Base` exists yet, differing entries are reported as conflicts and no record is deleted (KDBX-12).
- Validates all imported and merged records under RECORD-4 before writing, supports `--dry-run`, publishes the merged Vault through the STORE-1 to STORE-14 lock and atomic path, and then rewrites the KDBX file and updates `KDBX_Base` (KDBX-13).
- Stores `KDBX_Base` in `Vault_Directory` encrypted under the Vault's DEK with mode 0600, written under `vault.lock` and never transferred by Git sync (KDBX-14).
- Reports any KDBX data that Briarcrypt cannot represent (such as binary attachments, unknown XML elements, or auto-type rules) by name and preserves it intact when rewriting the KDBX file (KDBX-15).

### Architecture and dependencies

- `KDBX_Bridge` lives in `briarcrypt-core` with no terminal dependency.
- Evaluate the Rust `keepass` crate (or a dedicated KDBX 4 codec in `briarcrypt-core` using existing RustCrypto primitives) under [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md), because KDBX parsing processes untrusted input and handles key material.

## Verification

- Property tests: export followed by read-back returns equal records for all mapped fields; no secret string appears in plaintext in the KDBX file; unauthenticated KDBX files leave the Vault untouched; Stage 2 three-way merge never silently picks a winner on conflicting edits.
- Interoperability test in CI opening a Briarcrypt-exported KDBX 4 file with `keepassxc-cli`, plus a manual checklist with KeePassDX.
- Fuzz target on the KDBX 4 reader.
