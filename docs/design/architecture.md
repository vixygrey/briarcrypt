---
status: partly-built
decisions: [atomic-vault-updates, encrypted-vault-format, crate-structure-and-dependencies, linux-first, decision-gates]
specs: [persistence, format]
---

# Architecture

## Overview

This document describes how Briarcrypt satisfies the [requirements](../specs/README.md).
All MLP architecture decisions are settled in accepted [decision records](../decisions/README.md) and are summarized here rather than repeated, and the persisted format is specified in the [vault format](../formats/vault.md); only post-MLP [unlock-agent](../decisions/unlock-agent.md), [kdbx-export-and-sync-target](../decisions/kdbx-export-and-sync-target.md), and [offline-recovery-key](../decisions/offline-recovery-key.md) remain Proposed.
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

The active encrypted snapshot lives in `vault.rsk` inside a user-selected local vault directory.
The directory has owner-only access (0700 on Unix), and the vault and every temporary and backup file have owner-only access (0600) (STORE-1); a symlink or unexpected file type at these paths is refused (STORE-2).
The v1 durability promise covers a local filesystem with same-directory atomic rename and working file and directory synchronization; network filesystems and incompatible platforms are outside it ([atomic-vault-updates](../decisions/atomic-vault-updates.md)), and the README states this assumption for each platform (BUILD-6).
No temporary file holds plaintext (STORE-13), and sync moves no plaintext to Git (SYNC-3).

An exclusive advisory lock on a stable, owner-only `vault.lock` in that directory serializes local writers.
It is held across reading and authenticating the current snapshot, applying changes, and publishing a replacement, by every operation that modifies the vault, including rotation, migration, and Git integration (STORE-3).
A lock does not prevent a malicious or noncooperating process from changing files; verify the source snapshot before creating any backup or write, and report unexpected external changes instead of overwriting them.

Under the lock, authenticate and read the latest active generation, apply the requested change to that state, validate size and structure, then serialize and encrypt the new snapshot in memory with a fresh payload nonce.
Do not prepare a replacement from a stale pre-lock view.
For record edits and deletions, compare the record's current state under the lock against the expected `updated_at` and content hash from the view the caller edited; if another local writer modified or deleted that record in the meantime, abort with a conflict error instead of silently overwriting the concurrent change.
Publish in this order:

1. If an active vault exists, authenticate it.
   Copy its **encrypted bytes** into an unpredictable same-directory backup temporary file opened exclusively (no symlink following); synchronize the temporary file, rename it to `vault.rsk.bak`, then synchronize the directory.
   An active file that fails authentication is never copied over the backup (STORE-5).
2. Write the complete new encrypted bytes to a distinct unpredictable same-directory temporary file opened exclusively; synchronize the file and check every write and close error.
   Rename it over `vault.rsk` and synchronize the directory before reporting success (STORE-6).
3. Remove abandoned temporary files only after identifying them as owned by this operation or after an explicit recovery review.
   Ordinary success leaves the backup in place (STORE-14).

For first creation, skip the backup and use an atomic no-replace operation after writing and syncing the temporary file; if the platform cannot provide one, creation fails rather than risk replacing an existing vault (STORE-9).
A failed update before replacement leaves the old active snapshot (STORE-7).
A failure after replacement can leave either the old or the new snapshot after a crash, and on supported filesystems each is a complete authenticated generation (STORE-15).
An uncertain synchronization result counts as a failure, so the active file is inspected before retrying, and a write is reported successful only after durable publication (STORE-8).

#### Recovery

On startup validate the active snapshot first.
If it is absent, truncated, or unauthentic, the error is reported, and **explicit** recovery from the locally retained `vault.rsk.bak` is offered only after the backup authenticates with the user's unlock method (STORE-10).
The restore prompt shows that restoring can lose the most recent changes and may replay old data, and a copy of the failed encrypted snapshot is kept for diagnosis before the restore, so nothing rolls back or overwrites the corrupted file silently (STORE-11).
If both generations fail, the failure is reported and no secret is invented or reset (STORE-12).
A previous valid backup remains encrypted, and Git sync never transfers it (SYNC-3).

An advisory lock handles two local cooperating writers, not two Git clones or remote commits.
A remote snapshot is authenticated and its conflicts resolved before the local atomic publication path ([Sync_Engine](sync.md#sync_engine)).
Newer valid snapshots can be rolled back by a local adversary with write access, so backup recovery requires deliberate user choice.
