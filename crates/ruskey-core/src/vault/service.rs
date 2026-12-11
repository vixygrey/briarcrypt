//! In-memory vault operations. The store is responsible for atomic publication.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use zeroize::Zeroizing;

use super::{
    crypto::{self, CryptoRng, KdfParams, KdfPolicy, OsRng, SlotContext},
    envelope::{self, Decoded, FormatError, PasswordSlot, TAG_LEN},
};

const EMPTY_SNAPSHOT: &[u8] = br#"{"revision":0,"records":[]}"#;

pub const PASSWORD_LOSS_WARNING: &str = "If you lose your master password and have no enrolled hardware credential, your vault cannot be recovered.";
pub const REKEY_WARNING: &str = "Re-enroll hardware credentials after rekeying. If an old snapshot was exposed, rotate its secrets and replace exposed Git history.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeakPassword {
    #[default]
    Reject,
    Allow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaultError {
    Format(FormatError),
    InvalidPassword,
    WeakPassword,
    UnlockFailure,
    InvalidSnapshot,
    KdfDowngrade,
    CryptoFailure,
    RandomnessUnavailable,
    EpochExhausted,
    RevisionExhausted,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(error) => error.fmt(f),
            Self::InvalidPassword => f.write_str("master password cannot contain a NUL byte"),
            Self::WeakPassword => {
                f.write_str("weak master password; explicit confirmation required")
            }
            Self::UnlockFailure => f.write_str("vault unlock failed"),
            Self::InvalidSnapshot => f.write_str("invalid vault snapshot"),
            Self::KdfDowngrade => f.write_str("Argon2id costs cannot be reduced"),
            Self::CryptoFailure => f.write_str("vault encryption failed"),
            Self::RandomnessUnavailable => f.write_str("secure randomness unavailable"),
            Self::EpochExhausted => f.write_str("vault key epoch exhausted"),
            Self::RevisionExhausted => f.write_str("vault revision exhausted"),
        }
    }
}

impl std::error::Error for VaultError {}

impl From<FormatError> for VaultError {
    fn from(error: FormatError) -> Self {
        Self::Format(error)
    }
}

pub struct CreatedVault {
    pub bytes: Vec<u8>,
    pub warning: &'static str,
}

pub struct UnlockedVault(Zeroizing<Vec<u8>>);

impl UnlockedVault {
    /// Authenticated snapshot JSON. The data is secret and must not be logged.
    pub fn snapshot(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Snapshot<'a> {
    revision: u64,
    #[serde(borrow)]
    records: &'a RawValue,
}

impl<'a> Snapshot<'a> {
    fn read(bytes: &'a [u8]) -> Result<Self, VaultError> {
        let snapshot: Self =
            serde_json::from_slice(bytes).map_err(|_| VaultError::InvalidSnapshot)?;
        if !snapshot.records.get().starts_with('[') {
            return Err(VaultError::InvalidSnapshot);
        }
        Ok(snapshot)
    }

    fn next_revision(mut self) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or(VaultError::RevisionExhausted)?;
        let mut bytes = Zeroizing::new(Vec::with_capacity(self.records.get().len() + 45));
        serde_json::to_writer(&mut *bytes, &self).map_err(|_| VaultError::InvalidSnapshot)?;
        Ok(bytes)
    }
}

struct Authenticated {
    dek: Zeroizing<[u8; 32]>,
    snapshot: Zeroizing<Vec<u8>>,
}

pub struct VaultCrypto<R = OsRng> {
    rng: R,
    policy: KdfPolicy,
}

impl Default for VaultCrypto<OsRng> {
    fn default() -> Self {
        Self::with_rng(OsRng)
    }
}

impl<R: CryptoRng> VaultCrypto<R> {
    /// The injected source must provide cryptographically secure bytes in production.
    pub fn with_rng(rng: R) -> Self {
        Self {
            rng,
            policy: KdfPolicy::Production,
        }
    }

    pub fn create(
        &mut self,
        password: &str,
        weak: WeakPassword,
    ) -> Result<CreatedVault, VaultError> {
        let password = check_new_password(password, weak)?;
        let vault_id = self.random()?;
        let dek = self.data_key()?;
        let context = SlotContext {
            vault_id: &vault_id,
            epoch: 1,
        };
        let slot = self.password_slot(&context, KdfParams::default(), &password, &dek)?;
        let bytes = self.seal(&context, &slot, None, &dek, EMPTY_SNAPSHOT)?;
        Ok(CreatedVault {
            bytes,
            warning: PASSWORD_LOSS_WARNING,
        })
    }

    pub fn unlock(&self, bytes: &[u8], password: &str) -> Result<UnlockedVault, VaultError> {
        let password = crypto::normalize(password).ok_or(VaultError::InvalidPassword)?;
        let decoded = envelope::decode(bytes)?;
        let opened = self.authenticate(&decoded, &password)?;
        Snapshot::read(&opened.snapshot)?;
        Ok(UnlockedVault(opened.snapshot))
    }

