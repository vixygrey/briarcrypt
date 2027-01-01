<!-- markdownlint-disable MD033 MD041 -->
<!-- MD033 and MD041 are off: the README opens with the masthead image, which needs HTML for its width, before the title. -->
<img src=".assets/briarcrypt-masthead.png" alt="Briarcrypt, the strongroom: a masthead Gildframe drew, with an arched iron-banded door wrapped in thorned briars and a glowing leaf-green keyhole, in a deep sage-green night sky, petals drifting, and the tagline: A thorn-ringed vault for the terminal." width="100%">

# 🗝️ Briarcrypt

**A thorn-ringed vault for the terminal.**

Briarcrypt is a local-first password and secret manager written in Rust.
The design keeps passwords, API keys, secret notes, one-time code credentials, passkey records, and SSH keys in one encrypted vault file you own.
Work from scripts or a keyboard-driven TUI.
If you opt into Git sync, only the encrypted file leaves your machine.

> **Status: early development.** `briarcrypt init`, `add`, `get`, `list`, `search`, `edit`, and `rm` work with development vaults. The features below describe the broader design in [`docs/`](docs/). Do not store real secrets with Briarcrypt yet.

Run `briarcrypt init` from a terminal to enter and confirm a master password without echo.
For scripts, pass a UTF-8 password line via `briarcrypt init --password-stdin` or an inherited descriptor via `briarcrypt init --password-fd 3`.
Do not put the password in command-line arguments.

