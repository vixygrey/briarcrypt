---
status: accepted
date: 2026-12-10
area: crypto
scope: repo
---

# Password key wrapping

A random data-encryption key encrypts each vault, and the master password wraps it through Argon2id, HKDF key commitment, and XChaCha20-Poly1305, rather than deriving the vault key from the password directly. Changing the password rewraps one key without touching the data. The cost is that an old password and an old snapshot expose that key until a rekey.

## Decision

- A random 32-byte DEK encrypts the snapshot under a fresh 24-byte nonce on every rewrite.
- The password is NFC-normalized, bounded, and stretched with Argon2id within fixed cost bounds; HKDF-SHA256 derives a wrapping key and a key commitment checked in constant time before decryption.
- Every unlock failure looks the same; no password, key, or plaintext is logged or persisted, and keys live in zeroizing containers where feasible.
- Only maintained implementations of these primitives, and the OS RNG, are used.
- At creation, `passwd`, and `rekey`, a password scoring below 3 of 4 in an offline estimate, such as `zxcvbn`, needs confirmation, or `--allow-weak-password` when not interactive.
- There is no passwordless reset: the password slot can't be removed.
- The exact parameters, bounds, and `info` strings are in [vault-format.md](../vault-format.md#password-slot-key-derivation).

## Options considered

- **Wrapped random DEK, Argon2id, XChaCha20-Poly1305 (chosen):** resists offline guessing and nonce reuse without a durable counter.
- **PBKDF2 or a fast hash:** cheaper to guess offline.
- **AES-GCM with random 96-bit nonces:** more risk of nonce reuse.

## Consequences

- This isn't a FIPS-validated design, and a deliberately slow unlock doesn't make a weak password safe.
- After a suspected compromise, `rekey` ([vault-rekeying](vault-rekeying.md)) replaces the DEK.

## History

- 2026-12-10: decided as ADR-0002; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0002-password-key-wrapping.md).
- 2026-12-10: amended by ADR-0010, now [Hardware credential unlock](hardware-unlock.md).
- 2026-12-10: amended by ADR-0015, now [Vault rekeying](vault-rekeying.md).
- 2026-12-19: moved from ADR-0002 to this topic file (#135).
