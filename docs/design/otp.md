---
status: planned
decisions: [otp-support]
areas: [otp]
---

# OTP_Engine

> **Target design, not built:** #16.

HOTP follows RFC 4226 and TOTP follows RFC 6238 with SHA-1, SHA-256, and SHA-512.
TOTP takes the time as an input (`totp(seed, algo, digits, period, unix_time)`) so tests need no clock.
`remaining_seconds(period, unix_time)` returns a value in `1..=period`.
HOTP use goes through `apply(Change::AdvanceHotpCounter)` and the code is returned only after the publication succeeds (OTP-4).
`otpauth://` parsing is a pure function with a matching serializer.

## OTP rules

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
  They are a candidate post-MLP import source noted in [import-adapters](../decisions/import-adapters.md).
- The TOTP display shows the code and the remaining seconds in the step.
