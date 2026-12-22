---
status: partly-built
decisions: []
areas: []
---

# Testing and correctness properties

## Testing Strategy

### Layers

| Layer           | Tool                                                                  | Scope                                                                |
| --------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Unit            | `cargo test`                                                          | Envelope codec, record validation, OTP vectors, generator edge cases |
| Property-based  | `proptest`                                                            | The properties below, at least 100 cases each                        |
| Fault injection | `Filesystem` test implementation                                      | Every step of the publication sequence                               |
| Golden vectors  | Checked-in `.rsk` files                                               | Format stability, so a future change to version 1 fails a test       |
| Integration     | `assert_cmd` against the built binary                                 | CLI behavior, exit codes, stdout and stderr separation               |
| TUI             | `ratatui` test backend                                                | Rendering, masking, key handling                                     |
| Platform        | CI on Linux                                                           | Clipboard, locking, rename and fsync behavior                        |
| Sync            | Local bare Git repositories                                           | Tamper, rollback, and divergent edits                                |
| Benchmarks      | `criterion`                                                           | BUILD-1 to BUILD-4                                                       |
| Fuzz            | `cargo-fuzz` on `envelope::decode`, import parsers, `otpauth` parsing | Crash and allocation bugs on untrusted input                         |

Property tests use the cheap `test-kdf` policy for speed.
A small set of tests uses the production policy.
Each property test carries a comment `Feature: briarcrypt, Property N: <title>`.

### Configuration, documentation, and workflow requirements

BUILD-3, BUILD-4, BUILD-6, HYGIENE-7 to HYGIENE-14, and BUILD-14 to BUILD-17 are about documents and process.
They are checked by review and by CI smoke checks (for example, that the README links the threat model, that no MCP dependency appears in `Cargo.toml`, and that `cargo` runs with `--locked`).
They are not property-tested.

## Correctness Properties

A property is a statement that must hold for every generated input.
Each is implemented by exactly one property-based test using `proptest` with at least 100 cases.

### Property 1: Vault round trip

_For any_ Master_Password (without NUL bytes) and any canonically equivalent Unicode representation (NFC or NFD) of that password, and _for any_ valid list of Secret_Records across all six record kinds, creating a vault, adding the records, locking, and unlocking with the equivalent password returns a record list equal to the one stored, including the exact bytes of every secret value.

**Validates:** UNLOCK-1, UNLOCK-4, RECORD-1, RECORD-6, MANAGE-1, MANAGE-2

### Property 2: Envelope round trip

_For any_ valid envelope value, including `key_epoch >= 1` and any allowed number and order of wrapping slots, `decode(encode(envelope))` returns an equal envelope, and `encode` produces exactly the byte layout of [vault-format.md](../vault-format.md), with no trailing bytes.

**Validates:** FORMAT-1

### Property 3: Authenticated header, key commitment, and payload

_For any_ valid vault file and any single-byte change inside the authenticated region (including the 32-byte slot key commitment) that leaves the envelope structurally valid, and _for any_ wrong password, unlock returns `UnlockFailure` (the same value in every case), and no plaintext is parsed.

**Validates:** UNLOCK-4, UNLOCK-5, FORMAT-4, FORMAT-10

### Property 4: Structural rejection before key derivation

_For any_ byte string that is truncated, has trailing bytes, has an unsupported version, has `key_epoch == 0`, declares a length beyond the limit, or declares Argon2id parameters outside the [password-key-wrapping](../decisions/password-key-wrapping.md) bounds, and _for any_ Master_Password containing a NUL byte, the operation rejects the input before performing any key derivation or any allocation larger than the documented bound.

**Validates:** UNLOCK-12, FORMAT-2, FORMAT-3, FORMAT-8, HW-8

### Property 5: Fresh nonces on every write

_For any_ vault state, saving it twice produces two files whose payload nonces differ and whose ciphertexts differ.

**Validates:** FORMAT-5

### Property 6: Plaintext does not appear in the file

_For any_ set of records whose strings are at least 16 bytes of random content, and _for any_ Master_Password of at least 16 random bytes, no such string, and not the password, appears as a byte subsequence in `vault.rsk`, `vault.rsk.bak`, or any temporary file at any point of a save.

**Validates:** UNLOCK-6, FORMAT-6, STORE-13

### Property 7: Password change and rekey preserve content

_For any_ vault and any new Master_Password different from the old one: after `change_password` (including with increased Argon2id parameters within [password-key-wrapping](../decisions/password-key-wrapping.md) bounds), the new password unlocks the vault and returns identical records, `key_epoch` and the DEK are unchanged, the old password returns `UnlockFailure`, and the salt, key commitment, wrap nonce, and payload nonce all differ from before; after `rekey`, the new password unlocks the vault and returns identical records, `key_epoch` increases by 1, the DEK differs from before, all hardware slots are removed, and both the old password and the old DEK fail authentication.

**Validates:** UNLOCK-7, UNLOCK-10

### Property 8: Crash safety of publication

_For any_ vault state, any change, and any point at which the `Filesystem` test implementation fails or simulates a crash during publication, the directory afterward contains an active file or a backup that authenticates and equals either the previous or the new generation, and a failure before the rename leaves the active file byte-identical to the previous one.

**Validates:** STORE-5, STORE-6, STORE-7

### Property 9: Failures are never reported as success

