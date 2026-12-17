# Hardware credential unlock and the multi-slot envelope

Status: Accepted Date: 2026-12-10 Issue: [#15](https://github.com/vixygrey/briarcrypt/issues/15) Requirements: 12, 2.1, 2.2, 2.4, 1.7 Amends: [ADR 0001](0001-encrypted-vault-format.md) (envelope layout) and [ADR 0002](0002-password-key-wrapping.md) (wrapping layout, key commitment, and associated data).
Amended by [ADR 0015](0015-vault-rekeying.md) (`key_epoch` and DEK rotation).
Amended by [ADR 0020](0020-linux-first.md) (macOS waits, so its backend and checks do too).
Everything else in those ADRs stands.

## Context

The vision promises unlock with a hardware credential such as a YubiKey.
ADR 0002 gave version 1 a single password wrapping slot and said a hardware method needs a decided protocol, extra slots, factor-loss handling, and a format change.
Format version 1 is still open: it freezes at the beta tag (ADR 0005), and no user data exists yet.
Putting multiple slots into version 1 now means hardware unlock never needs a version 2 or a user migration.

Losing a hardware key must not lock the user out, and removing the last unlock method must be refused (Requirement 12.4).

## Options considered

### Protocol

1. **FIDO2/CTAP2 `hmac-secret`.**
   The authenticator returns 32 deterministic bytes for a credential and a salt Briarcrypt supplies.
   Works with many FIDO2 keys, usually with touch and PIN.
   Needs a CTAP2 library and USB HID access.
   The secret reaches host memory, like the master password does.
2. **YubiKey HMAC-SHA1 challenge-response.**
   Simple, but specific to one vendor's OTP slot.
3. **PIV or OpenPGP card keys.**
   Heavier setup and more interface.
4. **Hardware as a second factor combined with the password into one key.**
   The key alone cannot unlock, and losing it loses the vault.

### Format

A. Keep the single-slot envelope, and add version 2 plus a migration later.
B. Define a slot list in version 1 now. _(chosen)_

## Decision

Use protocol 1 as an additional wrapping slot, and format B.

### Envelope (version 1, replaces the ADR 0001 table)

Fixed-width little-endian integers, in this exact order:

| Field                     |            Size | Purpose                                             |
| ------------------------- | --------------: | --------------------------------------------------- |
| Magic `RUSKEY\0`          |         7 bytes | File identification                                 |
| Format version            |   2 bytes (`1`) | Parsing and migration boundary                      |
| Vault ID                  |        16 bytes | Random identifier                                   |
| Key epoch (`key_epoch`)   | 4 bytes (`>=1`) | Unsigned 32-bit DEK generation counter ([ADR 0015](0015-vault-rekeying.md)) |
| Slot count                | 1 byte (1 to 8) | Number of wrapping slots                            |
| Slots                     |        variable | Each is: type (1 byte), body length (2 bytes), body |
| Payload nonce             |        24 bytes | Independent random XChaCha20-Poly1305 nonce         |
| Payload ciphertext length |         8 bytes | Including the 16-byte tag                           |
| Payload ciphertext        | declared length | Encrypted JSON snapshot and tag                     |

Rules:

- `key_epoch` is `1` at vault creation, increases by 1 on each `rekey` ([ADR 0015](0015-vault-rekeying.md)), and is never `0`.
- Exactly one password slot (type 1), and it is slot index 0.
  Following slot 0, the list may contain zero to seven additional slots of type 2 (hardware slot, in enrollment order) and at most one reserved type 3 slot (post-MLP offline recovery key, 120-byte body, specified in [ADR 0017](0017-offline-recovery-key.md)), up to 8 slots in total.
  Any other count, order, duplicate type 1 or type 3, or unknown type is a format error.
- The whole header before the payload ciphertext (everything through the payload length) must be at most 16 KiB, and is bounded before allocation, as in ADR 0001.
- Every byte of the header through the payload ciphertext length is associated data of the payload, with the prefix `ruskey-vault-v1` (unchanged from ADR 0002).
  A tampered slot that is never used still fails authentication.

**Password slot (type 1, body exactly 132 bytes):** Argon2id salt (16), memory KiB (4), iterations (4), lanes (4), key commitment (32), wrap nonce (24), wrapped DEK (48).
Key derivation, NFC password normalization, parameter bounds, HKDF key-commitment and wrapping-key derivation, and XChaCha20-Poly1305 wrapping are as in ADR 0002.

**Hardware slot (type 2, body 139 bytes plus the credential ID length):** flags (1; bit 0 means user verification required), credential ID length (2), credential ID (1 to 1,024 bytes), hmac-secret salt (32), key commitment (32), wrap nonce (24), wrapped DEK (48).

**Wrap associated data (every slot):** ASCII `ruskey-wrap-v1`, format version, vault ID, `key_epoch`, slot type, and all slot body bytes that precede the wrap nonce (including the 32-byte key commitment).

**Hardware key-encryption key and commitment:** From the 32-byte FIDO2 `hmac-secret` output, derive two 32-byte values using HKDF-SHA256 with the 32-byte `hmac-secret` salt as the HKDF salt: a 32-byte wrapping key (`info = "ruskey-fido2-wrap-v1" || vault_id || key_epoch || credential_id`) and a 32-byte key commitment (`info = "ruskey-fido2-commit-v1" || vault_id || key_epoch || credential_id`).
The commitment is verified in constant time before unwrapping the DEK with XChaCha20-Poly1305 under a fresh nonce.
Adding HKDF is a dependency that handles key material and is subject to ADR 0004's rule.

### Behavior

- All slots wrap the same DEK.
  The payload encryption is unchanged.
- **Enrollment** requires a successful unlock and device touch, plus PIN where the device or the flag requires user verification.
  Briarcrypt creates a non-resident credential, draws a random 32-byte salt, obtains the hmac-secret output, wraps the DEK, adds the slot, and publishes through ADR 0003 with a fresh payload nonce.
  Enrolling never changes the DEK.
- **Unlock** by hardware finds the matching slot, asks the device for the hmac-secret, derives the key, and unwraps the DEK.
  Any failure after the slot is chosen returns the same `UnlockFailure` as other causes.
  A missing device reports that the device is unavailable and offers the password (Requirement 12.6).
- **Removal** deletes one hardware slot.
  The password slot cannot be removed, so the vault always has an unlock method (Requirement 12.4).
  There is no hardware-only vault.
- **Password change (`passwd`)** rewraps only the password slot (new salt, new key commitment, new nonce) and rewrites the payload under a fresh nonce because the header changed.
  Hardware slots and `key_epoch` are untouched.
- **Lost or stolen key:** unlock with the password and remove the lost slot.
  Because removing a slot keeps the same DEK, someone who holds the lost key, its PIN, and any older snapshot (from a backup or Git remote) can recover that DEK and read **past and future** snapshots encrypted under that epoch, or forge snapshots.
  Therefore, whenever a hardware key may have been stolen or exposed alongside any snapshot, run `briarcrypt rekey` ([ADR 0015](0015-vault-rekeying.md)) to generate a fresh DEK, increment `key_epoch`, and re-enroll remaining hardware keys, and rotate secrets stored in the vault.
- **No recovery key in the MLP:** version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) so an opt-in offline recovery key ([ADR 0017](0017-offline-recovery-key.md)) can be added after the beta without a format version 2 migration.
  Nothing in the MLP writes a type 3 slot.
