---
spec: build
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [Cargo.toml, Cargo.lock, deny.toml, rust-toolchain.toml, .github/workflows/ci.yml]
anchored: false
---

# Platforms, build, and development rules

Requirements for supported platforms, the build and release, and the rules development follows, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Users need to know which platforms work and to trust a reproducible build, and development tooling stays out of the shipped program so its surface is small and auditable.

## Requirements

- **BUILD-5:** The project MUST support Linux for the MLP ([linux-first](../decisions/linux-first.md)).
  Check: inspection shows the README's Platforms section names Linux as the first target, and CI builds and tests on Linux.
  Type: functional
  Source: the maintainer
- **BUILD-6:** The project MUST document, for each supported platform, the clipboard behavior, hardware credential behavior, and filesystem durability assumptions.
  Check: inspection shows the README's Platforms section states all three for each supported platform.
  Type: functional
  Source: the maintainer
  Why: [linux-first](../decisions/linux-first.md)
- **BUILD-7:** The project MUST build and test with a stable Rust toolchain using `--locked`.
  Check: inspection shows `rust-toolchain.toml` pins a stable release, and every `cargo` build and test step in `.github/workflows/ci.yml` passes `--locked`.
  Why: [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)
- **BUILD-8:** The project MUST run the format check, the lint check with warnings denied, the tests, the build, and the dependency policy check in CI for every pull request.
  Check: inspection shows `.github/workflows/ci.yml` runs on `pull_request` with `cargo fmt --all --check`, `cargo clippy ... -D warnings`, `cargo test`, `cargo build`, and `cargo-deny-action` against `deny.toml`.
  Why: [ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)
- **BUILD-9:** When a platform lacks a primitive the vault service requires, the vault service MUST fail with an error naming the missing primitive and MUST NOT fall back to a weaker behavior.
  Test: `vault::service::tests::missing_platform_primitive_fails_without_fallback`
  Why: [no-weaker-fallback](../decisions/no-weaker-fallback.md)
- **BUILD-10:** The project MUST run its tests in CI on Linux before the beta release.
  Check: inspection shows the `Checks` job in `.github/workflows/ci.yml` runs `cargo test` on `ubuntu-latest`.
  Type: functional
  Source: the maintainer
  Why: [linux-first](../decisions/linux-first.md)
- **BUILD-11:** The project MUST pin its minimum supported Rust version (`rust-version`) in `Cargo.toml` and its development toolchain in `rust-toolchain.toml`.
  Check: inspection shows `Cargo.toml` sets `rust-version` under `[workspace.package]`, and `rust-toolchain.toml` sets `channel`.
  Why: [toolchains](https://github.com/vixygrey/muniment/blob/main/docs/decisions/toolchains.md)
- **BUILD-12:** When the project publishes a release binary, the project MUST publish SHA-256 checksums, a cryptographic signature, and build provenance attestation for every release artifact.
  Check: inspection shows the release workflow attaches a SHA-256 checksum, a signature, and a provenance attestation to each artifact, reviewed in the release checklist.
  Why: [release-evidence](https://github.com/vixygrey/muniment/blob/main/docs/decisions/release-evidence.md)
- **BUILD-13:** The Briarcrypt workspace packages MUST NOT require, link, or expose any MCP server or development tooling at runtime.
  Check: inspection by the "Check workspace for MCP dependencies" step in `.github/workflows/ci.yml`, which fails if any workspace package depends on an MCP crate.
  Why: [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)
- **BUILD-14:** The core MUST use maintained cryptographic libraries for Argon2id, XChaCha20-Poly1305, and random number generation, and MUST NOT implement its own cryptographic primitives.
  Check: inspection shows `crates/briarcrypt-core/Cargo.toml` takes `argon2`, `chacha20poly1305`, and `getrandom`, `cargo deny` checks them for advisories, and review finds no primitive implemented in the crate.
  Why: [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)
- **BUILD-15:** When a change adds a dependency that handles key material or authentication, the project MUST record the choice in a decision record.
  Check: inspection in review of each pull request that adds such a dependency finds the choice recorded in [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md) or its own record.
  Why: [decision-gates](../decisions/decision-gates.md)
- **BUILD-16:** The project MUST link every implementation pull request to a GitHub issue that cites the requirement numbers it satisfies.
  Check: inspection of the pull request template's `Closes #` line and Requirements heading, in review.
  Type: functional
  Source: Muniment
  Why: [approval](https://github.com/vixygrey/muniment/blob/main/docs/decisions/approval.md)
- **BUILD-17:** The project MUST keep decision records as topic files in `docs/decisions/`, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out, each listed in `docs/decisions/README.md`.
  Check: inspection by the "Validate document layout" step in `.github/workflows/ci.yml`, which fails if a record is missing from the index, and by `hedgewitch tend`, which checks each record's format.
  Type: functional
  Source: Muniment

## Non-goals

- Supporting macOS or Windows in the MLP; they are later decisions.
- A FIPS-validated cryptographic module, which is post-MLP work.

## Related decisions

- [Crate structure and dependencies](../decisions/crate-structure-and-dependencies.md)
- [Linux is the only MLP platform](../decisions/linux-first.md)
- [Decision gates](../decisions/decision-gates.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: BUILD-12 and BUILD-13 open in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/build.md).
- 2027-01-01: retired BUILD-1, because now PERF-1 (#144); [the old text](https://github.com/vixygrey/briarcrypt/blob/18a4ce03749afd7ea929f2cd50e6f339914cb325/docs/specs/build.md).
- 2027-01-01: retired BUILD-2, because now PERF-2 (#144); [the old text](https://github.com/vixygrey/briarcrypt/blob/18a4ce03749afd7ea929f2cd50e6f339914cb325/docs/specs/build.md).
- 2027-01-01: retired BUILD-3, because now PERF-3 (#144); [the old text](https://github.com/vixygrey/briarcrypt/blob/18a4ce03749afd7ea929f2cd50e6f339914cb325/docs/specs/build.md).
- 2027-01-01: retired BUILD-4, because now PERF-4 (#144); [the old text](https://github.com/vixygrey/briarcrypt/blob/18a4ce03749afd7ea929f2cd50e6f339914cb325/docs/specs/build.md).
