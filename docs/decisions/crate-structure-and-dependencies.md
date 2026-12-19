---
status: accepted
date: 2026-12-10
area: build
scope: repo
---

# Crate structure and dependencies

Briarcrypt is a Cargo workspace of a terminal-independent `briarcrypt-core` library and a `briarcrypt` binary holding the CLI and TUI, not one package or a crate per frontend. The compiler enforces that the core has no terminal dependency, and the core is fuzzed on its own. Every dependency handling key material or untrusted input is justified in its pull request.

## Decision

- `briarcrypt-core` forbids `unsafe` with no exceptions; the binary allows it in one platform-hardening module, each block justified in a comment.
- Cryptography comes from maintained RustCrypto crates, the OS RNG, and `zeroize`; no primitive is written here.
- CI runs `cargo deny` against a checked-in `deny.toml`, and builds use `--locked` with `Cargo.lock` committed.
- CI builds `briarcrypt-core` alone, and fails if `Cargo.toml` names an MCP crate.
- Argon2id parameters are checked against Briarcrypt's bounds before the library sees them.
- The libraries in use are listed in [design: Dependencies](../design.md#dependencies).

## Options considered

- **A workspace of a core and a binary (chosen):** the core's isolation is enforced, at a little setup cost.
- **One package, modules only:** the isolation rests on review alone.
- **Separate CLI and TUI crates:** finer isolation, with more coupling work and little benefit at this size.

## Consequences

- The library list is a starting point, not a license to add crates freely.

## History

- 2026-12-10: decided as ADR-0004; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0004-crate-structure-and-dependencies.md).
- 2026-12-19: moved from ADR-0004 to this topic file (#135).
