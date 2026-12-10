# Project Roadmap: Ruskey

This is a planning outline, not a second task tracker. GitHub Issues own actionable tasks, acceptance criteria, status, and discussion. Create an issue for each independently verifiable slice; link relevant requirements, design sections, and any `specs/adr/` decision. Record execution and verification in TrueNorth's release plan using the issue number as the ticket ID.

## Foundation
1. Initialize Rust and establish focused verification commands.
2. Decide vault format, cryptographic primitives, sensitive metadata, and atomic storage in ADRs.
3. Implement vault creation, unlock, encrypted persistence, and corruption recovery.
4. Implement secret CRUD and password generation.

## Interfaces and access
5. Provide a scriptable CLI with safe secret input and output.
6. Build the keyboard-driven TUI.
7. Define clipboard platform behavior; implement copy and configurable ownership-aware clearing (default 45 seconds).
8. Decide hardware unlock, enrollment, and recovery in an ADR; implement and test a supported YubiKey method.

## Extended credentials and migration
9. Add OTP/TOTP support with standard vectors and time-boundary tests.
10. Define passkey scope and platform protocol in an ADR; implement credential management.
11. Implement import adapters for 1Password, Bitwarden, LastPass, and Apple Keychain exports.

## Encrypted Git sync
12. Decide encrypted artifact layout, conflicts, and threat model in an ADR.
13. Implement opt-in Git sync and test tampering and concurrent edits.

## Hardening and release
14. Review secret exposure and document import-file and clipboard limitations.
15. Benchmark representative local operations and document supported platforms and recovery.
16. Prepare a beta release.

## After the minimum lovable product
17. [Assess FIPS-approved cryptography support](https://github.com/vixygrey/ruskey/issues/28): choose a validated module and approved operating mode, decide a versioned vault migration in an ADR, and scope implementation and verification. This does not change the v1 design or block the MLP.
