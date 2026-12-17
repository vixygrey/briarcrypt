# Design Document: Briarcrypt

## Overview

This document describes how Briarcrypt satisfies the [requirements](requirements.md).
All MLP architecture decisions are settled in Accepted ADRs in the [ADR index](decisions/README.md) and are summarized here rather than repeated; only post-MLP [ADR 0014](decisions/0014-unlock-agent.md), [ADR 0016](decisions/0016-kdbx-export-and-sync-target.md), and [ADR 0017](decisions/0017-offline-recovery-key.md) remain Proposed.
The threat model is in [threat-model.md](threat-model.md).

### Key decisions

| Decision                                  | Choice                                                                 | Source              |
| ----------------------------------------- | ---------------------------------------------------------------------- | ------------------- |
| Storage                                   | One encrypted snapshot per vault, rewritten in full                    | ADR 0001            |
| Encryption                                | Random DEK, XChaCha20-Poly1305, NFC-normalized Argon2id + HKDF key commitment; explicit DEK rekeying | ADR 0002, 0015      |
| Durability                                | Lock, encrypted backup, temp file, fsync, rename; optimistic concurrency on edit | ADR 0003            |
| Structure                                 | A terminal-independent Core library plus a binary with the CLI and TUI | ADR 0004 |
| Record schema                             | One JSON schema for 6 kinds (including `ssh_key`, `notes`, login OTP, `password_history`, unique `custom_fields`, stable 16-byte IDs), fixed before beta | ADR 0005 |
| CLI input and session model               | No secrets in argv; single stdin source; name/prefix lookup; TTY guard; batch `get`; `exec`; no agent in MLP | ADR 0006 |
| Unlock agent (post-MLP)                   | Opt-in, off by default; holds only the DEK                             | ADR 0014 (Proposed) |
| KDBX 4 export and sync target (post-MLP)  | Encrypted KDBX 4 export and three-way merge against a local `KDBX_Base` | ADR 0016 (Proposed) |
| Offline recovery key (post-MLP)           | Opt-in 256-bit recovery key in reserved v1 slot type 3; cleared on use or `rekey` | ADR 0017 (Proposed) |
| Clipboard clearing from a short-lived CLI | Detached watcher: hash comparison on macOS, hardened selection owner on Linux | ADR 0007 |
| Password generation                       | Rejection sampling over classes; EFF large list for passphrases        | ADR 0008 |
| OTP                                       | RFC 4226 and RFC 6238, `otpauth://` import, standalone or login-attached | ADR 0009 |
| Hardware unlock                           | Multi-slot v1 envelope with `key_epoch` and key commitment; FIDO2 hmac-secret slot; password slot mandatory | ADR 0010, 0015 |
| Passkeys                                  | Record management only in the MLP                                      | ADR 0011 |
| Import                                    | Stream into memory, validate, then one publication                     | ADR 0012 |
| Git sync                                  | Single blob; three-way merge against a local base file (`key_epoch`-aware, HOTP counter merge); `git` executable behind a transport trait | ADR 0013, 0015 |

### Design constraints taken from the requirements

- The Core has no dependency on terminal libraries (Requirement 8.6, 20.2).
- Every Vault change goes through one publication path (Requirements 3, 5.1, 13.3, 14.8).
- Secrets travel through typed wrappers that redact on display (Requirement 15.4).
- Format version 1 stays open until the first beta tag.
  Before that tag no vault exists outside developer machines, so ADR 0005 can complete the v1 record schema without a migration.
  After the tag, version 1 is frozen and any change needs a new version (Requirement 2.9).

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

## Components and Interfaces

The signatures below are design-level Rust and show shape, not final code.

### Module layout (ADR 0004)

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

### Filesystem trait

All writes go through a `Filesystem` trait with `open_exclusive`, `write`, `sync_file`, `rename`, `rename_noreplace`, `sync_dir`, and `lock`.
The real implementation uses the operating system.
The test implementation records every call and can fail or "crash" after any call.
This is what makes Requirement 3 testable (Properties 8 and 9).

### Crypto and the KDF policy

