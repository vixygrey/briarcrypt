---
spec: otp
type: functional
sources: [RFC 4226, RFC 6238]
paths: [crates/briarcrypt-core/src/otp.rs]
anchored: false
---

# One-time passwords

Requirements for storing one-time-password seeds and computing HOTP and TOTP codes, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user stores one-time-password seeds in the vault and generates codes from them.
This lets Briarcrypt replace a separate authenticator app.

## Requirements

- **OTP-1:** The OTP engine MUST store the seed, algorithm, digit count, and period or counter of an OTP credential inside the encrypted snapshot, either as a standalone `otp` record or embedded on a `login` record.
  Test: `golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes`, `rejects_invalid_common_fields_and_nested_payloads`
  Type: security
  Source: OWASP ASVS 5.0, NIST SP 800-63B-4
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-2:** When a user requests a TOTP code, the OTP engine MUST compute it as RFC 6238 specifies and produce the published test vectors for SHA-1, SHA-256, and SHA-512.
  Test: `otp::tests::totp_matches_rfc_6238_vectors_for_sha1_sha256_and_sha512`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-3:** When a user requests an HOTP code, the OTP engine MUST compute it as RFC 4226 specifies and produce the published test vectors.
  Test: `otp::tests::hotp_matches_rfc_4226_vectors`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-4:** When the OTP engine generates an HOTP code, the OTP engine MUST persist the incremented counter before the OTP engine returns the code.
  Test: `otp::tests::hotp_publishes_the_incremented_counter_before_returning_a_code`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-5:** When a user adds an `otpauth://` URI, the OTP engine MUST parse and validate it into an OTP credential.
  Test: `otp::tests::parses_and_validates_otpauth_uris`
  Source: the maintainer
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-6:** If an `otpauth://` URI or Base32 seed is malformed, the OTP engine MUST reject it with an error that does not contain the seed.
  Test: `otp::tests::malformed_uris_and_seeds_are_rejected_without_the_seed`
  Type: security
  Source: OWASP ASVS 5.0
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-7:** When a frontend displays a TOTP code, the frontend MUST show the seconds remaining in the current time step, `period - (t mod period)` for Unix time `t` in whole seconds, from 1 to the period.
  Example: with a period of 30, `t = 60` shows 30 and `t = 89` shows 1.
  Test: `otp_shows_the_remaining_seconds_in_the_step`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-8:** When the current time crosses a time-step boundary, the OTP engine MUST return the code for the new step.
  Test: `otp::tests::totp_returns_the_new_code_after_a_step_boundary`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-9:** While a `login` record carries an embedded OTP credential, the OTP engine and the frontends MUST apply every requirement of this area to that embedded credential.
  Test: `otp::tests::embedded_login_credentials_follow_every_otp_rule`
  Why: [otp-support](../decisions/otp-support.md)
- **OTP-10:** When the OTP engine serializes an OTP credential as an `otpauth://` URI, the OTP engine MUST write every parameter into the URI, so that OTP-5 parses it back into a credential with the same seed, algorithm, digit count, period or counter, issuer, and account.
  Test: `otp::tests::serialized_otpauth_uris_parse_back_into_the_same_credential`
  Source: the maintainer
  Why: [otp-support](../decisions/otp-support.md)

## Non-goals

- Proprietary variants such as Steam Guard.
- Scanning QR codes; a user supplies the URI.
- Parsing `otpauth-migration://` exports from authenticator apps.
- Correcting clock skew; the engine takes the time as an input.

## Related decisions

- [One-time password support](../decisions/otp-support.md)
- [Snapshot and record schema](../decisions/record-schema.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: OTP-4, OTP-7, and OTP-9 open in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/otp.md).
- 2026-12-22: OTP-7 bounds the remaining seconds, and OTP-10 added, from the testing design's correctness properties, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/otp.md).
