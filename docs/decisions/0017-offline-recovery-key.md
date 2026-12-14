# Opt-in offline recovery key

Status: Proposed Issue: [#41](https://github.com/vixygrey/briarcrypt/issues/41) (post-MLP) Requirements: 1.9, 12.8, 19.1, 19.4, 23 Related: [ADR 0001](0001-encrypted-vault-format.md), [ADR 0002](0002-password-key-wrapping.md), [ADR 0003](0003-atomic-vault-updates.md), [ADR 0010](0010-hardware-unlock.md), [ADR 0015](0015-vault-rekeying.md)

## Context

In the MLP, losing the Master_Password (when no enrolled hardware credential is available) permanently loses the vault ([ADR 0002](0002-password-key-wrapping.md), Requirement 1.8).
The [vision](../vision.md) rejects backdoor recovery, server-assisted password resets, and unencrypted recovery keys stored on disk.

Users who do not own a FIDO2 hardware key still want an opt-in safety net against forgetting their Master_Password: a high-entropy offline recovery key generated locally, displayed once for the user to print or store in a physical safe, and capable of unlocking the vault and resetting the Master_Password without a server or third party.

Because the version 1 envelope already uses a typed wrapping-slot list ([ADR 0010](0010-hardware-unlock.md)), reserving slot type 3 for an optional recovery-key wrapping slot in version 1 now allows the recovery-key feature to ship after the beta without a format version 2 migration.

## Options considered

1. **No recovery key ever; hardware keys are the only second unlock path.**
   Simplest, but leaves users without hardware keys no offline backup for a forgotten Master_Password.
2. **Always generate a recovery key during `briarcrypt init`.**
   Adds mandatory paper-key ceremony to every new vault, and users who ignore or screenshot the key weaken their security.
3. **Opt-in offline 256-bit recovery key stored as wrapping slot type 3 (`briarcrypt recovery enable`).**
   Off by default.
   Uses 256 bits of OS RNG entropy so offline brute-force guessing is infeasible, wraps the DEK with the same HKDF key-commitment and XChaCha20-Poly1305 construction as other slots, is never persisted by Briarcrypt, and is cleared on `briarcrypt rekey`. _(chosen)_
4. **Shamir's Secret Sharing (M-of-N recovery shares).**
   Useful for teams, heavier ceremony for individuals.
   Out of scope for the initial recovery feature; can be evaluated later.

## Decision (proposed)

Use option 3, off by default, after the beta release.
Reserve slot type 3 in format version 1 before the beta freeze ([ADR 0010](0010-hardware-unlock.md)).

### Slot type 3 layout (reserved in version 1)

- **Recovery slot (type 3, body exactly 120 bytes):** recovery salt (16 bytes), HKDF key commitment (32 bytes), wrap nonce (24 bytes), wrapped DEK (48 bytes: 32-byte DEK + 16-byte Poly1305 tag).
- At most one recovery slot (type 3) may appear in a vault's slot list, after the mandatory password slot (type 1 at index 0), within the total cap of 8 slots.
- **Key derivation and commitment:** from the 32-byte raw `Recovery_Key` and the 16-byte recovery salt (as HKDF salt), HKDF-SHA256 derives:
  - A 32-byte slot wrapping key (`info = "ruskey-recovery-wrap-v1" || vault_id || key_epoch || slot_type`).
  - A 32-byte slot key commitment (`info = "ruskey-recovery-commit-v1" || vault_id || key_epoch || slot_type`), verified in constant time before AEAD decryption.
- **Wrap associated data:** identical rule to ADR 0010 (`"ruskey-wrap-v1" || format_version || vault_id || key_epoch || slot_type || salt || key_commitment`).

### Lifecycle and commands

- **Enrollment (`briarcrypt recovery enable`):**
  1. Requires authenticating with the current Master_Password (even if a hardware key or the post-MLP unlock agent is active).
  2. Generates 32 random bytes (256 bits) from the OS cryptographic RNG and encodes them as grouped Base32 characters with an embedded checksum (so transcription typos are caught offline before key derivation).
  3. Displays the `Recovery_Key` once (requiring `--reveal` on a terminal or writing to stdout when piped, never to logs or argv) and requires user confirmation before publishing the new type-3 slot through [ADR 0003](0003-atomic-vault-updates.md).
     If a type-3 slot already exists, replaces it only when `--rotate` is passed.
  4. Briarcrypt never writes the `Recovery_Key` to any file, Config, or Git repository.
- **Password reset (`briarcrypt recovery reset-password`):**
  1. Reads the `Recovery_Key` from a non-echoing prompt, standard input, or file descriptor (never argv; single-stdin rule of [ADR 0006](0006-cli-input-sessions-and-config.md) applies) and reads a new Master_Password.
  2. Validates the checksum, derives the slot key commitment and wrapping key, verifies the commitment in constant time, and unwraps the DEK.
     A wrong `Recovery_Key` after checksum validation returns the standard `Unlock_Failure`.
  3. Replaces the password slot at index 0 with a new password slot derived from the new Master_Password, removes the consumed type-3 recovery slot (or rotates it if requested) so a used recovery sheet cannot be reused silently, and publishes atomically under Requirement 3.
- **Revocation (`briarcrypt recovery disable`) and `rekey`:**
  - `briarcrypt recovery disable` authenticates with the Master_Password and removes the type-3 slot.
  - Because a stolen recovery key plus any historical snapshot from the same `key_epoch` exposes that epoch's DEK (just like an old password or lost hardware key), `briarcrypt rekey` ([ADR 0015](0015-vault-rekeying.md)) removes any type-3 recovery slot alongside hardware slots when rotating the DEK.
- **Git sync ([ADR 0013](0013-git-sync.md)):**
  - The recovery slot is part of the envelope's wrapping slot list and merges under the existing slot-list merge rule, with a user notice whenever a remote slot-list change enables, rotates, or disables the recovery slot.

## Consequences

Users can opt into an offline paper or safe-deposit recovery path without introducing any server, backdoor, or unencrypted key file.
Because the `Recovery_Key` carries 256 bits of random entropy, it is stronger against offline guessing than a human-chosen password, shifting the risk to physical theft of the printed key; the threat model records the printed recovery key as an asset and states that suspected exposure of a recovery key requires `briarcrypt rekey`.

## Verification

- Property tests: enrolling a recovery key, forgetting the password, and running `reset-password` with the recovery key restores full access under the new Master_Password with identical records, invalidates the old Master_Password and the consumed recovery key, and leaves the DEK and `key_epoch` unchanged; any wrong recovery key returns `Unlock_Failure`; `rekey` removes any enrolled recovery slot.
- Envelope decoder tests cover slot type 3 body length (120 bytes) and reject duplicate type-3 slots.

## Open questions

1. Should the human-readable encoding use grouped Base32 characters with a CRC/BLAKE2 checksum, or a 24-word phrase from the embedded EFF word list with a checksum word?
2. Should `reset-password` automatically generate and display a replacement recovery key in the same operation, or leave the recovery slot disabled until the user runs `briarcrypt recovery enable` again?
