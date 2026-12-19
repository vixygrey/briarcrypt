# Implementation Plan: Briarcrypt

## Overview

This plan orders the work that satisfies the [requirements](requirements.md) following the [design](design.md).
It is a planning outline, not a second tracker.
GitHub Issues own actionable tasks, acceptance criteria, status, and discussion.
Each slice below names its issue, the requirements it satisfies, the decision records that must be accepted first, and the design properties its tests implement.
The checkbox state here mirrors issue state and is updated when an issue closes.
The checklists in the group issues are generated from this file by `scripts/sync-issues.py`.

Working rules (from [CONVENTIONS.md](../CONVENTIONS.md)):

- One issue per independently verifiable slice.
  Each slice becomes one small pull request from a short-lived topic branch.
  Commits are Conventional Commits and include the issue number.
- Post-MLP tasks 15, 18, and 19 depend on proposed decision records ([unlock-agent](decisions/unlock-agent.md), [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md), and [offline-recovery-key](decisions/offline-recovery-key.md)), which must be Accepted before implementation starts (see the [decision records](decisions/README.md)).
- Where a slice is larger than one pull request, file child issues and keep each pull request single-purpose.
- Property tests use `proptest` with at least 100 cases.
  Each carries the comment `Feature: briarcrypt, Property N: <title>`.

