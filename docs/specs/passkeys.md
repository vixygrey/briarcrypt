---
spec: passkeys
type: functional
sources: [W3C WebAuthn Level 3]
paths: [crates/briarcrypt-core/src/passkey.rs]
anchored: false
---

# Passkeys

Requirements for storing and managing passkey records, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user keeps passkey credentials in the vault with their other secrets, so they manage them in one place.

## Requirements

- **PASSKEY-1:** The passkey manager MUST store a passkey's relying party ID, user handle, credential ID, display name, and private key material inside the encrypted snapshot.
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`
  Type: security
  Source: W3C WebAuthn Level 3, OWASP ASVS 5.0
  Why: [passkey-scope](../decisions/passkey-scope.md)
- **PASSKEY-2:** When a user lists passkeys, the passkey manager MUST show the relying party ID, display name, and creation time.
  Test: `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`
  Why: [passkey-scope](../decisions/passkey-scope.md)
- **PASSKEY-3:** The passkey manager MUST NOT display private key material in any frontend or log.
  Test: `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `unix::output::tests::golden_records_project_only_allowed_fields`, `passkey::tests::private_key_material_never_reaches_a_frontend_or_log`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [passkey-scope](../decisions/passkey-scope.md)
- **PASSKEY-4:** When a user deletes a passkey, the passkey manager MUST remove it from the active snapshot by atomic publication.
  Test: `passkey::tests::deleting_a_passkey_publishes_a_snapshot_without_it`
  Why: [passkey-scope](../decisions/passkey-scope.md)
- **PASSKEY-5:** If a passkey record is incomplete or malformed, the passkey manager MUST reject it and leave the vault unchanged.
  Test: `rejects_invalid_common_fields_and_nested_payloads`, `passkey::tests::malformed_passkeys_are_rejected_and_leave_the_vault_unchanged`
  Why: [passkey-scope](../decisions/passkey-scope.md)
- **PASSKEY-6:** When a user adds a passkey record from a structured document on a file or standard input, the passkey manager MUST validate it and store it by atomic publication.
  Test: `add_passkey_from_json_validates_and_publishes`
  Why: [passkey-scope](../decisions/passkey-scope.md)

## Non-goals

- Acting as a FIDO2 authenticator or signing with a passkey; that comes after the MLP and needs its own decision record.
- Importing passkeys from provider exports that do not carry the private key.

## Related decisions

- [Passkey scope](../decisions/passkey-scope.md)
- [Snapshot and record schema](../decisions/record-schema.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)

## History

- 2026-12-18: first recorded (#136).