`KdfPolicy` carries the Argon2id minimums, maximums, and creation defaults from ADR 0002: 65,536 KiB, 3 iterations, 1 lane at creation, with bounds up to 1,048,576 KiB, 10 iterations, 4 lanes.
Production code uses a constant policy.
Tests may construct a cheaper policy only behind a `test-kdf` feature that the release build rejects.
A separate set of tests runs at full production cost so that the real bounds stay exercised.

The `CryptoRng` trait wraps the operating system RNG.
Tests inject a seeded RNG to get reproducible vectors, and one test asserts that the production type is backed by the OS RNG (Requirement 1.2 and 6.1 cannot be tested by observation).

### Envelope codec

`envelope::decode(bytes) -> Result<Envelope, FormatError>` validates in this order: total size bound, magic, version, `key_epoch >= 1`, header size bound, slot count, slot order and types, slot body lengths (132 bytes for password slots, 139 + credential ID length for hardware slots), Argon2id bounds on the password slot, declared payload length against remaining bytes, and no trailing bytes.
It returns before any allocation sized by an untrusted field and before any key derivation.
`envelope::encode` writes the exact layout of ADR 0010.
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
See ADR 0008 for bounds and [third-party notices](../crates/briarcrypt-core/data/THIRD_PARTY_NOTICES.md) for attribution.

### OTP_Engine

HOTP follows RFC 4226 and TOTP follows RFC 6238 with SHA-1, SHA-256, and SHA-512.
TOTP takes the time as an input (`totp(seed, algo, digits, period, unix_time)`) so tests need no clock.
`remaining_seconds(period, unix_time)` returns a value in `1..=period`.
HOTP use goes through `apply(Change::AdvanceHotpCounter)` and the code is returned only after the publication succeeds (Requirement 10.4).
`otpauth://` parsing is a pure function with a matching serializer.
See ADR 0009.

### Passkey_Manager

Stores and lists passkey records and deletes them through `apply`.
It exposes no accessor that returns private key bytes to a Frontend.
Whether Briarcrypt also acts as an authenticator is decided in ADR 0011 and is outside the MLP.

### Clipboard_Service

```rust
pub trait ClipboardBackend { fn read(&self) -> Result<Option<Secret<String>>, ClipError>; fn write(&mut self, v: &Secret<String>) -> Result<(), ClipError>; fn clear(&mut self) -> Result<(), ClipError>; }
```

`copy(value, interval)` writes the value and schedules a clear.
The TUI schedules in-process.
For the short-lived CLI, `copy` starts a detached watcher receiving its input over standard input, never through argv: on macOS, the system pasteboard holds the bytes and the watcher receives only the SHA-256 hash and deadline, clearing at the deadline if the pasteboard hash still matches; on Linux (X11 and Wayland), selections require a live owner, so the watcher holds the secret in a zeroizing buffer (core dumps disabled, best-effort `mlock`), serves paste requests, exits immediately if another application takes selection ownership, and clears and zeroizes at the deadline.
If clearing cannot be guaranteed, the CLI tells the user (Requirement 9.4) and, when non-interactive without `--allow-no-clear`, refuses to copy (Requirement 9.9).
See ADR 0007.
The macOS watcher is designed but not built for the MLP (ADR 0020).

### Import_Adapters

Each adapter implements `parse(reader) -> Result<ImportPlan, ImportError>`.
`ImportPlan` contains normalized `SecretRecord`s, a list of unsupported field names with counts, and possible duplicates.
Parsing happens fully in memory.
Only `VaultService::apply(Change::Import(plan))` writes, as a single publication.
A dry run stops after producing the plan.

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
A `gix` implementation can be added behind a Cargo feature when ADR 0013's adoption criteria are met.

Second-machine setup (`briarcrypt sync clone <remote>`) refuses if a local `vault.rsk` already exists, warns that no prior local checkpoint exists, fetches `vault.rsk` into memory, authenticates it with the user's Master_Password or enrolled hardware credential, reports `key_epoch` and `revision`, and writes both `vault.rsk` and `vault.rsk.base` atomically under `vault.lock`.