The first beta (issue #23) is the first release that holds user data.
Format version 1 is frozen at that tag (design: Key decisions, [record-schema](decisions/record-schema.md)).

## Tasks

- [ ] 1. Foundation and documentation
  - [x] 1.1 Initialize the Rust executable and focused verification commands (#8)
    - _Requirements: 17.3, 17.4_
  - [x] 1.2 Accept [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [atomic-vault-updates](decisions/atomic-vault-updates.md) for the vault format, key wrapping, and atomic updates (#9)
    - _Requirements: 1.5, 2.1, 2.4, 3.5, 3.6_
  - [x] 1.3 Merge this revision of the vision, requirements, design, tasks, threat model, decision index, and repository policy files (#30)
    - Link every document to its neighbors and check that requirement numbers cited elsewhere exist.
    - _Requirements: 19.1, 20.4, 20.5_

- [x] 2. Vault core (#10)
  - [x] 2.1 Create the `briarcrypt-core` and `briarcrypt` workspace, and add the `Filesystem` and `CryptoRng` test seams
    - Pin `rust-version` in `Cargo.toml` and `rust-toolchain.toml`; add CI jobs for `cargo deny` (with `deny.toml`) and a build of `briarcrypt-core` alone.
    - _Requirements: 8.6, 17.3, 17.4, 17.7, 20.1, 20.2, 20.3_
  - [x] 2.2 Implement the envelope codec with strict decoding, including `key_epoch`, the slot list, and the 132-byte password slot with its 32-byte key commitment (the hardware slot body is added in task 8.2)
    - Write Property 2 (envelope round trip) and Property 4 (structural rejection before key derivation).
    - Add golden vector files for the envelope.
    - _Requirements: 2.1, 2.2, 2.3, 2.8, 12.8_
  - [x] 2.3 Implement NFC password normalization, key derivation, HKDF key commitment and wrapping, AEAD, vault creation, unlock, password change (with optional KDF cost upgrade), `rekey`, and offline password-strength checking
    - Use the production `KdfPolicy` and a `test-kdf` policy for property tests.
    - Write Property 3 (authenticated header, key commitment, and payload), Property 5 (fresh nonces), and Property 7 (password change and rekey preserve content).
    - Add the creation warning about password loss and the weak-password warning.
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 1.10, 1.11, 1.12, 2.4, 2.5, 2.10_
  - [x] 2.4 Implement the store: directory and file permissions, symlink refusal, advisory lock, encrypted backup, atomic publication, no-replace creation, and explicit recovery
    - Write Property 8 (crash safety), Property 9 (failures never reported as success), and Property 6 (plaintext does not appear in any file) using the fault-injecting `Filesystem`.
    - Add example tests for permissions, symlinks, lock contention, first creation, recovery, and double failure.
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12, 3.13, 3.14, 1.6, 2.6, 17.5_
  - [x] 2.5 Checkpoint: all tests pass; review the vault core for secret exposure and `unsafe` use
    - Ask the user if questions arise.

- [x] 3. Records, search, and password generation (#11)
  - [x] 3.1 Implement the record model (all six kinds including `ssh_key`, separate 4 KiB `description` and 64 KiB `notes`, unique `custom_fields`, `group:` tag rule, login-attached `otp`, 20-entry `password_history` on `login` and `api_key`, and immutable 16-byte record IDs), validation, and snapshot (de)serialization with the authenticated `revision`
    - Write Property 11 (invalid records change nothing).
    - Add golden vectors for each record kind and new field, plus a size-limit edge test.
    - _Requirements: 2.6, 2.7, 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8, 4.9, 4.10_
  - [x] 3.2 Implement `apply` for add, edit (with optimistic concurrency checks and 20-entry `password_history` on `login` and `api_key`), delete, name and hex-prefix record resolution, and NFC case-insensitive substring search (including `notes`)
    - Write Property 1 (vault round trip) and Property 10 (store equals a reference model).
    - _Requirements: 4.6, 4.9, 4.10, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6, 5.7_
  - [x] 3.3 Implement the Password_Generator with random-password and passphrase modes and the vendored EFF word list with attribution
    - Write Property 12 (generated passwords satisfy their request), Property 23 (passphrases satisfy their request), an unbiased sampling example test, and a word list integrity test.
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5, 6.6, 6.7, 6.8, 6.9_
  - [x] 3.4 Checkpoint: all tests pass
    - Ask the user if questions arise.

- [ ] 4. Scriptable CLI (#12)
  - [x] 4.1 Implement the Config resolver with precedence and bounds
    - Write Property 17 (configuration precedence).
    - _Requirements: 7.7, 18.1, 18.2, 18.3, 18.4, 18.5_
  - [ ] 4.2 Implement `init`, `add`, `get` (with TTY guard and multi-record `--json` batch mode), `list`, `search`, `edit`, `rm`, `exec`, `gen`, `passwd`, `rekey`, and `recover` with secure input, single-stdin validation, and distinct exit codes
    - Cover password prompts, stdin, and file descriptor input; rejection of multiple stdin sources; the absence of any secret-in-argv option; stdout and stderr separation.
    - _Requirements: 1.10, 1.11, 5.8, 7.1, 7.2, 7.3, 7.4, 7.5, 7.6, 7.9, 3.10, 3.11_
  - [ ] 4.3 Implement the redacting `Secret<T>` wrapper everywhere and the versioned JSON output
    - Write Property 18 (secrets are redacted) and Property 19 (JSON output round trip).
    - Disable core dumps where the platform allows it.
    - _Requirements: 5.8, 7.4, 7.6, 15.1, 15.2, 15.3, 15.4, 15.5, 15.6_
  - [ ] 4.4 Generate static shell completions (with no vault unlock or record-name completion) and the manual page; add `assert_cmd` integration tests for every command
    - _Requirements: 7.8_
  - [ ] 4.5 Checkpoint: all tests pass; try the CLI end to end on Linux
    - Ask the user if questions arise.

- [ ] 5. Clipboard (#14)
  - [ ] 5.1 Implement the Clipboard_Service and `ClipboardBackend` trait with a fake backend
    - Write Property 15 (clears only what it copied) and Property 16 (interval validation).
    - _Requirements: 9.1, 9.2, 9.3, 9.7, 9.8_
  - [ ] 5.2 Implement the Linux X11/Wayland (zeroizing selection-owner watcher) backends
    - Add platform integration tests and record the per-platform limits for the README.
    - _Requirements: 9.4, 9.6, 17.2_
  - [ ] 5.3 Add `briarcrypt copy` and the deadline and limitations notice
    - _Requirements: 9.1, 9.4, 9.5, 9.9_

- [ ] 6. Keyboard-driven TUI (#13)
  - [ ] 6.1 Implement the unlock screen, record list, terminal setup, and panic-safe terminal restore
    - Test with the `ratatui` test backend.
    - _Requirements: 8.1, 8.5, 8.6_
  - [ ] 6.2 Implement search, detail view with masking and reveal, add, edit, and delete
    - _Requirements: 8.2, 8.3, 5.8_
  - [ ] 6.3 Implement auto-lock, clipboard copy, and resize-safe drafts
    - _Requirements: 8.4, 8.7, 9.1, 9.5_

- [ ] 7. OTP and TOTP (#16)
  - [ ] 7.1 Implement the OTP_Engine, RFC test vectors, and `otpauth://` parsing and serialization
    - Write Property 13 (TOTP time-step behavior) and Property 14 (`otpauth` round trip and safe rejection).
    - _Requirements: 10.1, 10.2, 10.3, 10.5, 10.6, 10.7, 10.8_
  - [ ] 7.2 Integrate OTP into the CLI and TUI (for both standalone `otp` records and `login` records with embedded `otp`), including HOTP counter persistence before display and remaining-time display
    - _Requirements: 10.4, 10.7, 10.9_

- [ ] 8. Hardware credential unlock (#15)
  - [ ] 8.1 Prototype FIDO2 `hmac-secret` wrapping on real devices and confirm the provisional hardware-slot details in [hardware-unlock](decisions/hardware-unlock.md) (relying-party ID, user verification, credential ID size, CTAP library); update [vault-format.md](vault-format.md) and the record before the beta tag if anything changes (#31)
    - _Requirements: 12.1_
  - [ ] 8.2 Implement the hardware slot type, enrollment, unlock, and removal rules
    - Write Property 22 (the password slot is never removed).
    - _Requirements: 12.1, 12.2, 12.3, 12.4, 12.5, 12.6, 12.7, 12.8_
  - [ ] 8.3 Add emulator-based integration tests and a manual hardware test checklist
    - _Requirements: 12.3, 12.5, 12.6_

- [ ] 9. Passkeys (#17)
  - [ ] 9.1 Implement passkey record validation and storage, including adding a record from a JSON document on a file or standard input
    - _Requirements: 11.1, 11.5, 11.6_
  - [ ] 9.2 Implement passkey listing and deletion with no private key display
    - _Requirements: 11.2, 11.3, 11.4_

- [ ] 10. Import (#18)
  - [ ] 10.1 Implement the `ImportPlan`, all-or-nothing application, duplicate detection, and dry run
    - Write Property 20 (import is all or nothing).
    - _Requirements: 13.2, 13.3, 13.4, 13.5, 13.9, 13.10_
  - [ ] 10.2 Implement the Bitwarden (JSON and CSV), 1Password (`.1pux` and CSV), LastPass (CSV), and Apple Passwords (CSV) adapters (mapping custom fields, item `notes`, `password_history`, login-attached `otp`, and `ssh_key` records) with synthetic fixtures, strict CSV parsing, and bounded in-memory archive reading
    - _Requirements: 13.1, 13.6, 13.7, 13.11, 13.12, 13.13_
  - [ ] 10.3 Add `briarcrypt import` with file and stdin input and the disposal warning
    - _Requirements: 13.6, 13.8_

- [ ] 11. Encrypted Git sync (#19, #20)
  - [ ] 11.1 Define the `GitTransport` trait with the `GitCli` implementation and a fake, and add handling of the local `vault.rsk.base` under the store's lock and atomic path (#19)
    - _Requirements: 14.2, 14.3, 14.9, 14.11, 14.12_
  - [ ] 11.2 Implement opt-in sync and `sync clone` with authentication before use, `key_epoch` verification and rekey transitions, in-memory merge (including automatic HOTP counter merge and remote slot-list change notices), conflict reporting, and rollback warning (#20)
    - Write Property 21 (sync authenticates first and never picks a winner), including the slot list merge, HOTP counter merge, and `key_epoch` handling.
    - _Requirements: 14.1, 14.4, 14.5, 14.6, 14.7, 14.8, 14.10, 14.13, 14.14_
  - [ ] 11.3 Add integration tests with local bare repositories for second-machine clone, tampering, rollback, rekey across peers, and divergent edits
    - _Requirements: 14.4, 14.5, 14.6, 14.7, 14.13, 14.14_

- [ ] 12. Hardening
  - [ ] 12.1 Review secret exposure and publish the threat model and the import, clipboard, and history limitations (#21)
    - Update the README with every limitation in Requirement 19.
    - _Requirements: 15.1, 19.1, 19.2, 19.3, 19.4, 19.5, 19.6, 19.7, 19.8_
  - [ ] 12.2 Benchmark unlock, list, search, add, and save at 100, 1,000, and 10,000 records; document platforms and recovery (#22)
    - _Requirements: 16.1, 16.2, 16.3, 16.4, 17.1, 17.2, 17.6_
  - [ ]\* 12.3 Add `cargo-fuzz` targets for the envelope decoder, snapshot parser, `otpauth` parser, and each import parser, including the `.1pux` archive reader (#32)
    - _Requirements: 2.2, 10.6, 13.4_

- [ ] 13. Beta release (#23)
  - [ ] 13.1 Freeze format version 1, commit golden vector files for every record kind, and tag
    - _Requirements: 2.1, 2.9_
  - [ ] 13.2 Complete the release checklist, notes, supported-platform statement, and release artifact SHA-256 checksums, cryptographic signatures, and build provenance attestation
    - _Requirements: 17.1, 17.2, 17.8, 19.4_

- [ ] 14. After the minimum lovable product
  - [ ] 14.1 [Assess FIPS-approved cryptography support](https://github.com/vixygrey/briarcrypt/issues/28): choose a validated module and approved operating mode, decide a versioned vault migration in a decision record, and scope implementation and verification.
    This does not change the v1 design or block the MLP.
    - _Requirements: 19.7_

- [ ] 15. Optional unlock agent _(post-MLP, #33)_
  - [ ] 15.1 Accept [unlock-agent](decisions/unlock-agent.md) after benchmark results (#22) and beta feedback; update the threat model
    - _Requirements: 21.1, 19.1_
  - [ ] 15.2 Implement the agent: socket directory checks, peer-credential check, DEK-only state, timeouts, lock, protocol with strict parsing, and hardening in the binary crate's `unsafe` module
    - _Requirements: 21.2, 21.3, 21.4, 21.5, 21.6, 21.7, 21.8, 21.9, 21.10, 21.14_
  - [ ] 15.3 Integrate `unlock` and `lock` into the CLI with fallback prompting, forced re-authentication for sensitive commands, and protocol version mismatch handling; add integration tests and a protocol fuzz target
    - _Requirements: 21.1, 21.11, 21.12, 21.13_

- [ ] 16. Passkey authenticator bridge _(post-MLP, #34)_
  - [ ] 16.1 Write and accept a decision record that scopes the bridge: applicable standards and versions, the platform or browser integration, and the threat model for a signing capability
    - _Requirements: 11.1, 19.1_

- [ ] 17. Gitoxide transport _(post-MLP, recurring review, #35)_
  - [ ] 17.1 Review gitoxide against the adoption criteria in [git-sync](decisions/git-sync.md) at least every six months and before each minor release, recording the result in the issue; when all criteria are met, update [git-sync](decisions/git-sync.md) to adopt it
    - _Requirements: 14.12_
  - [ ] 17.2 Implement a `gix` `GitTransport` behind a Cargo feature, run the shared sync integration tests against it, and make it the default once they pass
    - _Requirements: 14.9, 14.11, 14.12_

- [ ] 18. KDBX export and sync target _(post-MLP, #37)_
  - [ ] 18.1 Accept [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md) for the KDBX 4 bridge: field and group mapping, export password handling, replacement marker, the local `KDBX_Base` file, and threat model updates
    - _Requirements: 13.1, 19.1, 22.1_
  - [ ] 18.2 Stage 1: implement one-way encrypted KDBX 4 export (`briarcrypt export kdbx`) with atomic writes, UUID mapping, and an unsupported-field report
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5, 22.6, 22.7, 22.8, 22.9_
  - [ ] 18.3 Stage 2: implement reading changes back from a KDBX 4 file (`briarcrypt import kdbx`) with three-way merge against `KDBX_Base`, conflict reporting, preservation of unrepresentable KDBX data, interoperability tests, and a KDBX reader fuzz target
    - _Requirements: 22.10, 22.11, 22.12, 22.13, 22.14, 22.15_

- [ ] 19. Opt-in offline recovery key _(post-MLP, #41)_
  - [ ] 19.1 Accept [offline-recovery-key](decisions/offline-recovery-key.md) for the opt-in offline recovery key: human-readable encoding and checksum, single-use reset vs. auto-rotation behavior, and threat model updates
    - _Requirements: 1.9, 19.1, 19.4, 23.1_
  - [ ] 19.2 Implement type 3 recovery slot enrollment, password reset via recovery key, revocation, `rekey` clearing, and sync slot-change notifications in `briarcrypt-core` and the CLI (`briarcrypt recovery enable`, `reset-password`, `disable`)
    - _Requirements: 12.8, 23.1, 23.2, 23.3, 23.4, 23.5, 23.6, 23.7, 23.8, 23.9_

## Notes

- GitHub Issues own the dependencies.
  After checkpoint 3.4, CLI, passkey storage, hardware prototyping, and Git transport planning can run in parallel in separate worktrees.
  Complete #12 before starting clipboard (#14), OTP (#16), or import (#18), and finish clipboard before starting the TUI (#13).
  Integrate OTP into the TUI after its vault screens are ready.
- Task 8.1 must finish before task 13.1, because the hardware slot body is frozen with format version 1 at the beta tag.
  The slot list and password slot are fixed by [hardware-unlock](decisions/hardware-unlock.md) and do not wait for it.
- Optional task 12.3 is marked with `*`.
  Property tests are not optional.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1", "1.2", "1.3", "2.1"] },
    { "id": 1, "tasks": ["2.2"] },
    { "id": 2, "tasks": ["2.3"] },
    { "id": 3, "tasks": ["2.4"] },
    { "id": 4, "tasks": ["2.5"] },
    { "id": 5, "tasks": ["3.1", "3.3"] },
    { "id": 6, "tasks": ["3.2"] },
    { "id": 7, "tasks": ["3.4"] },
    { "id": 8, "tasks": ["4.1", "8.1", "9.1", "11.1", "12.2"] },
    { "id": 9, "tasks": ["4.2", "8.2", "9.2", "11.2"] },
    { "id": 10, "tasks": ["4.3", "8.3", "11.3"] },
    { "id": 11, "tasks": ["4.4"] },
    { "id": 12, "tasks": ["4.5"] },
    { "id": 13, "tasks": ["5.1", "7.1", "10.1"] },
    { "id": 14, "tasks": ["5.2", "10.2"] },
    { "id": 15, "tasks": ["5.3", "10.3"] },
    { "id": 16, "tasks": ["6.1"] },
    { "id": 17, "tasks": ["6.2"] },
    { "id": 18, "tasks": ["6.3"] },
    { "id": 19, "tasks": ["7.2", "12.1"] },
    { "id": 20, "tasks": ["12.3", "13.1"] },
    { "id": 21, "tasks": ["13.2"] },
    { "id": 22, "tasks": ["14.1", "15.1", "16.1", "17.1", "18.1", "19.1"] },
    { "id": 23, "tasks": ["15.2", "17.2", "18.2", "19.2"] },
    { "id": 24, "tasks": ["15.3", "18.3"] }
  ]
}
```
