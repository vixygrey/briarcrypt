//! Locked publication of complete encrypted generations and explicit backup recovery.

use std::{fmt, io};

use crate::{
    fsx::Filesystem,
    model::{
        change::{Change, ChangeResult},
        record::RecordTimestamp,
    },
};

use super::{
    crypto::{CryptoRng, KdfParams},
    envelope::{FormatError, MAX_FILE_LEN},
    service::{REKEY_WARNING, UnlockedVault, VaultCrypto, VaultError, WeakPassword},
};

const ACTIVE: &str = "vault.rsk";
const BACKUP: &str = "vault.rsk.bak";
const LOCK: &str = "vault.lock";
const RECOVERY_WARNING: &str =
    "Restoring this backup can lose recent changes and replay older data.";

#[derive(Debug)]
pub enum GenerationError {
    Missing,
    Io(io::Error),
    Vault(VaultError),
}

impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("vault file is missing"),
            Self::Io(error) => error.fmt(f),
            Self::Vault(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for GenerationError {}

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Lock(io::Error),
    Vault(VaultError),
    Open(GenerationError),
    AlreadyExists,
    Changed,
    RecoveryNotNeeded,
    RecoveryUnavailable {
        active: GenerationError,
        backup: GenerationError,
    },
    PublicationUncertain(io::Error),
    RekeyBackup(Box<StoreError>),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Lock(error) => write!(f, "could not acquire vault lock: {error}"),
            Self::Vault(error) => error.fmt(f),
            Self::Open(error) => error.fmt(f),
            Self::AlreadyExists => f.write_str("an active vault or backup already exists"),
            Self::Changed => f.write_str(
                "vault files changed outside this operation; retry from the current state",
            ),
            Self::RecoveryNotNeeded => f.write_str("the active vault already authenticates"),
            Self::RecoveryUnavailable { active, backup } => write!(
                f,
                "active vault failed ({active}); backup recovery unavailable ({backup})"
            ),
            Self::PublicationUncertain(error) => write!(
                f,
                "vault publication may have occurred; inspect the active file before retrying: {error}"
            ),
            Self::RekeyBackup(error) => write!(
                f,
                "the active vault was rekeyed, but the backup update failed; inspect it before retrying: {error}"
            ),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<VaultError> for StoreError {
    fn from(error: VaultError) -> Self {
        Self::Vault(error)
    }
}

pub struct VaultStore<F, R = super::crypto::OsRng> {
    fs: F,
    crypto: VaultCrypto<R>,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl VaultStore<crate::fsx::OsFilesystem> {
    /// Opens a vault directory, creating missing directory components for initialization if requested.
    pub fn open(path: &std::path::Path, create: bool) -> Result<Self, StoreError> {
        Ok(Self::new(
            crate::fsx::OsFilesystem::open(path, create)?,
            VaultCrypto::default(),
        ))
    }
}

impl<F: Filesystem, R: CryptoRng> VaultStore<F, R> {
    pub fn new(fs: F, crypto: VaultCrypto<R>) -> Self {
        Self { fs, crypto }
    }

    pub fn create(
        &mut self,
        password: &str,
        weak: WeakPassword,
    ) -> Result<&'static str, StoreError> {
        let _lock = lock(&self.fs)?;
        if self.fs.exists(ACTIVE)? || self.fs.exists(BACKUP)? {
            return Err(StoreError::AlreadyExists);
        }
        let created = self.crypto.create(password, weak)?;
        publish(&self.fs, ACTIVE, &created.bytes, true, || {
            unchanged(&self.fs, BACKUP, None)
        })?;
        Ok(created.warning)
    }

    pub fn unlock(&self, password: &str) -> Result<UnlockedVault, StoreError> {
        let bytes = read(&self.fs, ACTIVE).map_err(StoreError::Open)?;
        self.crypto
            .unlock(&bytes, password)
            .map_err(|error| StoreError::Open(GenerationError::Vault(error)))
    }

    /// Applies a change to the latest authenticated snapshot and returns only after publication.
    pub fn apply(
        &mut self,
        password: &str,
        change: Change,
        now: RecordTimestamp,
    ) -> Result<ChangeResult, StoreError> {
        let _lock = lock(&self.fs)?;
        let active = read(&self.fs, ACTIVE).map_err(StoreError::Open)?;
        let (replacement, result) = self.crypto.apply(&active, password, change, now)?;
        self.replace(&active, &replacement)?;
        Ok(result)
    }

    pub fn change_password(
        &mut self,
        current: &str,
        new: &str,
        kdf: Option<KdfParams>,
        weak: WeakPassword,
    ) -> Result<(), StoreError> {
        let _lock = lock(&self.fs)?;
        let active = read(&self.fs, ACTIVE).map_err(StoreError::Open)?;
        let replacement = self
            .crypto
            .change_password(&active, current, new, kdf, weak)?;
        self.replace(&active, &replacement)
    }

    pub fn rekey(
        &mut self,
        current: &str,
        new: &str,
        kdf: Option<KdfParams>,
        weak: WeakPassword,
    ) -> Result<&'static str, StoreError> {
        let _lock = lock(&self.fs)?;
        let active = read(&self.fs, ACTIVE).map_err(StoreError::Open)?;
        let replacement = self.crypto.rekey(&active, current, new, kdf, weak)?;
        self.replace(&active, &replacement)?;
        publish(&self.fs, BACKUP, &replacement, false, || {
            unchanged(&self.fs, ACTIVE, Some(&replacement))
        })
        .map_err(|error| StoreError::RekeyBackup(Box::new(error)))?;
        Ok(REKEY_WARNING)
    }

    fn replace(&self, active: &[u8], replacement: &[u8]) -> Result<(), StoreError> {
        self.fs.exists(BACKUP)?;
        let verify = || unchanged(&self.fs, ACTIVE, Some(active));
        verify()?;
        publish(&self.fs, BACKUP, active, false, verify)?;
        publish(&self.fs, ACTIVE, replacement, false, verify)
    }

    /// Authenticates the backup without changing files. Restoring it is a separate operation.
    pub fn prepare_recovery(&self, password: &str) -> Result<RecoveryPlan<'_, F>, StoreError> {
        let (active, failure) = match read(&self.fs, ACTIVE) {
            Ok(bytes) => match self.crypto.unlock(&bytes, password) {
                Ok(_) => return Err(StoreError::RecoveryNotNeeded),
                Err(
                    error @ (VaultError::InvalidPassword
                    | VaultError::PasswordTooLong
                    | VaultError::Format(
                        FormatError::UnsupportedVersion(_) | FormatError::UnsupportedSlotType(_),
                    )),
                ) => {
                    return Err(StoreError::Open(GenerationError::Vault(error)));
                }
                Err(error) => (Some(bytes), GenerationError::Vault(error)),
            },
            Err(GenerationError::Missing) => (None, GenerationError::Missing),
            Err(error) => return Err(StoreError::Open(error)),
        };
        let backup = read(&self.fs, BACKUP).and_then(|bytes| {
            self.crypto
                .unlock(&bytes, password)
                .map_err(GenerationError::Vault)?;
            Ok(bytes)
        });
        match backup {
            Ok(backup) => Ok(RecoveryPlan {
                fs: &self.fs,
                active,
                failure,
                backup,
            }),
            Err(backup) => Err(StoreError::RecoveryUnavailable {
                active: failure,
                backup,
            }),
        }
    }
}