Pull flow: fetch, check `remote.key_epoch` against `local.key_epoch` (reject if lower; prompt for the new Master_Password and transition epochs under ADR 0015 if higher; authenticate with the unlocked DEK if equal and reject on failure), compare the remote `revision` with the one in `vault.rsk.base` (warn and confirm if lower), three-way merge by record `id` against the base (merging HOTP-counter-only differences to `max(local, remote)`), merge the wrapping slot list as one unit (notifying the user when a remote slot-list change is adopted), return remaining conflicts as data for the user to resolve, publish through the standard path with `revision` above both sides, then write the new `vault.rsk.base` and push.
Without a base file there is no ancestor: records on one side only are kept, differing records are conflicts, and deletions are not detected.

### Config

`Config::load` resolves each setting independently from command-line options, environment variables, the TOML file, then built-in defaults.
The resolved value records its source.
The supported TOML keys are `vault`, `clipboard_seconds`, and `autolock_seconds`; unknown keys are rejected and error messages do not print supplied values.
Relative vault overrides are relative to the process's working directory.

The file lives at `$XDG_CONFIG_HOME/briarcrypt/config.toml` (fallback `~/.config/briarcrypt/config.toml`) on Linux and `~/Library/Application Support/briarcrypt/config.toml` on macOS.
Relative XDG base paths are ignored.
A missing file contributes no settings, and reading configuration never creates a file.
Explicit creation writes mode 0600 without replacing an existing file.
See ADR 0006 for the vault path and timeout defaults.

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

Command surface (ADR 0006 settles input, output, defaults, and exit codes):

| Command                                       | Purpose                                              | Requirements |
| --------------------------------------------- | ---------------------------------------------------- | ------------ |
| `briarcrypt init`                                 | Create a vault, check password strength, warn about password loss | 1.1, 1.8, 1.11 |
| `briarcrypt add`                                  | Add a record; secret value from prompt, stdin, or fd | 5.1, 7.2     |
| `briarcrypt get <record>...`                      | Print one field (TTY-guarded unless `--reveal`) or batch `--json` | 5.2, 7.3, 7.4 |
| `briarcrypt list`, `briarcrypt search <q>`            | Show records without secret values                   | 5.6, 5.8     |
| `briarcrypt edit <record>`, `briarcrypt rm <record>`  | Change (with concurrency check) or delete by ID, prefix, or name | 5.3, 5.4     |
| `briarcrypt exec --env VAR=REC[:FIELD] -- <cmd>`  | Run one child process with secrets in its environment | 7.9          |
| `briarcrypt gen`                                  | Generate a password or passphrase                    | 6            |
| `briarcrypt passwd`                               | Change the Master_Password (and optionally raise KDF cost) | 1.7, 1.11    |
| `briarcrypt rekey`                                | Rotate the DEK, increment `key_epoch`, drop hardware slots | 1.10, 1.11   |
| `briarcrypt recover`                              | Restore from the Backup_File                         | 3.10, 3.11   |
| `briarcrypt copy <record>`                        | Copy with clearing                                   | 9            |
| `briarcrypt otp <record>`                         | Show a code (standalone `otp` or `login` with `otp`) | 10           |
| `briarcrypt import <provider>`                    | Import from 1Password, Bitwarden, LastPass, or Apple Passwords | 13           |
| `briarcrypt sync`, `briarcrypt sync clone <remote>`   | Git sync or second-machine clone setup               | 14           |
| `briarcrypt tui` (or no subcommand on a terminal) | Start the TUI                                        | 8            |

Exit codes: 0 success, 2 usage error, 10 Unlock_Failure, 11 not found, 12 lock contention, 13 conflict, 14 input or output error, 15 corrupt or unsupported vault.
A command that needs the password but has no terminal, no stdin, and no file descriptor fails with a usage error instead of hanging.

### Unlock_Agent (post-MLP)

