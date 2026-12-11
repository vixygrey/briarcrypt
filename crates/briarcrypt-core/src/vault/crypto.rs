use argon2::{Algorithm, Argon2, Block, Params, Version};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, aead::AeadInPlace};
use hkdf::Hkdf;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use zeroize::Zeroizing;

use super::envelope::{Decoded, PASSWORD, PasswordSlot, TAG_LEN, VERSION};

/// Supplies random bytes. Production callers must use a cryptographic source.
pub trait CryptoRng {
    type Error;

    /// Fills the entire buffer or returns an error. Discard the bytes on error.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error>;
}

pub struct OsRng;

impl CryptoRng for OsRng {
    type Error = getrandom::Error;

    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        getrandom::fill(bytes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub lanes: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self {
            memory_kib: 65_536,
            iterations: 3,
            lanes: 1,
        }
    }
}

impl From<&PasswordSlot> for KdfParams {
    fn from(slot: &PasswordSlot) -> Self {
        Self {
            memory_kib: slot.memory_kib,
            iterations: slot.iterations,
            lanes: slot.lanes,
        }
    }
}

/// Maximum UTF-8 byte length of a master password, before and after NFC.
pub const MAX_PASSWORD_BYTES: usize = 4096;

#[cfg(all(test, feature = "test-kdf"))]
std::thread_local! {
    pub(super) static KDF_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Copy)]
pub(super) enum KdfPolicy {
    Production,
    #[cfg(all(test, feature = "test-kdf"))]
    Test,
}

impl KdfPolicy {
    fn params(self, stored: KdfParams) -> Result<Params, argon2::Error> {
        match self {
            Self::Production => {
                Params::new(stored.memory_kib, stored.iterations, stored.lanes, Some(32))
            }
            #[cfg(all(test, feature = "test-kdf"))]
            Self::Test => {
                KDF_CALLS.with(|calls| calls.set(calls.get() + 1));
                Params::new(
                    8 * stored.lanes,
                    stored.iterations - 2,
                    stored.lanes,
                    Some(32),
                )
            }
        }
    }
}

pub(super) fn normalize(password: &str) -> Result<Zeroizing<String>, super::service::VaultError> {
    use super::service::VaultError;

    if password.len() > MAX_PASSWORD_BYTES {
        return Err(VaultError::PasswordTooLong);
    }
    if password.as_bytes().contains(&0) {
        return Err(VaultError::InvalidPassword);
    }
    if is_nfc_quick(password.chars()) == IsNormalized::Yes {
        return Ok(Zeroizing::new(password.to_owned()));
    }

    // Size the normalized buffer before copying any password bytes into it.
    let bytes = password.nfc().map(char::len_utf8).sum();
    if bytes > MAX_PASSWORD_BYTES {
        return Err(VaultError::PasswordTooLong);
    }
    let mut normalized = Zeroizing::new(String::with_capacity(bytes));
    for character in password.nfc() {
        normalized.push(character);
    }
    Ok(normalized)
}

pub(super) struct SlotContext<'a> {
    pub vault_id: &'a [u8; 16],
    pub epoch: u32,
}

impl SlotContext<'_> {
    fn bytes(&self) -> [u8; 21] {
        let mut bytes = [0; 21];
        bytes[..16].copy_from_slice(self.vault_id);
        bytes[16..20].copy_from_slice(&self.epoch.to_le_bytes());
        bytes[20] = PASSWORD;
        bytes
    }

    fn aad(&self, slot: &PasswordSlot) -> [u8; 97] {
        let mut aad = [0; 97];
        aad[..14].copy_from_slice(b"ruskey-wrap-v1");
        aad[14..16].copy_from_slice(&VERSION.to_le_bytes());
        aad[16..37].copy_from_slice(&self.bytes());
        aad[37..].copy_from_slice(&slot.metadata());
        aad
    }
}

struct SlotKeys {
    wrapping: Zeroizing<[u8; 32]>,
    commitment: Zeroizing<[u8; 32]>,
}

