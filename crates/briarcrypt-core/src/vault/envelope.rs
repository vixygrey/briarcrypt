//! Version 1 vault framing. Decoding validates structure, not authenticity.

use std::fmt;

use crate::model::snapshot::MAX_SNAPSHOT_LEN;

const MAGIC: &[u8; 7] = b"RUSKEY\0";
pub(super) const VERSION: u16 = 1;
pub(super) const PASSWORD: u8 = 1;
const RECOVERY: u8 = 3;
const SLOT_PREFIX_LEN: usize = 3;
const PASSWORD_LEN: usize = 132;
const RECOVERY_LEN: usize = 120;
const MAX_SLOTS: u8 = 8;
const MAX_HEADER: usize = 16 * 1024;
pub(super) const TAG_LEN: usize = 16;
const MAX_PAYLOAD: usize = MAX_SNAPSHOT_LEN + TAG_LEN;
pub(super) const MAX_FILE_LEN: usize = MAX_HEADER + MAX_PAYLOAD;
const FIXED_HEADER_LEN: usize = MAGIC.len() + 2 + 16 + 4 + 1 + 24 + 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PasswordSlot {
    pub salt: [u8; 16],
    pub memory_kib: u32,
    pub iterations: u32,
    pub lanes: u32,
    pub commitment: [u8; 32],
    pub nonce: [u8; 24],
    pub wrapped_dek: [u8; 48],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope<'a> {
    pub vault_id: [u8; 16],
    pub key_epoch: u32,
    pub password: PasswordSlot,
    /// Opaque reserved slot. The codec does not interpret it or use it to unlock.
    pub recovery: Option<&'a [u8; RECOVERY_LEN]>,
    pub payload_nonce: [u8; 24],
    pub ciphertext: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Decoded<'a> {
    pub envelope: Envelope<'a>,
    /// Original header bytes through the ciphertext length, excluding the AAD domain prefix.
    pub header: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    Truncated,
    TrailingBytes,
    InvalidMagic,
    UnsupportedVersion(u16),
    InvalidEpoch,
    InvalidSlotList,
    InvalidSlotLength,
    UnsupportedSlotType(u8),
    InvalidKdfParameters,
    HeaderTooLarge,
    InvalidPayloadLength,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("truncated vault file"),
            Self::TrailingBytes => f.write_str("trailing bytes after vault payload"),
            Self::InvalidMagic => f.write_str("invalid vault magic"),
            Self::UnsupportedVersion(version) => write!(f, "unsupported vault version {version}"),
            Self::InvalidEpoch => f.write_str("invalid vault key epoch"),
            Self::InvalidSlotList => f.write_str("invalid vault wrapping slot list"),
            Self::InvalidSlotLength => f.write_str("invalid vault wrapping slot length"),
            Self::UnsupportedSlotType(kind) => {
                write!(f, "unsupported vault wrapping slot type {kind}")
            }
            Self::InvalidKdfParameters => f.write_str("invalid vault key derivation parameters"),
            Self::HeaderTooLarge => f.write_str("vault header exceeds size limit"),
            Self::InvalidPayloadLength => f.write_str("invalid vault ciphertext length"),
        }
    }
}

impl std::error::Error for FormatError {}

fn take<'a, const N: usize>(input: &mut &'a [u8]) -> Result<&'a [u8; N], FormatError> {
    let (head, rest) = input.split_first_chunk().ok_or(FormatError::Truncated)?;
    *input = rest;
    Ok(head)
}

impl PasswordSlot {
    pub(super) fn validate(&self) -> Result<(), FormatError> {
        validate_kdf(self.memory_kib, self.iterations, self.lanes)
    }

    pub(super) fn metadata(&self) -> [u8; 60] {
        let mut bytes = [0; 60];
        bytes[..16].copy_from_slice(&self.salt);
        bytes[16..20].copy_from_slice(&self.memory_kib.to_le_bytes());
        bytes[20..24].copy_from_slice(&self.iterations.to_le_bytes());
        bytes[24..28].copy_from_slice(&self.lanes.to_le_bytes());
        bytes[28..].copy_from_slice(&self.commitment);
        bytes
    }

    fn decode(body: &[u8; PASSWORD_LEN]) -> Result<Self, FormatError> {
        let mut bytes = body.as_slice();
        let slot = Self {
            salt: *take(&mut bytes)?,
            memory_kib: u32::from_le_bytes(*take(&mut bytes)?),
            iterations: u32::from_le_bytes(*take(&mut bytes)?),
            lanes: u32::from_le_bytes(*take(&mut bytes)?),
            commitment: *take(&mut bytes)?,
            nonce: *take(&mut bytes)?,
            wrapped_dek: *take(&mut bytes)?,
        };
        slot.validate()?;
        Ok(slot)
    }

    fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.push(PASSWORD);
        bytes.extend_from_slice(&(PASSWORD_LEN as u16).to_le_bytes());
        bytes.extend_from_slice(&self.metadata());
        bytes.extend_from_slice(&self.nonce);
        bytes.extend_from_slice(&self.wrapped_dek);
    }
}