Specified in ADR 0014 and Requirement 21.
It is a third consumer of `Vault_Service`, not a new storage path: the agent holds the DEK, and each request reads, authenticates, decrypts, answers, and zeroizes the snapshot under the same `vault.lock`.
The CLI gains `briarcrypt unlock` and `briarcrypt lock`.
The agent code lives in the `briarcrypt` binary crate so that Core stays free of sockets and `unsafe`.

### KDBX_Bridge (post-MLP)

Specified in [ADR 0016](decisions/0016-kdbx-export-and-sync-target.md) and Requirement 22.
It lives in `briarcrypt-core` with no terminal dependency.
Stage 1 (`briarcrypt export kdbx <path>`) writes an encrypted KDBX 4 file (ChaCha20, Argon2id at or above ADR 0002 defaults, inner protected stream for secrets) through an exclusive temporary file and atomic rename, using each record's 16-byte `id` as the entry UUID and mapping `group:<path>` tags to KDBX groups.
Stage 2 (`briarcrypt import kdbx <path>`) authenticates the KDBX file with `Export_Password`, performs a three-way merge by entry UUID against a local DEK-encrypted `KDBX_Base` file in `Vault_Directory`, publishes through `Vault_Service::apply`, and rewrites the KDBX file while preserving unrepresentable KDBX data.

### Offline Recovery Key (post-MLP)

Specified in [ADR 0017](decisions/0017-offline-recovery-key.md) and Requirement 23.
Format version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) in the envelope codec so post-MLP vaults can enroll at most one opt-in 256-bit offline `Recovery_Key` without a format migration.
`briarcrypt recovery enable` authenticates with the Master_Password, generates the key from `CryptoRng`, displays it once with a checksum, and writes the type 3 slot.
`briarcrypt recovery reset-password` verifies the recovery slot's key commitment, unwraps the DEK, replaces the password slot at index 0, removes the consumed type 3 slot, and publishes through `Vault_Service`.
`rekey` removes any type 3 slot.

### TUI

An event loop with three screens: unlock, list (with incremental search), and record detail or edit.
Secret values are masked until the user presses a reveal key.
A timer locks the vault after the auto-lock timeout.
A panic hook and a drop guard restore the terminal.
The TUI keeps edits in a draft that survives resize and is committed through `apply` when the user saves.

Its default colors are the Estate palette's, by role, as [ADR 0019](decisions/0019-tui-estate-palette.md) sets them, and color is never the only indication of focus, selection, state, or severity.

## Data Models

### Snapshot (JSON inside the ciphertext), defined in ADR 0005

```json
{
  "revision": 0,
  "records": [
    {
      "id": "32 lowercase hex chars (16 random bytes)",
      "kind": "login | api_key | note | otp | passkey | ssh_key",
      "name": "string, 1..=256 bytes",
      "tags": ["string, 1..=64 bytes, at most 32; at most one group:<path> tag"],
      "description": "string, at most 4096 bytes",
      "notes": "string, at most 65536 bytes (64 KiB); empty on note records",
      "custom_fields": [
        { "name": "string, 1..=256 bytes, unique within record", "value": "string, at most 64 KiB", "secret": true }
      ],
      "created_at": "RFC 3339 UTC",
      "updated_at": "RFC 3339 UTC",
      "expires_at": "RFC 3339 UTC or null",
      "data": {}
    }
  ]
}
```

`data` per kind:

| Kind      | Fields                                                                                                                          |
| --------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `login`   | `username`, `password`, `urls[]`, optional `otp` (same fields as `otp`), `password_history[]` (`{value, changed_at}`, up to 20) |
| `api_key` | `token`, `service`, `password_history[]` (`{value, changed_at}`, up to 20)                                                      |
| `note`    | `body` (up to 10 MiB; common `notes` field is empty)                                                                            |
| `otp`     | `seed` (bytes, Base32 in the URI), `algorithm`, `digits`, `kind` (`totp` or `hotp`), `period` or `counter`, `issuer`, `account` |
| `passkey` | `rp_id`, `user_handle`, `credential_id`, `display_name`, `private_key`                                                          |
| `ssh_key` | `private_key`, `public_key`, `key_type`, `fingerprint`, optional `passphrase`                                                   |

