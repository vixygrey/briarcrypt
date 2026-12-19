---
status: accepted
date: 2026-12-10
area: passkeys
scope: repo
---

# Passkey scope

In the MLP, Briarcrypt stores, lists, and deletes passkey records for backup and migration, and doesn't sign in with them. Acting as an authenticator is a larger product with its own security surface, planned after the MLP. The cost is that users with passkeys in a platform keychain get record management only, and the README says so.

## Decision

- Private key material is never shown, and no accessor returns it to a frontend.
- Records arrive from a JSON document, or from an import only where the export holds the private key.
- An authenticator needs its own decision record first, covering the standards, the platform bridge, and a threat model for a long-lived signing capability ([#34](https://github.com/vixygrey/briarcrypt/issues/34)).
- The schema already holds the fields a signer needs.
- The details are in [design: Passkey_Manager](../design.md#passkey_manager).

## Options considered

- **Record management only, an authenticator later (chosen):** a promise that can be built and tested now.
- **A software authenticator over a local bridge now:** a larger product with its own surface.
- **Remove passkeys from scope:** breaks the vision.

## Consequences

- The product promise narrows to what the MLP can test.

## History

- 2026-12-10: decided as ADR-0011; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0011-passkey-scope.md).
- 2026-12-19: moved from ADR-0011 to this topic file (#135).
