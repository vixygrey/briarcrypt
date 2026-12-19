---
status: accepted
date: 2026-12-10
area: otp
scope: repo
---

# One-time password support

Briarcrypt computes TOTP and HOTP codes as RFC 6238 and RFC 4226 define them, with SHA-1, SHA-256, or SHA-512 and 6 to 8 digits, for standalone `otp` records and logins with an attached seed. This matches common authenticator apps. Proprietary variants such as Steam Guard, QR scanning, and authenticator-app exports are left out of the MLP.

## Decision

- Seeds are imported from `otpauth://` URIs, stored as raw bytes, and seeds under 10 bytes are rejected.
- Unknown URI parameters are reported and ignored, never echoed with the seed.
- The engine takes the time as an argument; clock skew is documented, not corrected.
- An HOTP code is shown only after its advanced counter is published.
- Parameters and display are in [design: OTP_Engine](../design.md#otp_engine).

## Options considered

- **TOTP and HOTP per the RFCs (chosen):** matches the common apps.
- **TOTP only:** smaller, but leaves out HOTP tokens some services still use.
- **Proprietary variants too:** out of scope.

## Consequences

- Users type or paste the `otpauth://` URI themselves.

## History

- 2026-12-10: decided as ADR-0009; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0009-otp-support.md).
- 2026-12-19: moved from ADR-0009 to this topic file (#135).
