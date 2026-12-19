---
status: accepted
date: 2026-12-10
area: crypto
scope: repo
---

# Vault rekeying

An explicit `rekey` replaces the data-encryption key and increases the vault's `key_epoch`, while routine password changes and slot removals keep the key. Rotating the key every time would break enrolled hardware and synced machines; never rotating it would leave an old password and an old snapshot exposing the vault forever. The cost is re-enrolling hardware keys after each rekey.

## Decision

- `passwd`, enrolling, and slot removal keep the DEK and `key_epoch`.
- `rekey` needs the current master password, draws a fresh DEK, adds 1 to `key_epoch`, keeps only a new password slot, encrypts the backup again under the new key, and warns the user to rotate secrets and replace exposed Git history.
- `key_epoch` is bound into every key derivation and every piece of associated data.
- Sync never moves to a lower `key_epoch`, and moves to a higher one only after the user unlocks it with the new password.
- The steps are in [design: Rekey](../design.md#rekey) and [design: Sync across key epochs](../design.md#sync-across-key-epochs).

## Options considered

- **`key_epoch` and an explicit `rekey` (chosen):** cheap routine changes and a real recovery from compromise.
- **Rotate the DEK on every password change and slot removal:** breaks hardware keys and other machines each time.
- **Never rotate; start a new vault instead:** loses record IDs, history, and sync continuity.

## Consequences

- Snapshots after a rekey can't be read or forged with an old DEK, but secrets already in old snapshots stay readable until they are changed at their services.

## History

- 2026-12-10: decided as ADR-0015; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0015-vault-rekeying.md).
- 2026-12-19: moved from ADR-0015 to this topic file (#135).
