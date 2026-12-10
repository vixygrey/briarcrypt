# Security Policy

Ruskey is a password manager, so security reports matter more here than in most projects. Thank you for taking the time to report one carefully.

## Status and supported versions

Ruskey is at the foundation stage. It has no release, and the executable does not yet handle secrets. Until the first beta is tagged, only the current `main` branch is supported. After the beta, this section will list the supported releases.

Do not store real secrets with a pre-release build.

## Reporting a vulnerability

Report vulnerabilities privately. Do not open a public issue, pull request, or discussion for a suspected vulnerability.

Use GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. This creates a private advisory visible only to you and the maintainer.

A useful report contains:

- the affected version or commit
- what the problem is and which protection it defeats (see the [threat model](specs/threat-model.md))
- steps or a small test case that reproduces it
- the impact you expect, and any fix you suggest

Use test vaults and synthetic data. Never send a real vault file, master password, provider export, or key material.

If you used an AI tool to find or write up the issue, confirm the problem yourself before reporting and include a working reproduction.

## What to expect

- Acknowledgement within 7 days.
- A first assessment, and a request for more detail if needed, within 14 days.
- Coordinated disclosure: the fix is prepared privately, released, and then published as a GitHub security advisory that credits you unless you prefer otherwise.

Ruskey is maintained by one person, so these are targets and not guarantees. If you hear nothing after 7 days, please follow up on the advisory.

## Scope

In scope:

- weaknesses in the vault format, key derivation, key wrapping, or encryption (ADRs [0001](specs/adr/0001-encrypted-vault-format.md), [0002](specs/adr/0002-password-key-wrapping.md), [0010](specs/adr/0010-hardware-unlock.md))
- loss, corruption, or exposure of vault data through the save and recovery path ([ADR 0003](specs/adr/0003-atomic-vault-updates.md))
- secrets reaching logs, error messages, arguments, environment variables, temporary files, or Git
- clipboard handling that clears the wrong value or leaves a value behind unexpectedly
- Git sync accepting an unauthenticated snapshot, or discarding data without reporting a conflict
- memory safety, crashes, or unbounded resource use when parsing a vault file, an import file, or an `otpauth://` URI
- the dependency tree, including a vulnerable or malicious dependency

Out of scope, because the [threat model](specs/threat-model.md) lists them as known limits:

- guessing a weak master password
- an attacker who controls the operating system, the terminal, or the unlocked process
- keyloggers, clipboard history managers, and screen capture
- rollback to an older valid vault when no local sync base exists
- secrets that remain in earlier backups or Git history after deletion
- plaintext provider export files left on disk by the user

A report that restates a documented limit is still welcome if you think the limit is described wrongly.

## Cryptography

Ruskey uses maintained libraries for Argon2id and XChaCha20-Poly1305 and does not implement its own primitives. The design has not been independently audited. Version 1 does not use a FIPS-validated cryptographic module.

## Dependencies and scanning

Dependabot (npm, Cargo, and GitHub Actions), secret scanning with push protection, CodeQL for Rust and workflows, and `zizmor` run on this repository. CI audits the development dependencies today. A Rust dependency policy check with `cargo deny` is planned with the first Core code ([ADR 0004](specs/adr/0004-crate-structure-and-dependencies.md)).
