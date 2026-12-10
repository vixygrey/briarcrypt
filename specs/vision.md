# Project Vision: Ruskey

## Overview
Ruskey is a local-first Rust CLI and TUI for managing passwords, API keys, secret notes, one-time codes, and passkeys. Users control their vault and encryption keys. Optional Git synchronization moves only encrypted vault data, not plaintext secrets or keys.

## Principles
- **Security first**: Protect secrets at rest and minimize plaintext exposure during use.
- **User control**: Keep the vault usable offline; make encrypted Git sync optional.
- **Terminal workflows**: Provide fast keyboard-driven access through a CLI and TUI.
- **Interoperability**: Support established credential standards and migration from popular password managers.

## Audience
Developers, administrators, and privacy-conscious people who prefer local, terminal-based secret management.

## Success Criteria
- Secrets remain confidential and tampering is detectable in local storage and during Git sync.
- Users can manage and import their credentials through a usable CLI and TUI.
- Users can unlock with a master password or supported hardware credential and copy secrets with time-limited clipboard exposure.

TrueNorth-MCP is a development tool for this repository, not part of the Ruskey product.
