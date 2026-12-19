# Threat Model: Briarcrypt

This document states what Briarcrypt protects, from whom, and what it does not protect.
It satisfies HYGIENE-7 to HYGIENE-14 in the [hygiene](requirements/hygiene.md) area and is the source for the README's limitations section.
It describes version 1 and updates when a decision record changes a protection.

## Assets

| Asset | Where it lives |
| --- | --- |
| Secret values, names, URLs, usernames, tags, notes, custom fields, OTP seeds, passkey keys, SSH keys | Encrypted payload in `vault.rsk`; decrypted in process memory while unlocked |
| Master password | The user's memory; process memory during unlock |
| Data-encryption key (DEK) | Wrapped in `vault.rsk`; process memory while unlocked |
| Vault integrity and availability | `vault.rsk`, `vault.rsk.bak`, Git remote |
| Clipboard contents | The system clipboard for the copy interval |
| Import source files | User-supplied plaintext files |

## Adversaries

| Adversary | Capability assumed |
| --- | --- |
| A1: Thief of the vault file | Has a copy of `vault.rsk` or a backup; unlimited offline time; no password |
| A2: Malicious or curious Git remote | Reads and modifies the pushed file and history; sees timing and size |
| A3: Another local user | Can list processes and read world-readable files; cannot read the owner's files or memory |
| A4: Local attacker with write access to the Vault_Directory | Can replace, truncate, or restore old files |
| A5: Network observer | Sees Git traffic metadata only |
| A6: Passive observer of the terminal session or logs | Sees what Briarcrypt prints or logs |
| A7: Author of a crafted import export or `otpauth://` URI | Supplies a malformed, oversized, or deeply nested export file, ZIP archive (`.1pux`), CSV, JSON, or URI to trigger parser crashes, excessive allocation, or path traversal |

Not assumed: an attacker who controls the operating system, the Briarcrypt binary, the user's terminal, or the unlocked process, or malware running as the same local OS user (which can read the user's files, ptrace or inspect same-user processes unless OS policy blocks it, read the live clipboard, and talk to a same-user unlock agent).

## Protections

