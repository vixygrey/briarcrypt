# OTP and TOTP support

Status: Accepted Date: 2026-12-10 Issue: [#16](https://github.com/vixygrey/briarcrypt/issues/16) Requirements: 10

## Context

Requirement 10 asks for HOTP (RFC 4226) and TOTP (RFC 6238) with standard test vectors and time-boundary tests.
Authenticator apps share seeds through `otpauth://` URIs, usually in QR codes.
HOTP needs a persisted counter, so a code display is a write.

## Options considered

1. **TOTP only.**
   Smaller.
   Leaves out HOTP tokens that some services still use.
2. **TOTP and HOTP with SHA-1, SHA-256, and SHA-512, 6 to 8 digits.**
   Matches the RFCs and common authenticator apps.
3. **Also support Steam Guard and other proprietary variants.**
   Out of scope.

## Decision

Use option 2.

- Parameters: algorithm `SHA1` (default), `SHA256`, or `SHA512`; digits 6 (default), 7, or 8; period 30 seconds by default, allowed 1 to 300.
- Seeds are Base32 in URIs (case-insensitive, padding optional, spaces ignored) and raw bytes in the record.
  Seeds shorter than 10 bytes are rejected, and shorter than the RFC-recommended 16 bytes produce a warning.
- `otpauth://totp/...` and `otpauth://hotp/...` are accepted.
  Unknown parameters are reported and ignored, never echoed with the seed.
- The engine takes the time as an argument.
  The Frontend supplies the system clock.
  Clock skew is the user's problem and is documented.
- HOTP: increment and publish the counter through `apply` before displaying the code.
  A failed publish shows no code.
- QR code scanning is not in the MLP.
  A user supplies the URI.
- `otpauth-migration://` URIs (authenticator app exports) are not parsed by the OTP engine.
  They are a candidate post-MLP import source noted in [ADR 0012](0012-import-adapters.md).
- The TOTP display shows the code and the remaining seconds in the step.

## Consequences

HOTP display is slower than TOTP display because it publishes.
TOTP needs no write.
Seeds are secrets and follow redaction rules.

## Verification

RFC 4226 and RFC 6238 test vectors as example tests.
Properties 13 and 14.
Fuzz target on URI parsing.
