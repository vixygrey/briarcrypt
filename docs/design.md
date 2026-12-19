# Design Document: Briarcrypt

## Overview

This document describes how Briarcrypt satisfies the [requirements](requirements/README.md).
All MLP architecture decisions are settled in accepted [decision records](decisions/README.md) and are summarized here rather than repeated, and the persisted format is specified in [vault-format.md](vault-format.md); only post-MLP [unlock-agent](decisions/unlock-agent.md), [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md), and [offline-recovery-key](decisions/offline-recovery-key.md) remain Proposed.
The threat model is in [threat-model.md](threat-model.md).

### Key decisions

| Decision                                  | Choice                                                                 | Source              |
| ----------------------------------------- | ---------------------------------------------------------------------- | ------------------- |
| Storage                                   | One encrypted snapshot per vault, rewritten in full                    | [encrypted-vault-format](decisions/encrypted-vault-format.md)            |
| Encryption                                | Random DEK, XChaCha20-Poly1305, NFC-normalized Argon2id + HKDF key commitment; explicit DEK rekeying | [password-key-wrapping](decisions/password-key-wrapping.md) and [vault-rekeying](decisions/vault-rekeying.md)      |
| Durability                                | Lock, encrypted backup, temp file, fsync, rename; optimistic concurrency on edit | [atomic-vault-updates](decisions/atomic-vault-updates.md)            |
| Structure                                 | A terminal-independent Core library plus a binary with the CLI and TUI | [crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md) |
| Record schema                             | One JSON schema for 6 kinds (including `ssh_key`, `notes`, login OTP, `password_history`, unique `custom_fields`, stable 16-byte IDs), fixed before beta | [record-schema](decisions/record-schema.md) |
| CLI input and session model               | No secrets in argv; single stdin source; name/prefix lookup; TTY guard; batch `get`; `exec`; no agent in MLP | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) |
| Unlock agent (post-MLP)                   | Opt-in, off by default; holds only the DEK                             | [unlock-agent](decisions/unlock-agent.md) (Proposed) |
| KDBX 4 export and sync target (post-MLP)  | Encrypted KDBX 4 export and three-way merge against a local `KDBX_Base` | [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md) (Proposed) |
| Offline recovery key (post-MLP)           | Opt-in 256-bit recovery key in reserved v1 slot type 3; cleared on use or `rekey` | [offline-recovery-key](decisions/offline-recovery-key.md) (Proposed) |
| Clipboard clearing from a short-lived CLI | Detached watcher: hash comparison on macOS, hardened selection owner on Linux | [clipboard-clearing](decisions/clipboard-clearing.md) |
| Password generation                       | Rejection sampling over classes; EFF large list for passphrases        | [password-generation](decisions/password-generation.md) |
| OTP                                       | RFC 4226 and RFC 6238, `otpauth://` import, standalone or login-attached | [otp-support](decisions/otp-support.md) |
| Hardware unlock                           | Multi-slot v1 envelope with `key_epoch` and key commitment; FIDO2 hmac-secret slot; password slot mandatory | [hardware-unlock](decisions/hardware-unlock.md) and [vault-rekeying](decisions/vault-rekeying.md) |
| Passkeys                                  | Record management only in the MLP                                      | [passkey-scope](decisions/passkey-scope.md) |
| Import                                    | Stream into memory, validate, then one publication                     | [import-adapters](decisions/import-adapters.md) |
| Git sync                                  | Single blob; three-way merge against a local base file (`key_epoch`-aware, HOTP counter merge); `git` executable behind a transport trait | [git-sync](decisions/git-sync.md) and [vault-rekeying](decisions/vault-rekeying.md) |

### Design constraints taken from the requirements

- The Core has no dependency on terminal libraries (TUI-6, BUILD-14).
- Every Vault change goes through one publication path (STORE-1 to STORE-14, MANAGE-1, IMPORT-3, SYNC-8).
- Secrets travel through typed wrappers that redact on display (HYGIENE-4).
- Format version 1 stays open until the first beta tag.
  Before that tag no vault exists outside developer machines, so [record-schema](decisions/record-schema.md) can complete the v1 record schema without a migration.
  After the tag, version 1 is frozen and any change needs a new version (FORMAT-9).

## Glossary

The terms the design, the [requirement areas](requirements/README.md), and the decision records use.

- **Briarcrypt**: The application as a whole: the CLI, the TUI, and the Core library.
- **Core**: The Rust library that implements vault operations, cryptography, record models, and import normalization.
  It has no dependency on terminal presentation.
- **Vault_Service**: The Core component that creates, unlocks, reads, modifies, and persists a Vault.
- **Vault**: The set of Secret_Records and the keys that protect them, stored in a Vault_Directory.
- **Vault_Directory**: The user-selected local directory holding `vault.rsk`, `vault.rsk.bak`, and `vault.lock`.
- **Vault_File**: The file `vault.rsk`, the active encrypted Snapshot in the binary envelope of [encrypted-vault-format](decisions/encrypted-vault-format.md).
- **Backup_File**: The file `vault.rsk.bak`, the previous authenticated generation of the Vault_File.
- **Snapshot**: One complete encrypted copy of the Vault contents, rewritten in full on each change.
- **Secret_Record**: One stored item: a password login, API key or token, secret note, OTP credential, passkey, or SSH key.
- **Master_Password**: The password a user types to unlock a Vault.
  It is normalized to Unicode NFC before key derivation and is never persisted.
