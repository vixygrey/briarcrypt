# Password key wrapping and authenticated encryption

Status: Accepted for issue #9. Amended by [ADR 0010](0010-hardware-unlock.md), which replaces the single wrapping slot with a slot list in version 1 and defines the slot associated data; password key derivation and bounds stand. This decision specifies v1 password unlock for [ADR 0001](0001-encrypted-vault-format.md); hardware unlock requires a separate decision in issue #15 before changing the format.

## Decision

Generate a fresh 32-byte data-encryption key (DEK) per vault using the operating system's cryptographic RNG. It encrypts the snapshot using XChaCha20-Poly1305 with an independently generated 24-byte random nonce for each complete rewrite. Never reuse a nonce with a given key; 192-bit random nonces make collision unlikely for this snapshot design. Do not invent cryptographic primitives: use maintained implementations of Argon2id and XChaCha20-Poly1305, their provided authenticated-decryption APIs, and a trusted OS RNG.

For v1 password unlock, derive a 32-byte key-encryption key (KEK) from the exact UTF-8 bytes entered as the master password, a fresh random 16-byte salt, and Argon2id version 0x13. Initial creation uses memory cost 65,536 KiB, 3 iterations, and 1 lane; implementations must reject stored costs below these minimums, above 1,048,576 KiB / 10 iterations / 4 lanes, or invalid Argon2 combinations before deriving. These bounds prevent an untrusted file from requesting unbounded work; do not silently reduce recorded parameters. A future change to defaults or accepted bounds requires a new compatibility decision.

Wrap the DEK with XChaCha20-Poly1305 under the KEK, using a fresh 24-byte nonce. Its associated data is the exact concatenation of ASCII `ruskey-wrap-v1`, format version, vault ID, salt, and all three Argon2id parameters in ADR 0001's binary encoding. The encrypted snapshot's associated data is ASCII `ruskey-vault-v1` followed by every envelope byte through the payload ciphertext length. Authentication must succeed before parsing plaintext JSON or exposing secrets. Use one indistinguishable unlock failure for wrong passwords, corrupted wrapping metadata, and ciphertext authentication failure; never log passwords, derived keys, or decrypted content.

The random DEK is never stored in plaintext; its authenticated wrapper is persisted. The password and KEK are never persisted. Keep transient keys and plaintext in memory only while needed and use zeroizing containers where feasible; Rust memory safety alone does not guarantee erasure of copies, swap, crash dumps, or terminal buffers. A dedicated password verifier is unnecessary because the authenticated wrapped key proves unlock success.

## Rotation, recovery, and compatibility

Master password change requires successful unlock with the old method. Derive a new KEK with a new salt, wrap the _same_ DEK with a fresh wrap nonce, and reencrypt the snapshot with a fresh payload nonce because its authenticated header changed. Publish atomically under ADR 0003. Changing the password does not erase old encrypted generations, including local backups or Git history: someone with an old password and an old snapshot may still read that old data. Compromise recovery requires replacing affected secrets and considering a new vault and Git history, not just rotating the wrapping password.

V1 contains one password-based wrapping slot. A compatible YubiKey unlock method cannot be specified by a generic hardware prompt alone; issue #15 must decide the actual protocol, additional wrapped-key slots, factor-loss handling, and migration to a new format version before enabling it. Until then, there is no passwordless recovery or reset: losing the master password loses access to the v1 vault. Never store an unencrypted recovery key or imply that a Git remote can recover it.

## Tradeoffs and threat model

We choose Argon2id over fast hashes or PBKDF2 for resistance to offline guessing and XChaCha20-Poly1305 over AES-GCM with random 96-bit nonces to reduce accidental nonce-reuse risk without maintaining a durable counter. This is not a FIPS-validated design. The KDF deliberately makes unlock slower than routine operations; it does not make weak passwords safe. Authenticated encryption detects tampering but cannot distinguish a valid old snapshot replayed by an adversary. A compromised host, memory dump, keylogger, or untrusted client after unlock remains out of scope.
