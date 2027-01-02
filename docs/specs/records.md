---
spec: records
type: functional
sources: [the maintainer]
paths: [crates/briarcrypt-core/src/model/record.rs, crates/briarcrypt-core/src/model/data.rs, crates/briarcrypt-core/src/model/snapshot.rs, crates/briarcrypt-core/tests/record.rs, crates/briarcrypt-core/tests/snapshot.rs]
anchored: true
---

# Record model

Requirements for the secret record model shared by every kind of secret, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Every kind of secret is described one consistent way, so a user can organize and find them.
The field limits are in the [snapshot section of the vault format](../formats/vault.md#snapshot).

## Requirements

- **RECORD-1:** The vault service MUST support the record kinds password login, API key or token, secret note, OTP credential, passkey, and SSH key ([record-schema](../decisions/record-schema.md)).
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`
- **RECORD-2:** The vault service MUST store for every record a unique ID, kind, name, creation time, and last-modified time. It MUST store optional tags, a description (up to 4,096 bytes), notes, custom fields, and an expiration time.
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`, `description_notes_and_history_enforce_inclusive_bounds`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-3:** When a record is created, the vault service MUST assign it a random unique ID.
  Test: `id_generation_uses_all_sixteen_bytes_and_propagates_rng_failure`, `model::change::tests::id_collisions_and_entropy_failure_leave_the_existing_record_unchanged`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-4:** If a record has an empty name, an invalid expiration time, more than one `group:` tag or an empty `group:` tag path, custom field names that are not unique, non-empty `notes` on a `note` record, or a field longer than its documented limit, the vault service MUST reject it and leave the vault unchanged.
  Test: `rejects_invalid_common_fields_and_nested_payloads`, `description_notes_and_history_enforce_inclusive_bounds`, `timestamps_reject_invalid_dates_offsets_and_subseconds`, `vault::service::tests::storage::records::invalid_add_does_not_stage_or_publish`, `vault::service::tests::storage::invalid_records_never_publish_a_generation`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-5:** While a record has an expiration time in the past, the frontend MUST mark that record as expired.
  Test: `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-6:** The vault service MUST preserve the exact bytes of a secret value across store and retrieve.
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`, `vault::service::tests::fast::added_records_round_trip_with_canonically_equivalent_passwords`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-7:** The vault service MUST support a list of custom fields (`name`, `value`, and `secret` flag), with names unique within the record as RECORD-4 enforces, on every record, and MUST redact custom field values marked `secret`.
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`, `rejects_invalid_common_fields_and_nested_payloads`, `unix::output::tests::golden_records_project_only_allowed_fields`, `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-8:** The vault service MUST support a `notes` field of up to 64 KiB on every record, separate from `description`, and empty on `note` records, whose content lives in `body`.
  Test: `description_notes_and_history_enforce_inclusive_bounds`, `rejects_invalid_common_fields_and_nested_payloads`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-9:** The vault service MUST store a bounded `password_history` of up to 20 `{ value, changed_at }` entries, newest first, on `login` and `api_key` records. When a user edits a `login` password or `api_key` token, the vault service MUST record the previous value and timestamp in `password_history`.
  Test: `description_notes_and_history_enforce_inclusive_bounds`, `rejects_invalid_common_fields_and_nested_payloads`, `model::change::tests::history_is_not_replaceable_and_stays_ordered_when_the_clock_regresses`, `vault::service::tests::storage::records::both_credential_kinds_trim_history_and_unchanged_values_do_not_append`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`
  Why: [record-schema](../decisions/record-schema.md)
- **RECORD-10:** When a record is created, the vault service MUST assign its 16-byte ID once and MUST NOT change or reuse that ID, so that it can serve as a stable external identifier such as a KDBX entry UUID.
  Test: `model::change::tests::history_is_not_replaceable_and_stays_ordered_when_the_clock_regresses`, `model::change::tests::id_collisions_and_entropy_failure_leave_the_existing_record_unchanged`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `record_id_keeps_leading_zeroes_and_rejects_noncanonical_text`, `vault::service::tests::storage::records::persisted_crud_lookup_and_search_agree_with_a_reference_model`
  Why: [record-schema](../decisions/record-schema.md)

## Non-goals

- Adding, editing, finding, and deleting records, which the manage area covers.
- Kinds beyond the six listed; a new kind is a schema change under [record-schema](../decisions/record-schema.md).

## Related decisions

- [Snapshot and record schema](../decisions/record-schema.md)
- [Encrypted vault format](../decisions/encrypted-vault-format.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: RECORD-4 names duplicate custom field names and `notes` on a `note` record, RECORD-7 leaves the rejection to RECORD-4, and RECORD-6 and RECORD-10 name the round-trip and reference-model property tests, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/records.md).