- **DEK**: The random 32-byte data-encryption key that encrypts the Snapshot for a given `key_epoch`.
- **KEK**: The key material derived from the Master_Password with Argon2id (or from a Hardware_Credential's `hmac-secret`), from which HKDF-SHA256 derives a 32-byte slot wrapping key and a 32-byte slot key commitment.
- **Wrapping_Slot**: One stored, authenticated wrapping of the DEK and its 32-byte key commitment under one unlock method.
  Every Vault has exactly one password slot (type 1) and up to seven additional slots (hardware slots of type 2, and post-MLP at most one recovery slot of type 3; [hardware-unlock](decisions/hardware-unlock.md), [offline-recovery-key](decisions/offline-recovery-key.md)).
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
- **Unlock_Agent**: The optional per-user background process, specified in [unlock-agent](decisions/unlock-agent.md), that holds a Vault's DEK for a limited time and performs operations for the CLI.
- **Recovery_Key**: The post-MLP opt-in 256-bit offline secret generated by Briarcrypt, displayed once to the user, and used to unwrap a type 3 Wrapping_Slot and reset a forgotten Master_Password ([offline-recovery-key](decisions/offline-recovery-key.md)).
- **KDBX_File**: A KeePass database file in KDBX format version 4 ([kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md)).
- **KDBX_Bridge**: The post-MLP Core component that writes Secret_Records to a KDBX_File and reads changes back from it.
- **Export_Password**: The password that protects a KDBX_File.
  It is never persisted by Briarcrypt.
- **KDBX_Base**: A local encrypted record of the Vault state at the last successful export or import for one KDBX_File, used as the common ancestor in a merge.
- **Config**: The non-secret user configuration (vault path, clipboard interval, auto-lock timeout).
- **Project**: The Briarcrypt repository, including source, tests, documentation, and CI.

## Architecture

```mermaid
flowchart TD
    subgraph Binary["briarcrypt binary"]
        CLI["CLI (clap)"]
        TUI["TUI (ratatui)"]
        CFG["Config resolver"]
    end
    subgraph Core["briarcrypt-core (no terminal dependency)"]
        VS["Vault_Service"]
        ST["Store: lock, backup, atomic publish, recovery"]
        CR["Crypto: Argon2id, XChaCha20-Poly1305, RNG"]
        EN["Envelope codec"]
        MD["Record model and validation"]
        PG["Password_Generator"]
        OT["OTP_Engine"]
        PK["Passkey_Manager"]
        CB["Clipboard_Service"]
        IM["Import_Adapters"]
        SY["Sync_Engine"]
        FS["Filesystem trait"]
    end
    CLI --> VS
    TUI --> VS
    CLI --> CB
    TUI --> CB
    CLI --> CFG
    TUI --> CFG
    VS --> ST
    VS --> MD
    ST --> EN
    ST --> CR
    ST --> FS
    PG --> CR
    OT --> MD
    PK --> MD
    IM --> MD
    IM --> VS
    SY --> VS
    SY --> GIT[(Git remote, untrusted)]
    FS --> DISK[(Local vault directory)]
    CB --> OSCLIP[(OS clipboard)]
```

The Core owns every rule that affects secrets.
The Frontends parse input, render output, and call the Core.
They contain no cryptography and no storage logic.

### Process and trust boundaries

| Boundary                      | Trusted                     | Untrusted                                   |
| ----------------------------- | --------------------------- | ------------------------------------------- |
| Process memory while unlocked | Briarcrypt process              | Other processes, swap, core dumps           |
| Vault_Directory               | Owner of the directory      | Other local users, symlinks, stale files    |
| Vault_File bytes              | Nothing until authenticated | Any reader, any Git remote                  |
| Import file                   | Nothing until validated     | Provider export formats                     |
| Clipboard                     | Nothing                     | Every other application and history manager |

### Vault lifecycle

```mermaid
stateDiagram-v2
    [*] --> Absent
    Absent --> Locked: create
    Locked --> Unlocked: unlock succeeds
    Locked --> Locked: Unlock_Failure
    Locked --> Recovering: active file invalid
    Recovering --> Locked: backup restored
    Recovering --> Failed: backup invalid
    Unlocked --> Unlocked: change published
    Unlocked --> Locked: lock, quit, auto-lock timeout
```

### Publication sequence (every change)

```mermaid
sequenceDiagram
    participant F as Frontend
    participant V as Vault_Service
    participant S as Store
    participant D as Disk
    F->>V: apply(change)
    V->>S: acquire vault.lock
    S->>D: read and authenticate vault.rsk
    S->>V: current Snapshot
    V->>V: apply and validate change, check 64 MiB limit
    V->>S: encrypt new Snapshot with fresh nonce
    S->>D: copy encrypted bytes to temp, fsync, rename to vault.rsk.bak, fsync dir
    S->>D: write new bytes to temp, fsync, rename to vault.rsk, fsync dir
    S->>V: published
    V->>S: release lock
    V->>F: ok (only after the last fsync)
```

#### Publication rules

Keep the active encrypted snapshot in `vault.rsk` inside a user-selected local vault directory.
Create the directory with owner-only access (0700 on Unix), the vault and all temporary and backup files with owner-only access (0600), and refuse symlinks or unexpected file types at these paths.
The directory must be a local filesystem with same-directory atomic rename and working file and directory synchronization; network filesystems and incompatible platforms are not supported by the v1 durability promise.
Do not write plaintext temporary files or leave plaintext in Git.

Serialize local writers using an exclusive advisory lock on a stable, owner-only `vault.lock` in that directory.
Hold it across reading and authenticating the current snapshot, applying changes, and publishing a replacement.
Every operation that modifies the vault, including rotation, migration, and Git integration, must use the same lock.
A lock does not prevent a malicious or noncooperating process from changing files; verify the source snapshot before creating any backup or write, and report unexpected external changes instead of overwriting them.

Under the lock, authenticate and read the latest active generation, apply the requested change to that state, validate size and structure, then serialize and encrypt the new snapshot in memory with a fresh payload nonce.
Do not prepare a replacement from a stale pre-lock view.
For record edits and deletions, compare the record's current state under the lock against the expected `updated_at` and content hash from the view the caller edited; if another local writer modified or deleted that record in the meantime, abort with a conflict error instead of silently overwriting the concurrent change.
Publish in this order:

1. If an active vault exists, authenticate it.
   Copy its **encrypted bytes** into an unpredictable same-directory backup temporary file opened exclusively (no symlink following); synchronize the temporary file, rename it to `vault.rsk.bak`, then synchronize the directory.
   Never overwrite the backup when the active file fails authentication.
2. Write the complete new encrypted bytes to a distinct unpredictable same-directory temporary file opened exclusively; synchronize the file and check every write and close error.
   Rename it over `vault.rsk` and synchronize the directory before reporting success.
3. Remove abandoned temporary files only after identifying them as owned by this operation or after an explicit recovery review.
   Do not remove the backup as part of ordinary success.

For first creation, skip the backup and use an atomic no-replace operation after writing and syncing the temporary file; if the platform cannot provide one, fail rather than risk replacing an existing vault.
A failed update before replacement leaves the old active snapshot.
A failure after replacement can leave either old or new snapshot after a crash, but each must be a complete authenticated generation on supported filesystems.
Treat an uncertain synchronization result as failure and inspect the active file before retrying; never report a write successful before durable publication.

#### Recovery

On startup validate the active snapshot first.
If absent, truncated, or unauthentic, report an error and offer **explicit** recovery from the locally retained `vault.rsk.bak` only after authenticating it with the user's unlock method.
Show that restoring it can lose the most recent changes and may replay old data; do not silently roll back or overwrite the corrupted file.
Preserve a copy of the failed encrypted snapshot for diagnosis before an explicit restore.
If both generations fail, do not attempt to invent or reset secrets.
A previous valid backup remains encrypted and is never pushed automatically by Git sync.

An advisory lock handles two local cooperating writers, not two Git clones or remote commits.
A remote snapshot is authenticated and its conflicts resolved before the local atomic publication path ([Sync_Engine](#sync_engine)).
Newer valid snapshots can be rolled back by a local adversary with write access, so backup recovery requires deliberate user choice.

## Components and Interfaces

The signatures below are design-level Rust and show shape, not final code.

### Module layout ([crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md))

```text
crates/
  briarcrypt-core/src/
    lib.rs
    error.rs            # VaultError and its categories
    secret.rs           # Secret<T>, redacting Debug/Display, zeroize
    fsx.rs              # Filesystem trait and the real and fault-injecting impls
    vault/
      envelope.rs       # encode/decode of the v1 envelope
      crypto.rs         # KdfPolicy, key wrap, AEAD, RNG trait
      store.rs          # lock, backup, atomic publish, recovery
      service.rs        # Vault_Service: create, unlock, apply, change_password
    model/
      record.rs         # Secret_Record, kinds, validation
      snapshot.rs       # Snapshot JSON (de)serialization
    generator.rs
    otp.rs
    passkey.rs
    clipboard.rs        # ClipboardBackend trait, Clipboard_Service
    import/             # one module per provider
    sync/
    config.rs
  briarcrypt/src/
    main.rs
    cli/
    tui/
```

### Dependencies

The libraries each concern uses, and the rules for adding one ([crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md)):

- Cryptography: use maintained RustCrypto crates for Argon2id and XChaCha20-Poly1305, `getrandom` or the `rand` OS-RNG for randomness, and `zeroize` for erasure.
  Confirm current versions, maintenance status, and audit history when adding each crate, and record them in the pull request.
- Serialization: `serde` and `serde_json`, with strict parsing (`deny_unknown_fields`).
- CLI: `clap` with derive, plus completion and man page generation.
- TUI: `ratatui` with `crossterm`.
- Testing: `proptest`, `assert_cmd`, `tempfile`, `criterion`, and `cargo-fuzz`.
- Each new dependency that touches key material, authentication, or parsing of untrusted input needs a line in the pull request naming why it is needed and what was considered.
  CI runs `cargo deny` with a checked-in `deny.toml` and fails on known advisories, disallowed licenses, banned crates, and yanked versions.
  Duplicate-version findings are warnings.
- `briarcrypt-core` uses `#![forbid(unsafe_code)]` with no exceptions.
  Platform hardening that may need `unsafe` (for example disabling core dumps, HYGIENE-5) lives in one module of the `briarcrypt` binary crate, which uses `#![deny(unsafe_code)]` and allows it only in that module, each block with a justification comment.
  Prefer a safe wrapper crate when one is maintained.
- Briarcrypt validates Argon2id parameters against the bounds in [vault-format.md](vault-format.md#password-slot-key-derivation) before calling the library, so an untrusted file cannot request unbounded work whatever the library accepts.
- Commit `Cargo.lock`.
  CI uses `--locked`.

### Vault_Service

```rust
pub struct VaultService<F: Filesystem, R: CryptoRng> { /* dir, fs, rng, KdfPolicy */ }

impl VaultService {
    pub fn create(&self, dir: &Path, password: &Secret<String>) -> Result<(), VaultError>;
    pub fn unlock(&self, dir: &Path, password: &Secret<String>) -> Result<UnlockedVault, VaultError>;
    pub fn apply(&mut self, dir: &Path, password: &Secret<String>, change: Change, now: RecordTimestamp) -> Result<ChangeResult, VaultError>;
    pub fn recover_from_backup(&self, dir: &Path, password: &Secret<String>) -> Result<RecoveryReport, VaultError>;
}

impl UnlockedVault {
    pub fn records(&self) -> &[SecretRecord];
    pub fn resolve(&self, selector: &str) -> Result<&SecretRecord, VaultError>;   // exact ID, >=4-char hex prefix, or case-insensitive name
    pub fn change_password(&mut self, new: &Secret<String>, kdf: Option<KdfParams>) -> Result<(), VaultError>;   // rewraps the password slot only
    pub fn rekey(&mut self, current: &Secret<String>, new: &Secret<String>, kdf: Option<KdfParams>) -> Result<(), VaultError>;   // new DEK, key_epoch + 1, drops hardware slots
    pub fn enroll_hardware(&mut self, device: &dyn HardwareToken) -> Result<SlotId, VaultError>;
    pub fn remove_hardware(&mut self, slot: SlotId) -> Result<(), VaultError>;   // never the password slot
    pub fn search(&self, query: &str) -> Vec<&SecretRecord>;
}
```

`apply` accepts add, edit, or delete.
The store acquires the lock, authenticates the latest Snapshot, and checks the caller's record version before replacing or deleting a record.
The version covers its modification time and serialized contents, so edits in the same second still conflict if the record changed.
Password and token history keeps the most recent 20 values.
If the local clock moves backward, a new history entry uses at least the newest existing history timestamp to preserve list ordering.
The read-only `UnlockedVault` holds the authenticated Snapshot, not the DEK.
Import batches and HOTP counter updates use the same publication path when added.
In-memory search matches a query by case-insensitive substring comparison after Unicode NFC normalization across `name`, `tags`, `description`, `notes`, custom field `name`s (never secret values), `login.username`, `login.urls`, `api_key.service`, `otp.issuer`, `otp.account`, `passkey.rp_id`, `passkey.display_name`, and `ssh_key.fingerprint`.

#### Hardware slots

- All slots wrap the same DEK.
  The payload encryption is unchanged.
- **Enrollment** requires a successful unlock and device touch, plus PIN where the device or the flag requires user verification.
  Briarcrypt creates a non-resident credential, draws a random 32-byte salt, obtains the hmac-secret output, wraps the DEK, adds the slot, and publishes through the [publication sequence](#publication-sequence-every-change) with a fresh payload nonce.
  Enrolling never changes the DEK.
- **Unlock** by hardware finds the matching slot, asks the device for the hmac-secret, derives the key, and unwraps the DEK.
  Any failure after the slot is chosen returns the same `UnlockFailure` as other causes.
  A missing device reports that the device is unavailable and offers the password (HW-6).
- **Removal** deletes one hardware slot.
  The password slot cannot be removed, so the vault always has an unlock method (HW-4).
  There is no hardware-only vault.
- **Password change (`passwd`)** rewraps only the password slot (new salt, new key commitment, new nonce) and rewrites the payload under a fresh nonce because the header changed.
  Hardware slots and `key_epoch` are untouched.
- **Lost or stolen key:** unlock with the password and remove the lost slot.
  Because removing a slot keeps the same DEK, someone who holds the lost key, its PIN, and any older snapshot (from a backup or Git remote) can recover that DEK and read **past and future** snapshots encrypted under that epoch, or forge snapshots.
  Therefore, whenever a hardware key may have been stolen or exposed alongside any snapshot, run `briarcrypt rekey` to generate a fresh DEK, increment `key_epoch`, and re-enroll remaining hardware keys, and rotate secrets stored in the vault.
- **No recovery key in the MLP:** version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) so an opt-in offline recovery key ([vault format](vault-format.md#recovery-slot-type-3-reserved)) can be added after the beta without a format version 2 migration.
  Nothing in the MLP writes a type 3 slot.
- **Slot limits:** at most 8 slots in total.
- Slot types beyond 1, 2, and reserved type 3 need a decision record before the beta tag, or a new format version after it.

#### Confirmation by prototype (task 8.1, [#31](https://github.com/vixygrey/briarcrypt/issues/31))

The slot structure and the password slot are fixed now so the envelope codec can be written.
Details of type 2 that depend on real devices are provisional and are confirmed by a prototype before task 8.2: the relying-party ID string, the credential type and user-verification handling, the maximum credential ID size, and the choice of CTAP library (`ctap-hid-fido2` is the first candidate and is subject to the [dependency rules](decisions/crate-structure-and-dependencies.md)).
If the prototype changes any of these, update [vault-format.md](vault-format.md) and [hardware-unlock](decisions/hardware-unlock.md) in a pull request before the beta tag.
Only the type 2 body may change.
The slot list, the password slot, and the rules above do not depend on the prototype.

#### Rekey

`rekey` performs a full DEK rotation:

1. Requires authenticating with the current Master_Password (even when hardware unlock or the post-MLP unlock agent is active) and reads a new Master_Password (evaluating strength and optional KDF cost overrides as [password-key-wrapping](decisions/password-key-wrapping.md) sets).
2. Generates a fresh 32-byte DEK from the operating system's cryptographic RNG.
3. Increments `key_epoch` by 1 (failing if `u32::MAX` would overflow) and increments the snapshot's `revision` by 1.
4. Derives a new password slot (fresh 16-byte salt, fresh 24-byte wrap nonce, new 32-byte key commitment) wrapping the new DEK, and removes all hardware wrapping slots (and any post-MLP recovery slot) so no old slot can unwrap the old or new key.
5. Re-encrypts the snapshot under the new DEK with a fresh 24-byte payload nonce and publishes atomically.
6. After the new `vault.rsk` is durably published, overwrites `vault.rsk.bak` with an encrypted copy of the new epoch through the same atomic temporary-file path so the local backup no longer holds a snapshot encrypted under the retired DEK.
7. Warns the user to rotate secret values that were present in earlier epochs, re-enroll hardware credentials, and purge or replace Git remote history if an old snapshot was exposed.

### Filesystem trait

All writes go through a `Filesystem` trait with `open_exclusive`, `write`, `sync_file`, `rename`, `rename_noreplace`, `sync_dir`, and `lock`.
The real implementation uses the operating system.
The test implementation records every call and can fail or "crash" after any call.
This is what makes STORE-1 to STORE-14 testable (Properties 8 and 9).

### Crypto and the KDF policy

`KdfPolicy` carries the Argon2id minimums, maximums, and creation defaults from [password-key-wrapping](decisions/password-key-wrapping.md): 65,536 KiB, 3 iterations, 1 lane at creation, with bounds up to 1,048,576 KiB, 10 iterations, 4 lanes.
Production code uses a constant policy.
Tests may construct a cheaper policy only behind a `test-kdf` feature that the release build rejects.
A separate set of tests runs at full production cost so that the real bounds stay exercised.

The `CryptoRng` trait wraps the operating system RNG.
Tests inject a seeded RNG to get reproducible vectors, and one test asserts that the production type is backed by the OS RNG (UNLOCK-2 and GEN-1 cannot be tested by observation).

### Envelope codec

`envelope::decode(bytes) -> Result<Envelope, FormatError>` validates in this order: total size bound, magic, version, `key_epoch >= 1`, header size bound, slot count, slot order and types, slot body lengths (132 bytes for password slots, 139 + credential ID length for hardware slots), Argon2id bounds on the password slot, declared payload length against remaining bytes, and no trailing bytes.
It returns before any allocation sized by an untrusted field and before any key derivation.
`envelope::encode` writes the exact layout of [hardware-unlock](decisions/hardware-unlock.md).
Property 2 states that `decode(encode(e)) == e`.

### Record model and snapshot

See [Data models](#data-models).
Validation (`SecretRecord::validate`) enforces non-empty names, field length limits, and valid expiration times.
It runs before every publication so an invalid record never reaches disk.

### Password_Generator

`generate_os(&GeneratorRequest)` returns a redacted secret plus entropy and warning information.
`generate` accepts an injected `CryptoRng` for deterministic verification.
Password mode samples each selected class after exclusions, fills the remaining positions uniformly from the combined alphabet, and applies a Fisher-Yates shuffle.
Its alphabet-space figure is an upper bound because required class coverage changes the distribution.
Passphrase mode samples independently from the complete embedded EFF long list and joins the words with the separator verbatim.
The original list contains hyphenated words, so splitting on a separator is not always a reliable way to count words.
[Third-party notices](../crates/briarcrypt-core/data/THIRD_PARTY_NOTICES.md) holds the word list's attribution.

#### Generator rules

- Classes: lowercase `a-z`, uppercase `A-Z`, digits `0-9`, and symbols `!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~`.
- Length: 8 to 256 inclusive.
  Default 24 with all four classes (confirmed).
  A request shorter than the number of selected classes is an error.
- Exclusions: a user-supplied set of characters is removed from every class.
  If a class becomes empty, the request is an error.
- Option `--no-ambiguous` excludes `0 O o 1 l I |`.
- Sampling: rejection sampling from the OS RNG to avoid modulo bias, and Fisher-Yates shuffle for position.
- Output type is `Secret<String>`.
  It is never logged.
- Passphrase mode: choose N words uniformly and independently from the EFF large word list (7,776 words, about 12.9 bits per word) and join them with a separator.
  Default 6 words (about 77.5 bits), separator `-`.
  Allowed range 4 to 32 words; fewer than 6 prints a warning, because EFF recommends at least six words for this list.
  Word choice uses the same rejection sampling over the OS RNG.
- Word list: vendor the list into the repository as a data file embedded in the binary, with its license text and attribution in a third-party notices file.
  EFF states that its lists are available under Creative Commons Attribution 3.0 US; confirm that on the EFF page for the large list when vendoring.
  A test asserts 7,776 unique, non-empty entries and a checksum, so an accidental edit fails CI.
- `--explain` prints the entropy in bits, computed from the alphabet size and length, or the word-list size and word count.
  It does not claim more than that.
  Entropy assumes the generator output is used as generated, and the text says so.

### OTP_Engine

HOTP follows RFC 4226 and TOTP follows RFC 6238 with SHA-1, SHA-256, and SHA-512.
TOTP takes the time as an input (`totp(seed, algo, digits, period, unix_time)`) so tests need no clock.
`remaining_seconds(period, unix_time)` returns a value in `1..=period`.
HOTP use goes through `apply(Change::AdvanceHotpCounter)` and the code is returned only after the publication succeeds (OTP-4).
`otpauth://` parsing is a pure function with a matching serializer.

#### OTP rules

- Parameters: algorithm `SHA1` (default), `SHA256`, or `SHA512`; digits 6 (default), 7, or 8; period 30 seconds by default, allowed 1 to 300.
- Seeds are Base32 in URIs (case-insensitive, padding optional, spaces ignored) and raw bytes in the record.
  Seeds shorter than 10 bytes are rejected, and shorter than the RFC-recommended 16 bytes produce a warning.
- `otpauth://totp/...` and `otpauth://hotp/...` are accepted.
  Unknown parameters are reported and ignored, never echoed with the seed.
- The engine takes the time as an argument.
  The Frontend supplies the system clock.
  Clock skew is the user's problem and is documented.
- HOTP: increment and publish the counter through `apply` before displaying the code.
  A failed publish shows no code.
- QR code scanning is not in the MLP.
  A user supplies the URI.
- `otpauth-migration://` URIs (authenticator app exports) are not parsed by the OTP engine.
  They are a candidate post-MLP import source noted in [import-adapters](decisions/import-adapters.md).
- The TOTP display shows the code and the remaining seconds in the step.

### Passkey_Manager

Stores and lists passkey records and deletes them through `apply`.
It exposes no accessor that returns private key bytes to a Frontend.
A user adds a passkey record from a JSON document on a file or standard input (`briarcrypt add --kind passkey --from-json -`), validated like any other record.
An import adapter brings one in only where a provider's export holds the private key, and otherwise reports it as unsupported.
Acting as an authenticator is outside the MLP ([passkey-scope](decisions/passkey-scope.md)).

### Clipboard_Service

```rust
pub trait ClipboardBackend { fn read(&self) -> Result<Option<Secret<String>>, ClipError>; fn write(&mut self, v: &Secret<String>) -> Result<(), ClipError>; fn clear(&mut self) -> Result<(), ClipError>; }
```

`copy(value, interval)` writes the value and schedules a clear.
The TUI schedules in-process.
For the short-lived CLI, `copy` starts a detached watcher receiving its input over standard input, never through argv: on macOS, the system pasteboard holds the bytes and the watcher receives only the SHA-256 hash and deadline, clearing at the deadline if the pasteboard hash still matches; on Linux (X11 and Wayland), selections require a live owner, so the watcher holds the secret in a zeroizing buffer (core dumps disabled, best-effort `mlock`), serves paste requests, exits immediately if another application takes selection ownership, and clears and zeroizes at the deadline.
If clearing cannot be guaranteed, the CLI tells the user (CLIP-4) and, when non-interactive without `--allow-no-clear`, refuses to copy (CLIP-9).

#### Clipboard rules

- **Platform-specific watcher behavior:**
  - **macOS:** the system pasteboard stores the copied bytes outside the process.
    The CLI passes only the SHA-256 hash of the copied value and the deadline to the detached watcher over standard input.
    At the deadline, the watcher reads the pasteboard, hashes it, and clears it only if the hashes match (CLIP-2, CLIP-3).
  - **Linux (X11 and Wayland):** clipboard selections are owned and served on demand by a live process; a watcher holding only a hash would leave nothing to paste after the CLI exits.
    On Linux, the CLI passes the secret and deadline to the detached watcher over standard input.
    The watcher holds the secret in a zeroizing buffer (with core dumps disabled and best-effort `mlock`), serves paste requests while it owns the selection, zeroizes its buffer and exits immediately if another application takes selection ownership before the deadline, and otherwise clears the selection, zeroizes its buffer, and exits at the deadline.
- On platforms that support a concealed or transient marker (such as `org.nspasteboard.ConcealedType` on macOS or the password-manager hint mime type on X11/Wayland), set it when copying.
- If clearing cannot be guaranteed (the watcher cannot start, or the platform forbids verifying ownership or clearing from the watcher), the CLI says so (CLIP-4).
  In interactive mode it asks the user to confirm.
  In non-interactive mode it refuses to copy unless `--allow-no-clear` is given (CLIP-9).
- The watcher survives the terminal closing.
  Its hard maximum lifetime is the interval plus 5 seconds, after which it zeroizes its state and exits whether or not it cleared.
- The copy and clear logic is one `ClipboardBackend` trait, so both Frontends share it and tests can inject a fake (CLIP-8).
- Backends: macOS via the system pasteboard.
  Linux X11 and Wayland via a maintained crate or the platform's clipboard tools, chosen in issue #14 under the [dependency rules](#dependencies); the behavior above holds whichever is chosen, and a backend that cannot read back the clipboard reports that clearing cannot be guaranteed.
  Document per-platform limits in the README (BUILD-6).

The macOS watcher is designed but not built for the MLP ([linux-first](decisions/linux-first.md)).

### Import_Adapters

Each adapter implements `parse(reader) -> Result<ImportPlan, ImportError>`.
`ImportPlan` contains normalized `SecretRecord`s, a list of unsupported field names with counts, and possible duplicates.
Parsing happens fully in memory.
Only `VaultService::apply(Change::Import(plan))` writes, as a single publication.
A dry run stops after producing the plan.

#### Import rules

- Adapters read from a file path or standard input.
  They parse in memory and return an `ImportPlan` (records, unsupported-field report, possible duplicates).
- Formats in the MLP: Bitwarden JSON and CSV, 1Password `.1pux` and CSV, LastPass CSV, and the Apple Passwords CSV (exported from the macOS Passwords app via File, Export All Passwords).
  Each adapter detects its format from the file content as well as the file name, and rejects anything else.
  Encrypted export formats are not supported in the MLP.
  Current provider documentation is re-checked when each adapter is written, and the adapter records the export layout it was written against.
- Passkeys: the exports above do not carry passkey private keys (Apple Passwords CSV, for example, excludes passkeys).
  The adapters report passkey items as unsupported.
  Passkey records enter the vault through the JSON add path of [Passkey_Manager](#passkey_manager).
- `.1pux` is a ZIP archive.
  The adapter opens it in memory, reads only the single expected data entry, enforces a compressed and an uncompressed size cap (the uncompressed cap is the 64 MiB snapshot limit of [vault-format.md](vault-format.md#snapshot)), rejects nested archives and entries with unexpected paths, and never writes entries to disk.
- CSV parsing is strict: required columns must be present, every row is checked, and a row with the wrong column count rejects the file.
- `otpauth-migration://` URIs from authenticator apps are not in the MLP.
  They are a candidate post-MLP import source.
- Mapping targets the record kinds in [vault-format.md](vault-format.md#snapshot).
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

### Sync_Engine

Opt-in and explicit (`briarcrypt sync`), with no daemon.
It never reads the Master_Password and works with the DEK of the unlocked vault.

```rust
pub trait GitTransport {
    fn fetch(&self, remote: &Remote) -> Result<RemoteHead, SyncError>;
    fn remote_head(&self, remote: &Remote) -> Result<RemoteHead, SyncError>;
    fn push(&self, remote: &Remote, file: &[u8]) -> Result<(), SyncError>;
    fn read_at(&self, head: &RemoteHead) -> Result<Vec<u8>, SyncError>;
}
```

The MLP has one implementation, `GitCli`, which runs the user's `git` executable with arguments passed directly (never through a shell) and never force-pushes.
A fake implementation serves tests.
A `gix` implementation can be added behind a Cargo feature when the [gitoxide adoption criteria](#gitoxide-adoption-criteria) are met.

Second-machine setup (`briarcrypt sync clone <remote>`) refuses if a local `vault.rsk` already exists, warns that no prior local checkpoint exists, fetches `vault.rsk` into memory, authenticates it with the user's Master_Password or enrolled hardware credential, reports `key_epoch` and `revision`, and writes both `vault.rsk` and `vault.rsk.base` atomically under `vault.lock`.

Pull flow: fetch, check `remote.key_epoch` against `local.key_epoch` (reject if lower; prompt for the new Master_Password and transition epochs under [vault-rekeying](decisions/vault-rekeying.md) if higher; authenticate with the unlocked DEK if equal and reject on failure), compare the remote `revision` with the one in `vault.rsk.base` (warn and confirm if lower), three-way merge by record `id` against the base (merging HOTP-counter-only differences to `max(local, remote)`), merge the wrapping slot list as one unit (notifying the user when a remote slot-list change is adopted), return remaining conflicts as data for the user to resolve, publish through the standard path with `revision` above both sides, then write the new `vault.rsk.base` and push.
Without a base file there is no ancestor: records on one side only are kept, differing records are conflicts, and deletions are not detected.

#### Sync rules

- **Layout:** The synced repository holds `vault.rsk` and a short README.
  It never holds the Backup_File, the lock file, temporary files, `vault.rsk.base`, or Config (SYNC-3).
  Git history keeps old encrypted generations, and the documentation says so (HYGIENE-11).
- **Transport (MLP):** Call the user's `git` executable with arguments passed directly, never through a shell, and with a fixed environment for the variables that change Git's behavior.
  Sync is explicit (`briarcrypt sync`), with no background daemon.
  While sync is disabled, Briarcrypt makes no Git or network call (SYNC-1).
  Remote authentication is the user's Git configuration (SYNC-9).
- **Transport boundary:** the Sync_Engine talks to Git through a small `GitTransport` trait (`fetch`, `push`, `remote_head`, and `read_at` for reading `vault.rsk` at a revision).
  The MLP has one implementation, `GitCli`.
  This keeps a later library backend a contained change, and lets tests use the same trait with a fake.
- **Second-machine setup (`briarcrypt sync clone <remote>`):**
  - Refuses if the target `Vault_Directory` already contains `vault.rsk`.
  - Fetches `vault.rsk` from the remote into memory and warns the user that a first clone has no local `vault.rsk.base` checkpoint and cannot detect whether the remote has rolled back to an older generation.
  - Prompts for the Master_Password (or an enrolled hardware credential), authenticates and decrypts the fetched snapshot in memory, reports its `key_epoch` and `revision`, and only after authentication succeeds writes both `vault.rsk` and `vault.rsk.base` atomically under `vault.lock` with mode 0600.
- **Conflict handling:**
  - Briarcrypt keeps a local, encrypted `vault.rsk.base`, a complete vault file recording the last snapshot synced successfully.
    It is the common ancestor.
    It is written under `vault.lock` through the [publication sequence](#publication-sequence-every-change), with mode 0600, and is never pushed.
  - Within the same `key_epoch`, a fetched snapshot is authenticated with the DEK of the unlocked vault before it is read or merged (SYNC-4).
    One that fails is rejected and the local vault stays unchanged (SYNC-7).
    If `remote.key_epoch` differs from `local.key_epoch`, sync follows the [epoch rules](#sync-across-key-epochs) (rejecting a lower `key_epoch`, or prompting for the new Master_Password when `remote.key_epoch > local.key_epoch`).
  - Three-way merge by record `id`, comparing local, remote, and base.
    A record changed on one side takes that side's version.
    A record added on one side is kept.
    A record changed on both sides, or changed on one and deleted on the other, is a conflict the user resolves, with one exception: if an `otp` record (or a `login` record's embedded `otp`) differs between local and remote only in its HOTP `counter` (and `updated_at`), merge automatically by taking `max(local.counter, remote.counter)`.
    Nothing else is resolved silently (SYNC-5).
    Comparison uses record content, never `updated_at`.
  - The wrapping slot list is merged as one unit by the same rule, comparing its serialized bytes.
    If only the remote changed it (for example a password change on another machine), the remote slots are taken and the Frontend explicitly notifies the user that the Master_Password or enrolled hardware credentials changed from the remote.
    If only the local side changed it, the local slots are kept.
    If both changed it, that is a conflict and the user chooses a side.
  - The merged result is published through the standard lock and atomic path (SYNC-8), with `revision` set above both sides.
  - If there is no `vault.rsk.base` on an already-initialized vault (the first sync against an existing remote), there is no common ancestor.
    Records present on one side only are kept, records that differ are conflicts, and deletions cannot be detected.
    The CLI says so.
- **Rollback:** The checkpoint is the `(key_epoch, revision)` stored in `vault.rsk.base`.
  A remote snapshot with a lower `key_epoch` is rejected; one at the same `key_epoch` with a lower `revision` than the base triggers a warning and needs explicit confirmation before it is used (SYNC-6).
  A machine with no base has no checkpoint, which the documentation and `sync clone` state.
- **Privacy of the remote:** Briarcrypt does not check whether the remote repository is private.
  The documentation says the file is encrypted but that its size, timing, and history are visible to the host.
- **Process-level detail:** on a push rejected because the remote moved, Briarcrypt fetches and merges again.
  It never force-pushes.

#### Gitoxide adoption criteria

Gitoxide is the preferred long-term transport.
It is tracked as a roadmap item ([#35](https://github.com/vixygrey/briarcrypt/issues/35)) and reviewed at least every six months and before each minor Briarcrypt release.
Briarcrypt adopts it, as a second `GitTransport` implementation behind a Cargo feature and then as the default, when all of these hold:

1. Push works end to end over `ssh://` and `https://`, with a documented stability policy for the APIs Briarcrypt uses.
2. It honors the user's Git setup: credential helpers, SSH agent and `core.sshCommand`, `url.*.insteadOf`, proxies, and `http.*` settings, at least as well as the `git` executable.
3. The crates are actively maintained and security advisories are handled, and a `cargo deny` review under the [dependency rules](#dependencies) passes.
   The integrity of object hashing (SHA-1 collision handling) is reviewed for the version in use.
4. The sync integration tests (local bare repositories, tamper, rollback, divergence) pass unchanged against the new backend.
5. The new backend does not add `unsafe` to `briarcrypt-core` and keeps the dependency tree justified in the pull request.

Adoption updates [git-sync](decisions/git-sync.md), recording the evaluation and which criteria were met.
Until then the `git` executable is the transport.

#### Sync across key epochs

- **Same epoch (`remote.key_epoch == local.key_epoch`):** both snapshots must authenticate under the current DEK.
  A remote snapshot at the same `key_epoch` that fails authentication under the local DEK is rejected as tampered (SYNC-7).
- **Older remote epoch (`remote.key_epoch < local.key_epoch`):** the remote is stale or rolled back.
  Sync refuses to apply the remote snapshot and never downgrades `key_epoch`.
  If the local vault already incorporates the remote's prior history, sync pushes the rekeyed vault.
- **Newer remote epoch (`remote.key_epoch > local.key_epoch`):** another machine rekeyed the vault.
  The local DEK cannot decrypt the remote file.
  Sync reports that the vault was rekeyed (`key_epoch` advanced from local to remote), prompts the user for the new Master_Password to unlock and authenticate the remote snapshot, checks that the remote's `revision` is greater than the revision in `vault.rsk.base` (warning on rollback if not), merges any local unsynced record changes from `vault.rsk` (decrypted with the old local DEK) against `vault.rsk.base` into the remote snapshot in memory, adopts the remote's `key_epoch`, new DEK, and wrapping slot list, and publishes the merged snapshot and updated `vault.rsk.base` under the new DEK.

### Config

`Config::load` resolves each setting independently from command-line options, environment variables, the TOML file, then built-in defaults.
The resolved value records its source.
The supported TOML keys are `vault`, `clipboard_seconds`, and `autolock_seconds`; unknown keys are rejected and error messages do not print supplied values.
Relative vault overrides are relative to the process's working directory.

The file lives at `$XDG_CONFIG_HOME/briarcrypt/config.toml` (fallback `~/.config/briarcrypt/config.toml`) on Linux and `~/Library/Application Support/briarcrypt/config.toml` on macOS.
Relative XDG base paths are ignored.
A missing file contributes no settings, and reading configuration never creates a file.
Explicit creation writes mode 0600 without replacing an existing file.
The default vault is in the platform data directory: `$XDG_DATA_HOME/briarcrypt`, or `~/.local/share/briarcrypt`, on Linux, and `~/Library/Application Support/briarcrypt` on macOS.
The defaults and bounds of the timeouts are in [Input, output, and defaults](#input-output-and-defaults).

### CLI

A matching full 32-character hex ID takes precedence.
Otherwise the CLI considers ID-prefix and case-insensitive name matches together.
One record matching both rules counts once; different matching records produce conflict exit code 13.
Use a full ID to disambiguate.

`get --json [--reveal] SELECTOR...` writes `{"schema_version":1,"records":[...]}`.
Records appear in selector order, including repeated selectors.
The command resolves the entire batch before writing anything; a missing or ambiguous selector fails the batch.
Records include IDs, kinds, names, tags, timestamps, custom field labels and nonsecret values, and kind-specific metadata.
Descriptions, notes, secret custom field values, and secret payload values (including password history) appear only with `--reveal`.
Passkey private keys and OTP seeds are never emitted by `get`.

Raw `get` writes one field followed by a newline, unless `--no-newline` is set.
Text fields are unquoted; structured fields such as tags, URLs, and password history use compact JSON.
Use `--field custom:NAME` to select a custom field whose name overlaps a built-in field.

`list` and `search QUERY` preserve vault order.
Text output has one line per record: full ID, kind, `active` or `expired`, and a quoted name separated by tabs.
Passkey rows append the relying party ID, display name, and creation time.
`--json` uses the same schema version and redacted record shape as `get --json`, with an additional `expired` boolean per record.
Neither command has a reveal mode.
A search with no matches succeeds with no text rows or an empty JSON record array.

`edit SELECTOR` accepts the same complete record document and input sources as `add`, using the existing record's kind.
It captures the base version before reading the replacement and prints the unchanged ID on success.
`rm SELECTOR` publishes a deletion with no stdout and warns on stderr that earlier backups and Git history can still contain the record.
Both recheck the captured version under the write lock; an intervening change or deletion is a conflict.

Command surface ([cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) settles input, output, defaults, and exit codes):

| Command                                       | Purpose                                              | Requirements |
| --------------------------------------------- | ---------------------------------------------------- | ------------ |
| `briarcrypt init`                                 | Create a vault, check password strength, warn about password loss | UNLOCK-1, UNLOCK-8, UNLOCK-11 |
| `briarcrypt add`                                  | Add a record; secret value from prompt, stdin, or fd | MANAGE-1, CLI-2     |
| `briarcrypt get <record>...`                      | Print one field (TTY-guarded unless `--reveal`) or batch `--json` | MANAGE-2, CLI-3, CLI-4 |
| `briarcrypt list`, `briarcrypt search <q>`            | Show records without secret values                   | MANAGE-6, MANAGE-8     |
| `briarcrypt edit <record>`, `briarcrypt rm <record>`  | Change (with concurrency check) or delete by ID, prefix, or name | MANAGE-3, MANAGE-4     |
| `briarcrypt exec --env VAR=REC[:FIELD] -- <cmd>`  | Run one child process with secrets in its environment | CLI-9          |
| `briarcrypt gen`                                  | Generate a password or passphrase                    | GEN-1 to GEN-9            |
| `briarcrypt passwd`                               | Change the Master_Password (and optionally raise KDF cost) | UNLOCK-7, UNLOCK-11    |
| `briarcrypt rekey`                                | Rotate the DEK, increment `key_epoch`, drop hardware slots | UNLOCK-10, UNLOCK-11   |
| `briarcrypt recover`                              | Restore from the Backup_File                         | STORE-10, STORE-11   |
| `briarcrypt copy <record>`                        | Copy with clearing                                   | CLIP-1 to CLIP-9            |
| `briarcrypt otp <record>`                         | Show a code (standalone `otp` or `login` with `otp`) | OTP-1 to OTP-9           |
| `briarcrypt import <provider>`                    | Import from 1Password, Bitwarden, LastPass, or Apple Passwords | IMPORT-1 to IMPORT-13           |
| `briarcrypt sync`, `briarcrypt sync clone <remote>`   | Git sync or second-machine clone setup               | SYNC-1 to SYNC-14           |
| `briarcrypt tui` (or no subcommand on a terminal) | Start the TUI                                        | TUI-1 to TUI-7            |

#### Input, output, and defaults

- Secret input: a terminal prompt with echo off, standard input, or an inherited file descriptor; never an environment variable or a stored password file.
  `--password-fd N` and `--password-stdin` are the scripted forms.
  There is no `--password VALUE` flag.
  At most one input per CLI invocation may read from standard input (`stdin`): combining `--password-stdin` with reading a secret value, JSON payload, or import export from `stdin` is rejected with a usage error (exit code 2) naming `--password-fd N` as the remedy.
- Child-process environment injection (`briarcrypt exec`): `briarcrypt exec --env VAR=RECORD[:FIELD] ... -- <command> [args...]` unlocks the vault once, injects the requested secrets as environment variables into that single child process (spawned directly without a shell), zeroizes its own buffers before waiting, and exits with the child's status.
  The threat model documents the exposure of environment variables within the child's process tree.
- Precedence: command line, then environment (`BRIARCRYPT_VAULT`, `BRIARCRYPT_CLIPBOARD_SECONDS`, `BRIARCRYPT_AUTOLOCK_SECONDS`), then the Config file (TOML in the platform config directory, mode 0600), then defaults.
- The TUI auto-lock timeout defaults to 300 seconds, and the clipboard interval to 45 seconds.
  Both are configurable within fixed bounds: clipboard 5 to 600 seconds, auto-lock 10 to 3,600 seconds.
- Default field: `get` prints the `password` field of a `login` record, the `token` of an `api_key`, the `body` of a `note`, and the `private_key` of an `ssh_key`.
  `--field NAME` selects another built-in or custom field.
  OTP codes come from `briarcrypt otp` (which works for `otp` records and `login` records with an attached `otp`), never from `get`.
- Output and TTY guard: when standard output is a terminal (TTY) and `--json` is not used, `get` refuses to print a raw secret unless `--reveal` is passed, pointing the user to `briarcrypt copy` or `--reveal` so secrets do not land in terminal scrollback by accident.
  When standard output is not a TTY (piped or redirected) or `--reveal` is passed, `get` prints only the requested field and a trailing newline to stdout, unless `--no-newline`.
  `--json` outputs a versioned document that omits secret values unless `--reveal` is given, and `briarcrypt get --json [--reveal] <record>...` accepts multiple record selectors in one call to amortize key derivation in scripts.
- The CLI refuses to read a password from a terminal when stdin is not a terminal and no password option is given, and exits with a usage error.
- Shell completions are generated statically from flag and subcommand definitions and never unlock the vault or complete record names or IDs.

Exit codes: 0 success, 2 usage error, 10 Unlock_Failure, 11 not found, 12 lock contention, 13 conflict, 14 input or output error, 15 corrupt or unsupported vault.
A command that needs the password but has no terminal, no stdin, and no file descriptor fails with a usage error instead of hanging.

### Unlock_Agent (post-MLP)

Specified in [unlock-agent](decisions/unlock-agent.md) and AGENT-1 to AGENT-14.
It is a third consumer of `Vault_Service`, not a new storage path: the agent holds the DEK, and each request reads, authenticates, decrypts, answers, and zeroizes the snapshot under the same `vault.lock`.
The CLI gains `briarcrypt unlock` and `briarcrypt lock`.
The agent code lives in the `briarcrypt` binary crate so that Core stays free of sockets and `unsafe`.

#### Proposed design

Not yet accepted; it changes as the proposal does.

Use option 2, off by default, after the beta.

##### Enabling and lifecycle

- Disabled unless `agent.enabled = true` in Config.
  While disabled, the CLI never starts or connects to an agent.
- `briarcrypt unlock` prompts for the password and starts an agent for that vault (one agent per vault ID).
  `briarcrypt lock` zeroizes the key and stops it.
- Defaults: idle timeout 300 seconds, absolute lifetime 1 hour.
  Both configurable (idle 10 to 3,600 seconds; lifetime up to 12 hours).
  The agent exits at whichever limit comes first.
- If the agent is enabled but unreachable or expired, the CLI says so and prompts for the password.
  It never fails silently or retries in a loop.

##### Resident state

- The agent holds the DEK and the vault path only.
  It does not keep the decrypted snapshot between requests.
  Each request reads, authenticates, and decrypts the snapshot, answers, and zeroizes the plaintext.
- The agent performs all operations itself, using the same `Vault_Service`, the same `vault.lock`, and the same publication path as the CLI (STORE-1 to STORE-14).
  A CLI without an agent can still run concurrently, because both take the lock.

##### Transport and access control

- A Unix domain socket in a per-user directory: `$XDG_RUNTIME_DIR/briarcrypt` on Linux and a per-user private directory on macOS (verify the exact location when implementing).
  The directory must be owned by the current user with mode 0700, or the agent refuses to start.
  Stale sockets are removed only after confirming that no agent answers.
- The agent checks the peer's user ID (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) and refuses any other user.
  It cannot distinguish one program from another running as the same user.
  The threat model says so.
- The protocol is a versioned, length-prefixed message format with a size limit and strict parsing.
  A version mismatch gives an error that names `briarcrypt lock` as the fix.
- Secret values appear in a response only when the request asks for them explicitly.

##### Hardening (best effort, reported when unavailable)

- Disable core dumps and ptrace attach (`PR_SET_DUMPABLE` on Linux, `PT_DENY_ATTACH` on macOS), lock key pages in memory, and zeroize on exit and on every signal the agent can handle.
- The platform calls live in the single `unsafe` module of the `briarcrypt` binary crate ([crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md)).
  If locking memory fails (for example a low `RLIMIT_MEMLOCK`), the agent starts, prints a warning, and the CLI shows it.
- The agent never logs secrets, request bodies, or response bodies.

##### Re-authentication

- Changing the master password, enrolling or removing a hardware credential, and restoring a backup require typing the password even when the agent is unlocked.

##### Out of scope

- The TUI keeps its own in-process session.
  Connecting it to the agent is a later decision.
- Windows, remote or forwarded agents, multiple users, and storing the key anywhere outside the agent process.

#### Verification

Example and integration tests for AGENT-1 to AGENT-14 on Linux, and on macOS if it is supported by then ([linux-first](decisions/linux-first.md)): socket directory checks, wrong-user refusal where testable, idle and lifetime expiry with an injected clock, `lock`, version mismatch, concurrent CLI and agent writes, and fallback to prompting.
A fuzz target for the protocol parser.
A manual review against the threat model before release.

#### Open questions

- Is a per-vault agent the right unit, or one agent per user with several vaults?
- Should the TUI use the agent when it is running?
- What are the exact macOS socket location and `LOCAL_PEERCRED` behavior on current releases?
- Does a hardware-credential unlock ([hardware-unlock](decisions/hardware-unlock.md)) start the agent too?
  (Proposed: yes, with the same limits.)

### KDBX_Bridge (post-MLP)

Specified in [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md) and KDBX-1 to KDBX-15.
It lives in `briarcrypt-core` with no terminal dependency.
Stage 1 (`briarcrypt export kdbx <path>`) writes an encrypted KDBX 4 file (ChaCha20, Argon2id at or above [password-key-wrapping](decisions/password-key-wrapping.md) defaults, inner protected stream for secrets) through an exclusive temporary file and atomic rename, using each record's 16-byte `id` as the entry UUID and mapping `group:<path>` tags to KDBX groups.
Stage 2 (`briarcrypt import kdbx <path>`) authenticates the KDBX file with `Export_Password`, performs a three-way merge by entry UUID against a local DEK-encrypted `KDBX_Base` file in `Vault_Directory`, publishes through `Vault_Service::apply`, and rewrites the KDBX file while preserving unrepresentable KDBX data.

#### Proposed design

Not yet accepted; it changes as the proposal does.

Use option 5, delivered in two stages after the beta release.

##### Non-goals

- A Briarcrypt mobile app or browser extension.
- Making KDBX the primary or only storage format.
- Network transport for the KDBX file.
  The user chooses how the file travels (Syncthing, a file share, or USB); Briarcrypt reads and writes a local path.
- KDBX 3.1 or older formats, KDB, key files, challenge-response composite keys, and binary attachments in the first version of the bridge.

##### Stage 1: one-way encrypted export (`briarcrypt export kdbx <path>`)

- Writes a KDBX 4 file containing every `Secret_Record` that has a mapping, without modifying the Vault (KDBX-1).
- Reads `Export_Password` from a non-echoing terminal prompt, standard input, or an inherited file descriptor, never from a command-line argument (KDBX-2), and enforces the single-stdin rule of [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md).
- Encrypts the KDBX 4 outer layer with ChaCha20 and derives the composite key with Argon2id using parameters no lower than the creation defaults in [password-key-wrapping](decisions/password-key-wrapping.md) (65,536 KiB, 3 iterations, 1 lane).
  Protects every secret field in the inner XML stream with KDBX inner protected-stream encryption (ChaCha20) (KDBX-3).
- Writes the target file through the atomic pattern of [atomic-vault-updates](decisions/atomic-vault-updates.md): an exclusively created temporary file in the target directory with mode 0600, `fsync`, rename over `<path>`, and directory `fsync`, with no plaintext temporary file (KDBX-4, KDBX-5).
  The target path lives outside `Vault_Directory` and does not use `vault.lock`.
- Replaces an existing target file only if it authenticates under `Export_Password` and carries Briarcrypt's vault marker matching this vault's 16-byte Vault ID; otherwise refuses unless `--replace` is given (KDBX-6).
- Uses each record's 16-byte `id` directly as its KDBX entry UUID (KDBX-7, [record-schema](decisions/record-schema.md)).
- Reports any record kind or field with no KDBX mapping by count and name only, never by value (KDBX-8).
- After export, states that the KDBX file is a second copy of the secrets, that edits made in other apps are not read back in Stage 1, and that deleting a record in Briarcrypt does not remove it from copies already synced to other devices (KDBX-9).

##### Field and group mapping

Confirm exact attribute names against current KeePassXC and KeePassDX releases before accepting [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md):

| Briarcrypt | KDBX 4 entry |
| --- | --- |
| `id` (16 bytes) | Entry UUID |
| `name` | `Title` |
| `login.username` | `UserName` |
| `login.password` | `Password` (protected) |
| `login.urls[0]` | `URL` |
| `login.urls[1..]` | Additional URL string fields (`KP2A_URL_1`, `URL_1`, or current KeePassXC/KeePassDX convention) |
| `api_key.token` | `Password` (protected), with `api_key.service` in a custom field |
| `notes` (or `note.body` on `note` records) | `Notes` |
| `description` | Custom string field `briarcrypt:description` when non-empty |
| `tags` | Entry tags; a single `group:<path>` tag maps to the KDBX group hierarchy (root group when absent) |
| `custom_fields` | Custom string fields, protected when `secret` is `true` |
| `login.otp` or standalone `otp` | `otp` protected string field holding the serialized `otpauth://` URI |
| `password_history` (`login` and `api_key`) | Entry `<History>` records |
| `created_at`, `updated_at` | `Times/CreationTime`, `Times/LastModificationTime` |
| `expires_at` | `Times/ExpiryTime` with `Times/Expires = true` |
| `passkey`, `ssh_key` | Mapped to documented KeePassXC attributes if stable when the proposal is accepted; otherwise reported as unsupported by kind and count |

##### Stage 2: reading changes back (`briarcrypt import kdbx <path>`)

- Authenticates the KDBX 4 file with `Export_Password` before reading any entry; authentication failure leaves the Vault unchanged (KDBX-10).
- Performs a three-way merge by entry UUID against `KDBX_Base` (the local encrypted record of the Vault state at the last KDBX export or merge for that target), following the conflict rules of [git-sync](decisions/git-sync.md): a change on one side takes that side; a change on both sides, or a change on one and a deletion on the other, is a conflict the user resolves; timestamps never pick a winner (KDBX-11).
- Detects KDBX-side deletions from the KDBX `<DeletedObjects>` list when present and from absence relative to `KDBX_Base` otherwise.
  If no `KDBX_Base` exists yet, differing entries are reported as conflicts and no record is deleted (KDBX-12).
- Validates all imported and merged records under RECORD-4 before writing, supports `--dry-run`, publishes the merged Vault through the STORE-1 to STORE-14 lock and atomic path, and then rewrites the KDBX file and updates `KDBX_Base` (KDBX-13).
- Stores `KDBX_Base` in `Vault_Directory` encrypted under the Vault's DEK with mode 0600, written under `vault.lock` and never transferred by Git sync (KDBX-14).
- Reports any KDBX data that Briarcrypt cannot represent (such as binary attachments, unknown XML elements, or auto-type rules) by name and preserves it intact when rewriting the KDBX file (KDBX-15).

##### Architecture and dependencies

- `KDBX_Bridge` lives in `briarcrypt-core` with no terminal dependency.
- Evaluate the Rust `keepass` crate (or a dedicated KDBX 4 codec in `briarcrypt-core` using existing RustCrypto primitives) under [crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md), because KDBX parsing processes untrusted input and handles key material.

#### Verification

- Property tests: export followed by read-back returns equal records for all mapped fields; no secret string appears in plaintext in the KDBX file; unauthenticated KDBX files leave the Vault untouched; Stage 2 three-way merge never silently picks a winner on conflicting edits.
- Interoperability test in CI opening a Briarcrypt-exported KDBX 4 file with `keepassxc-cli`, plus a manual checklist with KeePassDX.
- Fuzz target on the KDBX 4 reader.

#### Open questions

1. Should the vault marker inside the KDBX database store the 16-byte Vault ID in `<CustomData>` so `export kdbx` can recognize files it wrote for this vault?
2. Should Stage 2 preserve unrepresentable KDBX entry data (attachments, auto-type rules) by retaining opaque entry XML in `KDBX_Base`, or refuse to overwrite entries carrying unrepresentable data unless confirmed?
3. Should a vault support multiple KDBX targets (one `KDBX_Base` per target ID) so a user can keep separate phone and desktop exports?
4. Should `export kdbx` support filtering by tag (`--tag mobile`) so a phone database carries only selected records?
5. Should `export kdbx` always prompt for a distinct `Export_Password` by default to isolate phone compromise from the primary Master_Password?

### Offline Recovery Key (post-MLP)

Specified in [offline-recovery-key](decisions/offline-recovery-key.md) and RECOVERY-1 to RECOVERY-9.
Format version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) in the envelope codec so post-MLP vaults can enroll at most one opt-in 256-bit offline `Recovery_Key` without a format migration.
`briarcrypt recovery enable` authenticates with the Master_Password, generates the key from `CryptoRng`, displays it once with a checksum, and writes the type 3 slot.
`briarcrypt recovery reset-password` verifies the recovery slot's key commitment, unwraps the DEK, replaces the password slot at index 0, removes the consumed type 3 slot, and publishes through `Vault_Service`.
`rekey` removes any type 3 slot.

#### Proposed design

Not yet accepted; it changes as the proposal does.

Use option 3, off by default, after the beta release.
Reserve slot type 3 in format version 1 before the beta freeze ([hardware-unlock](decisions/hardware-unlock.md)).

##### Slot type 3 layout

The reserved slot is specified in [vault-format.md](vault-format.md#recovery-slot-type-3-reserved).

##### Lifecycle and commands

- **Enrollment (`briarcrypt recovery enable`):**
  1. Requires authenticating with the current Master_Password (even if a hardware key or the post-MLP unlock agent is active).
  2. Generates 32 random bytes (256 bits) from the OS cryptographic RNG and encodes them as grouped Base32 characters with an embedded checksum (so transcription typos are caught offline before key derivation).
  3. Displays the `Recovery_Key` once (requiring `--reveal` on a terminal or writing to stdout when piped, never to logs or argv) and requires user confirmation before publishing the new type-3 slot through [atomic-vault-updates](decisions/atomic-vault-updates.md).
     If a type-3 slot already exists, replaces it only when `--rotate` is passed.
  4. Briarcrypt never writes the `Recovery_Key` to any file, Config, or Git repository.
- **Password reset (`briarcrypt recovery reset-password`):**
  1. Reads the `Recovery_Key` from a non-echoing prompt, standard input, or file descriptor (never argv; single-stdin rule of [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) applies) and reads a new Master_Password.
  2. Validates the checksum, derives the slot key commitment and wrapping key, verifies the commitment in constant time, and unwraps the DEK.
     A wrong `Recovery_Key` after checksum validation returns the standard `Unlock_Failure`.
  3. Replaces the password slot at index 0 with a new password slot derived from the new Master_Password, removes the consumed type-3 recovery slot (or rotates it if requested) so a used recovery sheet cannot be reused silently, and publishes atomically under STORE-1 to STORE-14.
- **Revocation (`briarcrypt recovery disable`) and `rekey`:**
  - `briarcrypt recovery disable` authenticates with the Master_Password and removes the type-3 slot.
  - Because a stolen recovery key plus any historical snapshot from the same `key_epoch` exposes that epoch's DEK (just like an old password or lost hardware key), `briarcrypt rekey` ([vault-rekeying](decisions/vault-rekeying.md)) removes any type-3 recovery slot alongside hardware slots when rotating the DEK.
- **Git sync ([git-sync](decisions/git-sync.md)):**
  - The recovery slot is part of the envelope's wrapping slot list and merges under the existing slot-list merge rule, with a user notice whenever a remote slot-list change enables, rotates, or disables the recovery slot.

#### Verification

- Property tests: enrolling a recovery key, forgetting the password, and running `reset-password` with the recovery key restores full access under the new Master_Password with identical records, invalidates the old Master_Password and the consumed recovery key, and leaves the DEK and `key_epoch` unchanged; any wrong recovery key returns `Unlock_Failure`; `rekey` removes any enrolled recovery slot.
- Envelope decoder tests cover slot type 3 body length (120 bytes) and reject duplicate type-3 slots.

#### Open questions

1. Should the human-readable encoding use grouped Base32 characters with a CRC/BLAKE2 checksum, or a 24-word phrase from the embedded EFF word list with a checksum word?
2. Should `reset-password` automatically generate and display a replacement recovery key in the same operation, or leave the recovery slot disabled until the user runs `briarcrypt recovery enable` again?

### TUI

An event loop with three screens: unlock, list (with incremental search), and record detail or edit.
Secret values are masked until the user presses a reveal key.
A timer locks the vault after the auto-lock timeout.
A panic hook and a drop guard restore the terminal.
The TUI keeps edits in a draft that survives resize and is committed through `apply` when the user saves.

Its default colors are the Estate palette's, by role, as [tui-estate-palette](decisions/tui-estate-palette.md) sets them, and color is never the only indication of focus, selection, state, or severity.

#### Colors

| Role | Estate color | Use |
| :--- | :--- | :--- |
| Background | `bg` `#14060B` | Main canvas |
| Surface | `panel` `#241018` | Panels and dialogs |
| Text | `fg` `#F6ECE4` | Body and labels |
| Secondary text | `muted` `#D9C3C8` | Hints and metadata |
| Selection | `selection` `#4A1A2C` behind `fg` | The selected row, always with a visible marker |
| Focus | `lilac` `#A99BD8` | The focused pane's border and cursor, always with a visible marker |
| Accent | `rose` `#E85D8F` | Highlights, and destructive actions with explicit labels |
| Error | `red` `#E0445E` | Errors, on Background only |
| Success | `mint` `#8FB573` | Confirmed success |
| Warning | `peach` `#E3B36A` | Warnings and decisions that need attention |

The TUI takes the colors from one table in its code, named after these roles, and a test checks that table against this one.
`red` appears only on Background, where it measures 4.86:1; on Surface or Selection it would fall below 4.5:1.
The defaults assume a dark terminal; how a light terminal or `NO_COLOR` is handled is settled by the TUI's own task before it ships.

Measured on 2026-12-14 with the WCAG 2 contrast formula, on Estate as Hallow's `theme/palette.json` had it at commit `5d5b2d9`:

| Text color | On `bg` `#14060B` | On `panel` `#241018` | On `selection` `#4A1A2C` |
| :--- | ---: | ---: | ---: |
| `fg` `#F6ECE4` | 17.01 | 15.52 | 12.23 |
| `muted` `#D9C3C8` | 11.87 | 10.83 | 8.53 |
| `lilac` `#A99BD8` | 7.89 | 7.20 | 5.67 |
| `rose` `#E85D8F` | 6.03 | 5.50 | 4.33 |
| `red` `#E0445E` | 4.86 | 4.44 | 3.50 |
| `mint` `#8FB573` | 8.51 | 7.76 | 6.12 |
| `peach` `#E3B36A` | 10.30 | 9.40 | 7.40 |

WCAG AA asks for 4.5:1 for normal text.
The table is measured again whenever the color table changes.

## Data Models

The snapshot, its record fields by kind, the vault directory, and the envelope are specified in [vault-format.md](vault-format.md).

### Error model

```rust
pub enum VaultError {
    UnlockFailure,                      // wrong password, bad wrap, bad payload tag (one value)
    Format(FormatError),                // structural problems found before any key derivation
    UnsupportedVersion(u16),
    NotFound,
    Validation(ValidationError),
    SizeLimit,
    Lock,                               // contention
    Conflict(ConflictInfo),
    Io(IoErrorKind),                    // includes uncertain sync results
    Platform(MissingPrimitive),
}
```

No variant carries secret data, and none formats one.
`UnlockFailure` has no payload so callers cannot tell its causes apart.

## Error Handling

| Situation                                                  | Behavior                                     | Requirements  |
| ---------------------------------------------------------- | -------------------------------------------- | ------------- |
| Wrong password, bad wrap, bad payload tag                  | `UnlockFailure`, no detail                   | UNLOCK-5           |
| Truncated, trailing, bad version, bad length, bad KDF cost | `Format` or `UnsupportedVersion`, before KDF | FORMAT-2, FORMAT-3, FORMAT-8 |
| Existing vault on create                                   | Refuse, file unchanged                       | UNLOCK-3           |
| Lock held by another writer                                | `Lock`, nothing modified                     | STORE-4           |
| Failed or uncertain fsync, write, close, rename            | `Io`, never report saved                     | STORE-8           |
| Failure before rename                                      | Old file intact                              | STORE-7           |
| Active file invalid                                        | Offer backup recovery after authentication   | STORE-10          |
| Both generations invalid                                   | Report, no reset                             | STORE-12          |
| Invalid record                                             | `Validation`, vault unchanged                | RECORD-4           |
| Snapshot would exceed 64 MiB                               | `SizeLimit`, vault unchanged                 | FORMAT-7           |
| Missing platform primitive                                 | `Platform`, name the primitive, no fallback  | BUILD-9          |
| Clipboard unavailable                                      | Error, never print the secret                | CLIP-6           |
| Bad import                                                 | Reject whole import, vault unchanged         | IMPORT-4          |
| Remote fails authentication                                | Reject, local unchanged                      | SYNC-7          |
| Conflict                                                   | Return both sides, no winner                 | SYNC-5          |

Error text goes through a single renderer that takes only the error variant, never a record or password, so it cannot contain a secret (CLI-6).

## Secret handling in memory

Passwords, keys, and decrypted values live in `Secret<T>`, a wrapper that zeroizes on drop, redacts `Debug` and `Display`, and exposes the value only through an explicit `expose()` call.
`expose()` call sites are listed by a CI grep so reviews can focus on them.
Comparisons of tags and secrets use a constant-time function.
Core dumps are disabled at startup where the platform allows it.
Rust cannot guarantee that every copy is erased (for example terminal buffers, swap, or reallocated `String`s), so these steps reduce exposure and the threat model says so.

## Requirement coverage

| Requirement                 | Design sections                        | Primary tests                                      |
| --------------------------- | -------------------------------------- | -------------------------------------------------- |
| UNLOCK-1 to UNLOCK-12: Vault creation and unlock | Vault_Service, Crypto, Error model     | Properties 1, 3, 7; examples                       |
| FORMAT-1 to FORMAT-10: Format integrity | Envelope codec, Data models            | Properties 2, 3, 4, 5, 6                           |
| STORE-1 to STORE-14: Atomic persistence | Publication sequence, Filesystem trait | Properties 8, 9; examples                          |
| RECORD-1 to RECORD-10: Record model | Data models, Record model              | Properties 1, 10, 11; examples                     |
| MANAGE-1 to MANAGE-8: Management and search | Vault_Service, CLI                     | Property 10; examples                              |
| GEN-1 to GEN-9: Password generation | Password_Generator                     | Properties 12, 23                                        |
| CLI-1 to CLI-9: CLI | CLI, Config, Error model               | Properties 17, 18, 19; CLI examples                |
| TUI-1 to TUI-7: TUI | TUI                                    | TUI examples with a test backend                   |
| CLIP-1 to CLIP-9: Clipboard | Clipboard_Service                      | Properties 15, 16; platform integration tests      |
| OTP-1 to OTP-9: OTP | OTP_Engine                             | Properties 13, 14; RFC vectors                     |
| PASSKEY-1 to PASSKEY-6: Passkeys | Passkey_Manager, [passkey-scope](decisions/passkey-scope.md)              | Examples                                           |
| HW-1 to HW-8: Hardware unlock | [hardware-unlock](decisions/hardware-unlock.md)                               | Property 22; integration with a device or emulator |
| IMPORT-1 to IMPORT-13: Import | Import_Adapters                        | Property 20; fixtures per provider                 |
| SYNC-1 to SYNC-14: Git sync | Sync_Engine, [git-sync](decisions/git-sync.md)                  | Property 21; integration with a local bare repo    |
| HYGIENE-1 to HYGIENE-6: Secret hygiene | Secret handling in memory              | Property 18; smoke tests                           |
| BUILD-1 to BUILD-4: Performance | Testing strategy                       | Benchmarks                                         |
| BUILD-5 to BUILD-12: Platform and build | Testing strategy, CI                   | CI smoke checks                                    |
| CLI-10 to CLI-14: Configuration | Config                                 | Property 17; examples                              |
| HYGIENE-7 to HYGIENE-14: Security boundaries | threat-model.md, README                | Documentation review                               |
| BUILD-13 to BUILD-17: Development constraints | Overview, [decision-gates](decisions/decision-gates.md) | Dependency check in CI                             |
| AGENT-1 to AGENT-14: Unlock agent (post-MLP) | Unlock_Agent, [unlock-agent](decisions/unlock-agent.md)                 | Example and integration tests; protocol fuzz target |
| KDBX-1 to KDBX-15: KDBX bridge (post-MLP) | KDBX_Bridge, [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md)                  | Property, `keepassxc-cli` interop, and fuzz tests  |
| RECOVERY-1 to RECOVERY-9: Recovery key (post-MLP) | Offline Recovery Key, [offline-recovery-key](decisions/offline-recovery-key.md)         | Property and CLI integration tests                 |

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

_For any_ valid envelope value, including `key_epoch >= 1` and any allowed number and order of wrapping slots, `decode(encode(envelope))` returns an equal envelope, and `encode` produces exactly the byte layout of [vault-format.md](vault-format.md), with no trailing bytes.

**Validates:** FORMAT-1

### Property 3: Authenticated header, key commitment, and payload

_For any_ valid vault file and any single-byte change inside the authenticated region (including the 32-byte slot key commitment) that leaves the envelope structurally valid, and _for any_ wrong password, unlock returns `UnlockFailure` (the same value in every case), and no plaintext is parsed.

**Validates:** UNLOCK-4, UNLOCK-5, FORMAT-4, FORMAT-10

### Property 4: Structural rejection before key derivation

_For any_ byte string that is truncated, has trailing bytes, has an unsupported version, has `key_epoch == 0`, declares a length beyond the limit, or declares Argon2id parameters outside the [password-key-wrapping](decisions/password-key-wrapping.md) bounds, and _for any_ Master_Password containing a NUL byte, the operation rejects the input before performing any key derivation or any allocation larger than the documented bound.

**Validates:** UNLOCK-12, FORMAT-2, FORMAT-3, FORMAT-8, HW-8

### Property 5: Fresh nonces on every write

_For any_ vault state, saving it twice produces two files whose payload nonces differ and whose ciphertexts differ.

**Validates:** FORMAT-5

### Property 6: Plaintext does not appear in the file

_For any_ set of records whose strings are at least 16 bytes of random content, and _for any_ Master_Password of at least 16 random bytes, no such string, and not the password, appears as a byte subsequence in `vault.rsk`, `vault.rsk.bak`, or any temporary file at any point of a save.

**Validates:** UNLOCK-6, FORMAT-6, STORE-13

### Property 7: Password change and rekey preserve content

_For any_ vault and any new Master_Password different from the old one: after `change_password` (including with increased Argon2id parameters within [password-key-wrapping](decisions/password-key-wrapping.md) bounds), the new password unlocks the vault and returns identical records, `key_epoch` and the DEK are unchanged, the old password returns `UnlockFailure`, and the salt, key commitment, wrap nonce, and payload nonce all differ from before; after `rekey`, the new password unlocks the vault and returns identical records, `key_epoch` increases by 1, the DEK differs from before, all hardware slots are removed, and both the old password and the old DEK fail authentication.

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

## Open design questions

These are tracked for post-MLP work and must be closed before the issue that implements them.

1. Agent unit (per vault or per user), TUI use of the agent, and macOS socket details ([unlock-agent](decisions/unlock-agent.md), post-MLP).
2. KDBX vault marker representation, preservation of unrepresentable KDBX entry elements, multi-target `KDBX_Base` support, and tag-filtered export ([kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md), post-MLP).
3. Recovery key human-readable encoding (grouped Base32 vs. 24-word EFF phrase with checksum) and whether `reset-password` rotates or disables the slot by default ([offline-recovery-key](decisions/offline-recovery-key.md), post-MLP).
