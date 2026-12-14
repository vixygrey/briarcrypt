# Password key wrapping and authenticated encryption

Status: Accepted Date: 2026-12-10 Issue: [#9](https://github.com/vixygrey/briarcrypt/issues/9) Requirements: 1, 2 Amended by: [ADR 0010](0010-hardware-unlock.md) (multi-slot layout in version 1) and [ADR 0015](0015-vault-rekeying.md) (explicit DEK rekeying).

## Decision

Generate a fresh 32-byte data-encryption key (DEK) per vault using the operating system's cryptographic RNG.
It encrypts the snapshot using XChaCha20-Poly1305 with an independently generated 24-byte random nonce for each complete rewrite.
Never reuse a nonce with a given key; 192-bit random nonces make collision unlikely for this snapshot design.
Do not invent cryptographic primitives: use maintained implementations of Argon2id and XChaCha20-Poly1305, their provided authenticated-decryption APIs, and a trusted OS RNG.

For v1 password unlock, normalize the master password string to Unicode Normalization Form C (NFC) before key derivation and reject any password containing a NUL byte (`\0`), so that canonically equivalent characters entered on Linux and macOS produce identical UTF-8 byte sequences.
Derive a 32-byte raw key from the NFC-normalized UTF-8 bytes, a fresh random 16-byte salt, and Argon2id version 0x13.
Initial creation uses memory cost 65,536 KiB, 3 iterations, and 1 lane; implementations must reject stored costs below these minimums, above 1,048,576 KiB / 10 iterations / 4 lanes, or invalid Argon2 combinations before deriving.
These bounds prevent an untrusted file from requesting unbounded work; do not silently reduce recorded parameters.
Users may raise a vault's Argon2id parameters within these bounds during `passwd` or `rekey`.
At vault creation, password change, and rekey, evaluate password strength offline (for example with `zxcvbn`) and warn when the score is below 3 of 4, requiring confirmation interactively or `--allow-weak-password` non-interactively.

Master passwords must be at most 4,096 UTF-8 bytes both as entered and after NFC normalization ([#67](https://github.com/vixygrey/briarcrypt/issues/67)).
The core rejects oversized input before password strength estimation or Argon2id.
The first limit bounds normalization work; the second bounds the normalized password passed to cryptographic code.
This does not change the vault format, but development vaults created with longer passwords by earlier builds must be opened and have their passwords changed using an earlier build.

Because XChaCha20-Poly1305 is not key-committing on its own, derive two independent 32-byte keys from the Argon2id output using HKDF-SHA256 with the 16-byte Argon2id salt as the HKDF salt:

- A 32-byte slot wrapping key (`info = "ruskey-slot-wrap-v1" || vault_id || key_epoch || slot_type`).
- A 32-byte slot key commitment (`info = "ruskey-slot-commit-v1" || vault_id || key_epoch || slot_type`), stored in the slot body and verified in constant time before calling AEAD decryption.
  This prevents partitioning-oracle attacks in which one crafted file decrypts under multiple candidate passwords.

Wrap the DEK with XChaCha20-Poly1305 under the slot wrapping key, using a fresh 24-byte nonce.
Its associated data is defined by [ADR 0010](0010-hardware-unlock.md): ASCII `ruskey-wrap-v1`, format version, vault ID, `key_epoch`, slot type, and all slot body bytes that precede the wrap nonce (including the salt, Argon2id parameters, and 32-byte key commitment).
The encrypted snapshot's associated data is ASCII `ruskey-vault-v1` followed by every envelope byte through the payload ciphertext length.
Authentication must succeed before parsing plaintext JSON or exposing secrets.
Use one indistinguishable unlock failure for wrong passwords, key-commitment mismatches, corrupted wrapping metadata, and ciphertext authentication failure; never log passwords, derived keys, or decrypted content.

The random DEK is never stored in plaintext; its authenticated wrapper is persisted.
The password and KEK are never persisted.
Keep transient keys and plaintext in memory only while needed and use zeroizing containers where feasible; Rust memory safety alone does not guarantee erasure of copies, swap, crash dumps, or terminal buffers.
A dedicated password verifier is unnecessary because the authenticated wrapped key proves unlock success.

## Rotation, recovery, and compatibility

Master password change (`briarcrypt passwd`) requires successful unlock with the old method.
Derive a new slot wrapping key and key commitment from a new salt (and any requested KDF parameter upgrade within bounds), wrap the _same_ DEK with a fresh wrap nonce, and reencrypt the snapshot with a fresh payload nonce because its authenticated header changed.
Publish atomically under ADR 0003.
Because `passwd` keeps the same DEK, someone who holds both an old password and an old snapshot can recover that DEK, read past **and future** snapshots encrypted under that DEK, and forge snapshots until the vault is rekeyed.
When compromise of an old password, hardware key, or snapshot is suspected, use `briarcrypt rekey` ([ADR 0015](0015-vault-rekeying.md)) to generate a fresh DEK, increment `key_epoch`, and drop existing hardware slots, and rotate affected secrets at their relying services.

> **Amendment notice ([ADR 0010](0010-hardware-unlock.md)):** The single-slot limitation and version-migration note in the paragraph below are superseded by ADR 0010, which defines the multi-slot envelope in format version 1 before the beta freeze.

Originally, v1 was scoped to a single password-based wrapping slot pending issue #15.
[ADR 0010](0010-hardware-unlock.md) settles the FIDO2 `hmac-secret` protocol and multi-slot layout inside format version 1.
There is no passwordless recovery or reset: the password slot cannot be removed, and losing the master password (when no enrolled hardware credential is available) loses access to the v1 vault.
Never store an unencrypted recovery key or imply that a Git remote can recover it.

## Tradeoffs and threat model

We choose Argon2id over fast hashes or PBKDF2 for resistance to offline guessing and XChaCha20-Poly1305 over AES-GCM with random 96-bit nonces to reduce accidental nonce-reuse risk without maintaining a durable counter.
This is not a FIPS-validated design.
The KDF deliberately makes unlock slower than routine operations; it does not make weak passwords safe.
Authenticated encryption detects tampering but cannot distinguish a valid old snapshot replayed by an adversary.
A compromised host, memory dump, keylogger, or untrusted client after unlock remains out of scope.
