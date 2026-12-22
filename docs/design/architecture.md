---
status: partly-built
decisions: [atomic-vault-updates, encrypted-vault-format, crate-structure-and-dependencies, linux-first, decision-gates]
areas: [persistence, format]
---

# Architecture

## Overview

This document describes how Briarcrypt satisfies the [requirements](../requirements/README.md).
All MLP architecture decisions are settled in accepted [decision records](../decisions/README.md) and are summarized here rather than repeated, and the persisted format is specified in [vault-format.md](../vault-format.md); only post-MLP [unlock-agent](../decisions/unlock-agent.md), [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md), and [offline-recovery-key](../decisions/offline-recovery-key.md) remain Proposed.
The threat model is in [threat-model.md](../threat-model.md).

### Key decisions

| Decision                                  | Choice                                                                 | Source              |
| ----------------------------------------- | ---------------------------------------------------------------------- | ------------------- |
| Storage                                   | One encrypted snapshot per vault, rewritten in full                    | [encrypted-vault-format](../decisions/encrypted-vault-format.md)            |
| Encryption                                | Random DEK, XChaCha20-Poly1305, NFC-normalized Argon2id + HKDF key commitment; explicit DEK rekeying | [password-key-wrapping](../decisions/password-key-wrapping.md) and [vault-rekeying](../decisions/vault-rekeying.md)      |
| Durability                                | Lock, encrypted backup, temp file, fsync, rename; optimistic concurrency on edit | [atomic-vault-updates](../decisions/atomic-vault-updates.md)            |
| Structure                                 | A terminal-independent Core library plus a binary with the CLI and TUI | [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md) |
| Record schema                             | One JSON schema for 6 kinds (including `ssh_key`, `notes`, login OTP, `password_history`, unique `custom_fields`, stable 16-byte IDs), fixed before beta | [record-schema](../decisions/record-schema.md) |
| CLI input and session model               | No secrets in argv; single stdin source; name/prefix lookup; TTY guard; batch `get`; `exec`; no agent in MLP | [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md) |
| Unlock agent (post-MLP)                   | Opt-in, off by default; holds only the DEK                             | [unlock-agent](../decisions/unlock-agent.md) (Proposed) |
| KDBX 4 export and sync target (post-MLP)  | Encrypted KDBX 4 export and three-way merge against a local `KDBX_Base` | [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md) (Proposed) |
| Offline recovery key (post-MLP)           | Opt-in 256-bit recovery key in reserved v1 slot type 3; cleared on use or `rekey` | [offline-recovery-key](../decisions/offline-recovery-key.md) (Proposed) |
| Clipboard clearing from a short-lived CLI | Detached watcher: hash comparison on macOS, hardened selection owner on Linux | [clipboard-clearing](../decisions/clipboard-clearing.md) |
| Password generation                       | Rejection sampling over classes; EFF large list for passphrases        | [password-generation](../decisions/password-generation.md) |
| OTP                                       | RFC 4226 and RFC 6238, `otpauth://` import, standalone or login-attached | [otp-support](../decisions/otp-support.md) |
| Hardware unlock                           | Multi-slot v1 envelope with `key_epoch` and key commitment; FIDO2 hmac-secret slot; password slot mandatory | [hardware-unlock](../decisions/hardware-unlock.md) and [vault-rekeying](../decisions/vault-rekeying.md) |
| Passkeys                                  | Record management only in the MLP                                      | [passkey-scope](../decisions/passkey-scope.md) |
| Import                                    | Stream into memory, validate, then one publication                     | [import-adapters](../decisions/import-adapters.md) |
| Git sync                                  | Single blob; three-way merge against a local base file (`key_epoch`-aware, HOTP counter merge); `git` executable behind a transport trait | [git-sync](../decisions/git-sync.md) and [vault-rekeying](../decisions/vault-rekeying.md) |

### Design constraints taken from the requirements

- The Core has no dependency on terminal libraries (TUI-6, BUILD-14).
- Every Vault change goes through one publication path (STORE-1 to STORE-14, MANAGE-1, IMPORT-3, SYNC-8).
- Secrets travel through typed wrappers that redact on display (HYGIENE-4).
- Format version 1 stays open until the first beta tag.
  Before that tag no vault exists outside developer machines, so [record-schema](../decisions/record-schema.md) can complete the v1 record schema without a migration.
  After the tag, version 1 is frozen and any change needs a new version (FORMAT-9).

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
A remote snapshot is authenticated and its conflicts resolved before the local atomic publication path ([Sync_Engine](sync.md#sync_engine)).
Newer valid snapshots can be rolled back by a local adversary with write access, so backup recovery requires deliberate user choice.
