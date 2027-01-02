---
spec: hardware
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0, NIST SP 800-63B-4]
paths: [crates/briarcrypt-core/src/vault/service.rs, crates/briarcrypt-core/src/vault/envelope.rs]
anchored: false
---

# Hardware credential unlock

Requirements for unlocking the vault with a hardware security key through its own wrapping slot, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user unlocks the vault with a hardware key, such as a YubiKey.
This gives a second unlock method that does not depend on typing a password.

## Requirements

- **HW-1:** While a hardware credential is enrolled, the vault service MUST store a wrapping slot that wraps the same DEK under a key bound to that hardware credential.
  Test: `vault::service::tests::hardware_slot_wraps_the_same_dek`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-2:** When a user enrolls a hardware credential, the vault service MUST require a successful unlock first.
  Test: `vault::service::tests::enrollment_requires_a_successful_unlock`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-3:** When a user unlocks with a hardware credential, the vault service MUST authenticate the wrapped DEK before exposing any record.
  Test: `vault::service::tests::hardware_unlock_authenticates_the_wrapped_dek_first`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-4:** If a user asks to remove the password wrapping slot or the last remaining unlock method, the vault service MUST refuse the request.
  Test: `vault::service::tests::refuses_to_remove_the_password_slot_or_last_unlock_method`
  Type: safety
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-5:** If a hardware credential is lost, the vault service MUST allow unlock through another enrolled method and allow enrollment of a replacement.
  Test: `vault::service::tests::a_lost_credential_leaves_other_methods_and_allows_a_replacement`
  Type: safety
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-6:** If the hardware credential is absent or fails, the frontend MUST report that the device is unavailable and offer the password method.
  Test: `unavailable_hardware_credential_offers_the_password`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-7:** When a user enrolls or removes a hardware credential, the vault service MUST change only the wrapping slot list and the payload nonce, and MUST NOT change the DEK, `key_epoch`, or format version. By contrast, `rekey` rotates the DEK, increments `key_epoch`, and removes all hardware wrapping slots.
  Test: `vault::service::tests::enrollment_and_removal_change_only_slots_and_payload_nonce`, `vault::service::tests::rekey_removes_every_hardware_slot`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)
- **HW-8:** If the vault file does not have exactly one password wrapping slot at index 0, has more than eight wrapping slots in total, has more than one type 3 recovery wrapping slot, has an unknown slot type or invalid slot body length, or has a header larger than 16 KiB, the vault service MUST reject it as a format error before key derivation.
  Test: `rejects_invalid_slot_lists_and_lengths`, `malformed_framing_and_kdf_are_rejected`
  Why: [hardware-unlock](../decisions/hardware-unlock.md)

## Non-goals

- A hardware-only vault; the password slot is mandatory.
- Using a hardware key as a second factor combined with the password.
- Vendor-specific challenge-response such as YubiKey HMAC-SHA1.
- Writing a recovery slot; type 3 is reserved for the post-MLP offline recovery key.

## Related decisions

- [Hardware credential unlock](../decisions/hardware-unlock.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Encrypted vault format](../decisions/encrypted-vault-format.md)
- [Opt-in offline recovery key](../decisions/offline-recovery-key.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: HW-1 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/hardware.md).
