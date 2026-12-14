# Passkey scope

Status: Accepted Date: 2026-12-10 Issue: [#17](https://github.com/vixygrey/briarcrypt/issues/17) Requirements: 11

## Context

The product description promises passkey management.
A passkey is a FIDO2 credential: a private key bound to a relying party, usually held by a platform authenticator or a hardware key, and used by a browser through WebAuthn.
A terminal tool can store and move passkey data, but acting as an authenticator that browsers talk to needs operating-system or browser integration that a CLI does not provide.

## Options considered

1. **Record management only.**
   Store, list, and delete passkey records that came from an import or export.
   Useful for backup and migration, not for signing in.
2. **Software authenticator over a local bridge** (for example a browser extension and native messaging host).
   A larger product with its own security surface.
3. **Remove passkeys from scope.**
   Cleanest, but breaks the vision.

## Decision

Use option 1 for the MLP, and plan option 2 as post-MLP work.
Requirement 11 already covers the MLP part.

- Briarcrypt stores the fields listed in the design for `passkey` records and never shows private key material.
- A user adds a passkey record from a structured JSON document on a file or standard input (`briarcrypt add --kind passkey --from-json -`), which is validated like any other record (Requirement 11.6).
  Records can also arrive through an import adapter only where a provider's export actually contains the private key; ADR 0012 records what its survey finds.
  Where an export lacks the key, the importer reports the passkey as unsupported.
- Acting as an authenticator (a browser extension and native host, or a virtual device) is planned post-MLP ([#34](https://github.com/vixygrey/briarcrypt/issues/34)) and needs its own ADR, covering the applicable standards and versions (WebAuthn, CTAP2, and any credential exchange format), the platform bridge, and a threat model for a long-lived signing capability.
  Nothing in the MLP schema prevents it: a record already holds the fields a signer needs.
- The README says plainly that Briarcrypt does not sign in with passkeys in the MLP.

## Consequences

The product promise narrows to what can be built and tested.
Users with passkeys in a platform keychain are told the current limits.

## Verification

Example tests for store, list, delete, and rejection of malformed records.
