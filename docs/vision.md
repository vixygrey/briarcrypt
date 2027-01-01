# Project Vision: Briarcrypt

## Overview

Briarcrypt is a local-first Rust CLI and TUI for managing passwords, API keys, secret notes, one-time codes, passkeys, and SSH keys.
The user owns the vault file and the keys.
The vault is one encrypted file on the user's disk.
Optional Git synchronization moves only that encrypted file between machines and treats the remote as untrusted.

Briarcrypt is for people who live in a terminal and want a password manager that fits there, without an account, a cloud service, or a browser extension, and whose security claims they can read and check.

## The problem

Mainstream password managers assume a browser, a hosted account, and trust in the vendor's servers.
Terminal-centered people end up with plaintext dotfiles, environment variables, or shell history for API keys and tokens, and a separate app for passwords and authenticator codes.
Existing terminal tools usually cover one kind of secret, or leave sync, clipboard handling, and migration to the user.

## Principles

- **Security first.**
  Protect secrets at rest and minimize plaintext exposure during use.
  Prefer a simple design whose properties can be stated and tested over a clever one.
- **User control.**
  The vault works offline and without an account.
  Git sync is opt-in and moves only encrypted data.
  There is no hidden network call.
- **Terminal workflows.**
  Fast, keyboard-driven access in a CLI that works in scripts and a TUI that works interactively.
  Both use the same Core.
- **Stated limits.**
  Document what Briarcrypt does not protect against.
  Do not imply that Git can recover a lost password, that clipboard clearing is guaranteed, or that the tool is FIPS-validated.
- **Interoperability.**
  Use established standards (RFC 4226, RFC 6238, FIDO2) and migrate from popular password managers.
- **Small trusted surface.**
  Use maintained cryptographic libraries, not custom primitives.
  Keep development tooling out of the shipped program.

## Audience

| Who                     | What they need                                                                                                   |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Developers              | API keys and tokens usable from scripts and child processes (`briarcrypt exec`) without plaintext files; SSH keys and TOTP codes at the prompt |
| Administrators          | A vault they can sync between machines through infrastructure they already run; reproducible, auditable behavior |
| Privacy-conscious users | A local vault with no vendor account; a clear threat model                                                       |
| Migrating users         | An import from 1Password, Bitwarden, LastPass, or Apple Passwords that does not leave plaintext copies behind     |

## Minimum lovable product

