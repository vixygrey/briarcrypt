# Import adapters

Status: Accepted Date: 2026-12-10 Issue: [#18](https://github.com/vixygrey/briarcrypt/issues/18) Requirements: 13

## Context

Users move to Briarcrypt from 1Password, Bitwarden, LastPass, and Apple Passwords.
Exports are plaintext files, which are a hazard in themselves.
Requirement 13 asks for all-or-nothing import, no intermediate plaintext files, a report of unsupported fields without values, duplicate reporting, and a dry run.

## Options considered

1. **One adapter per provider, each parsing that provider's richest format.**
   Best fidelity.
2. **One generic CSV importer with column mapping.**
   Less code, lower fidelity, more user work, and more mistakes.
3. **Read the providers' command-line tools directly.**
   Adds dependencies on other tools and credentials.

## Decision

Use option 1.

- Adapters read from a file path or standard input.
  They parse in memory and return an `ImportPlan` (records, unsupported-field report, possible duplicates).
- Formats in the MLP: Bitwarden JSON and CSV, 1Password `.1pux` and CSV, LastPass CSV, and the Apple Passwords CSV (exported from the macOS Passwords app via File, Export All Passwords).
  Each adapter detects its format from the file content as well as the file name, and rejects anything else.
  Encrypted export formats are not supported in the MLP.
  Current provider documentation is re-checked when each adapter is written, and the adapter records the export layout it was written against.
- Passkeys: the exports above do not carry passkey private keys (Apple Passwords CSV, for example, excludes passkeys).
  The adapters report passkey items as unsupported.
  Passkey records enter the vault through the JSON add path of ADR 0011.
- `.1pux` is a ZIP archive.
  The adapter opens it in memory, reads only the single expected data entry, enforces a compressed and an uncompressed size cap (the uncompressed cap is the 64 MiB snapshot limit of ADR 0001), rejects nested archives and entries with unexpected paths, and never writes entries to disk.
- CSV parsing is strict: required columns must be present, every row is checked, and a row with the wrong column count rejects the file.
- `otpauth-migration://` URIs from authenticator apps are not in the MLP.
  They are a candidate post-MLP import source.
- Mapping targets the record kinds in ADR 0005.
  Provider items that have no matching kind (for example credit cards, identities) are reported as unsupported, with counts and field names but no values.
- Duplicate rule: same kind, name, and username.
  Duplicates are reported and not overwritten (Requirement 13.9).
- `--dry-run` prints the plan.
  The real run writes one publication.
  Parse errors in any entry reject the whole import.
- After a successful import, the CLI prints a reminder to dispose of the export securely.
  Briarcrypt does not delete the source file.
- Fixtures: synthetic exports only, in `tests/fixtures/`, built from each provider's documented layout.
  Never commit a real export.

## Consequences

Each provider needs a fixture set and a maintenance owner, because export formats change.
Adapter parsers are fuzzed because their input is untrusted.

## Verification

Property 20.
Fixture tests per provider.
Fuzz targets per parser.