`id` is 16 random bytes (32 lowercase hex characters) assigned once at creation, never changed or reused, and usable as an external identifier such as a KDBX entry UUID.
`revision` is an authenticated counter that increases by one on every publication.
Sync uses it to warn about rollback (Requirement 14.6).
Limits are set by ADR 0005.
The total Snapshot limit of 64 MiB is fixed by ADR 0001.
Unknown `kind` values and unknown fields are errors in version 1 (strict parsing) so that old readers never silently drop data.

### Vault_Directory

| File            | Contents                                  | Mode |
| --------------- | ----------------------------------------- | ---- |
| `vault.rsk`     | Active encrypted Snapshot                 | 0600 |
| `vault.rsk.bak` | Previous authenticated generation         | 0600 |
| `vault.lock`    | Advisory lock                             | 0600 |
| `vault.rsk.base` | Last snapshot synced; local only, never pushed (ADR 0013) | 0600 |
| temporary files | Unpredictable names, encrypted bytes only | 0600 |

### Envelope

As in ADR 0001 amended by ADR 0010 and ADR 0015 (with slot type 3 reserved for ADR 0017): magic (`RUSKEY\0`), format version (`1`), vault ID (16 bytes), `key_epoch` (4 bytes, `>= 1`), slot count (`1..=8`), a slot list (one password slot at index 0, then zero to seven additional slots of type 2 hardware and at most one reserved type 3 recovery slot), payload nonce (24 bytes), payload length (8 bytes), payload ciphertext.
Password slot (132 bytes): salt (16), Argon2id parameters (12), HKDF key commitment (32), wrap nonce (24), wrapped DEK (48).
Hardware slot (139 bytes + credential ID length): flags (1), credential ID length (2), credential ID (`1..=1024`), hmac-secret salt (32), HKDF key commitment (32), wrap nonce (24), wrapped DEK (48).
Reserved recovery slot (type 3, 120 bytes): salt (16), HKDF key commitment (32), wrap nonce (24), wrapped DEK (48).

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
| Wrong password, bad wrap, bad payload tag                  | `UnlockFailure`, no detail                   | 1.5           |
| Truncated, trailing, bad version, bad length, bad KDF cost | `Format` or `UnsupportedVersion`, before KDF | 2.2, 2.3, 2.8 |
| Existing vault on create                                   | Refuse, file unchanged                       | 1.3           |
| Lock held by another writer                                | `Lock`, nothing modified                     | 3.4           |
| Failed or uncertain fsync, write, close, rename            | `Io`, never report saved                     | 3.8           |
| Failure before rename                                      | Old file intact                              | 3.7           |
| Active file invalid                                        | Offer backup recovery after authentication   | 3.10          |
| Both generations invalid                                   | Report, no reset                             | 3.12          |
| Invalid record                                             | `Validation`, vault unchanged                | 4.4           |
| Snapshot would exceed 64 MiB                               | `SizeLimit`, vault unchanged                 | 2.7           |
| Missing platform primitive                                 | `Platform`, name the primitive, no fallback  | 17.5          |
| Clipboard unavailable                                      | Error, never print the secret                | 9.6           |
| Bad import                                                 | Reject whole import, vault unchanged         | 13.4          |
| Remote fails authentication                                | Reject, local unchanged                      | 14.7          |
| Conflict                                                   | Return both sides, no winner                 | 14.5          |

Error text goes through a single renderer that takes only the error variant, never a record or password, so it cannot contain a secret (Requirement 7.6).

## Secret handling in memory

Passwords, keys, and decrypted values live in `Secret<T>`, a wrapper that zeroizes on drop, redacts `Debug` and `Display`, and exposes the value only through an explicit `expose()` call.
`expose()` call sites are listed by a CI grep so reviews can focus on them.
Comparisons of tags and secrets use a constant-time function.
Core dumps are disabled at startup where the platform allows it.
Rust cannot guarantee that every copy is erased (for example terminal buffers, swap, or reallocated `String`s), so these steps reduce exposure and the threat model says so.

## Requirement coverage

