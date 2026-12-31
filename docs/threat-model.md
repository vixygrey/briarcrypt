---
reviewed: 2026-12-25
---

# Threat Model: Briarcrypt

This document states what Briarcrypt protects, from whom, and what it does not protect.
It satisfies HYGIENE-7 to HYGIENE-14 in the [hygiene](specs/hygiene.md) spec, and the README's limitations section points here for the full list.
It describes version 1, whose first beta release is the [minimum lovable product](vision.md#minimum-lovable-product) (MLP), and marks the post-MLP features it covers; it updates as the Review section sets out.
Each threat has a plain ID, the requirements that counter it, and how strong that protection is; a threat with no requirement to counter it is an accepted risk.
A threat's type is security when a secret could reach someone it shouldn't, or the vault could be changed, privacy when what leaks is metadata rather than a secret, and safety when a crash, a torn or truncated file, or the user's own loss could cost them the vault, whoever causes it.
A strength is Strong, Partial, Best effort, Weak, or None, then what qualifies it; it judges the protection, and no test checks it.

## Assets

| Asset | Where it lives |
| --- | --- |
| Secret values, names, URLs, usernames, tags, notes, custom fields, OTP seeds, passkey keys, SSH keys | Encrypted payload in `vault.rsk`; decrypted in process memory while unlocked |
| Master password | The user's memory; process memory during unlock |
| Data-encryption key (DEK) | Wrapped in `vault.rsk`; process memory while unlocked |
| Vault integrity and availability | `vault.rsk`, `vault.rsk.bak`, `vault.rsk.base`, Git remote |
| Clipboard contents | The system clipboard for the copy interval |
| Import source files | User-supplied plaintext files |

## Adversaries and trust boundaries

| Adversary | Capability assumed |
| --- | --- |
| A1: Thief of the vault file | Has a copy of `vault.rsk` or a backup; unlimited offline time; no password |
| A2: Malicious or curious Git remote | Reads and modifies the pushed file and history; sees timing and size |
| A3: Another local user | Can list processes and read world-readable files; cannot read the owner's files or memory |
| A4: Local attacker with write access to the Vault_Directory | Can replace, truncate, or restore old files |
| A5: Network observer | Sees Git traffic metadata only |
| A6: Passive observer of the terminal session or logs | Sees what Briarcrypt prints or logs |
| A7: Author of a crafted import export or `otpauth://` URI | Supplies a malformed, oversized, or deeply nested export file, ZIP archive (`.1pux`), CSV, JSON, or URI to trigger parser crashes, excessive allocation, or path traversal |
| A8: Holder of a past credential | Has an old master password, or a lost hardware key and its PIN, and an old snapshot from the same key epoch |

Not assumed: an attacker who controls the operating system, the Briarcrypt binary, the user's terminal, or the unlocked process, or malware running as the same local OS user (which can read the user's files, ptrace or inspect same-user processes unless OS policy blocks it, read the live clipboard, and talk to a same-user unlock agent).
The trust boundary is the user's account: Briarcrypt trusts the operating system, its own binary, and processes running as the same user, and treats the vault file, the Git remote, the network, other local users, and import files as untrusted.

## Threats

