---
spec: import
type: functional
sources: [the maintainer]
paths: [crates/briarcrypt-core/src/import/*.rs]
anchored: false
---

# Import from other password managers

Requirements for importing credentials exported by other password managers, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user of another password manager can bring their credentials into Briarcrypt without retyping them.
Import validates the whole export in memory and writes it in one publication, or not at all.

## Requirements

- **IMPORT-1:** When a user supplies an export from 1Password, Bitwarden, LastPass, or Apple Passwords, the import adapter for that provider MUST parse it into secret records.
  Test: `import::tests::each_provider_export_parses_into_secret_records`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-2:** The import adapter MUST validate the whole export before the vault service writes any record.
  Test: `import::tests::validates_the_whole_export_before_any_write`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-3:** When validation succeeds, the vault service MUST write all imported records in one atomic publication.
  Test: `import_writes_all_records_in_one_publication`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-4:** If an export is malformed or fails validation, the import adapter MUST reject it and leave the vault unchanged.
  Test: `malformed_import_is_rejected_and_leaves_the_vault_unchanged`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-5:** When an export contains fields that Briarcrypt does not support, the import adapter MUST report the count and names of those fields and MUST NOT report their values.
  Test: `import::tests::unsupported_fields_report_names_and_counts_without_values`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-6:** The import adapter MUST read the export from a user-named file or standard input, and MUST hold plaintext only in memory.
  Test: `import_reads_a_named_file_or_stdin_into_memory`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-7:** The import adapter MUST NOT write a plaintext intermediate file.
  Test: `import_writes_no_plaintext_intermediate_file`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-8:** When an import completes, the frontend MUST tell the user to dispose of the source export securely.
  Test: `import_reminds_the_user_to_dispose_of_the_export`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-9:** If an imported record matches an existing record by kind, name, and username, the import adapter MUST report it as a possible duplicate and MUST NOT overwrite the existing record.
  Test: `import::tests::possible_duplicates_are_reported_and_never_overwrite`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-10:** If the user selects dry run, the import adapter MUST report what would be imported, and the vault service MUST NOT modify the vault.
  Test: `import_dry_run_reports_the_plan_and_leaves_the_vault_unchanged`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-11:** When an import adapter reads an archive-based export, the import adapter MUST read only the expected data entry within the documented size limits and MUST NOT write any archive entry to disk.
  Test: `import::tests::archive_exports_read_only_the_expected_entry_within_limits`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-12:** If an export contains an item kind that Briarcrypt does not support, including a passkey, the import adapter MUST report it as unsupported and MUST continue with the supported items.
  Test: `import::tests::unsupported_item_kinds_are_reported_and_skipped`
  Why: [import-adapters](../decisions/import-adapters.md)
- **IMPORT-13:** When an export from 1Password, Bitwarden, LastPass, or Apple Passwords contains custom fields, item notes, password history, login-attached OTP seeds, or SSH keys within the version 1 limits of [record-schema](../decisions/record-schema.md), the import adapter MUST map them into `custom_fields`, `notes`, `password_history`, `login.otp`, and `ssh_key` records instead of reporting them as unsupported.
  Test: `import::tests::provider_extras_map_into_record_schema_fields`

## Non-goals

- Importing passkeys, which are reported as unsupported ([passkey-scope](../decisions/passkey-scope.md)).
- Merging or replacing duplicates: a possible duplicate is reported, never resolved automatically.
- Exporting to other formats, which the proposed KDBX export covers after the MLP.
- Securely deleting the source export, which stays the user's job.

## Related decisions

- [Import adapters](../decisions/import-adapters.md)
- [Record schema](../decisions/record-schema.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)
- [Passkey scope](../decisions/passkey-scope.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: IMPORT-10 and IMPORT-11 open in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/import.md).
