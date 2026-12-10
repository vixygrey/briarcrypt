# Threat Model: Ruskey

This document states what Ruskey protects, from whom, and what it does not protect. It satisfies [Requirement 19](requirements.md) and is the source for the README's limitations section. It describes version 1 and updates when an ADR changes a protection.

## Assets

| Asset | Where it lives |
| --- | --- |
| Secret values, names, URLs, usernames, tags, notes, OTP seeds, passkey keys | Encrypted payload in `vault.rsk`; decrypted in process memory while unlocked |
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
| A6: Passive observer of the terminal session or logs | Sees what Ruskey prints or logs |

Not assumed: an attacker who controls the operating system, the Ruskey binary, the user's terminal, or the unlocked process.

## Protections

| Threat | Protection | Requirements | Source |
| --- | --- | --- | --- |
| A1 reads secrets | XChaCha20-Poly1305 under a random DEK wrapped with an Argon2id-derived key; names and notes are inside the ciphertext | 1, 2.6 | ADR 0001, 0002 |
| A1 learns structure | Envelope reveals only version, random ID, KDF cost, and approximate size | 2.6 | ADR 0001 |
| A1/A2/A4 modify the file | Authenticated encryption over payload and header; any change fails unlock | 1.5, 2.4 | ADR 0001, 0002 |
| A4 or a crash leaves a torn file | Lock, encrypted backup, atomic rename, fsync | 3 | ADR 0003 |
| A4 uses symlinks or loose permissions | Owner-only modes, symlink refusal, exclusive temp files | 3.1, 3.2 | ADR 0003 |
| A3 reads the password or secrets from argv or the environment | No secrets in arguments or environment variables | 7.2 | ADR 0006 |
| A6 sees secrets in logs or errors | No secret in logs or errors; redacting types | 7.6, 15.1, 15.4 | Design |
| Clipboard retention | Time-limited clearing that checks ownership | 9 | ADR 0007 |
| A2 injects a bad snapshot | Authenticate before use; reject and report | 14.4, 14.7 | ADR 0013 |
| A2 hides concurrent edits | Conflicts are surfaced, never resolved silently | 14.5 | ADR 0013 |
| Malformed input crashes the parser | Bounds checked before allocation; fuzzed parsers | 2.2, 2.3 | ADR 0001, 0002 |

## Out of scope and known limits

These are documented so users are not misled.

1. **Weak master password.** Argon2id slows guessing but cannot save a guessable password (A1).
2. **Rollback.** Authenticated encryption detects modification, not replacement by an older valid snapshot. A4 or A2 can restore an old version. Ruskey warns when a remote's `revision` is lower than the one in its local sync base file, but a machine with no base file cannot know.
3. **Compromised host.** A keylogger, a debugger, a memory dump, or root access defeats every protection after unlock.
4. **Unlocked process.** While the vault is unlocked, the decrypted data is in memory. Zeroizing reduces, but does not eliminate, copies in swap, core dumps, terminal buffers, or reallocated strings.
5. **Clipboard.** History managers, other applications, and remote desktop tools can read or retain copied values. Clearing is best effort. Some platforms limit what a background process may do.
6. **Terminal capture.** Revealed values appear on screen and in scrollback.
7. **Deleted data.** Deleting or editing a secret does not remove it from `vault.rsk.bak` or Git history. Changing the master password does not re-encrypt old generations; someone with an old password and an old snapshot can read that old data.
8. **No recovery.** Version 1 has no recovery key. Losing the master password loses the vault.
9. **Import files.** Provider exports are plaintext. Ruskey reads them in memory and does not delete them. The user must dispose of them securely.
10. **Metadata outside the file.** The file path, size, modification times, Git commit metadata, and push timing are visible to whoever can see them.
11. **Dishonest storage.** Durability depends on the filesystem honoring `fsync` and atomic rename. Network filesystems are unsupported.
12. **Not FIPS-validated.** Version 1 does not use a validated cryptographic module (post-MLP issue #28).
13. **Hardware keys.** Hardware unlock ([ADR 0010](adr/0010-hardware-unlock.md)) inherits the key vendor's security properties and PIN policy. The hmac-secret output exists in host memory while unlocking. Removing a lost key's slot protects only newer generations: someone with the key, its PIN, and an older snapshot can still read that older data.
14. **Supply chain.** Ruskey relies on third-party crates. Mitigations are a locked dependency set, advisory scanning, and an ADR for key-handling dependencies (ADR 0004). They do not eliminate the risk.
15. **Unlock agent (post-MLP).** If a user enables the agent ([ADR 0014](adr/0014-unlock-agent.md)), the DEK stays in memory for up to the configured lifetime, and any process running as the same user can ask the agent to decrypt secrets during that time. Peer-credential checks stop other users, not same-user malware. The agent is off by default and does not exist in the MLP.

## Review

Review this document when any ADR that affects a protection changes status, when a new interface that handles secrets lands, and before each release (task 12.1).
