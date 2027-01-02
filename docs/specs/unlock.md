---
spec: unlock
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0, NIST SP 800-63B-4]
paths: [crates/briarcrypt-core/src/vault/crypto.rs, crates/briarcrypt-core/src/vault/service.rs]
anchored: true
---

# Unlock

Requirements for creating a vault, unlocking it with the master password, changing that password, and rekeying the vault, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

This area covers creating a vault protected by a master password and unlocking it later, so that secrets stay confidential at rest.
It also covers changing the master password and rekeying the vault.

## Requirements

- **UNLOCK-1:** When a user requests vault creation with a vault directory and a master password, the vault service MUST create a vault file containing an empty snapshot encrypted under a newly generated data encryption key (DEK).
  Test: `vault::service::tests::production_unlock_normalizes_and_supports_rotation`, `first_creation_is_private_and_cannot_replace_a_generation`, `stdin_creates_private_default_vault_and_never_overwrites`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-2:** When a vault is created, the vault service MUST generate the DEK, the vault ID, the Argon2id salt, and every nonce from the operating system's cryptographic random number generator.
  Test: `vault::service::tests::rng_failure_never_produces_a_vault`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-3:** If a vault file already exists at the target path, the vault service MUST refuse creation and leave the existing file unchanged.
  Test: `first_creation_is_private_and_cannot_replace_a_generation`, `stdin_creates_private_default_vault_and_never_overwrites`
  Type: safety
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **UNLOCK-4:** When a user supplies the master password for an existing vault, the vault service MUST normalize it to Unicode NFC, derive the slot key commitment and wrapping key, verify the key commitment in constant time, authenticate the wrapped DEK, and authenticate the snapshot before exposing any secret record.
  Test: `vault::service::tests::production_unlock_normalizes_and_supports_rotation`, `vault::service::tests::fast::added_records_round_trip_with_canonically_equivalent_passwords`, `vault::service::tests::fast::authentication_does_not_reveal_failure_stage`, `vault::service::tests::fast::malformed_json_is_only_reported_after_authentication`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-5:** If the master password is wrong, the slot key commitment does not match, the wrapping metadata is corrupted, or the snapshot fails authentication, the vault service MUST return the same unlock failure for all four cases.
  Test: `vault::service::tests::fast::authentication_does_not_reveal_failure_stage`, `vault::service::tests::production_unlock_normalizes_and_supports_rotation`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-6:** The vault service MUST NOT persist the master password, the key encryption key (KEK), or the DEK in plaintext.
  Test: `vault::service::tests::storage::encrypted_generations_survive_injected_failures`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-7:** When a user changes the master password (`passwd`) after a successful unlock, the vault service MUST derive a new slot wrapping key and key commitment from a new salt, applying any requested Argon2id parameter increase within the [password-key-wrapping](../decisions/password-key-wrapping.md) bounds. It MUST then wrap the same DEK under a fresh nonce, re-encrypt the snapshot under a fresh nonce without changing `key_epoch`, and publish the result atomically.
  Test: `vault::service::tests::fast::rotations_preserve_records_and_apply_key_policy`, `vault::service::tests::fast::encrypted_rotation_preserves_all_golden_record_kinds`, `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`
- **UNLOCK-8:** When a vault is created, the CLI MUST warn that losing the master password makes the vault unrecoverable.
  Test: `stdin_creates_private_default_vault_and_never_overwrites`
  Type: safety
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-9:** The vault service MUST provide no recovery path that bypasses the master password or an enrolled hardware credential in the MLP; an opt-in offline recovery key is specified for post-MLP in the [recovery](recovery.md) area.
  Check: inspection of `VaultCrypto` and `VaultStore` shows every unlock and recovery operation takes the master password, and `envelope.rs` keeps the reserved recovery slot opaque and never uses it to unlock.
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-10:** When a user requests a vault rekey (`rekey`) after authenticating with the current master password, the vault service MUST generate a new DEK from the operating system's cryptographic random number generator, increment `key_epoch` by one, derive a new password wrapping slot (applying any requested Argon2id parameter increase within the [password-key-wrapping](../decisions/password-key-wrapping.md) bounds), and remove all hardware wrapping slots. It MUST then re-encrypt the snapshot under the new DEK and publish the new vault file and backup file atomically ([vault-rekeying](../decisions/vault-rekeying.md)).
  Test: `vault::service::tests::fast::rotations_preserve_records_and_apply_key_policy`, `vault::service::tests::fast::counters_and_kdf_downgrades_are_rejected`, `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`
- **UNLOCK-11:** When a user creates a vault, changes the master password, or rekeys the vault with a master password that the offline strength estimator scores below the threshold in [password-key-wrapping](../decisions/password-key-wrapping.md), the CLI MUST warn the user and MUST require explicit confirmation interactively or `--allow-weak-password` non-interactively.
  Test: `inherited_fd_requires_explicit_weak_approval`, `vault::service::tests::weak_password_requires_explicit_approval`
- **UNLOCK-12:** If a master password contains a NUL byte (`\0`), the vault service MUST reject it before key derivation.
  Test: `vault::service::tests::fast::nul_rejected_even_before_envelope_parsing`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-13:** When `passwd` or `rekey` has published a vault file under a master password that differs from the previous one, the vault service MUST return the unlock failure of UNLOCK-5 for that vault file and the previous master password.
  Test: `vault::service::tests::fast::rotations_preserve_records_and_apply_key_policy`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **UNLOCK-14:** When `rekey` has published a vault file, the vault service MUST fail to authenticate that vault file's snapshot under the previous DEK.
  Test: `vault::service::tests::fast::rotations_preserve_records_and_apply_key_policy`
  Why: [vault-rekeying](../decisions/vault-rekeying.md)

## Non-goals

- Unlocking with a hardware credential, which has its own decision ([hardware-unlock](../decisions/hardware-unlock.md)).
- The opt-in offline recovery key, which is post-MLP ([offline-recovery-key](../decisions/offline-recovery-key.md)).
- The envelope byte layout and atomic publication, which the format and persistence areas cover.

## Related decisions

- [Password key wrapping](../decisions/password-key-wrapping.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Encrypted vault format](../decisions/encrypted-vault-format.md)
- [Hardware credential unlock](../decisions/hardware-unlock.md)
- [Opt-in offline recovery key](../decisions/offline-recovery-key.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: UNLOCK-13 and UNLOCK-14 added, from the testing design's correctness properties, and UNLOCK-9's Check names its method, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/unlock.md).
