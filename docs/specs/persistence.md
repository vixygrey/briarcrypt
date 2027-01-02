---
spec: persistence
type: safety
sources: [EU Cyber Resilience Act]
paths: [crates/briarcrypt-core/src/vault/store.rs, crates/briarcrypt-core/src/fsx.rs, crates/briarcrypt-core/src/fsx/unix.rs, crates/briarcrypt-core/tests/store.rs]
anchored: true
---

# Atomic persistence and recovery

Requirements for publishing each encrypted generation of the vault atomically and recovering from the backup file, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

This area covers how the vault service publishes each new encrypted generation, so that a crash or power loss during a save never destroys the vault.
A complete earlier version can be recovered from the backup file whenever the backup file authenticates.

## Requirements

- **STORE-1:** When the vault service creates a vault directory, the vault service MUST give the directory owner-only access (mode 0700 on Unix) and MUST create the vault file, backup file, lock file, and temporary files with owner-only access (mode 0600).
  Test: `first_creation_is_private_and_cannot_replace_a_generation`, `recovery_is_explicit_preserves_diagnostics_and_rejects_stale_plans`, `stdin_creates_private_default_vault_and_never_overwrites`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-2:** If a vault directory path component or a file in the vault directory is a symbolic link or an unexpected file type, the vault service MUST refuse the operation.
  Test: `rejects_symlink_components_and_unexpected_directory_entries`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-3:** When an operation modifies the vault, the vault service MUST hold an exclusive advisory lock on `vault.lock` while it reads and authenticates the current snapshot, applies the change, and publishes the replacement.
  Test: `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`, `first_creation_is_private_and_cannot_replace_a_generation`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-4:** If the vault service cannot acquire the lock, the vault service MUST fail with a lock error and MUST NOT modify any file in the vault directory.
  Test: `first_creation_is_private_and_cannot_replace_a_generation`, `rejects_symlink_components_and_unexpected_directory_entries`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-5:** When the vault service publishes a replacement and an active vault file exists, the vault service MUST first authenticate the active file and copy its encrypted bytes to the backup file through a synchronized temporary file and rename.
  Test: `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`, `vault::service::tests::storage::refuses_to_back_up_or_overwrite_an_externally_changed_generation`, `record_apply_publishes_only_encrypted_generations`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-6:** When the vault service publishes a replacement, the vault service MUST write the new encrypted bytes to an exclusively created temporary file, synchronize it, rename it over the vault file, and synchronize the directory before reporting success.
  Test: `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`, `vault::service::tests::storage::encrypted_generations_survive_injected_failures`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-7:** If a failure occurs before the rename in STORE-6, the vault service MUST leave the previous vault file unchanged.
  Test: `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`, `vault::service::tests::storage::encrypted_generations_survive_injected_failures`, `vault::service::tests::storage::invalid_records_never_publish_a_generation`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-8:** If a synchronize, write, close, or rename call fails or returns an uncertain result, the vault service MUST report failure and MUST NOT report that the change was saved.
  Test: `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`, `vault::service::tests::storage::encrypted_generations_survive_injected_failures`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-9:** When the vault service creates the first vault file, the vault service MUST use an atomic no-replace operation, and if the platform cannot provide one, the vault service MUST fail without writing the vault file.
  Test: `first_creation_is_private_and_cannot_replace_a_generation`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-10:** If the active vault file is absent, truncated, or fails authentication at startup, the vault service MUST report the error and offer recovery from the backup file only after the backup file authenticates with the user's unlock method.
  Test: `recovery_is_explicit_preserves_diagnostics_and_rejects_stale_plans`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-11:** When a user chooses to restore the backup file, the frontend MUST warn that recent changes can be lost and old data can be replayed, and the vault service MUST preserve a copy of the failed vault file before restoring.
  Test: `recovery_is_explicit_preserves_diagnostics_and_rejects_stale_plans`, `vault::service::tests::storage::recovery_never_stages_foreign_bytes_and_preservation_failure_leaves_active`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-12:** If both the vault file and the backup file fail authentication, the vault service MUST report the failure and MUST NOT create, reset, or invent secrets.
  Test: `recovery_is_explicit_preserves_diagnostics_and_rejects_stale_plans`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-13:** The vault service MUST NOT write plaintext secrets to any temporary file.
  Test: `vault::service::tests::storage::encrypted_generations_survive_injected_failures`, `record_apply_publishes_only_encrypted_generations`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-14:** The vault service MUST NOT remove the backup file during an ordinary successful write.
  Test: `record_apply_publishes_only_encrypted_generations`, `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)
- **STORE-15:** If a publication under STORE-6 fails, or the process stops after any write, synchronize, close, or rename call during it, the vault service MUST leave a vault file or backup file that authenticates, under the credentials of the generation it holds, and holds either the previous generation or the new one.
  Test: `vault::service::tests::storage::encrypted_generations_survive_injected_failures`, `vault::service::tests::storage::every_publication_step_handles_errors_and_crashes`
  Why: [atomic-vault-updates](../decisions/atomic-vault-updates.md)

## Non-goals

- Keeping more than one earlier generation: the backup file holds only the generation before the latest write.
- Platforms without the Unix filesystem calls this area relies on; the MLP targets Linux ([linux-first](../decisions/linux-first.md)).
- The envelope and its authentication, which the format area covers.

## Related decisions

- [Atomic vault updates](../decisions/atomic-vault-updates.md)
- [Linux is the only MLP platform](../decisions/linux-first.md)
- [Encrypted vault format](../decisions/encrypted-vault-format.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: STORE-1, STORE-4, STORE-5, STORE-6, and STORE-9 open in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/persistence.md).
- 2026-12-22: STORE-15 added, and the Purpose says the backup file recovers only when it authenticates, from the testing design's correctness properties, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/persistence.md).
