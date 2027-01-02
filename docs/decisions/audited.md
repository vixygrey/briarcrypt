---
status: accepted
area: process
scope: repo
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0, NIST SP 800-63B-4, RFC 4226, RFC 6238, W3C WebAuthn Level 3, KDBX 4.x]
adopted: 2027-01-02
---

# Audited

Briarcrypt follows Muniment's audited profile, because a password manager earns trust through an independent security audit and the EU names password managers important products, rather than leaving that proof to be rebuilt when the first audit comes.
The cost is the threat model, documents, checks, and release evidence the profile switches on.

## Decision

- Briarcrypt follows Muniment's [audited profile](https://github.com/vixygrey/muniment/blob/main/docs/decisions/audited-profile.md).
- A security firm with no ties to its development audits it before its first release not marked pre-release.
- If Briarcrypt is made available on the EU market in the course of a commercial activity, it takes the Cyber Resilience Act's conformity assessment for Annex III, class I, products.
- Both answer to:
  - the EU Cyber Resilience Act, Regulation (EU) 2024/2847, whose essential requirements Briarcrypt is built to meet whether or not it is ever sold;
  - OWASP ASVS 5.0, chapters V11 Cryptography and V14 Data Protection;
  - NIST SP 800-63B-4, for passwords and one-time codes;
  - RFC 4226 and RFC 6238, for HOTP and TOTP;
  - W3C WebAuthn Level 3, for passkeys;
  - KDBX 4.x, as KeePass documents it, for import and export.

## Options considered

- **The audited profile (chosen):** its threat model and its users both need a security claim someone outside can check.
- **No profile:** the proof would be rebuilt when the first audit comes.

## Consequences

- Briarcrypt has no tagged release before `adopted`, so no evidence is owed for any past release.

## History

- 2027-01-02: first recorded (#143).