| Requirement                 | Design sections                        | Primary tests                                      |
| --------------------------- | -------------------------------------- | -------------------------------------------------- |
| 1 Vault creation and unlock | Vault_Service, Crypto, Error model     | Properties 1, 3, 7; examples                       |
| 2 Format integrity          | Envelope codec, Data models            | Properties 2, 3, 4, 5, 6                           |
| 3 Atomic persistence        | Publication sequence, Filesystem trait | Properties 8, 9; examples                          |
| 4 Record model              | Data models, Record model              | Properties 1, 10, 11; examples                     |
| 5 Management and search     | Vault_Service, CLI                     | Property 10; examples                              |
| 6 Password generation       | Password_Generator                     | Properties 12, 23                                        |
| 7 CLI                       | CLI, Config, Error model               | Properties 17, 18, 19; CLI examples                |
| 8 TUI                       | TUI                                    | TUI examples with a test backend                   |
| 9 Clipboard                 | Clipboard_Service                      | Properties 15, 16; platform integration tests      |
| 10 OTP                      | OTP_Engine                             | Properties 13, 14; RFC vectors                     |
| 11 Passkeys                 | Passkey_Manager, ADR 0011              | Examples                                           |
| 12 Hardware unlock          | ADR 0010                               | Property 22; integration with a device or emulator |
| 13 Import                   | Import_Adapters                        | Property 20; fixtures per provider                 |
| 14 Git sync                 | Sync_Engine, ADR 0013                  | Property 21; integration with a local bare repo    |
| 15 Secret hygiene           | Secret handling in memory              | Property 18; smoke tests                           |
| 16 Performance              | Testing strategy                       | Benchmarks                                         |
| 17 Platform and build       | Testing strategy, CI                   | CI smoke checks                                    |
| 18 Configuration            | Config                                 | Property 17; examples                              |
| 19 Security boundaries      | threat-model.md, README                | Documentation review                               |
| 20 Development constraints  | Overview, ADR process                  | Dependency check in CI                             |
| 21 Unlock agent (post-MLP)  | Unlock_Agent, ADR 0014                 | Example and integration tests; protocol fuzz target |
| 22 KDBX bridge (post-MLP)   | KDBX_Bridge, ADR 0016                  | Property, `keepassxc-cli` interop, and fuzz tests  |
| 23 Recovery key (post-MLP)  | Offline Recovery Key, ADR 0017         | Property and CLI integration tests                 |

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
| Benchmarks      | `criterion`                                                           | Requirement 16                                                       |
| Fuzz            | `cargo-fuzz` on `envelope::decode`, import parsers, `otpauth` parsing | Crash and allocation bugs on untrusted input                         |

Property tests use the cheap `test-kdf` policy for speed.
A small set of tests uses the production policy.
Each property test carries a comment `Feature: briarcrypt, Property N: <title>`.

### Configuration, documentation, and workflow requirements

Requirements 16.3, 16.4, 17.2, 19, and 20.2 to 20.5 are about documents and process.
They are checked by review and by CI smoke checks (for example, that the README links the threat model, that no MCP dependency appears in `Cargo.toml`, and that `cargo` runs with `--locked`).
They are not property-tested.

## Correctness Properties

A property is a statement that must hold for every generated input.
Each is implemented by exactly one property-based test using `proptest` with at least 100 cases.

### Property 1: Vault round trip

_For any_ Master_Password (without NUL bytes) and any canonically equivalent Unicode representation (NFC or NFD) of that password, and _for any_ valid list of Secret_Records across all six record kinds, creating a vault, adding the records, locking, and unlocking with the equivalent password returns a record list equal to the one stored, including the exact bytes of every secret value.

**Validates:** Requirements 1.1, 1.4, 4.1, 4.6, 5.1, 5.2

### Property 2: Envelope round trip

_For any_ valid envelope value, including `key_epoch >= 1` and any allowed number and order of wrapping slots, `decode(encode(envelope))` returns an equal envelope, and `encode` produces exactly the byte layout of ADR 0001 as amended by ADR 0010 and ADR 0015, with no trailing bytes.