_For any_ change and any injected write, close, sync, or rename error or uncertain result, the operation returns an error and never reports that the change was saved.

**Validates:** STORE-8

### Property 10: Store equals a reference model

_For any_ sequence of add, edit (including stale-base edits and `login` password or `api_key` token edits), delete, resolve (by exact ID, hex prefix, or case-insensitive name), and search operations, the records returned by the vault equal those of an in-memory reference model: IDs are assigned once and never reused, every stored record has the mandatory fields, a stale-base edit returns `Conflict` without changing the vault, editing a `login` password or `api_key` token prepends the prior value to `password_history` (capped at 20 entries), ambiguous name or prefix lookups return `Conflict`, and search returns exactly the records that match by NFC case-insensitive substring across the documented searchable fields.

**Validates:** RECORD-2, RECORD-3, RECORD-7, RECORD-8, RECORD-9, RECORD-10, MANAGE-1, MANAGE-2, MANAGE-3, MANAGE-4, MANAGE-5, MANAGE-6

### Property 11: Invalid records change nothing

_For any_ record with an empty name, duplicate custom field names, multiple or empty `group:` tags, non-empty `notes` on a `note` record, an invalid expiration time, or an over-limit field, the add or edit is rejected and the vault file bytes are unchanged.

**Validates:** RECORD-4, RECORD-7, RECORD-8

### Property 12: Generated passwords satisfy their request

_For any_ valid request (length within bounds, one or more classes, optional exclusions), the generated password has exactly the requested length, uses only allowed characters, includes at least one character from each selected class, and contains no excluded character.
_For any_ invalid request (length out of bounds, no classes, length below the class count), generation returns an error.

**Validates:** GEN-2, GEN-3, GEN-4, GEN-5

### Property 13: TOTP time-step behavior

_For any_ Unix time, period, and seed, `remaining_seconds` is in `1..=period`, and the code is equal for every time within one step and is computed from step index `floor(time / period)`.

**Validates:** OTP-7, OTP-8

### Property 14: `otpauth` round trip and safe rejection

_For any_ valid OTP credential, parsing the serialized `otpauth://` URI returns the same credential.
_For any_ malformed URI or Base32 seed, parsing returns an error whose text does not contain the seed.

**Validates:** OTP-5, OTP-6

### Property 15: Clipboard clears only what it copied

_For any_ sequence of external clipboard writes between a copy and its deadline, the Clipboard_Service clears the clipboard if and only if its content at the deadline equals the value Briarcrypt copied.

**Validates:** CLIP-2, CLIP-3

### Property 16: Clipboard interval validation

_For any_ duration value, the Clipboard_Service accepts it exactly when it is positive and within the documented bounds, and rejects every other value.

**Validates:** CLIP-7

### Property 17: Configuration precedence

_For any_ combination of values present in the command line, environment, Config file, and defaults, the resolved setting equals the highest-precedence value present.

**Validates:** CLI-7, CLI-10

### Property 18: Secrets are redacted

_For any_ secret value and any secret-bearing type or error, the `Debug` output, `Display` output, and rendered error text do not contain the value.

**Validates:** CLI-6, HYGIENE-4

### Property 19: JSON output round trip

_For any_ record list, the CLI's JSON output parses back into an equal list, the output carries a schema version, and it omits secret values unless explicitly requested.

**Validates:** MANAGE-8, CLI-4

### Property 20: Import is all or nothing

_For any_ export, if any entry is invalid or the export is malformed, or the run is a dry run, the vault file bytes are unchanged.
_For any_ export containing unsupported fields, the report lists their names and counts and no values.
_For any_ imported record that matches an existing record by kind, name, and username, the existing record is unchanged and the match is reported.

**Validates:** IMPORT-2, IMPORT-4, IMPORT-5, IMPORT-9, IMPORT-10

### Property 21: Sync authenticates first and never picks a winner

_For any_ remote byte string at the local `key_epoch` that fails authentication under the local DEK, or has a lower `key_epoch`, the local vault is unchanged.
_For any_ pair of divergent histories, the Sync_Engine reports a conflict and both sides remain recoverable, except when an OTP credential differs only in its HOTP counter, which merges to `max(local, remote)`.
_For any_ divergent histories in which only one side changed the wrapping slot list, the merged vault carries that side's slot list and records a slot-change notice when the remote list was taken.

**Validates:** SYNC-4, SYNC-5, SYNC-6, SYNC-7, SYNC-10, SYNC-13, SYNC-14

### Property 22: The password slot is never removed

_For any_ sequence of hardware enrollments and removals on a vault, removing the password slot is always refused, at least one unlock method always remains, and the DEK and format version are unchanged after every step.

**Validates:** HW-1, HW-4, HW-7

### Property 23: Passphrases satisfy their request

_For any_ valid word count and separator, the output equals the independently selected list words joined with that separator verbatim, including separators that also occur within words.
_For any_ out-of-bounds word count, generation returns an error.

**Validates:** GEN-7, GEN-8

### Properties not used

Requirements about UI rendering and masking (TUI-1 to TUI-7), CLI structure (CLI-1, CLI-2, CLI-3, CLI-5), documentation (HYGIENE-7 to HYGIENE-14), and process (BUILD-13 to BUILD-17) are covered by example, smoke, and review tests, because their behavior does not vary meaningfully with generated input.
