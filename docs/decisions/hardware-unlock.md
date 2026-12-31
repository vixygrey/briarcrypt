---
status: accepted
area: hardware
scope: repo
---

# Hardware credential unlock

A FIDO2 `hmac-secret` credential unlocks the vault through its own wrapping slot beside the mandatory password slot, in a slot list that format version 1 holds from the start. Losing a hardware key never locks the user out, and hardware unlock needs no format migration. The cost is a variable-length header, and the key vendor inside the trust boundary.

## Decision

- Every slot wraps the same DEK; enrolling or removing a hardware slot never changes it.
- The password slot is always slot 0 and can't be removed, so there is no hardware-only vault.
- A vault holds at most 8 slots; slot type 3 is reserved for the [offline recovery key](offline-recovery-key.md).
- After a hardware key may have been exposed with any snapshot, `rekey` ([vault-rekeying](vault-rekeying.md)) is the remedy, not slot removal.
- Details of the type 2 body that depend on real devices are provisional until the [#31](https://github.com/vixygrey/briarcrypt/issues/31) prototype, and may change only before the beta tag.
- The layout is in [formats/vault.md](../formats/vault.md#envelope), and enrollment, unlock, and removal are in [design: Hardware slots](../design/vault.md#hardware-slots).

## Options considered

- **FIDO2 `hmac-secret` as an extra wrapping slot, in a version 1 slot list (chosen):** works with many keys, and never needs a version 2.
- **YubiKey HMAC-SHA1 challenge-response:** tied to one vendor.
- **Hardware combined with the password as a second factor:** losing the key loses the vault.

## Consequences

- The `hmac-secret` output is in host memory while unlocking.
- macOS hardware checks wait, as [linux-first](linux-first.md) sets.

## History

- 2026-12-10: first recorded, from [ADR-0010](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0010-hardware-unlock.md) (#105).
- 2026-12-10: amended by ADR-0015, now [Vault rekeying](vault-rekeying.md).
- 2026-12-19: moved from ADR-0010 to this topic file (#135).
