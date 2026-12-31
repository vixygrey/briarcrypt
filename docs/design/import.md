---
status: planned
decisions: [import-adapters]
specs: [import]
---

# Import_Adapters

> **Target design, not built:** #18.

Each adapter implements `parse(reader) -> Result<ImportPlan, ImportError>`.
`ImportPlan` contains normalized `SecretRecord`s, a list of unsupported field names with counts, and possible duplicates.
Parsing happens fully in memory.
Only `VaultService::apply(Change::Import(plan))` writes, as a single publication.
A dry run stops after producing the plan.

## Import rules

- Adapters read from a file path or standard input.
  They parse in memory and return an `ImportPlan` (records, unsupported-field report, possible duplicates).
- Formats in the MLP: Bitwarden JSON and CSV, 1Password `.1pux` and CSV, LastPass CSV, and the Apple Passwords CSV (exported from the macOS Passwords app via File, Export All Passwords).
  Each adapter detects its format from the file content as well as the file name, and rejects anything else.
  Encrypted export formats are not supported in the MLP.
  Current provider documentation is re-checked when each adapter is written, and the adapter records the export layout it was written against.
- Passkeys: the exports above do not carry passkey private keys (Apple Passwords CSV, for example, excludes passkeys).
  The adapters report passkey items as unsupported.
  Passkey records enter the vault through the JSON add path of [Passkey_Manager](passkeys.md#passkey_manager).
- `.1pux` is a ZIP archive.
  The adapter opens it in memory, reads only the single expected data entry, enforces a compressed and an uncompressed size cap (the uncompressed cap is the 64 MiB snapshot limit of the [vault format](../formats/vault.md#snapshot)), rejects nested archives and entries with unexpected paths, and never writes entries to disk.
- CSV parsing is strict: required columns must be present, every row is checked, and a row with the wrong column count rejects the file.
- `otpauth-migration://` URIs from authenticator apps are not in the MLP.
  They are a candidate post-MLP import source.
- Mapping targets the record kinds in the [vault format](../formats/vault.md#snapshot).
  Provider items that have no matching kind (for example credit cards, identities) are reported as unsupported, with counts and field names but no values.
- Duplicate rule: same kind, name, and username.
  Duplicates are reported and not overwritten (IMPORT-9).
- `--dry-run` prints the plan.
  The real run writes one publication.
  Parse errors in any entry reject the whole import.
- After a successful import, the CLI prints a reminder to dispose of the export securely.
  Briarcrypt does not delete the source file.
- Fixtures: synthetic exports only, in `tests/fixtures/`, built from each provider's documented layout.
  Never commit a real export.
- **Provider import mapping:** the import adapters map provider custom fields into `custom_fields`, item notes on non-note records into `notes`, login and API-key value history into `password_history` (up to 20 entries), login-attached TOTP/HOTP seeds into `login.otp`, and SSH key items into `ssh_key` records instead of reporting them as unsupported.
