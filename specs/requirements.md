# Requirements Document

## Introduction

Ruskey is a local-first Rust CLI and TUI for managing passwords, API keys, secret notes, one-time codes, and passkeys. This document states what Ruskey must do, in testable form. [Vision](vision.md) explains why. [Design](design.md) explains how. [Tasks](tasks.md) sequences the work. [ADRs](adr/README.md) record the decisions the design depends on.

Each requirement has a number. Each acceptance criterion has a number of the form `N.M`. Design sections, tests, ADRs, and GitHub Issues cite criteria by that number. Do not renumber a criterion once another document cites it. Append new criteria, and retire obsolete ones by marking them _Withdrawn_ instead of deleting them.

Every MLP architecture decision is settled in an Accepted ADR in `specs/adr/`. Only post-MLP [ADR 0014](adr/0014-unlock-agent.md) (Requirement 21) and [ADR 0016](adr/0016-kdbx-export-and-sync-target.md) (Requirement 22) remain Proposed until after the beta release.

Scope for the first release (the minimum lovable product, MLP) is defined in the [vision](vision.md#minimum-lovable-product). Requirements marked _(post-MLP)_ are recorded so that the design does not preclude them.

## Glossary

- **Ruskey**: The application as a whole: the CLI, the TUI, and the Core library.
- **Core**: The Rust library that implements vault operations, cryptography, record models, and import normalization. It has no dependency on terminal presentation.
- **Vault_Service**: The Core component that creates, unlocks, reads, modifies, and persists a Vault.
- **Vault**: The set of Secret_Records and the keys that protect them, stored in a Vault_Directory.
- **Vault_Directory**: The user-selected local directory holding `vault.rsk`, `vault.rsk.bak`, and `vault.lock`.
- **Vault_File**: The file `vault.rsk`, the active encrypted Snapshot in the binary envelope of [ADR 0001](adr/0001-encrypted-vault-format.md).
- **Backup_File**: The file `vault.rsk.bak`, the previous authenticated generation of the Vault_File.
- **Snapshot**: One complete encrypted copy of the Vault contents, rewritten in full on each change.
- **Secret_Record**: One stored item: a password login, API key or token, secret note, OTP credential, passkey, or SSH key.
- **Master_Password**: The password a user types to unlock a Vault. It is normalized to Unicode NFC before key derivation and is never persisted.
- **DEK**: The random 32-byte data-encryption key that encrypts the Snapshot for a given `key_epoch`.
- **KEK**: The key material derived from the Master_Password with Argon2id (or from a Hardware_Credential's `hmac-secret`), from which HKDF-SHA256 derives a 32-byte slot wrapping key and a 32-byte slot key commitment.
- **Wrapping_Slot**: One stored, authenticated wrapping of the DEK and its 32-byte key commitment under one unlock method. Every Vault has exactly one password slot and up to seven hardware slots ([ADR 0010](adr/0010-hardware-unlock.md)).
- **Unlock_Failure**: The single error returned for a wrong Master_Password, a slot key-commitment mismatch, corrupted wrapping metadata, or failed payload authentication.
- **Frontend**: Either the CLI or the TUI.
- **CLI**: The non-interactive, scriptable command-line interface.
- **TUI**: The interactive, keyboard-driven terminal user interface.
- **Clipboard_Service**: The shared Core component that copies a value to the system clipboard and clears it.
- **Password_Generator**: The Core component that generates random passwords.
- **OTP_Engine**: The Core component that computes HOTP and TOTP codes.
- **Passkey_Manager**: The Core component that stores and manages passkey credential records.
- **Hardware_Credential**: A hardware security key, such as a YubiKey, used as an unlock method.
- **Import_Adapter**: A component that parses one provider's export into Secret_Records.
- **Sync_Engine**: The optional component that exchanges the Vault_File with a Git remote.
- **Unlock_Agent**: The optional per-user background process, specified in [ADR 0014](adr/0014-unlock-agent.md), that holds a Vault's DEK for a limited time and performs operations for the CLI.
- **KDBX_File**: A KeePass database file in KDBX format version 4 ([ADR 0016](adr/0016-kdbx-export-and-sync-target.md)).
- **KDBX_Bridge**: The post-MLP Core component that writes Secret_Records to a KDBX_File and reads changes back from it.
- **Export_Password**: The password that protects a KDBX_File. It is never persisted by Ruskey.
- **KDBX_Base**: A local encrypted record of the Vault state at the last successful export or import for one KDBX_File, used as the common ancestor in a merge.
- **Config**: The non-secret user configuration (vault path, clipboard interval, auto-lock timeout).
- **Project**: The Ruskey repository, including source, tests, documentation, and CI.

## Requirements

### Requirement 1: Vault creation and password unlock

**User Story:** As a user, I want to create a vault protected by a master password and unlock it later, so that my secrets are confidential at rest.

#### Acceptance Criteria

1. WHEN a user requests vault creation with a Vault_Directory and a Master_Password, THE Vault_Service SHALL create a Vault_File containing an empty Snapshot encrypted under a newly generated DEK.
2. WHEN a vault is created, THE Vault_Service SHALL generate the DEK, vault ID, Argon2id salt, and every nonce from the operating system's cryptographic random number generator.
3. IF a Vault_File already exists at the target path, THEN THE Vault_Service SHALL refuse creation and leave the existing file unchanged.
4. WHEN a user supplies a Master_Password for an existing Vault, THE Vault_Service SHALL normalize the Master_Password to Unicode NFC, derive the slot key commitment and wrapping key, verify the key commitment in constant time, authenticate the wrapped DEK, and authenticate the Snapshot before exposing any Secret_Record.
5. IF the Master_Password is wrong, the slot key commitment does not match, the wrapping metadata is corrupted, or the Snapshot fails authentication, THEN THE Vault_Service SHALL return the same Unlock_Failure for all four cases.
6. THE Vault_Service SHALL NOT persist the Master_Password, the KEK, or the DEK in plaintext.
7. WHEN a user changes the Master_Password (`passwd`) after a successful unlock, THE Vault_Service SHALL derive a new slot wrapping key and key commitment from a new salt (applying any requested Argon2id parameter increase within the ADR 0002 bounds), wrap the same DEK under a fresh nonce, re-encrypt the Snapshot under a fresh nonce without changing `key_epoch`, and publish the result atomically.
8. WHEN a vault is created, THE CLI SHALL warn that losing the Master_Password makes the Vault unrecoverable.
9. THE Vault_Service SHALL provide no recovery path that bypasses the Master_Password in version 1.
10. WHEN a user requests a vault rekey (`rekey`) after authenticating with the current Master_Password, THE Vault_Service SHALL generate a new DEK from the operating system's cryptographic random number generator, increment `key_epoch` by one, derive a new password Wrapping_Slot (applying any requested Argon2id parameter increase within the ADR 0002 bounds), remove all hardware Wrapping_Slots, re-encrypt the Snapshot under the new DEK, and publish the new Vault_File and Backup_File atomically ([ADR 0015](adr/0015-vault-rekeying.md)).
11. WHEN a user creates a vault, changes the Master_Password, or rekeys the vault with a Master_Password that the offline strength estimator scores below the threshold in ADR 0002, THE CLI SHALL warn the user and SHALL require explicit confirmation interactively or `--allow-weak-password` non-interactively.
12. IF a Master_Password contains a NUL byte (`\0`), THEN THE Vault_Service SHALL reject it before key derivation.

### Requirement 2: Vault format integrity

**User Story:** As a user, I want the vault file to reveal almost nothing and to reject tampering, so that a stolen or modified file does not expose or corrupt my secrets.

#### Acceptance Criteria

1. THE Vault_Service SHALL write and read the version 1 envelope exactly as specified in ADR 0001 as amended by ADR 0010 and ADR 0015, including `key_epoch` and per-slot key commitments, with no trailing bytes.
2. IF a Vault_File has a truncated field, a trailing byte, an unexpected format version, a `key_epoch` of zero, or a length beyond the documented limit, THEN THE Vault_Service SHALL reject it before allocating payload memory or deriving a key.
3. IF the stored Argon2id parameters fall outside the bounds in ADR 0002, THEN THE Vault_Service SHALL reject the Vault_File before key derivation and SHALL NOT lower the stored parameters.
4. THE Vault_Service SHALL authenticate every envelope byte that precedes the payload ciphertext as associated data of the payload.
5. WHEN the Vault_Service writes a Snapshot, THE Vault_Service SHALL use a fresh random payload nonce for that write.
6. THE Vault_Service SHALL store names, URLs, usernames, tags, notes, custom fields, password history, expiration times, OTP seeds, passkey material, SSH keys, and settings only inside the encrypted payload.
7. IF a requested change would make the plaintext Snapshot exceed 64 MiB, THEN THE Vault_Service SHALL reject the change and leave the Vault unchanged.
8. IF the Vault_File has an authentic but unsupported format version, THEN THE Vault_Service SHALL return an unsupported-version error and SHALL NOT downgrade or rewrite the file.
9. WHEN a newer format version requires migration, THE Vault_Service SHALL authenticate and validate the old Snapshot, migrate it in memory, retain the previous encrypted generation, and publish the new Snapshot atomically.
10. THE Vault_Service SHALL parse Snapshot plaintext only after authentication succeeds.

### Requirement 3: Atomic persistence and recovery

**User Story:** As a user, I want a crash or power loss during a save never to destroy my vault, so that I can always recover a complete earlier version.

#### Acceptance Criteria

1. WHEN the Vault_Service creates a Vault_Directory, THE Vault_Service SHALL give it owner-only access (mode 0700 on Unix) and SHALL create the Vault_File, Backup_File, lock file, and temporary files with owner-only access (mode 0600).
2. IF a Vault_Directory path component or Vault_Directory file is a symbolic link or an unexpected file type, THEN THE Vault_Service SHALL refuse the operation.
3. WHEN an operation modifies the Vault, THE Vault_Service SHALL hold an exclusive advisory lock on `vault.lock` while it reads and authenticates the current Snapshot, applies the change, and publishes the replacement.
4. IF the Vault_Service cannot acquire the lock, THEN THE Vault_Service SHALL fail with a lock error and SHALL NOT modify any Vault_Directory file.
5. WHEN the Vault_Service publishes a replacement and an active Vault_File exists, THE Vault_Service SHALL first authenticate the active file and copy its encrypted bytes to the Backup_File through a synchronized temporary file and rename.
6. WHEN the Vault_Service publishes a replacement, THE Vault_Service SHALL write the new encrypted bytes to an exclusively created temporary file, synchronize it, rename it over the Vault_File, and synchronize the directory before reporting success.
7. IF a failure occurs before the rename in criterion 3.6, THEN THE Vault_Service SHALL leave the previous Vault_File unchanged.
8. IF a synchronize, write, close, or rename call fails or returns an uncertain result, THEN THE Vault_Service SHALL report failure and SHALL NOT report that the change was saved.
9. WHEN the Vault_Service creates the first Vault_File, THE Vault_Service SHALL use an atomic no-replace operation, and IF the platform cannot provide one, THEN THE Vault_Service SHALL fail without writing the Vault_File.
10. IF the active Vault_File is absent, truncated, or fails authentication at startup, THEN THE Vault_Service SHALL report the error and offer recovery from the Backup_File only after the Backup_File authenticates with the user's unlock method.
11. WHEN a user chooses to restore the Backup_File, THE Frontend SHALL warn that recent changes can be lost and old data can be replayed, and THE Vault_Service SHALL preserve a copy of the failed Vault_File before restoring.
12. IF both the Vault_File and the Backup_File fail authentication, THEN THE Vault_Service SHALL report the failure and SHALL NOT create, reset, or invent secrets.
13. THE Vault_Service SHALL NOT write plaintext secrets to any temporary file.
14. THE Vault_Service SHALL NOT remove the Backup_File during an ordinary successful write.

### Requirement 4: Secret record model

**User Story:** As a user, I want one consistent way to describe every kind of secret, so that I can organize and find them.

#### Acceptance Criteria

1. THE Vault_Service SHALL support the Secret_Record kinds password login, API key or token, secret note, OTP credential, passkey, and SSH key ([ADR 0005](adr/0005-record-schema.md)).
2. THE Vault_Service SHALL store for every Secret_Record a unique ID, kind, name, creation time, and last-modified time, and SHALL store optional tags, a description (up to 4,096 bytes), notes, custom fields, and an expiration time.
3. WHEN a Secret_Record is created, THE Vault_Service SHALL assign it a random unique ID.
4. IF a Secret_Record has an empty name, an invalid expiration time, more than one `group:` tag or an empty `group:` tag path, or a field longer than its documented limit, THEN THE Vault_Service SHALL reject it and leave the Vault unchanged.
5. WHILE a Secret_Record has an expiration time in the past, THE Frontend SHALL mark that record as expired.
6. THE Vault_Service SHALL preserve the exact bytes of a secret value across store and retrieve.
7. THE Vault_Service SHALL support a list of custom fields (`name`, `value`, and `secret` flag) on every Secret_Record, SHALL reject a Secret_Record whose custom field names are not unique within that record, and SHALL redact custom field values marked `secret`.
8. THE Vault_Service SHALL support a `notes` field of up to 64 KiB on every Secret_Record, separate from `description` (and empty on `note` records, whose content lives in `body`).
9. THE Vault_Service SHALL store a bounded `password_history` of up to 20 `{ value, changed_at }` entries (newest first) on `login` and `api_key` records, and WHEN a user edits a `login` password or `api_key` token, THE Vault_Service SHALL record the previous value and timestamp in `password_history`.
10. WHEN a Secret_Record is created, THE Vault_Service SHALL assign its 16-byte ID once and SHALL NOT change or reuse that ID, so that it can serve as a stable external identifier such as a KDBX entry UUID.

### Requirement 5: Secret management and search

**User Story:** As a user, I want to add, view, edit, delete, and find secrets, so that I can manage my credentials day to day.

#### Acceptance Criteria

1. WHEN a user adds a valid Secret_Record, THE Vault_Service SHALL persist it by atomic publication and return its ID.
2. WHEN a user requests a Secret_Record by exact 32-character hex ID, unambiguous hex ID prefix of at least four characters, or case-insensitive name, THE Vault_Service SHALL return its full contents, and IF a name or ID prefix matches more than one Secret_Record, THEN THE Vault_Service SHALL return an ambiguous-match conflict error listing the matching IDs, kinds, names, and modification times without secret values.
3. WHEN a user edits a Secret_Record, THE Vault_Service SHALL verify under the lock that the record matches the caller's base version (returning a conflict error without modifying the Vault if another writer changed it), append the previous secret to `password_history` when a `login` password or `api_key` token changes, persist the change, and update the last-modified time.
4. WHEN a user deletes a Secret_Record, THE Vault_Service SHALL remove it from the active Snapshot and THE Frontend SHALL state that earlier generations in the Backup_File and Git history can still contain it.
5. IF a requested Secret_Record selector matches no record, THEN THE Vault_Service SHALL return a not-found error and SHALL NOT modify the Vault.
6. WHEN a user searches with a query, THE Vault_Service SHALL return the Secret_Records that match by case-insensitive substring comparison (after Unicode NFC normalization) across name, tags, description, notes, custom field names, login username and URLs, API key service, OTP issuer and account, passkey relying party ID and display name, or SSH key fingerprint, by decrypting in memory.
7. THE Vault_Service SHALL NOT store a plaintext search index on disk.
8. WHEN a Frontend lists or searches Secret_Records, THE Frontend SHALL omit secret values unless the user explicitly requests them.

### Requirement 6: Password generation

**User Story:** As a user, I want strong random passwords generated for me, so that I do not reuse or invent weak ones.

#### Acceptance Criteria

1. WHEN a user requests a generated password, THE Password_Generator SHALL produce it from the operating system's cryptographic random number generator without modulo bias.
2. WHEN a user selects a length and one or more character classes, THE Password_Generator SHALL produce a password of exactly that length using only the selected classes.
3. WHEN a user selects more than one character class, THE Password_Generator SHALL include at least one character from each selected class.
4. IF the requested length is outside the bounds set by [ADR 0008](adr/0008-password-generation.md), or no character class is selected, or the length is shorter than the number of selected classes, THEN THE Password_Generator SHALL reject the request with an error.
5. WHERE the user selects excluded characters, THE Password_Generator SHALL NOT include them in the output.
6. THE Password_Generator SHALL NOT write a generated password or passphrase to any log.
7. WHEN a user requests a passphrase of N words, THE Password_Generator SHALL produce N words, each chosen uniformly and independently from the embedded word list, joined by the selected separator.
8. IF the requested word count is outside the bounds set by [ADR 0008](adr/0008-password-generation.md), THEN THE Password_Generator SHALL reject the request with an error.
9. WHEN a user requests an explanation, THE Password_Generator SHALL report the entropy in bits computed from the alphabet size and length, or from the word-list size and word count.

### Requirement 7: Scriptable CLI

**User Story:** As a developer or administrator, I want a CLI that works in scripts, so that I can use secrets safely in automation.

#### Acceptance Criteria

1. THE CLI SHALL provide commands to create a vault, add, get, list, search, edit, and delete Secret_Records, run a child process with secret environment variables (`exec`), generate a password, change the Master_Password, rekey the Vault (`rekey`), and recover from the Backup_File.
2. THE CLI SHALL read the Master_Password and secret values from a non-echoing terminal prompt, from standard input, or from an inherited file descriptor, SHALL NOT accept them as command-line arguments, and SHALL reject with a usage error any invocation that assigns more than one input to standard input.
3. WHEN a user requests a raw secret value with `get`, THE CLI SHALL refuse if standard output is a terminal unless `--reveal` is passed, and WHEN standard output is not a terminal or `--reveal` is passed, THE CLI SHALL write only that value to standard output and SHALL write diagnostics to standard error.
4. WHERE the user selects JSON output, THE CLI SHALL write a documented, versioned JSON document to standard output, and WHEN multiple record selectors are supplied to `get --json`, THE CLI SHALL unlock once and return all requested records in that document.
5. THE CLI SHALL exit with zero on success and with a distinct nonzero code for each of: usage error, Unlock_Failure, not found, lock contention, conflict, and input or output error.
6. IF a command fails, THEN THE CLI SHALL write an error message that contains no secret value, Master_Password, or key material.
7. WHEN a user supplies no vault path, THE CLI SHALL resolve the Vault_Directory by the precedence in Requirement 18.
8. THE CLI SHALL provide shell completions and a manual page generated statically from the command definitions, and shell completions SHALL NOT unlock the Vault or complete record names, tags, or IDs.
9. WHEN a user runs `exec` with one or more environment-variable mappings and a command, THE CLI SHALL unlock the Vault once, resolve the requested fields, spawn the child process directly with those environment variables set only for that child, zeroize its own secret buffers before waiting, and exit with the child's status.

### Requirement 8: Interactive TUI

**User Story:** As a user, I want a fast keyboard-driven interface, so that I can browse and edit secrets without leaving the terminal.

#### Acceptance Criteria

1. WHEN the TUI starts, THE TUI SHALL prompt for unlock and, on success, show the Secret_Record list.
2. WHILE the Vault is unlocked, THE TUI SHALL support keyboard-only browsing, searching, viewing, adding, editing, deleting, and copying of Secret_Records.
3. WHILE the TUI displays a Secret_Record, THE TUI SHALL mask secret values until the user explicitly reveals them.
4. WHEN the user quits or the idle time exceeds the auto-lock timeout, THE TUI SHALL discard the unlocked keys and plaintext and clear the screen.
5. WHEN the TUI exits normally or through a panic, THE TUI SHALL restore the terminal to its prior mode.
6. THE TUI SHALL perform every Vault change through the same Vault_Service operations as the CLI.
7. WHEN the terminal is resized, THE TUI SHALL redraw without losing unsaved input.

### Requirement 9: Clipboard

**User Story:** As a user, I want to copy a secret and have it cleared automatically, so that it does not linger on the clipboard.

#### Acceptance Criteria

1. WHEN a user copies a secret value, THE Clipboard_Service SHALL place it on the system clipboard and schedule clearing after the configured interval, which defaults to 45 seconds.
2. WHEN the clearing deadline arrives, THE Clipboard_Service SHALL clear the clipboard only if it still contains the value Ruskey copied.
3. IF the clipboard contains a different value at the deadline, THEN THE Clipboard_Service SHALL leave it unchanged.
4. WHEN a CLI copy command returns before the deadline, THE Clipboard_Service SHALL still clear the clipboard at the deadline through a detached watcher (holding only a hash on macOS, or serving the selection from a zeroizing buffer on Linux X11 and Wayland until ownership changes or the deadline arrives), or THE CLI SHALL tell the user that it cannot ([ADR 0007](adr/0007-clipboard-clearing.md)).
5. WHEN a Frontend copies a value, THE Frontend SHALL show the clearing deadline and state that clipboard history managers can retain the value.
6. IF the platform clipboard is unavailable or the copy fails, THEN THE Clipboard_Service SHALL return an error and SHALL NOT print the secret as a fallback.
7. IF the configured interval is not a positive duration within the bounds in [ADR 0006](adr/0006-cli-input-sessions-and-config.md) (5 to 600 seconds), THEN THE Clipboard_Service SHALL reject the Config value.
8. THE Clipboard_Service SHALL be the only component that writes secret values to the clipboard, and both Frontends SHALL use it.
9. IF clearing cannot be guaranteed and the CLI is running non-interactively without the explicit allow-no-clear option, THEN THE CLI SHALL refuse to copy the value.

### Requirement 10: OTP and TOTP

**User Story:** As a user, I want to store one-time-password seeds and generate codes, so that I can replace a separate authenticator app.

#### Acceptance Criteria

1. THE OTP_Engine SHALL store the seed, algorithm, digit count, and period or counter of an OTP credential inside the encrypted Snapshot, either as a standalone `otp` record or embedded on a `login` record.
2. WHEN a user requests a TOTP code, THE OTP_Engine SHALL compute it as specified by RFC 6238 and produce the published test vectors for SHA-1, SHA-256, and SHA-512.
3. WHEN a user requests an HOTP code, THE OTP_Engine SHALL compute it as specified by RFC 4226 and produce the published test vectors.
4. WHEN the OTP_Engine generates an HOTP code, THE OTP_Engine SHALL persist the incremented counter before it displays the code.
5. WHEN a user adds an `otpauth://` URI, THE OTP_Engine SHALL parse and validate it into an OTP credential.
6. IF an `otpauth://` URI or Base32 seed is malformed, THEN THE OTP_Engine SHALL reject it with an error that does not contain the seed.
7. WHEN a Frontend displays a TOTP code, THE Frontend SHALL show the remaining seconds in the current time step.
8. WHEN the current time crosses a time-step boundary, THE OTP_Engine SHALL return the code for the new step.
9. WHERE a `login` Secret_Record carries an embedded OTP credential, THE OTP_Engine and Frontends SHALL apply every criterion of Requirement 10 to that embedded credential.

### Requirement 11: Passkeys

**User Story:** As a user, I want to keep my passkey credentials with my other secrets, so that I can manage them in one place.

Scope note: this requirement covers storing and managing passkey records ([ADR 0011](adr/0011-passkey-scope.md)). Acting as a FIDO2 authenticator is planned after the MLP and needs its own ADR.

#### Acceptance Criteria

1. THE Passkey_Manager SHALL store a passkey's relying party ID, user handle, credential ID, display name, and private key material inside the encrypted Snapshot.
2. WHEN a user lists passkeys, THE Passkey_Manager SHALL show relying party ID, display name, and creation time.
3. THE Passkey_Manager SHALL NOT display private key material in any Frontend or log.
4. WHEN a user deletes a passkey, THE Passkey_Manager SHALL remove it from the active Snapshot by atomic publication.
5. IF a passkey record is incomplete or malformed, THEN THE Passkey_Manager SHALL reject it and leave the Vault unchanged.
6. WHEN a user adds a passkey record from a structured document on a file or standard input, THE Passkey_Manager SHALL validate it and store it by atomic publication.

### Requirement 12: Hardware credential unlock

**User Story:** As a user, I want to unlock with a hardware key, so that I have a second option that does not depend on typing a password.

Scope note: [ADR 0010](adr/0010-hardware-unlock.md) defines the multi-slot envelope in format version 1 and the FIDO2 `hmac-secret` slot. Details of the hardware slot that depend on real devices are confirmed by a prototype before implementation.

#### Acceptance Criteria

1. WHERE a Hardware_Credential is enrolled, THE Vault_Service SHALL store a Wrapping_Slot that wraps the same DEK under a key bound to that Hardware_Credential.
2. WHEN a user enrolls a Hardware_Credential, THE Vault_Service SHALL require a successful unlock first.
3. WHEN a user unlocks with a Hardware_Credential, THE Vault_Service SHALL authenticate the wrapped DEK before exposing any Secret_Record.
4. IF a user asks to remove the password Wrapping_Slot or the last remaining unlock method, THEN THE Vault_Service SHALL refuse the request.
5. IF a Hardware_Credential is lost, THEN THE Vault_Service SHALL allow unlock through another enrolled method and allow enrollment of a replacement.
6. IF the Hardware_Credential is absent or fails, THEN THE Frontend SHALL report that the device is unavailable and offer the password method.
7. WHEN a user enrolls or removes a Hardware_Credential, THE Vault_Service SHALL change only the Wrapping_Slot list and the payload nonce, and SHALL NOT change the DEK, `key_epoch`, or format version (whereas `rekey` rotates the DEK, increments `key_epoch`, and removes all hardware Wrapping_Slots).
8. IF a Vault_File does not have exactly one password Wrapping_Slot at index 0, more than seven hardware Wrapping_Slots, an unknown slot type, or a header larger than 16 KiB, THEN THE Vault_Service SHALL reject it as a format error before key derivation.

### Requirement 13: Import from other password managers

**User Story:** As a user of another password manager, I want to import my credentials, so that I can move to Ruskey without retyping them.

#### Acceptance Criteria

1. WHEN a user supplies an export from 1Password, Bitwarden, LastPass, or Apple Passwords, THE Import_Adapter for that provider SHALL parse it into Secret_Records.
2. THE Import_Adapter SHALL validate the whole export before the Vault_Service writes any record.
3. WHEN validation succeeds, THE Vault_Service SHALL write all imported records in one atomic publication.
4. IF an export is malformed or fails validation, THEN THE Import_Adapter SHALL reject it and leave the Vault unchanged.
5. WHEN an export contains fields that Ruskey does not support, THE Import_Adapter SHALL report the count and names of those fields and SHALL NOT report their values.
6. THE Import_Adapter SHALL read the export from a user-named file or standard input and SHALL hold plaintext only in memory.
7. THE Import_Adapter SHALL NOT write a plaintext intermediate file.
8. WHEN an import completes, THE Frontend SHALL tell the user to dispose of the source export securely.
9. IF an imported record matches an existing record by kind, name, and username, THEN THE Import_Adapter SHALL report it as a possible duplicate and SHALL NOT overwrite the existing record.
10. WHERE the user selects dry run, THE Import_Adapter SHALL report what would be imported and the Vault_Service SHALL NOT modify the Vault.
11. WHEN an Import_Adapter reads an archive-based export, THE Import_Adapter SHALL read only the expected data entry within the documented size limits and SHALL NOT write any archive entry to disk.
12. IF an export contains an item kind that Ruskey does not support, including a passkey, THEN THE Import_Adapter SHALL report it as unsupported and SHALL continue with the supported items.
13. WHEN an export from 1Password, Bitwarden, LastPass, or Apple Passwords contains custom fields, item notes, password history, login-attached OTP seeds, or SSH keys within the version 1 limits of [ADR 0005](adr/0005-record-schema.md), THE Import_Adapter SHALL map them into `custom_fields`, `notes`, `password_history`, `login.otp`, and `ssh_key` records instead of reporting them as unsupported.

### Requirement 14: Encrypted Git synchronization

**User Story:** As a user with several machines, I want optional Git sync of my encrypted vault, so that I can share it without trusting the remote.

Scope note: [ADR 0013](adr/0013-git-sync.md) fixes the artifact layout, the three-way merge against a local base file, and the transport (the user's `git` executable in the MLP).

#### Acceptance Criteria

1. WHILE Git synchronization is not enabled, THE Sync_Engine SHALL make no Git or network call.
2. WHERE Git synchronization is enabled, THE Sync_Engine SHALL transfer only the encrypted Vault_File and files the ADR designates as encrypted artifacts.
3. THE Sync_Engine SHALL NOT transfer the Backup_File, the lock file, temporary files, the local sync base file, Config, or any plaintext.
4. WHEN the Sync_Engine fetches a remote Snapshot, THE Vault_Service SHALL authenticate it before the Sync_Engine uses it.
5. IF the local and the remote Vault have both changed a record since their last common revision, THEN THE Sync_Engine SHALL report a conflict and SHALL NOT choose a winner or discard either side, except when two versions of an OTP credential differ only in their HOTP counter, in which case THE Sync_Engine SHALL take the higher counter value.
6. IF a remote Snapshot has a lower `key_epoch` than the local Vault, THE Sync_Engine SHALL reject it, and IF a remote Snapshot at the same `key_epoch` has a lower `revision` than the local sync base file, THEN THE Sync_Engine SHALL warn that the remote may have been rolled back and SHALL NOT apply it without explicit confirmation.
7. IF a fetched remote Snapshot at the local `key_epoch` fails authentication under the local DEK, THEN THE Sync_Engine SHALL reject it and leave the local Vault unchanged.
8. WHEN the user resolves a conflict, THE Vault_Service SHALL publish the result through the lock and atomic publication path of Requirement 3.
9. THE Sync_Engine SHALL delegate remote authentication to the user's Git configuration and SHALL NOT store remote credentials in the Vault.
10. WHEN the Sync_Engine merges a local and a remote Snapshot at the same `key_epoch`, THE Sync_Engine SHALL compare the Wrapping_Slot list with the common ancestor, SHALL take a side's list only when the other side did not change it, SHALL notify the user when the remote's Wrapping_Slot list replaces the local list, and SHALL report a conflict when both changed it.
11. THE Sync_Engine SHALL NOT force-push.
12. THE Sync_Engine SHALL reach Git only through a transport interface, so that the transport can be replaced without changing merge or authentication behavior.
13. WHEN a user clones a synced Vault onto a machine with no existing Vault_File (`sync clone`), THE Sync_Engine SHALL warn that no local revision checkpoint exists yet, require authenticating the fetched Snapshot with the Master_Password or an enrolled Hardware_Credential in memory, and write both the Vault_File and the local sync base file atomically only after authentication succeeds.
14. WHEN a fetched remote Snapshot has a higher `key_epoch` than the local Vault, THE Sync_Engine SHALL report that the Vault was rekeyed, prompt for the new Master_Password to authenticate the remote Snapshot, merge any unsynced local record changes into the new epoch, and publish the merged Vault_File and local sync base file under the new DEK ([ADR 0015](adr/0015-vault-rekeying.md)).

### Requirement 15: Secret hygiene

**User Story:** As a user, I want Ruskey to avoid leaking secrets through its own behavior, so that using it does not create new exposure.

#### Acceptance Criteria

1. THE Project SHALL NOT write passwords, secret values, OTP seeds, key material, or decrypted content to logs, error messages, crash reports, or Git.
2. THE Core SHALL hold the Master_Password, KEK, DEK, and decrypted Snapshot in zeroizing containers where the language and libraries allow.
3. WHEN the Vault is locked or the process exits normally, THE Core SHALL drop the KEK, DEK, and decrypted Snapshot.
4. THE Core SHALL redact secret values in every `Debug` and `Display` implementation of secret-bearing types.
5. WHERE the platform supports it, THE Ruskey SHALL disable core dumps for its process at startup.
6. THE Core SHALL compare authentication tags and secret values only with constant-time comparison.

### Requirement 16: Performance measurement

**User Story:** As a user, I want routine operations to feel instant, so that a terminal workflow is not slower than the alternatives.

#### Acceptance Criteria

1. THE Project SHALL include benchmarks for vault unlock, list, search, add, and save at 100, 1,000, and 10,000 Secret_Records.
2. THE Project SHALL report key-derivation time separately from all other operation time.
3. THE Project SHALL publish benchmark results and the machine used for them in its documentation before the beta release.
4. IF a benchmark regresses by more than the threshold chosen in the benchmark documentation, THEN THE Project SHALL flag it for review before release.

### Requirement 17: Platform support and build

**User Story:** As a maintainer, I want clear platform support and a reproducible build, so that users know what works.

#### Acceptance Criteria

1. THE Project SHALL support Linux and macOS for the MLP.
2. THE Project SHALL document, for each supported platform, the clipboard behavior, Hardware_Credential behavior, and filesystem durability assumptions.
3. THE Project SHALL build and test with a stable Rust toolchain using `--locked`.
4. THE Project SHALL run the format check, lint check with warnings denied, tests, build, and dependency policy check in CI for every pull request.
5. WHEN a platform lacks a primitive the Vault_Service requires, THE Vault_Service SHALL fail with an error naming the missing primitive and SHALL NOT fall back to a weaker behavior.
6. THE Project SHALL run its tests in CI on both Linux and macOS before the beta release.
7. THE Project SHALL pin its minimum supported Rust version (`rust-version`) in `Cargo.toml` and its development toolchain in `rust-toolchain.toml`.
8. WHEN the Project publishes a release binary, THE Project SHALL publish SHA-256 checksums, a cryptographic signature, and build provenance attestation for every release artifact.

### Requirement 18: Configuration

**User Story:** As a user, I want predictable settings, so that Ruskey behaves the same in scripts and interactively.

#### Acceptance Criteria

1. THE Config SHALL resolve each setting by this precedence: command-line option, environment variable, Config file, built-in default.
2. THE Config SHALL define the Vault_Directory, the clipboard interval, and the TUI auto-lock timeout.
3. THE Config SHALL NOT contain a Master_Password, key, or secret value.
4. IF a Config value is invalid, THEN THE Frontend SHALL report the setting name and source and SHALL NOT report the value if it could be secret.
5. THE Config file SHALL be readable only by its owner when Ruskey creates it.

### Requirement 19: Documented security boundaries

**User Story:** As a user, I want to know what Ruskey does and does not protect against, so that I can judge it accurately.

#### Acceptance Criteria

1. THE Project SHALL publish a threat model that lists the assets, adversaries, protections, and out-of-scope threats.
2. THE Project SHALL document that authenticated encryption detects modification but cannot detect rollback to an older valid Snapshot.
3. THE Project SHALL document that a compromised host, unlocked process, keylogger, or clipboard history manager is out of scope.
4. THE Project SHALL document that losing the Master_Password loses the Vault in version 1.
5. THE Project SHALL document that deleting or changing a secret does not remove it from earlier backups or Git history, that `passwd` and hardware slot removal re-wrap the same DEK (so an attacker with an old password or lost key plus PIN and any old Snapshot can decrypt past and future Snapshots of that epoch and forge Snapshots), and that recovering from a suspected compromise requires `rekey`, rotating affected secrets, and replacing exposed Git history.
6. THE Project SHALL document that import files are plaintext and must be disposed of securely.
7. THE Project SHALL state that Ruskey does not use a FIPS-validated cryptographic module in version 1.
8. THE Project SHALL document that `exec` exposes injected secrets in the spawned child process's environment block for the lifetime of that child process.

### Requirement 20: Development constraints

**User Story:** As a maintainer, I want development tooling kept separate from the product, so that the shipped program has a small, auditable surface.

#### Acceptance Criteria

1. THE Ruskey SHALL NOT require, link, or expose any MCP server or development tooling at runtime.
2. THE Core SHALL use maintained cryptographic libraries for Argon2id, XChaCha20-Poly1305, and random number generation, and SHALL NOT implement its own cryptographic primitives.
3. WHEN a change adds a dependency that handles key material or authentication, THE Project SHALL record the choice in an ADR.
4. THE Project SHALL link every implementation pull request to a GitHub Issue that cites the requirement numbers it satisfies.
5. THE Project SHALL keep Architecture Decision Records in `specs/adr/` with the status and issue links defined in the ADR index.

### Requirement 21: Optional unlock agent *(post-MLP)*

**User Story:** As a frequent CLI user, I want to unlock once for a limited time, so that I do not retype the Master_Password for every command.

Scope note: this requirement is specified now and implemented after the beta. [ADR 0014](adr/0014-unlock-agent.md) must be Accepted first. Nothing in the MLP starts or connects to an Unlock_Agent.

#### Acceptance Criteria

1. WHILE the agent is not enabled in Config, THE CLI SHALL NOT start an Unlock_Agent and SHALL NOT connect to one.
2. WHEN a user runs the unlock command with the agent enabled, THE Unlock_Agent SHALL authenticate the Master_Password and retain only the DEK and the Vault path.
3. THE Unlock_Agent SHALL NOT retain the decrypted Snapshot between requests.
4. WHEN the Unlock_Agent receives a connection, THE Unlock_Agent SHALL refuse it unless the peer's user ID equals the agent's user ID.
5. IF the socket directory is not owned by the current user with owner-only access, THEN THE Unlock_Agent SHALL refuse to start.
6. WHEN the idle time exceeds the idle timeout, THE Unlock_Agent SHALL zeroize the DEK and exit.
7. WHEN the absolute lifetime elapses, THE Unlock_Agent SHALL zeroize the DEK and exit regardless of activity.
8. WHEN a user runs the lock command, THE Unlock_Agent SHALL zeroize the DEK and exit.
9. WHERE the platform supports it, THE Unlock_Agent SHALL disable core dumps and debugger attachment and lock key memory against swapping, and IF memory locking fails, THEN THE CLI SHALL show a warning.
10. WHEN a request changes the Vault, THE Unlock_Agent SHALL use the lock and atomic publication path of Requirement 3.
11. WHEN the agent is enabled and cannot be reached, THE CLI SHALL tell the user and prompt for the Master_Password.
12. WHEN a user changes the Master_Password, enrolls or removes a Hardware_Credential, or restores the Backup_File, THE CLI SHALL require the Master_Password even while the Unlock_Agent is unlocked.
13. IF the CLI and the Unlock_Agent use different protocol versions, THEN THE CLI SHALL report the mismatch and name the lock command as the remedy.
14. THE Unlock_Agent SHALL NOT write secret values, request bodies, or response bodies to any log.

### Requirement 22: KDBX export and sync target *(post-MLP)*

**User Story:** As a user who needs my secrets on a phone, I want Ruskey to write and read a KeePass database file, so that KeePass apps can use my secrets without a Ruskey mobile app.

Scope note: this requirement is specified now and implemented after the beta ([#37](https://github.com/vixygrey/ruskey/issues/37)). [ADR 0016](adr/0016-kdbx-export-and-sync-target.md) must be Accepted first. The version 1 record schema in [ADR 0005](adr/0005-record-schema.md) already includes the fields and ID guarantees this bridge needs.

#### Acceptance Criteria

1. WHEN a user exports an unlocked Vault to a KDBX_File, THE KDBX_Bridge SHALL write a KDBX 4 file containing every Secret_Record that has a mapping, and SHALL NOT modify the Vault.
2. THE KDBX_Bridge SHALL read the Export_Password from a non-echoing terminal prompt, standard input, or an inherited file descriptor, and SHALL NOT accept it as a command-line argument.
3. THE KDBX_Bridge SHALL encrypt the KDBX_File with ChaCha20 and Argon2id parameters no lower than the creation defaults of ADR 0002, and SHALL protect every field that Ruskey treats as secret.
4. THE KDBX_Bridge SHALL write the KDBX_File through an exclusively created temporary file, synchronize it, and rename it over the target, and SHALL NOT write plaintext to any temporary file.
5. WHEN the KDBX_Bridge creates a KDBX_File, THE KDBX_Bridge SHALL give it owner-only access.
6. IF the target KDBX_File exists and was not written by Ruskey for this Vault, THEN THE KDBX_Bridge SHALL refuse to replace it unless the user selects the explicit replace option.
7. THE KDBX_Bridge SHALL use each Secret_Record ID as the UUID of its KDBX entry.
8. WHEN a Secret_Record kind or field has no KDBX mapping, THE KDBX_Bridge SHALL report the count and names of the affected items and SHALL NOT report their values.
9. WHEN an export completes, THE Frontend SHALL state that the KDBX_File is a second copy of the secrets and that deleting a record in Ruskey does not remove it from copies on other devices.
10. WHEN a user imports changes from a KDBX_File, THE KDBX_Bridge SHALL authenticate the file before reading any entry and SHALL leave the Vault unchanged if authentication fails.
11. WHEN the KDBX_Bridge merges a KDBX_File into the Vault, THE KDBX_Bridge SHALL compare both sides with the KDBX_Base by entry UUID, SHALL take a side's change only when the other side did not change the same record, and SHALL report a conflict otherwise.
12. IF no KDBX_Base exists for the KDBX_File, THEN THE KDBX_Bridge SHALL treat entries that differ from Vault records as conflicts and SHALL NOT delete any record.
13. WHEN a merge completes, THE Vault_Service SHALL publish the result through the lock and atomic publication path of Requirement 3.
14. THE KDBX_Bridge SHALL store the KDBX_Base encrypted under the DEK in the Vault_Directory, and THE Sync_Engine SHALL NOT transfer it.
15. IF a KDBX_File contains data the KDBX_Bridge cannot represent, THEN THE KDBX_Bridge SHALL report it by name and SHALL NOT remove it from the KDBX_File when rewriting it.
