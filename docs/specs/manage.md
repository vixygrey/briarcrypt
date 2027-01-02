---
spec: manage
type: functional
sources: [the maintainer]
paths: [crates/briarcrypt-core/src/model/change.rs, crates/briarcrypt-core/src/model/lookup.rs]
anchored: false
---

# Managing and searching secrets

Requirements for adding, viewing, editing, deleting, and searching records, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user can add, view, edit, delete, and find secrets, to manage their credentials day to day.

## Requirements

- **MANAGE-1:** When a user adds a valid record, the vault service MUST persist it by atomic publication and return its ID.
  Test: `add_authenticates_then_publishes_and_prints_only_id`, `record_apply_publishes_only_encrypted_generations`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **MANAGE-2:** When a user requests a record, the vault service MUST prefer a matching exact 32-character hex ID, and otherwise MUST consider the union of hex ID prefix matches (at least four characters) and case-insensitive name matches. It MUST return the record on a unique match, or an ambiguous-match conflict listing all matching IDs, kinds, names, and modification times without secret values if more than one record matches.
  Test: `model::lookup::tests::exact_ids_win_and_prefix_candidates_include_names`, `model::lookup::tests::a_nonexact_selector_resolves_only_a_unique_union_match`, `model::lookup::tests::resolves_canonical_and_expanding_name_folds`, `vault::service::tests::storage::records::persisted_crud_lookup_and_search_agree_with_a_reference_model`
  Why: [interface-conventions](../decisions/interface-conventions.md)
- **MANAGE-3:** When a user edits a record, the vault service MUST verify under the lock that the record matches the caller's base version, returning a conflict error without modifying the vault if another writer changed it. It MUST append the previous secret to `password_history` when a `login` password or `api_key` token changes, persist the change, and update the last-modified time.
  Test: `vault::service::tests::storage::records::same_second_edit_rejects_a_stale_delete_without_writing`, `vault::service::tests::storage::records::both_credential_kinds_trim_history_and_unchanged_values_do_not_append`, `model::change::tests::history_is_not_replaceable_and_stays_ordered_when_the_clock_regresses`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `vault::service::tests::storage::records::persisted_crud_lookup_and_search_agree_with_a_reference_model`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **MANAGE-4:** When a user deletes a record, the vault service MUST remove it from the active snapshot, and the frontend MUST state that earlier generations in the backup file and Git history can still contain it.
  Test: `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `record_apply_publishes_only_encrypted_generations`
  Why: [git-sync](../decisions/git-sync.md)
- **MANAGE-5:** If a requested record selector matches no record, the vault service MUST return a not-found error and MUST NOT modify the vault.
  Test: `model::lookup::tests::exact_ids_win_and_prefix_candidates_include_names`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `vault::service::tests::storage::records::persisted_crud_lookup_and_search_agree_with_a_reference_model`
  Why: [interface-conventions](../decisions/interface-conventions.md)
- **MANAGE-6:** When a user searches with a query, the vault service MUST return the records that match by case-insensitive substring comparison, after Unicode NFC normalization, across name, tags, description, notes, custom field names, login username and URLs, API key service, OTP issuer and account, passkey relying party ID and display name, or SSH key fingerprint, by decrypting in memory.
  Test: `model::lookup::tests::searches_folded_substrings_and_embedded_otp_but_not_payloads`, `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `vault::service::tests::storage::records::persisted_crud_lookup_and_search_agree_with_a_reference_model`
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **MANAGE-7:** The vault service MUST NOT store a plaintext search index on disk.
  Test: `record_apply_publishes_only_encrypted_generations`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [encrypted-vault-format](../decisions/encrypted-vault-format.md)
- **MANAGE-8:** When a frontend lists or searches records, the frontend MUST omit secret values unless the user explicitly requests them.
  Test: `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `unix::output::tests::golden_records_project_only_allowed_fields`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [record-schema](../decisions/record-schema.md)

## Non-goals

- The record fields, kinds, and limits themselves, which the records area covers.
- Removing a deleted record from the backup file or Git history; the frontend warns instead.

## Related decisions

- [Atomic vault updates](../decisions/atomic-vault-updates.md)
- [Snapshot and record schema](../decisions/record-schema.md)
- [Git sync](../decisions/git-sync.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: MANAGE-2, MANAGE-3, MANAGE-5, and MANAGE-6 name the reference-model property test, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/manage.md).
