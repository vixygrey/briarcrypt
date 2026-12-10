# Project Requirements: Ruskey

## Functional Requirements

### Secret management
- Store, retrieve, edit, delete, and generate passwords; store arbitrary API keys, tokens, and secret notes.
- Manage TOTP/OTP credentials and passkeys where supported by the chosen standards and platform.
- Support names, tags, descriptions, and optional expiration metadata.
- Import supported exports from 1Password, Bitwarden, LastPass, and Apple Keychain without persisting plaintext intermediate files.

### Interfaces and clipboard
- Provide a scriptable CLI and a keyboard-driven TUI for browsing, searching, and editing secrets.
- Let users copy sensitive values to the system clipboard. Clear a copied value after a configurable interval, defaulting to 45 seconds; do not clear a newer clipboard value owned by another application.
- Make clipboard exposure and platform limitations visible to users; clipboard history managers may retain copies beyond Ruskey's control.

### Vault security and synchronization
- Encrypt and authenticate secret data at rest; never write plaintext secrets, master passwords, or key material to logs, temporary files, or Git.
- Derive an unlocking key from a master password using a suitable memory-hard KDF. Support unlocking with a compatible hardware credential such as a YubiKey; define enrollment, recovery, and loss behavior before implementation.
- Support optional Git synchronization of encrypted vault data only. Detect tampering and handle concurrent edits without silently discarding secrets.

## Non-Functional Requirements
- Use Rust for the application and established cryptographic libraries rather than custom primitives.
- Make vault updates atomic and recoverable after interruption.
- Keep routine local interactions responsive; measure performance with representative vault sizes rather than imposing a fixed latency on key derivation or hardware prompts.
- Target Linux and macOS first; document platform-specific clipboard and hardware-key behavior. Windows support remains a later decision.

## Development Constraints
TrueNorth-MCP is a development-only dependency used to manage the engineering workflow. Ruskey must not require or expose an MCP server at runtime.
