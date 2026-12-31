---
status: partly-built
decisions: [encrypted-vault-format, password-key-wrapping, atomic-vault-updates, record-schema, crate-structure-and-dependencies, hardware-unlock, vault-rekeying]
specs: [format, persistence, records, unlock, hardware, hygiene, manage]
---

# Vault service and core

## Components and Interfaces

The signatures below are design-level Rust and show shape, not final code.

### Module layout ([crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md))

```text
crates/
  briarcrypt-core/src/
    lib.rs
    error.rs            # VaultError and its categories
    secret.rs           # Secret<T>, redacting Debug/Display, zeroize
    fsx.rs              # Filesystem trait and the real and fault-injecting impls
    vault/
      envelope.rs       # encode/decode of the v1 envelope
      crypto.rs         # KdfPolicy, key wrap, AEAD, RNG trait
      store.rs          # lock, backup, atomic publish, recovery
      service.rs        # Vault_Service: create, unlock, apply, change_password
    model/
      record.rs         # Secret_Record, kinds, validation
      snapshot.rs       # Snapshot JSON (de)serialization
    generator.rs
    otp.rs
    passkey.rs
    clipboard.rs        # ClipboardBackend trait, Clipboard_Service
    import/             # one module per provider
    sync/
    config.rs
  briarcrypt/src/
    main.rs
    cli/
    tui/
```

### Dependencies

The libraries each concern uses, and the rules for adding one ([crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)):

- Cryptography: use maintained RustCrypto crates for Argon2id and XChaCha20-Poly1305, `getrandom` or the `rand` OS-RNG for randomness, and `zeroize` for erasure.
  Confirm current versions, maintenance status, and audit history when adding each crate, and record them in the pull request.
- Serialization: `serde` and `serde_json`, with strict parsing (`deny_unknown_fields`).
- CLI: `clap` with derive, plus completion and man page generation.
- TUI: `ratatui` with `crossterm`.
- Testing: `proptest`, `assert_cmd`, `tempfile`, `criterion`, and `cargo-fuzz`.
- Each new dependency that touches key material, authentication, or parsing of untrusted input needs a line in the pull request naming why it is needed and what was considered.
  CI runs `cargo deny` with a checked-in `deny.toml` and fails on known advisories, disallowed licenses, banned crates, and yanked versions.
  Duplicate-version findings are warnings.
- `briarcrypt-core` uses `#![forbid(unsafe_code)]` with no exceptions.
  Platform hardening that may need `unsafe` (for example disabling core dumps, HYGIENE-5) lives in one module of the `briarcrypt` binary crate, which uses `#![deny(unsafe_code)]` and allows it only in that module, each block with a justification comment.
  Prefer a safe wrapper crate when one is maintained.