/// An authenticated recovery candidate. Present the warning and call `restore` only on confirmation.
pub struct RecoveryPlan<'a, F> {
    fs: &'a F,
    active: Option<Vec<u8>>,
    failure: GenerationError,
    backup: Vec<u8>,
}

#[derive(Debug)]
pub struct RecoveryReport {
    /// Name relative to the vault directory; absent if there was no active file.
    pub preserved_active: Option<String>,
}

impl<F: Filesystem> RecoveryPlan<'_, F> {
    pub fn warning(&self) -> &'static str {
        RECOVERY_WARNING
    }

    pub fn active_error(&self) -> &GenerationError {
        &self.failure
    }

    pub fn restore(self) -> Result<RecoveryReport, StoreError> {
        let _lock = lock(self.fs)?;
        let verify = || {
            unchanged(self.fs, ACTIVE, self.active.as_deref())?;
            unchanged(self.fs, BACKUP, Some(&self.backup))
        };
        verify()?;
        let preserved_active = if self.active.is_some() {
            let name = random_name("vault.rsk.failed")?;
            self.fs.link_noreplace(ACTIVE, &name)?;
            self.fs.sync_dir()?;
            Some(name)
        } else {
            None
        };
        publish(self.fs, ACTIVE, &self.backup, self.active.is_none(), || {
            verify()?;
            if let Some(name) = &preserved_active {
                unchanged(self.fs, name, self.active.as_deref())?;
            }
            Ok(())
        })?;
        Ok(RecoveryReport { preserved_active })
    }
}

fn lock<F: Filesystem>(fs: &F) -> Result<F::LockGuard, StoreError> {
    fs.lock(LOCK).map_err(StoreError::Lock)
}

fn read(fs: &impl Filesystem, name: &str) -> Result<Vec<u8>, GenerationError> {
    fs.read(name, MAX_FILE_LEN).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            GenerationError::Missing
        } else {
            GenerationError::Io(error)
        }
    })
}

fn unchanged(fs: &impl Filesystem, name: &str, expected: Option<&[u8]>) -> Result<(), StoreError> {
    if !fs.matches(name, expected)? {
        return Err(StoreError::Changed);
    }
    Ok(())
}

fn random_name(prefix: &str) -> Result<String, VaultError> {
    let mut suffix = [0; 16];
    getrandom::fill(&mut suffix).map_err(|_| VaultError::RandomnessUnavailable)?;
    Ok(format!("{prefix}.{:032x}", u128::from_be_bytes(suffix)))
}

fn publish<F: Filesystem>(
    fs: &F,
    destination: &str,
    bytes: &[u8],
    no_replace: bool,
    verify: impl FnOnce() -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let temp = random_name(".vault.rsk.tmp")?;
    let mut file = fs.open_exclusive(&temp)?;
    let result = (|| {
        fs.write(&mut file, bytes)?;
        fs.sync_file(&file)?;
        fs.close(file)?;
        verify()?;
        if no_replace {
            match fs.rename_noreplace(&temp, destination) {
                Ok(()) => {}
                Err(error)
                    if destination == ACTIVE && error.kind() == io::ErrorKind::AlreadyExists =>
                {
                    return Err(StoreError::AlreadyExists);
                }
                Err(error) => return Err(error.into()),
            }
        } else {
            fs.rename(&temp, destination)?;
        }
        fs.sync_dir().map_err(StoreError::PublicationUncertain)
    })();
    if result.is_err() {
        // The temporary name belongs to this call. Cleanup cannot make a failed publication succeed.
        let _ = fs.remove(&temp);
    }
    result
}
