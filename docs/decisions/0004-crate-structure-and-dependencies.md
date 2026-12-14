# Crate structure and dependency policy

Status: Accepted Date: 2026-12-10 Issue: [#10](https://github.com/vixygrey/briarcrypt/issues/10) Requirements: 8.6, 15.2, 17.3, 20.2, 20.3

## Context

Requirement 8.6 and the [design](../design.md) require a Core with no terminal dependency, shared by the CLI and the TUI.
The repository is one package with a placeholder `src/main.rs`.
Requirement 20.2 forbids custom cryptographic primitives, and 20.3 requires an ADR for dependencies that handle key material.
ADRs 0001 and 0002 fix the algorithms (Argon2id, XChaCha20-Poly1305) but not the libraries.

## Options considered

1. **Single package, modules only.**
   Least ceremony.
   The no-terminal-dependency rule is enforced by review only.
2. **Cargo workspace with `briarcrypt-core` and `briarcrypt`.**
   The compiler enforces that Core cannot import terminal crates, and Core can be fuzzed and benchmarked on its own.
   Slightly more setup.
3. **Workspace with separate `briarcrypt-cli` and `briarcrypt-tui` crates.**
   Finer isolation, more coupling work, little benefit at this size.

## Decision

Use option 2.
Create the workspace when the first Core code lands (issue #10).
Until then, keep the single package.

Library policy:

- Cryptography: use maintained RustCrypto crates for Argon2id and XChaCha20-Poly1305, `getrandom` or the `rand` OS-RNG for randomness, and `zeroize` for erasure.
  Confirm current versions, maintenance status, and audit history when adding each crate, and record them in the pull request.
- Serialization: `serde` and `serde_json`, with strict parsing (`deny_unknown_fields`).
- CLI: `clap` with derive, plus completion and man page generation.
- TUI: `ratatui` with `crossterm`.
- Testing: `proptest`, `assert_cmd`, `tempfile`, `criterion`, and `cargo-fuzz`.
- Each new dependency that touches key material, authentication, or parsing of untrusted input needs a line in the pull request naming why it is needed and what was considered.
  CI runs `cargo deny` with a checked-in `deny.toml` and fails on known advisories, disallowed licenses, banned crates, and yanked versions.
  Duplicate-version findings are warnings.
- `briarcrypt-core` uses `#![forbid(unsafe_code)]` with no exceptions.
  Platform hardening that may need `unsafe` (for example disabling core dumps, Requirement 15.5) lives in one module of the `briarcrypt` binary crate, which uses `#![deny(unsafe_code)]` and allows it only in that module, each block with a justification comment.
  Prefer a safe wrapper crate when one is maintained.
- Briarcrypt validates Argon2id parameters against the ADR 0002 bounds before calling the library, so an untrusted file cannot request unbounded work whatever the library accepts.
- Commit `Cargo.lock`.
  CI uses `--locked`.

## Consequences

Core compile times and tests stay independent of terminal crates.
Moving files into `crates/` later is a mechanical change, which is why the decision can wait for issue #10.
The dependency list above is a starting point and not a license to add crates freely.

## Verification

CI builds `briarcrypt-core` alone to prove it has no terminal dependency (Requirement 8.6).
A CI check fails if `Cargo.toml` mentions an MCP crate (Requirement 20.1).
`cargo deny check` runs on every pull request.
Property 4 covers the bounds check.