The minimum lovable product (MLP) is the first beta release (issue #23).
It includes:

- Encrypted vault creation, password unlock (with NFC normalization and key commitment), atomic saves, backup recovery, and full DEK rotation (`rekey`).
- Password logins (with optional attached OTP and password history), API keys and tokens (with password history), secret notes, OTP credentials, passkey records, and SSH keys, with names, tags, descriptions, notes, custom fields, and optional expiration.
- Add, view, edit, delete, search, and generation of random passwords and passphrases.
- A scriptable CLI (including batch `get` and single-child environment injection via `exec`) and a keyboard-driven TUI.
- Clipboard copy with automatic clearing (default 45 seconds) that does not clear a newer value.
- TOTP and HOTP codes.
- Unlock with a supported hardware credential in addition to the master password.
- Import from 1Password, Bitwarden, LastPass, and Apple Passwords exports.
- Opt-in encrypted Git sync with second-machine clone setup, conflict reporting, and a rollback warning.
- Published threat model, supported platforms (Linux), and benchmarks.

The MLP manages passkey records but does not sign in with them ([passkey-scope](decisions/passkey-scope.md)).
Hardware unlock uses additional wrapping slots in format version 1 ([hardware-unlock](decisions/hardware-unlock.md)), so it needs no later migration.
The password slot is always present.

## Non-goals

- Briarcrypt's own browser autofill, browser extensions, or mobile apps.
  Phone access is planned after the MLP through existing KeePass mobile clients by exporting and syncing a KDBX 4 file (see After the MLP).
- A hosted service, accounts, or a Briarcrypt-operated sync server.
- Team features such as shared vaults, roles, or audit logs.
- Protection against a compromised host, a keylogger, or an attacker who can read the unlocked process.
- Custom cryptographic primitives, or unauthenticated password recovery that bypasses the vault's cryptographic keys.
  An opt-in offline 256-bit recovery key is planned after the beta ([offline-recovery-key](decisions/offline-recovery-key.md), [#41](https://github.com/vixygrey/briarcrypt/issues/41)).
- macOS and Windows support in the first release.
- FIPS-validated cryptography in the first release (assessed after the MLP in [#28](https://github.com/vixygrey/briarcrypt/issues/28)).
- Acting as a passkey authenticator for browsers in the MLP (planned after it, [passkey-scope](decisions/passkey-scope.md)).
- A background agent that holds unlocked keys in the MLP.
  An opt-in agent is planned after the beta ([unlock-agent](decisions/unlock-agent.md)).

## Success criteria

Each criterion maps to requirements that make it testable.

| Outcome                           | Measure                                                                                                                         | Requirements |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------ |
| Secrets stay confidential at rest | The vault file contains no plaintext secret, name, or note; the header reveals only version, random ID, KDF cost, and size      | FORMAT-1 to FORMAT-10, HYGIENE-1 to HYGIENE-6        |
| Tampering is detected             | Any change to an authenticated byte fails unlock with one indistinguishable error                                               | UNLOCK-5, FORMAT-4     |
| Saves survive interruption        | After a crash at any step, a complete earlier or later generation authenticates                                                 | STORE-1 to STORE-14            |
| A user can do daily work          | Add, find, copy, and use a secret from either interface without reading the manual twice                                        | MANAGE-1 to MANAGE-8, CLI-1 to CLI-9, TUI-1 to TUI-7, CLIP-1 to CLIP-9   |
| Migration is safe                 | An import is all or nothing and leaves no plaintext copy                                                                        | IMPORT-1 to IMPORT-13           |
| Sync does not trust the remote    | A tampered, rolled-back, or divergent remote never overwrites local data silently                                               | SYNC-1 to SYNC-14           |
| Limits are visible                | Every limit listed in the threat model is stated in the README                                                                  | HYGIENE-7 to HYGIENE-14           |
| Routine use is quick              | Local list, search, add, and save times are measured at 100, 1,000, and 10,000 records, with key derivation reported separately | PERF-1 to PERF-4             |

## Constraints

- Rust for the application.
  Maintained cryptographic libraries only.
- Linux first.
- Everything works with no network.

## Risks

| Risk                                   | Effect                                                     | Mitigation                                                                                |
| -------------------------------------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| A weak master password                 | Offline guessing of a stolen vault file                    | Argon2id at the [password-key-wrapping](decisions/password-key-wrapping.md) cost; document the limit; do not over-claim                      |
| Clipboard exposure                     | Another process or a history manager reads a copied secret | Time-limited clearing, ownership check, visible warning ([clipboard-clearing](decisions/clipboard-clearing.md))                        |
| Rollback to an older valid vault       | An attacker with write access restores old data            | Local revision checkpoint and warning; documented as not fully preventable                |
| Import export files remain on disk     | Plaintext copies of every credential                       | Memory-only processing, a disposal reminder, documentation                                |
| Hardware-key protocol churn            | Lockout or a format change after release                   | Multi-slot envelope fixed in version 1 ([hardware-unlock](decisions/hardware-unlock.md)); a prototype confirms device details before the beta tag; the password slot cannot be removed |
| Provider export formats change         | Imports break                                              | Synthetic fixtures, small adapters, fuzzing                                               |
| Scope growth (autofill, agent, mobile) | The core promise is diluted                                | Non-goals above; each addition needs a decision record                                              |

## Open questions

- Should Briarcrypt offer a plaintext export for portability, and with what warnings?
  Current position: not in the MLP.
  The vault file plus the master password is the portable form.
  After the MLP, the planned portability route is an encrypted KDBX 4 export ([kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md), [#37](https://github.com/vixygrey/briarcrypt/issues/37)); a plaintext export is still not planned.

## After the MLP

- Opt-in unlock agent ([unlock-agent](decisions/unlock-agent.md), AGENT-1 to AGENT-14, [#33](https://github.com/vixygrey/briarcrypt/issues/33)).
- KDBX 4 export and sync target, so KeePass clients on phones and desktops can use Briarcrypt secrets ([kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md), KDBX-1 to KDBX-15, [#37](https://github.com/vixygrey/briarcrypt/issues/37)).
- Opt-in offline recovery key ([offline-recovery-key](decisions/offline-recovery-key.md), RECOVERY-1 to RECOVERY-9, [#41](https://github.com/vixygrey/briarcrypt/issues/41)).
- Passkey authenticator bridge ([passkey-scope](decisions/passkey-scope.md), [#34](https://github.com/vixygrey/briarcrypt/issues/34)).
- Replace the `git` executable with gitoxide for sync once it meets the criteria in [git-sync](decisions/git-sync.md) (reviewed at least every six months, [#35](https://github.com/vixygrey/briarcrypt/issues/35)).
- FIPS-approved cryptography assessment ([#28](https://github.com/vixygrey/briarcrypt/issues/28)).

## Related documents

[Specs](specs/README.md), [Design](design/README.md), [Milestones](https://github.com/vixygrey/briarcrypt/milestones), [Threat model](threat-model.md), [Vault format](formats/vault.md), [Decision records](decisions/README.md).
