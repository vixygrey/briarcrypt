---
status: planned
decisions: [offline-recovery-key]
specs: [recovery]
---

# Offline Recovery Key (post-MLP)

> **Target design, not built:** #41.

Specified in [offline-recovery-key](../decisions/offline-recovery-key.md) and RECOVERY-1 to RECOVERY-9.
Format version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) in the envelope codec so post-MLP vaults can enroll at most one opt-in 256-bit offline `Recovery_Key` without a format migration.
`briarcrypt recovery enable` authenticates with the Master_Password, generates the key from `CryptoRng`, displays it once with a checksum, and writes the type 3 slot.
`briarcrypt recovery reset-password` verifies the recovery slot's key commitment, unwraps the DEK, replaces the password slot at index 0, removes the consumed type 3 slot, and publishes through `Vault_Service`.
`rekey` removes any type 3 slot.

## Proposed design

Not yet accepted; it changes as the proposal does.

Use option 3, off by default, after the beta release.
Reserve slot type 3 in format version 1 before the beta freeze ([hardware-unlock](../decisions/hardware-unlock.md)).

### Slot type 3 layout

The reserved slot is specified in the [vault format](../formats/vault.md#recovery-slot-type-3-reserved).

### Lifecycle and commands

- **Enrollment (`briarcrypt recovery enable`):**
  1. Requires authenticating with the current Master_Password (even if a hardware key or the post-MLP unlock agent is active).
  2. Generates 32 random bytes (256 bits) from the OS cryptographic RNG and encodes them as grouped Base32 characters with an embedded checksum (so transcription typos are caught offline before key derivation).
  3. Displays the `Recovery_Key` once (requiring `--reveal` on a terminal or writing to stdout when piped, never to logs or argv) and requires user confirmation before publishing the new type-3 slot through [atomic-vault-updates](../decisions/atomic-vault-updates.md).
     If a type-3 slot already exists, replaces it only when `--rotate` is passed.
  4. Briarcrypt never writes the `Recovery_Key` to any file, Config, or Git repository.
- **Password reset (`briarcrypt recovery reset-password`):**
  1. Reads the `Recovery_Key` from a non-echoing prompt, standard input, or file descriptor (never argv; single-stdin rule of [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md) applies) and reads a new Master_Password.
  2. Validates the checksum, derives the slot key commitment and wrapping key, verifies the commitment in constant time, and unwraps the DEK.
     A wrong `Recovery_Key` after checksum validation returns the standard `Unlock_Failure`.
  3. Replaces the password slot at index 0 with a new password slot derived from the new Master_Password, removes the consumed type-3 recovery slot (or rotates it if requested) so a used recovery sheet cannot be reused silently, and publishes atomically under STORE-1 to STORE-14.
- **Revocation (`briarcrypt recovery disable`) and `rekey`:**
  - `briarcrypt recovery disable` authenticates with the Master_Password and removes the type-3 slot.
  - Because a stolen recovery key plus any historical snapshot from the same `key_epoch` exposes that epoch's DEK (just like an old password or lost hardware key), `briarcrypt rekey` ([vault-rekeying](../decisions/vault-rekeying.md)) removes any type-3 recovery slot alongside hardware slots when rotating the DEK.
- **Git sync ([git-sync](../decisions/git-sync.md)):**
  - The recovery slot is part of the envelope's wrapping slot list and merges under the existing slot-list merge rule, with a user notice whenever a remote slot-list change enables, rotates, or disables the recovery slot.

## Verification

- Property tests: enrolling a recovery key, forgetting the password, and running `reset-password` with the recovery key restores full access under the new Master_Password with identical records, invalidates the old Master_Password and the consumed recovery key, and leaves the DEK and `key_epoch` unchanged; any wrong recovery key returns `Unlock_Failure`; `rekey` removes any enrolled recovery slot.
- Envelope decoder tests cover slot type 3 body length (120 bytes) and reject duplicate type-3 slots.