**Validates:** Requirements 2.1

### Property 3: Authenticated header, key commitment, and payload

_For any_ valid vault file and any single-byte change inside the authenticated region (including the 32-byte slot key commitment) that leaves the envelope structurally valid, and _for any_ wrong password, unlock returns `UnlockFailure` (the same value in every case), and no plaintext is parsed.

**Validates:** Requirements 1.4, 1.5, 2.4, 2.10

### Property 4: Structural rejection before key derivation

_For any_ byte string that is truncated, has trailing bytes, has an unsupported version, has `key_epoch == 0`, declares a length beyond the limit, or declares Argon2id parameters outside the ADR 0002 bounds, and _for any_ Master_Password containing a NUL byte, the operation rejects the input before performing any key derivation or any allocation larger than the documented bound.

**Validates:** Requirements 1.12, 2.2, 2.3, 2.8, 12.8

### Property 5: Fresh nonces on every write

_For any_ vault state, saving it twice produces two files whose payload nonces differ and whose ciphertexts differ.

**Validates:** Requirements 2.5

### Property 6: Plaintext does not appear in the file

_For any_ set of records whose strings are at least 16 bytes of random content, and _for any_ Master_Password of at least 16 random bytes, no such string, and not the password, appears as a byte subsequence in `vault.rsk`, `vault.rsk.bak`, or any temporary file at any point of a save.

**Validates:** Requirements 1.6, 2.6, 3.13

### Property 7: Password change and rekey preserve content

_For any_ vault and any new Master_Password different from the old one: after `change_password` (including with increased Argon2id parameters within ADR 0002 bounds), the new password unlocks the vault and returns identical records, `key_epoch` and the DEK are unchanged, the old password returns `UnlockFailure`, and the salt, key commitment, wrap nonce, and payload nonce all differ from before; after `rekey`, the new password unlocks the vault and returns identical records, `key_epoch` increases by 1, the DEK differs from before, all hardware slots are removed, and both the old password and the old DEK fail authentication.

**Validates:** Requirements 1.7, 1.10

### Property 8: Crash safety of publication

_For any_ vault state, any change, and any point at which the `Filesystem` test implementation fails or simulates a crash during publication, the directory afterward contains an active file or a backup that authenticates and equals either the previous or the new generation, and a failure before the rename leaves the active file byte-identical to the previous one.

**Validates:** Requirements 3.5, 3.6, 3.7

### Property 9: Failures are never reported as success

_For any_ change and any injected write, close, sync, or rename error or uncertain result, the operation returns an error and never reports that the change was saved.

**Validates:** Requirements 3.8

### Property 10: Store equals a reference model

_For any_ sequence of add, edit (including stale-base edits and `login` password or `api_key` token edits), delete, resolve (by exact ID, hex prefix, or case-insensitive name), and search operations, the records returned by the vault equal those of an in-memory reference model: IDs are assigned once and never reused, every stored record has the mandatory fields, a stale-base edit returns `Conflict` without changing the vault, editing a `login` password or `api_key` token prepends the prior value to `password_history` (capped at 20 entries), ambiguous name or prefix lookups return `Conflict`, and search returns exactly the records that match by NFC case-insensitive substring across the documented searchable fields.

**Validates:** Requirements 4.2, 4.3, 4.7, 4.8, 4.9, 4.10, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6

### Property 11: Invalid records change nothing

_For any_ record with an empty name, duplicate custom field names, multiple or empty `group:` tags, non-empty `notes` on a `note` record, an invalid expiration time, or an over-limit field, the add or edit is rejected and the vault file bytes are unchanged.

**Validates:** Requirements 4.4, 4.7, 4.8

### Property 12: Generated passwords satisfy their request

_For any_ valid request (length within bounds, one or more classes, optional exclusions), the generated password has exactly the requested length, uses only allowed characters, includes at least one character from each selected class, and contains no excluded character.
_For any_ invalid request (length out of bounds, no classes, length below the class count), generation returns an error.

**Validates:** Requirements 6.2, 6.3, 6.4, 6.5