- Briarcrypt validates Argon2id parameters against the bounds in the [vault format](../formats/vault.md#password-slot-key-derivation) before calling the library, so an untrusted file cannot request unbounded work whatever the library accepts.
- Commit `Cargo.lock`.
  CI uses `--locked`.

### Vault_Service

```rust
pub struct VaultService<F: Filesystem, R: CryptoRng> { /* dir, fs, rng, KdfPolicy */ }

impl VaultService {
    pub fn create(&self, dir: &Path, password: &Secret<String>) -> Result<(), VaultError>;
    pub fn unlock(&self, dir: &Path, password: &Secret<String>) -> Result<UnlockedVault, VaultError>;
    pub fn apply(&mut self, dir: &Path, password: &Secret<String>, change: Change, now: RecordTimestamp) -> Result<ChangeResult, VaultError>;
    pub fn recover_from_backup(&self, dir: &Path, password: &Secret<String>) -> Result<RecoveryReport, VaultError>;
}

impl UnlockedVault {
    pub fn records(&self) -> &[SecretRecord];
    pub fn resolve(&self, selector: &str) -> Result<&SecretRecord, VaultError>;   // exact ID, >=4-char hex prefix, or case-insensitive name
    pub fn change_password(&mut self, new: &Secret<String>, kdf: Option<KdfParams>) -> Result<(), VaultError>;   // rewraps the password slot only
    pub fn rekey(&mut self, current: &Secret<String>, new: &Secret<String>, kdf: Option<KdfParams>) -> Result<(), VaultError>;   // new DEK, key_epoch + 1, drops hardware slots
    pub fn enroll_hardware(&mut self, device: &dyn HardwareToken) -> Result<SlotId, VaultError>;
    pub fn remove_hardware(&mut self, slot: SlotId) -> Result<(), VaultError>;   // never the password slot
    pub fn search(&self, query: &str) -> Vec<&SecretRecord>;
}
```

`apply` accepts add, edit, or delete.
The store acquires the lock, authenticates the latest Snapshot, and checks the caller's record version before replacing or deleting a record.
The version covers its modification time and serialized contents, so edits in the same second still conflict if the record changed.
Password and token history keeps the most recent 20 values.
If the local clock moves backward, a new history entry uses at least the newest existing history timestamp to preserve list ordering.
The read-only `UnlockedVault` holds the authenticated Snapshot, not the DEK.
Import batches and HOTP counter updates use the same publication path when added.
In-memory search matches a query by case-insensitive substring comparison after Unicode NFC normalization across `name`, `tags`, `description`, `notes`, custom field `name`s (never secret values), `login.username`, `login.urls`, `api_key.service`, `otp.issuer`, `otp.account`, `passkey.rp_id`, `passkey.display_name`, and `ssh_key.fingerprint`.

#### Hardware slots

- All slots wrap the same DEK.
  The payload encryption is unchanged.
- **Enrollment** requires a successful unlock and device touch, plus PIN where the device or the flag requires user verification.
  Briarcrypt creates a non-resident credential, draws a random 32-byte salt, obtains the hmac-secret output, wraps the DEK, adds the slot, and publishes through the [publication sequence](architecture.md#publication-sequence-every-change) with a fresh payload nonce.
  Enrolling never changes the DEK.
- **Unlock** by hardware finds the matching slot, asks the device for the hmac-secret, derives the key, and unwraps the DEK.
  Any failure after the slot is chosen returns the same `UnlockFailure` as other causes.
  A missing device reports that the device is unavailable and offers the password (HW-6).
- **Removal** deletes one hardware slot.
  The password slot cannot be removed, so the vault always has an unlock method (HW-4).
  There is no hardware-only vault.
- **Password change (`passwd`)** rewraps only the password slot (new salt, new key commitment, new nonce) and rewrites the payload under a fresh nonce because the header changed.
  Hardware slots and `key_epoch` are untouched.
- **Lost or stolen key:** unlock with the password and remove the lost slot.
  Because removing a slot keeps the same DEK, someone who holds the lost key, its PIN, and any older snapshot (from a backup or Git remote) can recover that DEK and read **past and future** snapshots encrypted under that epoch, or forge snapshots.
  Therefore, whenever a hardware key may have been stolen or exposed alongside any snapshot, run `briarcrypt rekey` to generate a fresh DEK, increment `key_epoch`, and re-enroll remaining hardware keys, and rotate secrets stored in the vault.
- **No recovery key in the MLP:** version 1 reserves slot type 3 (120-byte body: 16-byte salt, 32-byte HKDF key commitment, 24-byte wrap nonce, 48-byte wrapped DEK) so an opt-in offline recovery key ([vault format](../formats/vault.md#recovery-slot-type-3-reserved)) can be added after the beta without a format version 2 migration.
  Nothing in the MLP writes a type 3 slot.
- **Slot limits:** at most 8 slots in total.
- Slot types beyond 1, 2, and reserved type 3 need a decision record before the beta tag, or a new format version after it.

#### Confirmation by prototype ([#31](https://github.com/vixygrey/briarcrypt/issues/31))

The slot structure and the password slot are fixed now so the envelope codec can be written.
Details of type 2 that depend on real devices are provisional and are confirmed by a prototype before [#15](https://github.com/vixygrey/briarcrypt/issues/15): the relying-party ID string, the credential type and user-verification handling, the maximum credential ID size, and the choice of CTAP library (`ctap-hid-fido2` is the first candidate and is subject to the [dependency rules](../decisions/crate-structure-and-dependencies.md)).
If the prototype changes any of these, update the [vault format](../formats/vault.md) and [hardware-unlock](../decisions/hardware-unlock.md) in a pull request before the beta tag.
Only the type 2 body may change.
The slot list, the password slot, and the rules above do not depend on the prototype.

#### Rekey

`rekey` performs a full DEK rotation:

1. Requires authenticating with the current Master_Password (even when hardware unlock or the post-MLP unlock agent is active) and reads a new Master_Password (evaluating strength and optional KDF cost overrides as [password-key-wrapping](../decisions/password-key-wrapping.md) sets).
2. Generates a fresh 32-byte DEK from the operating system's cryptographic RNG.
3. Increments `key_epoch` by 1 (failing if `u32::MAX` would overflow) and increments the snapshot's `revision` by 1.
4. Derives a new password slot (fresh 16-byte salt, fresh 24-byte wrap nonce, new 32-byte key commitment) wrapping the new DEK, and removes all hardware wrapping slots (and any post-MLP recovery slot) so no old slot can unwrap the old or new key.
5. Re-encrypts the snapshot under the new DEK with a fresh 24-byte payload nonce and publishes atomically.
6. After the new `vault.rsk` is durably published, overwrites `vault.rsk.bak` with an encrypted copy of the new epoch through the same atomic temporary-file path so the local backup no longer holds a snapshot encrypted under the retired DEK.
7. Warns the user to rotate secret values that were present in earlier epochs, re-enroll hardware credentials, and purge or replace Git remote history if an old snapshot was exposed.

### Filesystem trait

All writes go through a `Filesystem` trait with `open_exclusive`, `write`, `sync_file`, `rename`, `rename_noreplace`, `sync_dir`, and `lock`.
The real implementation uses the operating system.
The test implementation records every call and can fail or "crash" after any call.
This is what makes STORE-1 to STORE-15 testable, including the property tests for STORE-8 and STORE-15.

### Crypto and the KDF policy

`KdfPolicy` carries the Argon2id minimums, maximums, and creation defaults from [password-key-wrapping](../decisions/password-key-wrapping.md): 65,536 KiB, 3 iterations, 1 lane at creation, with bounds up to 1,048,576 KiB, 10 iterations, 4 lanes.
Production code uses a constant policy.
Tests may construct a cheaper policy only behind a `test-kdf` feature that the release build rejects.
A separate set of tests runs at full production cost so that the real bounds stay exercised.

The `CryptoRng` trait wraps the operating system RNG.
Tests inject a seeded RNG to get reproducible vectors, and one test asserts that the production type is backed by the OS RNG (UNLOCK-2 and GEN-1 cannot be tested by observation).

### Envelope codec

`envelope::decode(bytes) -> Result<Envelope, FormatError>` validates in this order: total size bound, magic, version, `key_epoch >= 1`, header size bound, slot count, slot order and types, slot body lengths (132 bytes for password slots, 139 + credential ID length for hardware slots), Argon2id bounds on the password slot, declared payload length against remaining bytes, and no trailing bytes.
It returns before any allocation sized by an untrusted field and before any key derivation.
`envelope::encode` writes the exact layout of [hardware-unlock](../decisions/hardware-unlock.md).
FORMAT-1's property test checks that `decode(encode(e)) == e`.

### Record model and snapshot

See [Data models](#data-models).
Validation (`SecretRecord::validate`) enforces non-empty names, field length limits, and valid expiration times.
It runs before every publication so an invalid record never reaches disk.

## Data Models

The snapshot, its record fields by kind, the vault directory, and the envelope are specified in the [vault format](../formats/vault.md).

### Error model

```rust
pub enum VaultError {
    UnlockFailure,                      // wrong password, bad wrap, bad payload tag (one value)
    Format(FormatError),                // structural problems found before any key derivation
    UnsupportedVersion(u16),
    NotFound,
    Validation(ValidationError),
    SizeLimit,
    Lock,                               // contention
    Conflict(ConflictInfo),
    Io(IoErrorKind),                    // includes uncertain sync results
    Platform(MissingPrimitive),
}
```

No variant carries secret data, and none formats one.
`UnlockFailure` has no payload so callers cannot tell its causes apart.

## Error Handling

| Situation                                                  | Behavior                                     | Requirements  |
| ---------------------------------------------------------- | -------------------------------------------- | ------------- |
| Wrong password, bad wrap, bad payload tag                  | `UnlockFailure`, no detail                   | UNLOCK-5           |
| Truncated, trailing, bad version, bad length, bad KDF cost | `Format` or `UnsupportedVersion`, before KDF | FORMAT-2, FORMAT-3, FORMAT-8 |
| Existing vault on create                                   | Refuse, file unchanged                       | UNLOCK-3           |
| Lock held by another writer                                | `Lock`, nothing modified                     | STORE-4           |
| Failed or uncertain fsync, write, close, rename            | `Io`, never report saved                     | STORE-8           |
| Failure before rename                                      | Old file intact                              | STORE-7           |
| Active file invalid                                        | Offer backup recovery after authentication   | STORE-10          |
| Both generations invalid                                   | Report, no reset                             | STORE-12          |
| Invalid record                                             | `Validation`, vault unchanged                | RECORD-4           |
| Snapshot would exceed 64 MiB                               | `SizeLimit`, vault unchanged                 | FORMAT-7           |
| Missing platform primitive                                 | `Platform`, name the primitive, no fallback  | BUILD-9          |
| Clipboard unavailable                                      | Error, never print the secret                | CLIP-6           |
| Bad import                                                 | Reject whole import, vault unchanged         | IMPORT-4          |
| Remote fails authentication                                | Reject, local unchanged                      | SYNC-7          |
| Conflict                                                   | Return both sides, no winner                 | SYNC-5          |

Error text goes through a single renderer that takes only the error variant, never a record or password, so it cannot contain a secret (CLI-6).

## Secret handling in memory

Passwords, keys, and decrypted values live in `Secret<T>`, a wrapper that zeroizes on drop, redacts `Debug` and `Display`, and exposes the value only through an explicit `expose()` call.
`expose()` call sites are listed by a CI grep so reviews can focus on them.
Comparisons of tags and secrets use a constant-time function.
Core dumps are disabled at startup where the platform allows it.
Rust cannot guarantee that every copy is erased (for example terminal buffers, swap, or reallocated `String`s), so these steps reduce exposure and the threat model says so.