| Threat | Protection | Requirements | Source |
| --- | --- | --- | --- |
| A1 reads secrets | XChaCha20-Poly1305 under a random DEK wrapped with an Argon2id-derived key; names, custom fields, and notes are inside the ciphertext | UNLOCK-1 to UNLOCK-12, FORMAT-6 | [encrypted-vault-format](decisions/encrypted-vault-format.md) and [password-key-wrapping](decisions/password-key-wrapping.md) |
| A1 learns structure | Envelope reveals only version, random ID, key epoch, slot types and KDF cost, and approximate size | FORMAT-6 | [encrypted-vault-format](decisions/encrypted-vault-format.md) and [hardware-unlock](decisions/hardware-unlock.md) |
| A1/A2/A4 modify the file or mount a partitioning-oracle attack | Per-slot 32-byte HKDF key commitment checked before AEAD decryption, plus authenticated encryption over payload and header; any change fails unlock with one error | UNLOCK-4, UNLOCK-5, FORMAT-4 | [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [hardware-unlock](decisions/hardware-unlock.md) |
| A4 or a crash leaves a torn file | Lock, encrypted backup, atomic rename, fsync | STORE-1 to STORE-14 | [atomic-vault-updates](decisions/atomic-vault-updates.md) |
| A4 uses symlinks or loose permissions | Owner-only modes, symlink refusal, exclusive temp files | STORE-1, STORE-2 | [atomic-vault-updates](decisions/atomic-vault-updates.md) |
| A3 reads the password or secrets from argv | No secrets in arguments; `exec` sets environment variables only for the spawned child process | CLI-2, CLI-9 | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) |
| A6 sees secrets in logs, errors, or accidental terminal output | No secret in logs or errors; redacting types; TTY stdout guard on `get` unless `--reveal` is passed | CLI-3, CLI-6, HYGIENE-1, HYGIENE-4 | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md), Design |
| Clipboard retention | Time-limited clearing that checks ownership; hardened selection owner on Linux | CLIP-1 to CLIP-9 | [clipboard-clearing](decisions/clipboard-clearing.md) |
| A2 injects a bad snapshot | Authenticate and verify `key_epoch` before use; reject and report | SYNC-4, SYNC-6, SYNC-7 | [git-sync](decisions/git-sync.md) and [vault-rekeying](decisions/vault-rekeying.md) |
| A2 hides concurrent edits | Conflicts are surfaced, never resolved silently (except monotonic HOTP counter advancement) | SYNC-5 | [git-sync](decisions/git-sync.md) |
| A1/A2/A4/A7 supply malformed vault files, URIs, or import archives | Bounds checked before allocation; in-memory bounded `.1pux` reader with no disk extraction; strict CSV/JSON parsing; fuzzed parsers | FORMAT-2, FORMAT-3, OTP-6, IMPORT-4, IMPORT-11 | [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [import-adapters](decisions/import-adapters.md) |

## Out of scope and known limits

These are documented so users are not misled.

1. **Weak master password.**
   Argon2id slows guessing but cannot save a guessable password (A1).
   Briarcrypt warns when an offline estimator scores a password as weak, but users can override the warning.
2. **Rollback and first-clone trust.**
   Authenticated encryption detects modification, not replacement by an older valid snapshot.
   A4 or A2 can restore an old version.
   Briarcrypt rejects a lower `key_epoch` and warns when a remote's `revision` is lower than the one in `vault.rsk.base`, but a machine doing its first `sync clone` has no prior base file and relies on the user verifying the reported epoch and revision.
3. **Compromised host or same-user malware.**
   A keylogger, a debugger, a memory dump, root access, or malware running under the same OS user account defeats local protections after unlock.
4. **Unlocked process.**
   While the vault is unlocked, the decrypted data is in memory.
   Zeroizing reduces, but does not eliminate, copies in swap, core dumps, terminal buffers, or reallocated strings.
   The core clears its owned normalized password buffer, but dependencies such as the password strength estimator may retain temporary copies that the core cannot clear.
5. **Clipboard.**
   History managers, other applications, and remote desktop tools can read or retain copied values.
   On Linux (X11 and Wayland), the detached watcher must hold the copied plaintext in memory while it owns the selection so pastes succeed.
   Clearing is best effort.
6. **Terminal capture.**
   Revealed values appear on screen and in scrollback.
7. **Deleted data and password rotation vs. rekeying.**
   Deleting or editing a secret does not remove it from `vault.rsk.bak` or Git history.
   Routine password change (`briarcrypt passwd`) re-wraps the existing DEK rather than generating a new one: anyone who holds an old password together with any old snapshot can recover that DEK, decrypt **past and future** snapshots of that key epoch, and forge snapshots (including slot-list updates that sync would accept).
   Recovering from a suspected password or snapshot compromise requires running `briarcrypt rekey` ([vault-rekeying](decisions/vault-rekeying.md)) to rotate the DEK and advance `key_epoch`, changing the affected secrets at their relying services, and replacing exposed Git history.
8. **No recovery in the MLP.**
   The first release has no recovery key; losing the master password (when no enrolled hardware credential is available) loses the vault.
   An opt-in offline recovery key is planned after the beta ([offline-recovery-key](decisions/offline-recovery-key.md)).
9. **Import files.**
   Provider exports are plaintext.
   Briarcrypt reads them in memory and does not delete them.
   The user must dispose of them securely.
10. **Metadata outside the file.**
    The file path, size, modification times, Git commit metadata, and push timing are visible to whoever can see them.
11. **Dishonest storage.**
    Durability depends on the filesystem honoring `fsync` and atomic rename.
    Network filesystems are unsupported.
12. **Not FIPS-validated.**
    Version 1 does not use a validated cryptographic module (post-MLP issue #28).
13. **Hardware keys.**
    Hardware unlock ([hardware-unlock](decisions/hardware-unlock.md)) inherits the key vendor's security properties and PIN policy.
    The hmac-secret output exists in host memory while unlocking.
    Removing a lost key's slot keeps the same DEK, so someone who has the lost key, its PIN, and any older snapshot from that epoch can recover the DEK and decrypt **past and future** snapshots of that epoch or forge snapshots.
    Whenever a hardware key may have been stolen alongside a snapshot, run `briarcrypt rekey` ([vault-rekeying](decisions/vault-rekeying.md)), re-enroll remaining keys, and rotate secrets.
14. **Supply chain.**
    Briarcrypt relies on third-party crates.
    Mitigations are a locked dependency set, advisory scanning (`cargo deny`), and a decision record for key-handling dependencies ([crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md)).
    They do not eliminate the risk.
15. **Child-process environment variables (`briarcrypt exec`).**
    `briarcrypt exec` avoids plaintext `.env` files and shell history by setting secrets in the environment of one spawned child process.
    While that child runs, any code inside the child process, child processes it spawns that inherit its environment, and same-user tools able to inspect process environments can read those variables.
16. **Unlock agent (post-MLP).**
    If a user enables the agent ([unlock-agent](decisions/unlock-agent.md)), the DEK stays in memory for up to the configured lifetime, and any process running as the same user can ask the agent to decrypt secrets during that time.
    Peer-credential checks stop other users, not same-user malware.
    The agent is off by default and does not exist in the MLP.

## Review

Review this document when any decision record that affects a protection changes, when a new interface that handles secrets lands, and before each release (task 12.1).
