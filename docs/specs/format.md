---
spec: format
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [crates/briarcrypt-core/src/vault/envelope.rs, crates/briarcrypt-core/tests/envelope.rs]
anchored: true
---

# Vault format

Requirements for the encrypted vault file: its envelope, what it reveals, and how it rejects tampering, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

This area covers the envelope of the vault file: what it reveals, how it is authenticated, and how malformed or tampered files are rejected.
A stolen or modified vault file must not expose or corrupt secrets.

## Requirements

- **FORMAT-1:** The vault service MUST write and read the version 1 envelope exactly as [formats/vault.md](../formats/vault.md) specifies, including `key_epoch` and per-slot key commitments, with no trailing bytes.
  Test: `golden_wire_layout_and_original_header`, `envelope_round_trip`, `malformed_framing_and_kdf_are_rejected`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-2:** If a vault file has a truncated field, a trailing byte, an unexpected format version, a `key_epoch` of zero, or a length beyond the limit documented in [formats/vault.md](../formats/vault.md), the vault service MUST reject it before allocating payload memory or deriving a key.
  Test: `malformed_framing_and_kdf_are_rejected`, `rejects_invalid_slot_lists_and_lengths`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-3:** If the stored Argon2id parameters fall outside the bounds in [password-key-wrapping](../decisions/password-key-wrapping.md), the vault service MUST reject the vault file before key derivation and MUST NOT lower the stored parameters.
  Test: `malformed_framing_and_kdf_are_rejected`, `encoder_refuses_invalid_input`, `vault::service::tests::fast::counters_and_kdf_downgrades_are_rejected`
- **FORMAT-4:** The vault service MUST authenticate every envelope byte that precedes the payload ciphertext, as laid out in [formats/vault.md](../formats/vault.md), as associated data of the payload.
  Test: `vault::service::tests::fast::authentication_does_not_reveal_failure_stage`, `golden_wire_layout_and_original_header`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-5:** When the vault service writes a snapshot, the vault service MUST use a fresh random payload nonce for that write.
  Test: `vault::service::tests::fast::identical_snapshots_use_fresh_nonces`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **FORMAT-6:** The vault service MUST store names, URLs, usernames, tags, notes, custom fields, password history, expiration times, OTP seeds, passkey material, SSH keys, and settings only inside the encrypted payload.
  Test: `golden_wire_layout_and_original_header`, `record_apply_publishes_only_encrypted_generations`, `vault::service::tests::storage::encrypted_generations_survive_injected_failures`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-7:** If a requested change would make the plaintext snapshot exceed 64 MiB, the vault service MUST reject the change and leave the vault unchanged.
  Test: `plaintext_snapshot_limit_counts_encoded_bytes`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-8:** If the vault file has an authentic but unsupported format version, the vault service MUST return an unsupported-version error and MUST NOT downgrade or rewrite the file.
  Test: `malformed_framing_and_kdf_are_rejected`
  Type: safety
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-9:** When a newer format version requires migration, the vault service MUST authenticate and validate the old snapshot, migrate it in memory, retain the previous encrypted generation, and publish the new snapshot atomically.
  Check: analysis: only format version 1 exists, so no migration can run, and `malformed_framing_and_kdf_are_rejected` shows every other version is refused; the pull request that adds version 2 replaces this line with its migration test.
  Type: safety
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **FORMAT-10:** The vault service MUST parse snapshot plaintext only after authentication succeeds.
  Test: `vault::service::tests::fast::malformed_json_is_only_reported_after_authentication`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)

## Non-goals

- Key derivation, unlock, and rekeying, which the unlock area covers.
- Atomic publication and backup recovery, which the persistence area covers.
- Hiding the vault ID, the key epoch, the wrapping slot list, or the payload length, which the envelope stores outside the ciphertext ([formats/vault.md](../formats/vault.md)).

## Related decisions

- [Encrypted vault format](../decisions/encrypted-vault-format.md)
- [Password key wrapping](../decisions/password-key-wrapping.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: FORMAT-5 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/format.md).
- 2026-12-22: the envelope property tests now cite FORMAT-1 to FORMAT-3, FORMAT-8, and FORMAT-9, which already stated the testing design's envelope round-trip and structural-rejection properties, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/format.md).
