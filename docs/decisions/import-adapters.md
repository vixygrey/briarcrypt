---
status: accepted
date: 2026-12-10
area: import
scope: repo
---

# Import adapters

Briarcrypt imports from Bitwarden, 1Password, LastPass, and Apple Passwords through one adapter per provider, each parsing that provider's richest unencrypted export entirely in memory and publishing once. This gives the best fidelity, with no dependency on other tools. The cost is an adapter to maintain for each export layout, which the adapter records when it's written.

## Decision

- An import is all or nothing: any parse error rejects it, and the real run is one publication.
- Formats are detected from content, and anything else is rejected; archives are read in memory under size caps.
- Unsupported items and fields are reported with counts and names, never values; duplicates are reported, not overwritten.
- Briarcrypt reminds the user to dispose of the export, and never deletes it.
- Fixtures are synthetic; a real export is never committed.
- The formats and mappings are in [design: Import_Adapters](../design.md#import_adapters).

## Options considered

- **One adapter per provider (chosen):** the best fidelity.
- **One generic CSV importer with column mapping:** less code, lower fidelity, and more user mistakes.
- **Read the providers' command-line tools:** adds dependencies on other tools and their credentials.

## Consequences

- Encrypted exports and `otpauth-migration://` URIs aren't supported in the MLP.

## History

- 2026-12-10: decided as ADR-0012; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0012-import-adapters.md).
- 2026-12-19: moved from ADR-0012 to this topic file (#135).