| ID | Threat | Type | Countered by | Protection | Strength | Source |
| --- | --- | --- | --- | --- | --- | --- |
| THREAT-1 | A1 reads secrets from a copy of the vault file | security | UNLOCK-1, UNLOCK-2, UNLOCK-4, UNLOCK-6, UNLOCK-9, FORMAT-6 | XChaCha20-Poly1305 under a random DEK wrapped with an Argon2id-derived key; names, custom fields, and notes are inside the ciphertext | Strong, unless the master password can be guessed (THREAT-12) | [encrypted-vault-format](decisions/encrypted-vault-format.md) and [password-key-wrapping](decisions/password-key-wrapping.md) |
| THREAT-2 | A1 learns the vault's structure from the envelope | privacy | FORMAT-6 | The envelope reveals only version, random ID, key epoch, slot types and KDF cost, and approximate size | Strong; the approximate size still shows | [encrypted-vault-format](decisions/encrypted-vault-format.md) and [hardware-unlock](decisions/hardware-unlock.md) |
| THREAT-3 | A1, A2, or A4 modifies the file or mounts a partitioning-oracle attack | security | UNLOCK-4, UNLOCK-5, FORMAT-4 | Per-slot 32-byte HKDF key commitment checked before AEAD decryption, plus authenticated encryption over payload and header; any change fails unlock with the same unlock failure, whatever changed (UNLOCK-5) | Strong | [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [hardware-unlock](decisions/hardware-unlock.md) |
| THREAT-4 | A4, a crash, or power loss leaves a torn or truncated file | safety | STORE-3, STORE-4, STORE-5, STORE-6, STORE-7, STORE-8, STORE-9, STORE-10, STORE-11, STORE-12, STORE-13, STORE-14, STORE-15 | Lock, encrypted backup, atomic rename, fsync | Strong, where the filesystem honours `fsync` and rename (limit 11) | [atomic-vault-updates](decisions/atomic-vault-updates.md) |
| THREAT-5 | A4 uses symlinks or loose permissions | security | STORE-1, STORE-2 | Owner-only modes, symlink refusal, exclusive temp files | Strong | [atomic-vault-updates](decisions/atomic-vault-updates.md) |
| THREAT-6 | A3 reads the password or secrets from the command line | security | CLI-2, CLI-9 | No secrets in arguments; `exec` sets environment variables only for the spawned child process | Strong for arguments; for the child's environment, see THREAT-20 | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) |
| THREAT-7 | A6 sees secrets in logs, errors, or accidental terminal output | security | CLI-3, CLI-6, HYGIENE-1, HYGIENE-4 | No secret in logs or errors; redacting types; TTY stdout guard on `get` unless `--reveal` is passed | Strong for logs and errors; revealed values, see THREAT-16 | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) and [architecture](design/architecture.md) |
| THREAT-8 | A copied secret stays on the clipboard | security | CLIP-1, CLIP-2, CLIP-3, CLIP-4, CLIP-5, CLIP-6, CLIP-7, CLIP-8, CLIP-9 | Time-limited clearing that checks ownership; hardened selection owner on Linux | Best effort: history managers and other tools can keep the value (limit 5) | [clipboard-clearing](decisions/clipboard-clearing.md) |
| THREAT-9 | A2 injects a bad snapshot | security | SYNC-4, SYNC-6, SYNC-7 | Authenticate and verify `key_epoch` before use; reject and report | Strong against forged snapshots from anyone without the current DEK, and against a lower `key_epoch`; for A8, see THREAT-14 and THREAT-15, and for older valid snapshots, THREAT-13 | [git-sync](decisions/git-sync.md) and [vault-rekeying](decisions/vault-rekeying.md) |
| THREAT-10 | A2 hides concurrent edits | security | SYNC-5 | Conflicts are surfaced, never resolved silently (except monotonic HOTP counter advancement) | Strong | [git-sync](decisions/git-sync.md) |
| THREAT-11 | A1, A2, A4, or A7 supplies a malformed vault file, URI, or import archive | security | FORMAT-2, FORMAT-3, OTP-6, IMPORT-4, IMPORT-11 | Bounds checked before allocation, including the stored Argon2id cost (FORMAT-3); in-memory bounded `.1pux` reader with no disk extraction; strict CSV/JSON parsing; property tests for the envelope parser | Partial: the checked bounds hold, but no parser is fuzzed yet | [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [import-adapters](decisions/import-adapters.md) |
| THREAT-12 | A1 guesses a weak master password offline | security | UNLOCK-11, FORMAT-3 | Argon2id slows guessing, and its stored cost can't be lowered (FORMAT-3); an offline estimator warns on a weak password | Weak against a guessable password, and the user can override the warning (limit 1) | [password-key-wrapping](decisions/password-key-wrapping.md) |
| THREAT-13 | A2 or A4 restores an older valid snapshot | security | SYNC-6, SYNC-13, STORE-11 | A lower `key_epoch` is rejected, a lower `revision` warns, and restoring the backup warns | Partial: a first `sync clone` relies on the user checking the epoch and revision (limit 2) | [git-sync](decisions/git-sync.md) and [vault-rekeying](decisions/vault-rekeying.md) |
| THREAT-14 | A8, with an old password, recovers the DEK, or anyone with the backup or Git history recovers deleted secrets | security | UNLOCK-10, UNLOCK-13, UNLOCK-14, MANAGE-4 | `rekey` rotates the DEK and advances `key_epoch`; deleting a record says earlier copies remain | Partial: `passwd` re-wraps the same DEK, and only `rekey`, rotating the affected secrets, and replacing Git history restore protection (limit 7) | [vault-rekeying](decisions/vault-rekeying.md) |
| THREAT-15 | A8, with a lost hardware key and its PIN, recovers the DEK | security | HW-5, UNLOCK-10, UNLOCK-14 | A replacement key can be enrolled, and `rekey` rotates the DEK | Partial: removing the lost key's slot keeps the DEK, so recovery needs `rekey` (limit 13) | [hardware-unlock](decisions/hardware-unlock.md) and [vault-rekeying](decisions/vault-rekeying.md) |
| THREAT-16 | Revealed values stay on screen and in scrollback | security | CLI-3, TUI-3, TUI-4 | Values are masked until revealed, and the TUI clears the screen on lock | Weak: once revealed, the terminal keeps them (limit 6) | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) |
| THREAT-17 | A plaintext provider export is left on disk after import | security | IMPORT-6, IMPORT-7, IMPORT-8 | Imports are read in memory, write no plaintext file, and end by telling the user to dispose of the export | Weak: Briarcrypt doesn't delete the export (limit 9) | [import-adapters](decisions/import-adapters.md) |
| THREAT-18 | A2, A4, or A5 learns metadata outside the file | privacy | Accepted: the file path, size, modification times, Git commit metadata, and push timing are visible to whoever can see them, and hiding them is out of reach for a file-based vault (limit 10); by Grey; review by 2027-12-25 | None | None | None |
| THREAT-19 | A compromised dependency subverts Briarcrypt | security | BUILD-7, BUILD-8, BUILD-14, BUILD-15 | A locked dependency set, advisory scanning (`cargo deny`), and a decision record for key-handling dependencies | Partial: these lower the risk but don't eliminate it (limit 14) | [crate-structure-and-dependencies](decisions/crate-structure-and-dependencies.md) |
| THREAT-20 | Code in an `exec` child, or a process it spawns, reads the injected secrets | security | CLI-9 | Secrets are set only in the one spawned child's environment, never in files or shell history | Weak inside the child and its descendants (limit 15) | [cli-input-sessions-and-config](decisions/cli-input-sessions-and-config.md) |
| THREAT-21 | A3 asks the unlock agent, a post-MLP feature off by default, to decrypt secrets | security | AGENT-1, AGENT-4, AGENT-5, AGENT-6, AGENT-7, AGENT-8 | Off by default; peer user ID checked; owner-only socket directory; the DEK is dropped on idle, lifetime, or lock | Strong against other users; same-user malware is out of scope (limit 16) | [unlock-agent](decisions/unlock-agent.md) |
| THREAT-22 | Decrypted data lingers in swap, core dumps, or freed memory | security | HYGIENE-2, HYGIENE-3, HYGIENE-5, AGENT-9 | Zeroizing containers, keys dropped on lock or exit, core dumps disabled | Partial: copies in swap, terminal buffers, reallocated strings, or a dependency's buffers can remain (limit 4) | [architecture](design/architecture.md) |
| THREAT-23 | The user loses the master password and has no enrolled hardware credential | safety | Accepted: the MLP has no recovery key, so the vault is lost, which creation warns about, and an opt-in offline recovery key is planned after the beta (limit 8); by Grey; review by 2027-12-25 | None | None | [offline-recovery-key](decisions/offline-recovery-key.md) |

## Out of scope

- A compromised host or same-user malware: a keylogger, a debugger, a memory dump, root access, or malware running under the same OS user account defeats local protections after unlock (limit 3).
- An attacker reading the live unlocked process's memory: while the vault is unlocked, the decrypted data is in memory (limit 4). What outlasts the process, in swap or a core dump, is THREAT-22.
- Storage that doesn't honour `fsync` and atomic rename, including network filesystems (limit 11).
- A FIPS-validated cryptographic module, which version 1 doesn't use (limit 12).
- A hardware key's own security properties and PIN policy, which come from its vendor (limit 13).

## Known limits

These are documented so users are not misled; the threats above cite them by number.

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

Review this document when any decision record that affects a protection changes, when a new interface that handles secrets lands, and before each release ([#21](https://github.com/vixygrey/briarcrypt/issues/21)).

## History

- 2026-12-25: first recorded in Muniment's threat-model format, with plain IDs, the requirements that counter each threat, and accepted risks (#158).