`briarcrypt add --kind note --from-json - --password-fd 3` reads a piped record document and a password from an already-open descriptor 3.
For a note, the document has the shape `{"name":"Example","data":{"body":"example text"}}`.
Other kinds use their [kind-specific data fields](docs/formats/vault.md#snapshot).
Optional metadata keys are `tags`, `description`, `notes`, `custom_fields`, and `expires_at`.
Briarcrypt assigns the ID and timestamps, and prints only the ID on success.
Use `--from-json FILE` or `--record-fd N` to keep stdin available for the password.
A JSON input file is plaintext.

`briarcrypt get Entry` writes the default field to a pipe or file.
It refuses raw terminal output unless you pass `--reveal`.
Use `--field NAME` to select a field or `--no-newline` to write the value exactly.
`briarcrypt get --json Entry Other` unlocks once and returns both records in a [versioned JSON document](docs/design/cli.md#cli).
JSON omits secret values unless `--reveal` is passed, and never includes passkey private keys or OTP seeds.

`briarcrypt list` lists records, and `briarcrypt search QUERY` filters them by case-insensitive metadata.
Both mark expired records and accept `--json` for scripting.
Neither displays secret values; use `get` when you need one.

`briarcrypt edit SELECTOR --from-json FILE` replaces a record using the same document shape as `add`.
The vault keeps its ID, kind, creation time, and password history.
Include all metadata you want to keep.
`briarcrypt rm SELECTOR` removes a record from the active vault; earlier backups and Git history can still contain it.
Both reject ambiguous selectors and concurrent modifications.

## Inside the vault

- **Store secrets locally.**
  One encrypted vault file per vault.
  No account, no hosted service, no network call unless you turn on sync.
- **Cover the usual secret types.**
  Password logins (with optional attached OTP and password history), API keys and tokens (with password history), secret notes, TOTP and HOTP credentials, passkey records (stored and managed in the first release; acting as a browser or OS authenticator is planned after the beta), and SSH keys, each with names, tags, a description, notes, custom fields, and an optional expiration.
- **Work in scripts and at the prompt.**
  The CLI never takes a secret as a command-line argument, supports batch JSON fetches (`get --json`), and can inject secrets as environment variables into a single child process (`briarcrypt exec`).
  The TUI masks values until you reveal them and locks itself after an idle timeout.
- **Copy safely.**
  Copied values are cleared from the clipboard after 45 seconds by default, and only if the clipboard still holds the value Briarcrypt copied.
- **Unlock with a master password or a hardware key.**
  The master password is NFC-normalized and derived with Argon2id, with an HKDF key commitment checked before decryption.
  A FIDO2 hardware key can be added as a second unlock method, never as the only one.
- **Generate passwords and passphrases** from the operating system's random number generator.
- **Import** from 1Password, Bitwarden, LastPass, and Apple Passwords.
  An import is all or nothing and never writes a plaintext copy to disk.
- **Sync through Git, optionally.**
  Only the encrypted vault file travels, using the system `git` executable in the first release.
  The remote is untrusted: Briarcrypt authenticates what it fetches, provides a second-machine clone flow, reports conflicts instead of picking a winner, and warns when a remote looks older than what it has seen.

The full list of planned behavior, as testable requirements by spec, is in the [specs](docs/specs/README.md).

## Behind the thorns

The design uses well-known building blocks and no custom cryptography.

| Concern                | Approach                                                                                                                           |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Encryption             | A random 32-byte key encrypts the whole vault with XChaCha20-Poly1305                                                              |
| Password unlock        | NFC-normalized password, Argon2id, and a 32-byte HKDF key commitment checked before unwrapping the vault key                       |
| What the file reveals  | Format version, a random ID, the key epoch, slot types and KDF cost, and approximate size. Names, URLs, notes, custom fields, and tags are inside the ciphertext |
| Tampering              | Per-slot key commitments and authenticated encryption over header and payload make any change fail unlock with one error           |
| Crashes and power loss | A lock, an encrypted backup of the previous version, a temporary file, `fsync`, and an atomic rename                               |
| Secrets in memory      | Zeroizing containers, redacted debug output, no secrets in logs or arguments                                                       |

The formats and parameters are fixed in the [vault format](docs/formats/vault.md), and the reasons in the [decision records](docs/decisions/README.md).

The name change does not change the v1 vault format.
Its legacy magic bytes and cryptographic labels stay fixed.
Once the CLI is available, development vaults in the old default directory can be selected explicitly.
The new default directory is `briarcrypt`, and configuration variables now use `BRIARCRYPT_`.

## What the thorns can't keep out

Briarcrypt states its limits up front.
The [threat model](docs/threat-model.md) has the full list.
The short version:

- A weak master password can be guessed offline from a stolen vault file.
- Losing the master password (when no enrolled hardware key is available) loses the vault in the first release.
  An opt-in offline recovery key is planned after the beta ([offline-recovery-key](docs/decisions/offline-recovery-key.md)).
- Authenticated encryption detects changes but not a swap to an older valid vault.
- A compromised machine, same-user malware, a keylogger, or a clipboard history manager is outside what Briarcrypt can defend.
- Deleting a secret does not remove it from earlier backups or Git history.
  Routine password rotation (`passwd`) and hardware slot removal re-wrap the same data key, so someone with an old password (or a lost key and its PIN) and any old snapshot can decrypt past and future snapshots of that epoch and forge snapshots until you run `briarcrypt rekey`, rotate affected secrets, and replace exposed Git history.
- `briarcrypt exec` passes secrets in the environment of the spawned child process, where code inside that process tree can read them while it runs.
- Provider export files are plaintext.
  Dispose of them securely after importing.
- Version 1 does not use a FIPS-validated cryptographic module.

## Platforms

Linux is the first target.
macOS and Windows are later decisions ([linux-first](docs/decisions/linux-first.md)).
The code has macOS parts, but nothing tests them.
The vault directory must be on a local filesystem.
Network filesystems are not supported by the durability guarantees.

## Documentation

| Document                              | What it answers                                                                                          |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| [Vision](docs/vision.md)             | Why Briarcrypt exists, who it is for, what the first release includes, and what it will not do               |
| [Specs](docs/specs/README.md)               | What must be true, as testable requirements by spec, each naming its test                         |
| [Design](docs/design/README.md)             | How the requirements are met: components, data models, error handling, and tests                         |
| [Milestones](https://github.com/vixygrey/briarcrypt/milestones) | The ordered plan, as GitHub Issues that cite requirements and decisions                                  |
| [Threat model](docs/threat-model.md) | Assets, adversaries, protections, and known limits                                                       |
| [Data inventory](docs/data-inventory.md) | What Briarcrypt reads, stores, or sends, where, for how long, and who can read it |
| [Vault format](docs/formats/vault.md)       | The persisted format version 1: directory, envelope, key derivation, and snapshot                        |
| [Decision records](docs/decisions/README.md) | Each design decision, its status, and its reasoning                                                    |

## Development

Install the development toolchain pinned in `rust-toolchain.toml` with `rustfmt`, `clippy`, and [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny).
The workspace declares Rust 1.88 as its minimum supported version.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --features test-kdf
cargo build --locked
cargo build --locked -p briarcrypt-core
cargo deny check
rumdl check .
```

CI runs these commands on Linux alongside workflow linting and document layout checks.

### How changes are made

- GitHub Issues own the tasks.
  Each issue cites the requirement numbers it satisfies and the decision records it depends on.
- Work happens on a short-lived topic branch from current `main`.
  Each pull request is small and single-purpose, and CI must pass before it lands as a merge commit, which keeps every commit's signature.
  Nothing is pushed to `main` directly.
- Commits are atomic, signed, and follow Conventional Commits, with the issue in a `Refs: #N` footer.
- A change that alters behavior updates the requirements, design, and plan in the same pull request.

[`AGENTS.md`](AGENTS.md) has the full workflow, with the command for each step, and [`CONVENTIONS.md`](CONVENTIONS.md) summarizes it.

## Security, contributing, and AI use

- Report vulnerabilities privately as described in [`SECURITY.md`](SECURITY.md).
- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request.
- [`AI-DECLARATION.md`](AI-DECLARATION.md) states how AI tools are used in this project.

## License

MIT.
See [`LICENSE`](LICENSE).

---

🌸 Briarcrypt is part of [the estate](https://github.com/vixygrey), vixygrey's family of projects.
