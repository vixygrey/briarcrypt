# Ruskey

A local-first password and secret manager for the terminal, written in Rust.

Ruskey keeps passwords, API keys, secret notes, one-time codes, and passkey records in one encrypted file that you own. It has a scriptable CLI and a keyboard-driven TUI. Syncing between machines is optional, goes through Git, and moves only the encrypted file.

> **Status: foundation stage.** The executable prints its version and nothing else. Everything else in this README describes the planned design, which lives in [`specs/`](specs/), except the Development section. Do not store real secrets with Ruskey yet.

## What it is designed to do

- **Store secrets locally.** One encrypted vault file per vault. No account, no hosted service, no network call unless you turn on sync.
- **Cover the usual secret types.** Password logins, API keys and tokens, secret notes, TOTP and HOTP credentials, and passkey records, each with names, tags, a description, and an optional expiration.
- **Work in scripts and at the prompt.** The CLI never takes a secret as a command-line argument. The TUI masks values until you reveal them and locks itself after an idle timeout.
- **Copy safely.** Copied values are cleared from the clipboard after 45 seconds by default, and only if the clipboard still holds the value Ruskey copied.
- **Unlock with a master password or a hardware key.** The master password is derived with Argon2id. A FIDO2 hardware key can be added as a second unlock method, never as the only one.
- **Generate passwords and passphrases** from the operating system's random number generator.
- **Import** from 1Password, Bitwarden, LastPass, and the macOS Passwords app. An import is all or nothing and never writes a plaintext copy to disk.
- **Sync through Git, optionally.** Only the encrypted vault file travels. The remote is untrusted: Ruskey authenticates what it fetches, reports conflicts instead of picking a winner, and warns when a remote looks older than what it has seen.

The full list of planned behavior, with numbered acceptance criteria, is in the [requirements](specs/requirements.md).

## How the vault is protected

The design uses well-known building blocks and no custom cryptography.

| Concern                | Approach                                                                                                                           |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Encryption             | A random 32-byte key encrypts the whole vault with XChaCha20-Poly1305                                                              |
| Password unlock        | Argon2id derives a key that wraps the vault key                                                                                    |
| What the file reveals  | Format version, a random ID, the key-derivation cost, and approximate size. Names, URLs, notes, and tags are inside the ciphertext |
| Tampering              | Any change to an authenticated byte makes unlock fail with one error                                                               |
| Crashes and power loss | A lock, an encrypted backup of the previous version, a temporary file, `fsync`, and an atomic rename                               |
| Secrets in memory      | Zeroizing containers, redacted debug output, no secrets in logs or arguments                                                       |

The formats and parameters are fixed in the [architecture decision records](specs/adr/README.md).

## Limits you should know about

Ruskey states its limits up front. The [threat model](specs/threat-model.md) has the full list. The short version:

- A weak master password can be guessed offline from a stolen vault file.
- Losing the master password loses the vault. Version 1 has no recovery key.
- Authenticated encryption detects changes but not a swap to an older valid vault.
- A compromised machine, a keylogger, or a clipboard history manager is outside what Ruskey can defend.
- Deleting a secret does not remove it from earlier backups or Git history.
- Provider export files are plaintext. Dispose of them securely after importing.
- Version 1 does not use a FIPS-validated cryptographic module.

## Platforms

Linux and macOS are the first targets. Windows is a later decision. The vault directory must be on a local filesystem. Network filesystems are not supported by the durability guarantees.

## Documentation

| Document                              | What it answers                                                                                          |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| [Vision](specs/vision.md)             | Why Ruskey exists, who it is for, what the first release includes, and what it will not do               |
| [Requirements](specs/requirements.md) | What must be true, as numbered, testable acceptance criteria                                             |
| [Design](specs/design.md)             | How the requirements are met: components, data models, error handling, tests, and correctness properties |
| [Tasks](specs/tasks.md)               | The ordered plan, mapped to GitHub Issues, requirements, and decisions                                   |
| [Threat model](specs/threat-model.md) | Assets, adversaries, protections, and known limits                                                       |
| [ADR index](specs/adr/README.md)      | Each architecture decision, its status, and its reasoning                                                |

## Development

Install a current stable Rust toolchain with `rustfmt` and `clippy`, plus Node.js 22 for the development-only TrueNorth tooling.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
```

CI runs these commands on Linux alongside workflow linting and the npm dependency audit. Configure the TrueNorth MCP client's `TRUENORTH_VERIFY_CMD` as `cargo test --locked` to run its review gate. The CI configuration check uses the same command.

### How changes are made

- GitHub Issues own the tasks. Each issue cites the requirement numbers it satisfies and the ADRs it depends on.
- Work happens on a short-lived topic branch from current `main`. Each pull request is small and single-purpose, and CI must pass before a squash merge. Nothing is pushed to `main` directly.
- Commits are atomic and follow Conventional Commits, with the issue number included.
- A change that alters behavior updates the requirements, design, and plan in the same pull request.

[`CONVENTIONS.md`](CONVENTIONS.md) has the details. TrueNorth-MCP organizes the development workflow through `.agent/` and `skills/`. It is a development tool only and is not part of Ruskey at runtime.

## Security, contributing, and AI use

- Report vulnerabilities privately as described in [`SECURITY.md`](SECURITY.md).
- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request.
- [`AI-DECLARATION.md`](AI-DECLARATION.md) states how AI tools are used in this project.

## License

MIT. See [`LICENSE`](LICENSE).