- **Slot limits:** at most 8 slots in total.
- Slot types beyond 1, 2, and reserved type 3 need a new ADR before the beta tag, or a new format version after it.

### Confirmation by prototype (task 8.1, [#31](https://github.com/vixygrey/briarcrypt/issues/31))

The slot structure and the password slot are fixed now so the envelope codec can be written.
Details of type 2 that depend on real devices are provisional and are confirmed by a prototype before task 8.2: the relying-party ID string, the credential type and user-verification handling, the maximum credential ID size, and the choice of CTAP library (`ctap-hid-fido2` is the first candidate and is subject to ADR 0004's dependency rules).
If the prototype changes any of these, amend this ADR in a pull request before the beta tag.
Only the type 2 body may change.
The slot list, the password slot, and the rules above do not depend on the prototype.

## Consequences

The envelope codec and golden vectors are written for the slot list from the start, so there is no later migration for hardware unlock.
The header is variable length, so the decoder bounds and walks it with care and is fuzzed.
Hardware unlock puts the key vendor's properties and PIN policy inside Briarcrypt's trust, which the threat model records.
The hmac-secret output exists in host memory while unlocking.

## Verification

- Property 2 (envelope round trip) and Property 4 (structural rejection) cover slot counts, ordering, and length bounds.
- Property 3 (authenticated header) includes tampering with an unused hardware slot.
- Property 22: the password slot is never removable and the DEK never changes through enrollment and removal.
- An emulator-based integration test in CI for enroll, unlock, and removal.
- A manual checklist with at least one physical YubiKey on Linux and macOS.
