//! In-memory vault operations. The store is responsible for atomic publication.

use std::fmt;

use zeroize::Zeroizing;

use crate::model::{
    change::{Change, ChangeError, ChangeResult},
    lookup::{self, ResolveError},
    record::{Record, RecordTimestamp},
    snapshot::{Snapshot, SnapshotError},
};

use super::{
    crypto::{self, CryptoRng, KdfParams, KdfPolicy, OsRng, SlotContext},
    envelope::{self, Decoded, FormatError, PasswordSlot, TAG_LEN},
};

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
    PasswordTooLong,
    WeakPassword,
    UnlockFailure,
    Change(ChangeError),
    InvalidSnapshot,
    SizeLimit,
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
            Self::PasswordTooLong => write!(
                f,
                "master password exceeds {} UTF-8 bytes",
                crypto::MAX_PASSWORD_BYTES
            ),
            Self::WeakPassword => {
                f.write_str("weak master password; explicit confirmation required")
            }
            Self::UnlockFailure => f.write_str("vault unlock failed"),
            Self::Change(error) => error.fmt(f),
            Self::InvalidSnapshot => f.write_str("invalid vault snapshot"),
            Self::SizeLimit => f.write_str("vault snapshot exceeds 64 MiB"),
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

impl From<SnapshotError> for VaultError {
    fn from(error: SnapshotError) -> Self {
        match error {
            SnapshotError::SizeLimit => Self::SizeLimit,
            _ => Self::InvalidSnapshot,
        }
    }
}

pub struct CreatedVault {
    pub bytes: Vec<u8>,
    pub warning: &'static str,
}

pub struct UnlockedVault(Snapshot);

impl UnlockedVault {
    /// Authenticated records. The snapshot contains secrets and must not be logged.
    pub fn snapshot(&self) -> &Snapshot {
        &self.0
    }

    pub fn resolve(&self, selector: &str) -> Result<&Record, ResolveError<'_>> {
        lookup::resolve(&self.0, selector)
    }

    pub fn search(&self, query: &str) -> Vec<&Record> {
        lookup::search(&self.0, query)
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
        let snapshot = Snapshot::new(0, Vec::new())?.encode()?;
        let bytes = self.seal(&context, &slot, None, &dek, &snapshot)?;
        Ok(CreatedVault {
            bytes,
            warning: PASSWORD_LOSS_WARNING,
        })
    }

    pub fn unlock(&self, bytes: &[u8], password: &str) -> Result<UnlockedVault, VaultError> {
        let password = crypto::normalize(password)?;
        let decoded = envelope::decode(bytes)?;
        let opened = self.authenticate(&decoded, &password)?;
        Ok(UnlockedVault(Snapshot::decode(&opened.snapshot)?))
    }

    /// Returns the next encrypted generation. The store publishes it under the write lock.
    pub fn apply(
        &mut self,
        bytes: &[u8],
        password: &str,
        change: Change,
        now: RecordTimestamp,
    ) -> Result<(Vec<u8>, ChangeResult), VaultError> {
        let password = crypto::normalize(password)?;
        let decoded = envelope::decode(bytes)?;
        let Authenticated {
            dek,
            snapshot: plaintext,
        } = self.authenticate(&decoded, &password)?;
        let mut snapshot = Snapshot::decode(&plaintext)?;
        drop(plaintext);
        let result = snapshot
            .apply_change(change, now, &mut self.rng)
            .map_err(VaultError::Change)?;
        snapshot
            .increment_revision()
            .ok_or(VaultError::RevisionExhausted)?;
        let plaintext = snapshot.encode()?;
        let old = &decoded.envelope;
        let context = SlotContext {
            vault_id: &old.vault_id,
            epoch: old.key_epoch,
        };
        let bytes = self.seal(&context, &old.password, old.recovery, &dek, &plaintext)?;
        Ok((bytes, result))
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
        let current = crypto::normalize(current)?;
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
        let Authenticated {
            dek: previous_dek,
            snapshot: plaintext,
        } = self.authenticate(&decoded, &current)?;
        let mut snapshot = Snapshot::decode(&plaintext)?;
        drop(plaintext);
        snapshot
            .increment_revision()
            .ok_or(VaultError::RevisionExhausted)?;
        let snapshot = snapshot.encode()?;
        let (epoch, dek, recovery) = if rekey {
            (
                old.key_epoch
                    .checked_add(1)
                    .ok_or(VaultError::EpochExhausted)?,
                self.data_key()?,
                None,
            )
        } else {
            (old.key_epoch, previous_dek, old.recovery)
        };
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
    let normalized = crypto::normalize(password)?;
    if zxcvbn::zxcvbn(&normalized, &[]).score() < zxcvbn::Score::Three
        && weak == WeakPassword::Reject
    {
        return Err(VaultError::WeakPassword);
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests;
