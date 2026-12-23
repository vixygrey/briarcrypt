# Implementation Plan: Briarcrypt

## Overview

This plan orders the work that satisfies the [requirements](requirements/README.md) following the [design](design/README.md).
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
  Each carries a comment naming the requirements it shows, and those requirements name it on their `Test:` lines ([testing](design/testing.md#property-tests)).

The first beta (issue #23) is the first release that holds user data.
Format version 1 is frozen at that tag (design: Key decisions, [record-schema](decisions/record-schema.md)).

## Tasks

- [ ] 1. Foundation and documentation
  - [x] 1.1 Initialize the Rust executable and focused verification commands (#8)
    - _Requirements: BUILD-7, BUILD-8_
  - [x] 1.2 Accept [encrypted-vault-format](decisions/encrypted-vault-format.md), [password-key-wrapping](decisions/password-key-wrapping.md), and [atomic-vault-updates](decisions/atomic-vault-updates.md) for the vault format, key wrapping, and atomic updates (#9)
    - _Requirements: UNLOCK-5, FORMAT-1, FORMAT-4, STORE-5, STORE-6_
  - [x] 1.3 Merge this revision of the vision, requirements, design, tasks, threat model, decision index, and repository policy files (#30)
    - Link every document to its neighbors and check that requirement numbers cited elsewhere exist.
    - _Requirements: HYGIENE-7, BUILD-16, BUILD-17_

- [x] 2. Vault core (#10)
  - [x] 2.1 Create the `briarcrypt-core` and `briarcrypt` workspace, and add the `Filesystem` and `CryptoRng` test seams
    - Pin `rust-version` in `Cargo.toml` and `rust-toolchain.toml`; add CI jobs for `cargo deny` (with `deny.toml`) and a build of `briarcrypt-core` alone.
    - _Requirements: TUI-6, BUILD-7, BUILD-8, BUILD-11, BUILD-13, BUILD-14, BUILD-15_
  - [x] 2.2 Implement the envelope codec with strict decoding, including `key_epoch`, the slot list, and the 132-byte password slot with its 32-byte key commitment (the hardware slot body is added in task 8.2)
    - Write the property tests for FORMAT-1 (envelope round trip) and FORMAT-1 to FORMAT-3, FORMAT-8, FORMAT-9, and HW-8 (structural rejection before key derivation).
    - Add golden vector files for the envelope.
    - _Requirements: FORMAT-1, FORMAT-2, FORMAT-3, FORMAT-8, HW-8_
  - [x] 2.3 Implement NFC password normalization, key derivation, HKDF key commitment and wrapping, AEAD, vault creation, unlock, password change (with optional KDF cost upgrade), `rekey`, and offline password-strength checking
    - Use the production `KdfPolicy` and a `test-kdf` policy for property tests.
    - Write the property tests for UNLOCK-4, UNLOCK-5, and FORMAT-4 (authenticated header, key commitment, and payload), FORMAT-5 (fresh nonces), UNLOCK-12 (NUL bytes rejected), and UNLOCK-7, UNLOCK-10, UNLOCK-13, and UNLOCK-14 (password change and rekey preserve content).
    - Add the creation warning about password loss and the weak-password warning.
    - _Requirements: UNLOCK-1, UNLOCK-2, UNLOCK-3, UNLOCK-4, UNLOCK-5, UNLOCK-6, UNLOCK-7, UNLOCK-8, UNLOCK-9, UNLOCK-10, UNLOCK-11, UNLOCK-12, UNLOCK-13, UNLOCK-14, FORMAT-4, FORMAT-5, FORMAT-10_
  - [x] 2.4 Implement the store: directory and file permissions, symlink refusal, advisory lock, encrypted backup, atomic publication, no-replace creation, and explicit recovery
    - Write the property test for STORE-6 to STORE-8, STORE-15 (crash safety, and failures never reported as success), and STORE-13, UNLOCK-6, and FORMAT-6 (plaintext does not appear in any file) using the fault-injecting `Filesystem`.
    - Add example tests for permissions, symlinks, lock contention, first creation, recovery, and double failure.
    - _Requirements: STORE-1, STORE-2, STORE-3, STORE-4, STORE-5, STORE-6, STORE-7, STORE-8, STORE-9, STORE-10, STORE-11, STORE-12, STORE-13, STORE-14, STORE-15, UNLOCK-6, FORMAT-6, BUILD-9_
  - [x] 2.5 Checkpoint: all tests pass; review the vault core for secret exposure and `unsafe` use
    - Ask the user if questions arise.

- [x] 3. Records, search, and password generation (#11)
  - [x] 3.1 Implement the record model (all six kinds including `ssh_key`, separate 4 KiB `description` and 64 KiB `notes`, unique `custom_fields`, `group:` tag rule, login-attached `otp`, 20-entry `password_history` on `login` and `api_key`, and immutable 16-byte record IDs), validation, and snapshot (de)serialization with the authenticated `revision`
    - Write the property test for RECORD-4 and STORE-7 (invalid records change nothing).
    - Add golden vectors for each record kind and new field, plus a size-limit edge test.
    - _Requirements: FORMAT-6, FORMAT-7, RECORD-1, RECORD-2, RECORD-3, RECORD-4, RECORD-5, RECORD-6, RECORD-7, RECORD-8, RECORD-9, RECORD-10_
  - [x] 3.2 Implement `apply` for add, edit (with optimistic concurrency checks and 20-entry `password_history` on `login` and `api_key`), delete, name and hex-prefix record resolution, and NFC case-insensitive substring search (including `notes`)
    - Write the property tests for UNLOCK-4 and RECORD-6 (vault round trip) and MANAGE-2, MANAGE-3, MANAGE-5, MANAGE-6, and RECORD-10 (store equals a reference model).
    - _Requirements: RECORD-6, RECORD-9, RECORD-10, MANAGE-1, MANAGE-2, MANAGE-3, MANAGE-4, MANAGE-5, MANAGE-6, MANAGE-7_
  - [x] 3.3 Implement the Password_Generator with random-password and passphrase modes and the vendored EFF word list with attribution
    - Write the property tests for GEN-2 to GEN-5 and GEN-9 (generated passwords satisfy their request) and GEN-7 and GEN-9 (passphrases satisfy their request), an unbiased sampling example test, and a word list integrity test.
    - _Requirements: GEN-1, GEN-2, GEN-3, GEN-4, GEN-5, GEN-6, GEN-7, GEN-8, GEN-9_
  - [x] 3.4 Checkpoint: all tests pass
    - Ask the user if questions arise.

- [ ] 4. Scriptable CLI (#12)
  - [x] 4.1 Implement the Config resolver with precedence and bounds
    - Write the property test for CLI-10 and CLI-11 (configuration precedence).
    - _Requirements: CLI-7, CLI-10, CLI-11, CLI-12, CLI-13, CLI-14_
  - [ ] 4.2 Implement `init`, `add`, `get` (with TTY guard and multi-record `--json` batch mode), `list`, `search`, `edit`, `rm`, `exec`, `gen`, `passwd`, `rekey`, and `recover` with secure input, single-stdin validation, and distinct exit codes
    - Cover password prompts, stdin, and file descriptor input; rejection of multiple stdin sources; the absence of any secret-in-argv option; stdout and stderr separation.
    - _Requirements: UNLOCK-10, UNLOCK-11, MANAGE-8, CLI-1, CLI-2, CLI-3, CLI-4, CLI-5, CLI-6, CLI-9, STORE-10, STORE-11_
  - [ ] 4.3 Implement the redacting `Secret<T>` wrapper everywhere and the versioned JSON output
    - Write the property tests for CLI-6 and HYGIENE-4 (secrets are redacted) and CLI-15 (JSON output round trip).
    - Disable core dumps where the platform allows it.
    - _Requirements: MANAGE-8, CLI-4, CLI-6, CLI-15, HYGIENE-1, HYGIENE-2, HYGIENE-3, HYGIENE-4, HYGIENE-5, HYGIENE-6_
  - [ ] 4.4 Generate static shell completions (with no vault unlock or record-name completion) and the manual page; add `assert_cmd` integration tests for every command
    - _Requirements: CLI-8_
  - [ ] 4.5 Checkpoint: all tests pass; try the CLI end to end on Linux
    - Ask the user if questions arise.

- [ ] 5. Clipboard (#14)
  - [ ] 5.1 Implement the Clipboard_Service and `ClipboardBackend` trait with a fake backend
    - Write the property tests for CLIP-2 and CLIP-3 (clears only what it copied) and CLIP-7 (interval validation).
    - _Requirements: CLIP-1, CLIP-2, CLIP-3, CLIP-7, CLIP-8_
  - [ ] 5.2 Implement the Linux X11/Wayland (zeroizing selection-owner watcher) backends
    - Add platform integration tests and record the per-platform limits for the README.
    - _Requirements: CLIP-4, CLIP-6, BUILD-6_
  - [ ] 5.3 Add `briarcrypt copy` and the deadline and limitations notice
    - _Requirements: CLIP-1, CLIP-4, CLIP-5, CLIP-9_

- [ ] 6. Keyboard-driven TUI (#13)
  - [ ] 6.1 Implement the unlock screen, record list, terminal setup, and panic-safe terminal restore
    - Test with the `ratatui` test backend.
    - _Requirements: TUI-1, TUI-5, TUI-6_
  - [ ] 6.2 Implement search, detail view with masking and reveal, add, edit, and delete
    - _Requirements: TUI-2, TUI-3, MANAGE-8_
  - [ ] 6.3 Implement auto-lock, clipboard copy, and resize-safe drafts
    - _Requirements: TUI-4, TUI-7, CLIP-1, CLIP-5_

- [ ] 7. OTP and TOTP (#16)
  - [ ] 7.1 Implement the OTP_Engine, RFC test vectors, and `otpauth://` parsing and serialization
    - Write the property tests for OTP-8 (TOTP time-step behavior) and OTP-5, OTP-6, and OTP-10 (`otpauth` round trip and safe rejection).
    - _Requirements: OTP-1, OTP-2, OTP-3, OTP-5, OTP-6, OTP-7, OTP-8, OTP-10_
  - [ ] 7.2 Integrate OTP into the CLI and TUI (for both standalone `otp` records and `login` records with embedded `otp`), including HOTP counter persistence before display and remaining-time display
    - Write the property test for OTP-7 (the remaining seconds run from 1 to the period).
    - _Requirements: OTP-4, OTP-7, OTP-9_

- [ ] 8. Hardware credential unlock (#15)
  - [ ] 8.1 Prototype FIDO2 `hmac-secret` wrapping on real devices and confirm the provisional hardware-slot details in [hardware-unlock](decisions/hardware-unlock.md) (relying-party ID, user verification, credential ID size, CTAP library); update [vault-format.md](vault-format.md) and the record before the beta tag if anything changes (#31)
    - _Requirements: HW-1_
  - [ ] 8.2 Implement the hardware slot type, enrollment, unlock, and removal rules
    - Write the property test for HW-1, HW-4, and HW-7 (the password slot is never removed).
    - _Requirements: HW-1, HW-2, HW-3, HW-4, HW-5, HW-6, HW-7, HW-8_
  - [ ] 8.3 Add emulator-based integration tests and a manual hardware test checklist
    - _Requirements: HW-3, HW-5, HW-6_

- [ ] 9. Passkeys (#17)
  - [ ] 9.1 Implement passkey record validation and storage, including adding a record from a JSON document on a file or standard input
    - _Requirements: PASSKEY-1, PASSKEY-5, PASSKEY-6_
  - [ ] 9.2 Implement passkey listing and deletion with no private key display
    - _Requirements: PASSKEY-2, PASSKEY-3, PASSKEY-4_

- [ ] 10. Import (#18)
  - [ ] 10.1 Implement the `ImportPlan`, all-or-nothing application, duplicate detection, and dry run
    - Write the property test for IMPORT-2, IMPORT-4, IMPORT-5, IMPORT-9, and IMPORT-10 (import is all or nothing).
    - _Requirements: IMPORT-2, IMPORT-3, IMPORT-4, IMPORT-5, IMPORT-9, IMPORT-10_
  - [ ] 10.2 Implement the Bitwarden (JSON and CSV), 1Password (`.1pux` and CSV), LastPass (CSV), and Apple Passwords (CSV) adapters (mapping custom fields, item `notes`, `password_history`, login-attached `otp`, and `ssh_key` records) with synthetic fixtures, strict CSV parsing, and bounded in-memory archive reading
    - _Requirements: IMPORT-1, IMPORT-6, IMPORT-7, IMPORT-11, IMPORT-12, IMPORT-13_
  - [ ] 10.3 Add `briarcrypt import` with file and stdin input and the disposal warning
    - _Requirements: IMPORT-6, IMPORT-8_

- [ ] 11. Encrypted Git sync (#19, #20)
  - [ ] 11.1 Define the `GitTransport` trait with the `GitCli` implementation and a fake, and add handling of the local `vault.rsk.base` under the store's lock and atomic path (#19)
    - _Requirements: SYNC-2, SYNC-3, SYNC-9, SYNC-11, SYNC-12_
  - [ ] 11.2 Implement opt-in sync and `sync clone` with authentication before use, `key_epoch` verification and rekey transitions, in-memory merge (including automatic HOTP counter merge and remote slot-list change notices), conflict reporting, and rollback warning (#20)
    - Write the property test for SYNC-4 to SYNC-7, SYNC-10, SYNC-13, and SYNC-14 (sync authenticates first and never picks a winner), including the slot list merge, HOTP counter merge, and `key_epoch` handling.
    - _Requirements: SYNC-1, SYNC-4, SYNC-5, SYNC-6, SYNC-7, SYNC-8, SYNC-10, SYNC-13, SYNC-14_
  - [ ] 11.3 Add integration tests with local bare repositories for second-machine clone, tampering, rollback, rekey across peers, and divergent edits
    - _Requirements: SYNC-4, SYNC-5, SYNC-6, SYNC-7, SYNC-13, SYNC-14_

- [ ] 12. Hardening
  - [ ] 12.1 Review secret exposure and publish the threat model and the import, clipboard, and history limitations (#21)
    - Update the README with every limitation in HYGIENE-7 to HYGIENE-14.
    - _Requirements: HYGIENE-1, HYGIENE-7, HYGIENE-8, HYGIENE-9, HYGIENE-10, HYGIENE-11, HYGIENE-12, HYGIENE-13, HYGIENE-14_
  - [ ] 12.2 Benchmark unlock, list, search, add, and save at 100, 1,000, and 10,000 records; document platforms and recovery (#22)
    - _Requirements: BUILD-1, BUILD-2, BUILD-3, BUILD-4, BUILD-5, BUILD-6, BUILD-10_
  - [ ]\* 12.3 Add `cargo-fuzz` targets for the envelope decoder, snapshot parser, `otpauth` parser, and each import parser, including the `.1pux` archive reader (#32)
    - _Requirements: FORMAT-2, OTP-6, IMPORT-4_

- [ ] 13. Beta release (#23)
  - [ ] 13.1 Freeze format version 1, commit golden vector files for every record kind, and tag
    - _Requirements: FORMAT-1, FORMAT-9_
  - [ ] 13.2 Complete the release checklist, notes, supported-platform statement, and release artifact SHA-256 checksums, cryptographic signatures, and build provenance attestation
    - _Requirements: BUILD-5, BUILD-6, BUILD-12, HYGIENE-10_

- [ ] 14. After the minimum lovable product
  - [ ] 14.1 [Assess FIPS-approved cryptography support](https://github.com/vixygrey/briarcrypt/issues/28): choose a validated module and approved operating mode, decide a versioned vault migration in a decision record, and scope implementation and verification.
    This does not change the v1 design or block the MLP.
    - _Requirements: HYGIENE-13_

- [ ] 15. Optional unlock agent _(post-MLP, #33)_
  - [ ] 15.1 Accept [unlock-agent](decisions/unlock-agent.md) after benchmark results (#22) and beta feedback; update the threat model
    - _Requirements: AGENT-1, HYGIENE-7_
  - [ ] 15.2 Implement the agent: socket directory checks, peer-credential check, DEK-only state, timeouts, lock, protocol with strict parsing, and hardening in the binary crate's `unsafe` module
    - _Requirements: AGENT-2, AGENT-3, AGENT-4, AGENT-5, AGENT-6, AGENT-7, AGENT-8, AGENT-9, AGENT-10, AGENT-14_
  - [ ] 15.3 Integrate `unlock` and `lock` into the CLI with fallback prompting, forced re-authentication for sensitive commands, and protocol version mismatch handling; add integration tests and a protocol fuzz target
    - _Requirements: AGENT-1, AGENT-11, AGENT-12, AGENT-13_

- [ ] 16. Passkey authenticator bridge _(post-MLP, #34)_
  - [ ] 16.1 Write and accept a decision record that scopes the bridge: applicable standards and versions, the platform or browser integration, and the threat model for a signing capability
    - _Requirements: PASSKEY-1, HYGIENE-7_

- [ ] 17. Gitoxide transport _(post-MLP, recurring review, #35)_
  - [ ] 17.1 Review gitoxide against the adoption criteria in [git-sync](decisions/git-sync.md) at least every six months and before each minor release, recording the result in the issue; when all criteria are met, update [git-sync](decisions/git-sync.md) to adopt it
    - _Requirements: SYNC-12_
  - [ ] 17.2 Implement a `gix` `GitTransport` behind a Cargo feature, run the shared sync integration tests against it, and make it the default once they pass
    - _Requirements: SYNC-9, SYNC-11, SYNC-12_

- [ ] 18. KDBX export and sync target _(post-MLP, #37)_
  - [ ] 18.1 Accept [kdbx-export-and-sync-target](decisions/kdbx-export-and-sync-target.md) for the KDBX 4 bridge: field and group mapping, export password handling, replacement marker, the local `KDBX_Base` file, and threat model updates
    - _Requirements: IMPORT-1, HYGIENE-7, KDBX-1_
  - [ ] 18.2 Stage 1: implement one-way encrypted KDBX 4 export (`briarcrypt export kdbx`) with atomic writes, UUID mapping, and an unsupported-field report
    - _Requirements: KDBX-1, KDBX-2, KDBX-3, KDBX-4, KDBX-5, KDBX-6, KDBX-7, KDBX-8, KDBX-9_
  - [ ] 18.3 Stage 2: implement reading changes back from a KDBX 4 file (`briarcrypt import kdbx`) with three-way merge against `KDBX_Base`, conflict reporting, preservation of unrepresentable KDBX data, interoperability tests, and a KDBX reader fuzz target
    - _Requirements: KDBX-10, KDBX-11, KDBX-12, KDBX-13, KDBX-14, KDBX-15_

- [ ] 19. Opt-in offline recovery key _(post-MLP, #41)_
  - [ ] 19.1 Accept [offline-recovery-key](decisions/offline-recovery-key.md) for the opt-in offline recovery key: human-readable encoding and checksum, single-use reset vs. auto-rotation behavior, and threat model updates
    - _Requirements: UNLOCK-9, HYGIENE-7, HYGIENE-10, RECOVERY-1_
  - [ ] 19.2 Implement type 3 recovery slot enrollment, password reset via recovery key, revocation, `rekey` clearing, and sync slot-change notifications in `briarcrypt-core` and the CLI (`briarcrypt recovery enable`, `reset-password`, `disable`)
    - _Requirements: HW-8, RECOVERY-1, RECOVERY-2, RECOVERY-3, RECOVERY-4, RECOVERY-5, RECOVERY-6, RECOVERY-7, RECOVERY-8, RECOVERY-9_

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
