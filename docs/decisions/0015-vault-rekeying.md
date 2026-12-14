# Vault rekeying and DEK rotation

Status: Accepted Date: 2026-12-10 Issue: [#10](https://github.com/vixygrey/briarcrypt/issues/10) Requirements: 1.7, 1.10, 1.11, 2.1, 12.7, 14.13, 19.5 Amends: [ADR 0001](0001-encrypted-vault-format.md), [ADR 0002](0002-password-key-wrapping.md), [ADR 0010](0010-hardware-unlock.md), [ADR 0013](0013-git-sync.md)

## Context

Under [ADR 0002](0002-password-key-wrapping.md) and [ADR 0010](0010-hardware-unlock.md), changing the master password or removing a hardware credential re-wraps the existing 32-byte data-encryption key (DEK).
Keeping the same DEK lets other enrolled hardware keys and other synced machines continue to work without re-enrollment.

It also creates a permanent exposure if an old wrapping method is compromised:

1. An attacker who obtains an old master password, or a lost hardware key together with its PIN, and any historical snapshot (for example from an untrusted Git remote or an old backup) can unwrap the DEK from that old snapshot.
2. Because the DEK never changed, that same DEK decrypts every subsequent snapshot too, including secrets added or rotated after the password change or slot removal.
3. With the DEK, an attacker who controls the Git remote can also encrypt and authenticate a forged snapshot.
   Under [ADR 0013](0013-git-sync.md), sync accepts a remote slot-list change whenever only the remote modified the slot list, so a forged snapshot could inject a new wrapping slot or alter records.

Users need an operation that stays cheap for routine password rotation (`passwd`) and an explicit compromise-recovery operation (`rekey`) that replaces the DEK itself without bumping the file format version.

## Options considered

1. **Always rotate the DEK on every password change and slot removal.**
   Every password change invalidates all enrolled hardware keys and makes every other synced machine unable to decrypt with its cached DEK.
   Rejected as too disruptive for routine maintenance when no historical snapshot was exposed.
2. **Never rotate the DEK; tell users to create a new vault from scratch.**
   Forces an unencrypted export and re-import, losing record IDs, revision history, and sync continuity.
   Rejected.
3. **Add a `key_epoch` counter in the version 1 envelope header and provide an explicit `briarcrypt rekey` command.**
   Routine `passwd` and hardware enrollment keep the DEK and `key_epoch`.
   `rekey` generates a fresh DEK, increments `key_epoch`, replaces the password slot, drops hardware slots so they must be re-enrolled under the new DEK, and defines how Git sync transitions across epochs.

## Decision

Use option 3.

### Envelope and operation

- The version 1 envelope header includes a 4-byte unsigned little-endian `key_epoch` field immediately after the 16-byte Vault ID ([ADR 0010](0010-hardware-unlock.md)).
  A newly created vault starts at `key_epoch = 1`.
  Value `0` is invalid and rejected before key derivation.
- `key_epoch` is bound into every slot's HKDF key-commitment and wrapping-key info strings, every slot's wrap associated data, and the payload's associated data ([ADR 0002](0002-password-key-wrapping.md), [ADR 0010](0010-hardware-unlock.md)).
- `briarcrypt rekey` (`VaultService::rekey`) performs a full DEK rotation:
  1. Requires authenticating with the current Master_Password (even when hardware unlock or the post-MLP unlock agent is active) and reads a new Master_Password (evaluating strength and optional KDF cost overrides under ADR 0002).
  2. Generates a fresh 32-byte DEK from the operating system's cryptographic RNG.
  3. Increments `key_epoch` by 1 (failing if `u32::MAX` would overflow) and increments the snapshot's `revision` by 1.
  4. Derives a new password slot (fresh 16-byte salt, fresh 24-byte wrap nonce, new 32-byte key commitment) wrapping the new DEK, and removes all hardware wrapping slots (and any post-MLP recovery slot of [ADR 0017](0017-offline-recovery-key.md)) so no old slot can unwrap the old or new key.
  5. Re-encrypts the snapshot under the new DEK with a fresh 24-byte payload nonce and publishes atomically under [ADR 0003](0003-atomic-vault-updates.md).
  6. After the new `vault.rsk` is durably published, overwrites `vault.rsk.bak` with an encrypted copy of the new epoch through the same atomic temporary-file path so the local backup no longer holds a snapshot encrypted under the retired DEK.
  7. Warns the user to rotate secret values that were present in earlier epochs, re-enroll hardware credentials, and purge or replace Git remote history if an old snapshot was exposed.

### Git sync across `key_epoch` (amends ADR 0013)

- **Same epoch (`remote.key_epoch == local.key_epoch`):** both snapshots must authenticate under the current DEK.
  A remote snapshot at the same `key_epoch` that fails authentication under the local DEK is rejected as tampered (Requirement 14.7).
- **Older remote epoch (`remote.key_epoch < local.key_epoch`):** the remote is stale or rolled back.
  Sync refuses to apply the remote snapshot and never downgrades `key_epoch`.
  If the local vault already incorporates the remote's prior history, sync pushes the rekeyed vault.
- **Newer remote epoch (`remote.key_epoch > local.key_epoch`):** another machine rekeyed the vault.
  The local DEK cannot decrypt the remote file.
  Sync reports that the vault was rekeyed (`key_epoch` advanced from local to remote), prompts the user for the new Master_Password to unlock and authenticate the remote snapshot, checks that the remote's `revision` is greater than the revision in `vault.rsk.base` (warning on rollback if not), merges any local unsynced record changes from `vault.rsk` (decrypted with the old local DEK) against `vault.rsk.base` into the remote snapshot in memory, adopts the remote's `key_epoch`, new DEK, and wrapping slot list, and publishes the merged snapshot and updated `vault.rsk.base` under the new DEK.

## Consequences

Snapshots created after `rekey` cannot be decrypted or forged with an old DEK.
Secrets that already existed before `rekey` remain readable in historical snapshots stored on a Git remote until those secrets themselves are changed at their relying services and old Git history is replaced.
Requiring hardware keys to be re-enrolled after `rekey` is intentional because the host cannot re-wrap the new DEK for an offline hardware token without physical touch and PIN.

## Verification

- Property 7 covers both `change_password` (same DEK and `key_epoch`) and `rekey` (fresh DEK, `key_epoch` incremented by 1, hardware slots cleared, old DEK and old password both rejected).
- Sync integration tests cover pulling a rekeyed vault (`remote.key_epoch > local.key_epoch`) and rejecting a rolled-back `key_epoch`.