### Property 13: TOTP time-step behavior

_For any_ Unix time, period, and seed, `remaining_seconds` is in `1..=period`, and the code is equal for every time within one step and is computed from step index `floor(time / period)`.

**Validates:** Requirements 10.7, 10.8

### Property 14: `otpauth` round trip and safe rejection

_For any_ valid OTP credential, parsing the serialized `otpauth://` URI returns the same credential.
_For any_ malformed URI or Base32 seed, parsing returns an error whose text does not contain the seed.

**Validates:** Requirements 10.5, 10.6

### Property 15: Clipboard clears only what it copied

_For any_ sequence of external clipboard writes between a copy and its deadline, the Clipboard_Service clears the clipboard if and only if its content at the deadline equals the value Briarcrypt copied.

**Validates:** Requirements 9.2, 9.3

### Property 16: Clipboard interval validation

_For any_ duration value, the Clipboard_Service accepts it exactly when it is positive and within the documented bounds, and rejects every other value.

**Validates:** Requirements 9.7

### Property 17: Configuration precedence

_For any_ combination of values present in the command line, environment, Config file, and defaults, the resolved setting equals the highest-precedence value present.

**Validates:** Requirements 7.7, 18.1

### Property 18: Secrets are redacted

_For any_ secret value and any secret-bearing type or error, the `Debug` output, `Display` output, and rendered error text do not contain the value.

**Validates:** Requirements 7.6, 15.4

### Property 19: JSON output round trip

_For any_ record list, the CLI's JSON output parses back into an equal list, the output carries a schema version, and it omits secret values unless explicitly requested.

**Validates:** Requirements 5.8, 7.4

### Property 20: Import is all or nothing

_For any_ export, if any entry is invalid or the export is malformed, or the run is a dry run, the vault file bytes are unchanged.
_For any_ export containing unsupported fields, the report lists their names and counts and no values.
_For any_ imported record that matches an existing record by kind, name, and username, the existing record is unchanged and the match is reported.

**Validates:** Requirements 13.2, 13.4, 13.5, 13.9, 13.10

### Property 21: Sync authenticates first and never picks a winner

_For any_ remote byte string at the local `key_epoch` that fails authentication under the local DEK, or has a lower `key_epoch`, the local vault is unchanged.
_For any_ pair of divergent histories, the Sync_Engine reports a conflict and both sides remain recoverable, except when an OTP credential differs only in its HOTP counter, which merges to `max(local, remote)`.
_For any_ divergent histories in which only one side changed the wrapping slot list, the merged vault carries that side's slot list and records a slot-change notice when the remote list was taken.

**Validates:** Requirements 14.4, 14.5, 14.6, 14.7, 14.10, 14.13, 14.14

### Property 22: The password slot is never removed

_For any_ sequence of hardware enrollments and removals on a vault, removing the password slot is always refused, at least one unlock method always remains, and the DEK and format version are unchanged after every step.

**Validates:** Requirements 12.1, 12.4, 12.7

### Property 23: Passphrases satisfy their request

_For any_ valid word count and separator, the output equals the independently selected list words joined with that separator verbatim, including separators that also occur within words.
_For any_ out-of-bounds word count, generation returns an error.

**Validates:** Requirements 6.7, 6.8

### Properties not used

Requirements about UI rendering and masking (8), CLI structure (7.1, 7.2, 7.3, 7.5), documentation (19), and process (20) are covered by example, smoke, and review tests, because their behavior does not vary meaningfully with generated input.

## Open design questions

These are tracked for post-MLP work and must be closed before the issue that implements them.

1. Agent unit (per vault or per user), TUI use of the agent, and macOS socket details (ADR 0014, post-MLP).
2. KDBX vault marker representation, preservation of unrepresentable KDBX entry elements, multi-target `KDBX_Base` support, and tag-filtered export (ADR 0016, post-MLP).
3. Recovery key human-readable encoding (grouped Base32 vs. 24-word EFF phrase with checksum) and whether `reset-password` rotates or disables the slot by default (ADR 0017, post-MLP).