pub(super) fn validate_kdf(
    memory_kib: u32,
    iterations: u32,
    lanes: u32,
) -> Result<(), FormatError> {
    if !(65_536..=1_048_576).contains(&memory_kib)
        || !(3..=10).contains(&iterations)
        || !(1..=4).contains(&lanes)
    {
        return Err(FormatError::InvalidKdfParameters);
    }
    Ok(())
}

pub fn decode(bytes: &[u8]) -> Result<Decoded<'_>, FormatError> {
    if bytes.len() > MAX_FILE_LEN {
        return Err(FormatError::InvalidPayloadLength);
    }
    let mut input = bytes;
    if take(&mut input)? != MAGIC {
        return Err(FormatError::InvalidMagic);
    }
    let version = u16::from_le_bytes(*take(&mut input)?);
    if version != VERSION {
        return Err(FormatError::UnsupportedVersion(version));
    }
    let vault_id = *take(&mut input)?;
    let key_epoch = u32::from_le_bytes(*take(&mut input)?);
    if key_epoch == 0 {
        return Err(FormatError::InvalidEpoch);
    }
    let [count] = *take(&mut input)?;
    if !(1..=MAX_SLOTS).contains(&count) {
        return Err(FormatError::InvalidSlotList);
    }
    let mut password = None;
    let mut recovery = None;
    for index in 0..count {
        let [kind] = *take(&mut input)?;
        let len = usize::from(u16::from_le_bytes(*take(&mut input)?));
        let header_len = bytes.len() - input.len() + len + 24 + 8;
        if header_len > MAX_HEADER {
            return Err(FormatError::HeaderTooLarge);
        }
        match (index, kind) {
            (0, PASSWORD) if len == PASSWORD_LEN => password = Some(take(&mut input)?),
            (0, PASSWORD) => return Err(FormatError::InvalidSlotLength),
            (0, _) | (_, PASSWORD) => return Err(FormatError::InvalidSlotList),
            (_, RECOVERY) if recovery.is_some() => return Err(FormatError::InvalidSlotList),
            (_, RECOVERY) if len == RECOVERY_LEN => recovery = Some(take(&mut input)?),
            (_, RECOVERY) => return Err(FormatError::InvalidSlotLength),
            (_, kind) => return Err(FormatError::UnsupportedSlotType(kind)),
        }
    }
    let password = PasswordSlot::decode(password.ok_or(FormatError::InvalidSlotList)?)?;
    let payload_nonce = *take(&mut input)?;
    let payload_len = u64::from_le_bytes(*take(&mut input)?);
    if !(TAG_LEN as u64..=MAX_PAYLOAD as u64).contains(&payload_len) {
        return Err(FormatError::InvalidPayloadLength);
    }
    match (input.len() as u64).cmp(&payload_len) {
        std::cmp::Ordering::Less => return Err(FormatError::Truncated),
        std::cmp::Ordering::Greater => return Err(FormatError::TrailingBytes),
        std::cmp::Ordering::Equal => {}
    }
    Ok(Decoded {
        envelope: Envelope {
            vault_id,
            key_epoch,
            password,
            recovery,
            payload_nonce,
            ciphertext: input,
        },
        header: &bytes[..bytes.len() - input.len()],
    })
}

pub fn encode(envelope: &Envelope<'_>) -> Result<Vec<u8>, FormatError> {
    let mut bytes = encode_header(
        &envelope.vault_id,
        envelope.key_epoch,
        &envelope.password,
        envelope.recovery,
        &envelope.payload_nonce,
        envelope.ciphertext.len(),
    )?;
    bytes.extend_from_slice(envelope.ciphertext);
    Ok(bytes)
}

pub(super) fn encode_header(
    vault_id: &[u8; 16],
    key_epoch: u32,
    password: &PasswordSlot,
    recovery: Option<&[u8; RECOVERY_LEN]>,
    payload_nonce: &[u8; 24],
    ciphertext_len: usize,
) -> Result<Vec<u8>, FormatError> {
    if key_epoch == 0 {
        return Err(FormatError::InvalidEpoch);
    }
    password.validate()?;
    if !(TAG_LEN..=MAX_PAYLOAD).contains(&ciphertext_len) {
        return Err(FormatError::InvalidPayloadLength);
    }
    let recovery_len = recovery.map_or(0, |_| SLOT_PREFIX_LEN + RECOVERY_LEN);
    let mut bytes = Vec::with_capacity(
        FIXED_HEADER_LEN + SLOT_PREFIX_LEN + PASSWORD_LEN + recovery_len + ciphertext_len,
    );
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(vault_id);
    bytes.extend_from_slice(&key_epoch.to_le_bytes());
    bytes.push(1 + u8::from(recovery.is_some()));
    password.encode(&mut bytes);
    if let Some(recovery) = recovery {
        bytes.push(RECOVERY);
        bytes.extend_from_slice(&(RECOVERY_LEN as u16).to_le_bytes());
        bytes.extend_from_slice(recovery);
    }
    bytes.extend_from_slice(payload_nonce);
    bytes.extend_from_slice(&(ciphertext_len as u64).to_le_bytes());
    Ok(bytes)
}
