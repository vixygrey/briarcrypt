---
spec: recovery
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0, NIST SP 800-63B-4]
paths: [crates/briarcrypt-core/src/vault/recovery.rs]
anchored: false
---

# Offline recovery key

Requirements for the opt-in offline recovery key that resets a forgotten master password, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user who wants a backup against forgetting the master password, without buying a hardware key, can enroll an opt-in offline recovery key to print and store in a safe.
This area is post-MLP and not built yet, and its decision, [offline-recovery-key](../decisions/offline-recovery-key.md), is proposed.
Format version 1 reserves slot type 3 ([formats/vault.md](../formats/vault.md)), so the feature needs no format migration.

## Requirements

- **RECOVERY-1:** While the user has not enabled a recovery key for a vault, the vault service MUST NOT write a recovery wrapping slot.
  Test: `recovery_slot_not_written_unless_enabled`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-2:** When a user enables or rotates a recovery key (`recovery enable`), the vault service MUST require authenticating with the current master password; generate 256 bits from the operating system's cryptographic random number generator; derive a 32-byte slot key commitment and wrapping key with HKDF-SHA256; wrap the current DEK in a type 3 wrapping slot; and publish the vault atomically.
  Test: `recovery_enable_wraps_dek_in_type3_slot_after_password_auth`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-3:** When a recovery key is generated, the frontend MUST display the formatted recovery key, with an embedded checksum, only once after explicit user confirmation. It MUST NOT persist the recovery key to any file, config, log, or Git repository.
  Test: `recovery_key_shown_once_after_confirmation_and_never_persisted`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-4:** When a user supplies a valid recovery key and a new master password (`recovery reset-password`), the vault service MUST verify the checksum and the type 3 slot's key commitment in constant time, unwrap the DEK, and replace the password wrapping slot at index 0 with a new one. It MUST also remove the consumed recovery wrapping slot and publish the vault atomically.
  Test: `recovery_reset_password_replaces_password_slot_and_consumes_recovery_slot`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-5:** If a supplied recovery key has a valid checksum but fails the key commitment or AEAD tag check, the vault service MUST return `Unlock_Failure` and leave the vault unchanged.
  Test: `recovery_wrong_key_returns_unlock_failure_and_leaves_vault_unchanged`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-6:** The CLI MUST read a recovery key only from a non-echoing terminal prompt, standard input, or an inherited file descriptor, and MUST NOT accept it as a command-line argument.
  Test: `recovery_key_never_from_argv`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-7:** When a user disables the recovery key (`recovery disable`) after authenticating with the master password, the vault service MUST remove the type 3 wrapping slot and publish the vault atomically.
  Test: `recovery_disable_removes_type3_slot`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-8:** When a user rekeys the vault (`rekey`), the vault service MUST remove any type 3 recovery wrapping slot alongside hardware wrapping slots, so the old recovery key cannot unwrap the new DEK.
  Test: `rekey_removes_recovery_slot`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)
- **RECOVERY-9:** When the sync engine adopts a remote wrapping slot list that enables, rotates, or removes a type 3 recovery wrapping slot, the frontend MUST notify the user.
  Test: `sync_notifies_on_remote_recovery_slot_change`
  Why: [offline-recovery-key](../decisions/offline-recovery-key.md)

## Non-goals

- Generating a recovery key automatically, for example at `init`; recovery is off by default.
- Any server, escrow, or stored key file.

## Related decisions

- [Opt-in offline recovery key](../decisions/offline-recovery-key.md)
- [Hardware credential unlock](../decisions/hardware-unlock.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Password key wrapping](../decisions/password-key-wrapping.md)

## History

- 2026-12-18: first recorded (#136).
