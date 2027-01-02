---
spec: kdbx
type: functional
sources: [KDBX 4.x]
paths: [crates/briarcrypt-core/src/kdbx/*.rs]
anchored: false
---

# KDBX export and sync target

Requirements for writing and reading a KeePass KDBX 4 file as an export and sync target, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user who needs their secrets on a phone can have Briarcrypt write and read a KeePass database file, so KeePass apps can use them without a Briarcrypt mobile app.
This area is post-MLP and not built yet, and its decision, [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md), is proposed.

## Requirements

- **KDBX-1:** When a user exports an unlocked vault to a KDBX file, the KDBX bridge MUST write a KDBX 4 file containing every record that has a mapping, and MUST NOT modify the vault.
  Test: `kdbx_export_writes_mapped_records_and_leaves_vault_unchanged`
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-2:** The KDBX bridge MUST read the export password from a non-echoing terminal prompt, standard input, or an inherited file descriptor, and MUST NOT accept it as a command-line argument.
  Test: `kdbx_export_password_never_from_argv`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-3:** The KDBX bridge MUST encrypt the KDBX file with ChaCha20 and Argon2id parameters no lower than the creation defaults of [password-key-wrapping](../decisions/password-key-wrapping.md), and MUST protect every field that Briarcrypt treats as secret.
  Test: `kdbx_export_uses_chacha20_argon2id_and_protects_secret_fields`
  Type: security
  Source: KDBX 4.x, OWASP ASVS 5.0
- **KDBX-4:** The KDBX bridge MUST write the KDBX file through an exclusively created temporary file, synchronize it, and rename it over the target, and MUST NOT write plaintext to any temporary file.
  Test: `kdbx_export_publishes_atomically_without_plaintext_temp`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-5:** When the KDBX bridge creates a KDBX file, the KDBX bridge MUST give the file owner-only access.
  Test: `kdbx_export_creates_owner_only_file`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-6:** If the target KDBX file exists and was not written by Briarcrypt for this vault, the KDBX bridge MUST refuse to replace it unless the user selects the explicit replace option.
  Test: `kdbx_export_refuses_foreign_target_without_replace`
  Type: safety
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-7:** The KDBX bridge MUST use each record ID as the UUID of its KDBX entry.
  Test: `kdbx_entry_uuid_is_record_id`
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-8:** When a record kind or field has no KDBX mapping, the KDBX bridge MUST report the count and names of the affected items and MUST NOT report their values.
  Test: `kdbx_export_reports_unmapped_items_without_values`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-9:** When an export completes, the frontend MUST state that the KDBX file is a second copy of the secrets and that deleting a record in Briarcrypt does not remove it from copies on other devices.
  Test: `kdbx_export_states_second_copy_notice`
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-10:** When a user imports changes from a KDBX file, the KDBX bridge MUST authenticate the file before reading any entry and MUST leave the vault unchanged if authentication fails.
  Test: `kdbx_import_unauthenticated_file_leaves_vault_unchanged`
  Type: security
  Source: KDBX 4.x, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-11:** When merging a KDBX file into the vault, the KDBX bridge MUST compare both sides with the KDBX base by entry UUID and take a side's change only when the other side did not change the same record. Otherwise it MUST report a conflict.
  Test: `kdbx_three_way_merge_reports_conflicting_edits`
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-12:** If no KDBX base exists for the KDBX file, the KDBX bridge MUST treat entries that differ from vault records as conflicts and MUST NOT delete any record.
  Test: `kdbx_merge_without_base_treats_differences_as_conflicts`
  Type: safety
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-13:** When a merge completes, the vault service MUST publish the result through the lock and atomic publication path of the [persistence](persistence.md) area.
  Test: `kdbx_merge_publishes_through_vault_service`
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-14:** The KDBX bridge MUST store the KDBX base encrypted under the DEK in the vault directory, and the sync engine MUST NOT transfer it.
  Test: `kdbx_base_is_encrypted_and_not_synced`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)
- **KDBX-15:** If a KDBX file contains data the KDBX bridge cannot represent, the bridge MUST report it by name and MUST NOT remove it from the KDBX file when rewriting it.
  Test: `kdbx_rewrite_preserves_and_reports_unrepresentable_data`
  Type: safety
  Why: [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md)

## Non-goals

- KDBX is not the native vault format; Briarcrypt's own format stays the primary vault.
- A Briarcrypt mobile app.

## Related decisions

- [KDBX export and sync target](../decisions/kdbx-export-and-sync-target.md)
- [Snapshot and record schema](../decisions/record-schema.md)
- [Password key wrapping](../decisions/password-key-wrapping.md)
- [Crate structure and dependencies](../decisions/crate-structure-and-dependencies.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: KDBX-5 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/kdbx.md).