fn derive(
    policy: KdfPolicy,
    context: &SlotContext<'_>,
    slot: &PasswordSlot,
    password: &str,
) -> Result<SlotKeys, argon2::Error> {
    let params = policy.params(slot.into())?;
    let mut memory = Zeroizing::new(vec![Block::default(); params.block_count()]);
    let mut raw = Zeroizing::new([0; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into_with_memory(
        password.as_bytes(),
        &slot.salt,
        &mut *raw,
        &mut *memory,
    )?;
    drop(memory);

    let hkdf = Hkdf::<Sha256>::new(Some(&slot.salt), &*raw);
    let info = context.bytes();
    let mut wrapping = Zeroizing::new([0; 32]);
    let mut commitment = Zeroizing::new([0; 32]);
    hkdf.expand_multi_info(&[b"ruskey-slot-wrap-v1", &info], &mut *wrapping)
        .expect("32 bytes is a valid HKDF output length");
    hkdf.expand_multi_info(&[b"ruskey-slot-commit-v1", &info], &mut *commitment)
        .expect("32 bytes is a valid HKDF output length");
    Ok(SlotKeys {
        wrapping,
        commitment,
    })
}

pub(super) fn wrap(
    policy: KdfPolicy,
    context: &SlotContext<'_>,
    slot: &mut PasswordSlot,
    password: &str,
    dek: &[u8; 32],
) -> Option<()> {
    let keys = derive(policy, context, slot, password).ok()?;
    slot.commitment.copy_from_slice(&*keys.commitment);
    let mut wrapped = Zeroizing::new(*dek);
    let tag = XChaCha20Poly1305::new((&*keys.wrapping).into())
        .encrypt_in_place_detached((&slot.nonce).into(), &context.aad(slot), &mut *wrapped)
        .ok()?;
    slot.wrapped_dek[..32].copy_from_slice(&*wrapped);
    slot.wrapped_dek[32..].copy_from_slice(&tag);
    Some(())
}

pub(super) fn unwrap(
    policy: KdfPolicy,
    context: &SlotContext<'_>,
    slot: &PasswordSlot,
    password: &str,
) -> Option<Zeroizing<[u8; 32]>> {
    let keys = derive(policy, context, slot, password).ok()?;
    if !bool::from(slot.commitment.ct_eq(&*keys.commitment)) {
        return None;
    }
    let (wrapped, tag) = slot.wrapped_dek.split_first_chunk::<32>().unwrap();
    let mut dek = Zeroizing::new(*wrapped);
    XChaCha20Poly1305::new((&*keys.wrapping).into())
        .decrypt_in_place_detached(
            (&slot.nonce).into(),
            &context.aad(slot),
            &mut *dek,
            tag.into(),
        )
        .ok()?;
    Some(dek)
}

fn payload_aad(header: &[u8]) -> Vec<u8> {
    [b"ruskey-vault-v1".as_slice(), header].concat()
}

pub(super) fn decrypt(
    decoded: &Decoded<'_>,
    dek: &[u8; 32],
) -> Result<Zeroizing<Vec<u8>>, chacha20poly1305::Error> {
    let payload = decoded.envelope.ciphertext;
    let (ciphertext, tag) = payload.split_at(payload.len() - TAG_LEN);
    let mut snapshot = Zeroizing::new(ciphertext.to_vec());
    XChaCha20Poly1305::new(dek.into()).decrypt_in_place_detached(
        (&decoded.envelope.payload_nonce).into(),
        &payload_aad(decoded.header),
        &mut snapshot,
        tag.into(),
    )?;
    Ok(snapshot)
}

pub(super) fn encrypt(
    dek: &[u8; 32],
    nonce: &[u8; 24],
    header: Vec<u8>,
    snapshot: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::Error> {
    // The output buffer contains plaintext until encryption succeeds.
    let mut bytes = Zeroizing::new(header);
    let header_len = bytes.len();
    bytes.extend_from_slice(snapshot);
    let (header, payload) = bytes.split_at_mut(header_len);
    let tag = XChaCha20Poly1305::new(dek.into()).encrypt_in_place_detached(
        nonce.into(),
        &payload_aad(header),
        payload,
    )?;
    bytes.extend_from_slice(&tag);
    Ok(std::mem::take(&mut *bytes))
}