    pub fn change_password(
        &mut self,
        bytes: &[u8],
        current: &str,
        new: &str,
        kdf: Option<KdfParams>,
        weak: WeakPassword,
    ) -> Result<Vec<u8>, VaultError> {
        self.rotate(bytes, current, new, kdf, weak, false)
    }

    /// Returns a new encrypted generation. Publish it before replacing its encrypted backup.
    pub fn rekey(
        &mut self,
        bytes: &[u8],
        current: &str,
        new: &str,
        kdf: Option<KdfParams>,
        weak: WeakPassword,
    ) -> Result<Vec<u8>, VaultError> {
        self.rotate(bytes, current, new, kdf, weak, true)
    }

    fn rotate(
        &mut self,
        bytes: &[u8],
        current: &str,
        new: &str,
        upgrade: Option<KdfParams>,
        weak: WeakPassword,
        rekey: bool,
    ) -> Result<Vec<u8>, VaultError> {
        let current = crypto::normalize(current).ok_or(VaultError::InvalidPassword)?;
        let new = check_new_password(new, weak)?;
        let decoded = envelope::decode(bytes)?;
        let old = &decoded.envelope;
        let stored = KdfParams::from(&old.password);
        let kdf = upgrade.unwrap_or(stored);
        envelope::validate_kdf(kdf.memory_kib, kdf.iterations, kdf.lanes)?;
        if kdf.memory_kib < stored.memory_kib
            || kdf.iterations < stored.iterations
            || kdf.lanes < stored.lanes
        {
            return Err(VaultError::KdfDowngrade);
        }
        let opened = self.authenticate(&decoded, &current)?;
        let (epoch, dek, recovery) = if rekey {
            (
                old.key_epoch
                    .checked_add(1)
                    .ok_or(VaultError::EpochExhausted)?,
                self.data_key()?,
                None,
            )
        } else {
            (old.key_epoch, opened.dek, old.recovery)
        };
        let snapshot = Snapshot::read(&opened.snapshot)?.next_revision()?;
        let context = SlotContext {
            vault_id: &old.vault_id,
            epoch,
        };
        let slot = self.password_slot(&context, kdf, &new, &dek)?;
        self.seal(&context, &slot, recovery, &dek, &snapshot)
    }

    fn authenticate(
        &self,
        decoded: &Decoded<'_>,
        password: &str,
    ) -> Result<Authenticated, VaultError> {
        let envelope = &decoded.envelope;
        let context = SlotContext {
            vault_id: &envelope.vault_id,
            epoch: envelope.key_epoch,
        };
        let dek = crypto::unwrap(self.policy, &context, &envelope.password, password)
            .ok_or(VaultError::UnlockFailure)?;
        let snapshot = crypto::decrypt(decoded, &dek).map_err(|_| VaultError::UnlockFailure)?;
        Ok(Authenticated { dek, snapshot })
    }

    fn password_slot(
        &mut self,
        context: &SlotContext<'_>,
        kdf: KdfParams,
        password: &str,
        dek: &[u8; 32],
    ) -> Result<PasswordSlot, VaultError> {
        let mut slot = PasswordSlot {
            salt: self.random()?,
            memory_kib: kdf.memory_kib,
            iterations: kdf.iterations,
            lanes: kdf.lanes,
            commitment: [0; 32],
            nonce: self.random()?,
            wrapped_dek: [0; 48],
        };
        crypto::wrap(self.policy, context, &mut slot, password, dek)
            .ok_or(VaultError::CryptoFailure)?;
        Ok(slot)
    }

    fn seal(
        &mut self,
        context: &SlotContext<'_>,
        slot: &PasswordSlot,
        recovery: Option<&[u8; 120]>,
        dek: &[u8; 32],
        snapshot: &[u8],
    ) -> Result<Vec<u8>, VaultError> {
        let nonce = self.random()?;
        let header = envelope::encode_header(
            context.vault_id,
            context.epoch,
            slot,
            recovery,
            &nonce,
            snapshot.len() + TAG_LEN,
        )?;
        crypto::encrypt(dek, &nonce, header, snapshot).map_err(|_| VaultError::CryptoFailure)
    }

    fn random<const N: usize>(&mut self) -> Result<[u8; N], VaultError> {
        let mut bytes = [0; N];
        self.rng
            .fill(&mut bytes)
            .map_err(|_| VaultError::RandomnessUnavailable)?;
        Ok(bytes)
    }

    fn data_key(&mut self) -> Result<Zeroizing<[u8; 32]>, VaultError> {
        let mut bytes = Zeroizing::new([0; 32]);
        self.rng
            .fill(&mut *bytes)
            .map_err(|_| VaultError::RandomnessUnavailable)?;
        Ok(bytes)
    }
}

fn check_new_password(password: &str, weak: WeakPassword) -> Result<Zeroizing<String>, VaultError> {
    let normalized = crypto::normalize(password).ok_or(VaultError::InvalidPassword)?;
    if zxcvbn::zxcvbn(&normalized, &[]).score() < zxcvbn::Score::Three
        && weak == WeakPassword::Reject
    {
        return Err(VaultError::WeakPassword);
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests;
