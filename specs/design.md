# Project Design: Ruskey

## Architecture
- **Core**: Owns secret types, vault operations, encryption, authentication, and import normalization. It does not depend on terminal presentation.
- **Storage**: Persists versioned encrypted vault data with atomic updates. Storage format and cryptographic primitives require ADRs before implementation.
- **CLI and TUI**: Present core operations and accept unlock input without exposing secrets in logs or command arguments by default.
- **Git sync**: Transfers only encrypted vault artifacts. Authenticate loaded data, compare revisions, and surface conflicts rather than overwriting concurrent edits. The remote is untrusted.
- **Import adapters**: Parse supported provider exports into common secret types, report unsupported fields, and write to the vault only after validation. Keep plaintext imports in memory and warn users to dispose of source exports securely.

## Unlocking and keys
A vault data-encryption key is generated randomly and stored only in wrapped form. Password-based and supported hardware-credential unlock methods each unwrap it; removing or losing a factor must not silently make the vault inaccessible. Specify the hardware protocol, enrollment, recovery policy, and key-wrapping format in an ADR. Never store the master password.

## Clipboard
The CLI and TUI share a clipboard operation with a configurable clearing deadline (45 seconds by default). Before clearing, check that the clipboard still contains the value Ruskey copied. Clipboard history, terminal capture, and other processes are outside Ruskey's control; document those limitations.

## Storage and metadata
Encrypt sensitive fields, including secret names and notes if they could disclose account information. Keep exposed metadata to the minimum required by the chosen storage and sync format. Nonces, schema versions, and authentication tags accompany ciphertext; storage and merge granularity remain ADR decisions.

## Development workflow
TrueNorth-MCP organizes development through `.agent/` and `skills/`. It is not a Ruskey interface or runtime dependency. Architecture decisions belong in `specs/adr/`.
