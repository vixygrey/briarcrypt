//! Non-secret settings shared by the CLI and TUI.

use std::{
    env,
    ffi::{OsStr, OsString},
    fmt, io,
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;

const MAX_FILE_BYTES: usize = 64 * 1024;
const CLIPBOARD: RangeInclusive<u64> = 5..=600;
const AUTOLOCK: RangeInclusive<u64> = 10..=3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    CommandLine,
    Environment,
    File,
    Default,
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::CommandLine => "command line",
            Self::Environment => "environment",
            Self::File => "config file",
            Self::Default => "built-in default",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Vault,
    ClipboardSeconds,
    AutolockSeconds,
    File,
}

impl fmt::Display for Setting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Vault => "vault",
            Self::ClipboardSeconds => "clipboard_seconds",
            Self::AutolockSeconds => "autolock_seconds",
            Self::File => "configuration file",
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    Invalid {
        setting: Setting,
        source: Source,
    },
    FilePermissions,
    FileIo {
        operation: &'static str,
        kind: io::ErrorKind,
    },
}

impl ConfigError {
    const fn invalid_file() -> Self {
        Self::Invalid {
            setting: Setting::File,
            source: Source::File,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { setting, source } => {
                if *setting == Setting::File {
                    return f.write_str("invalid configuration file");
                }
                write!(f, "invalid {setting} from the {source}")?;
                match setting {
                    Setting::ClipboardSeconds => f.write_str(": expected 5 to 600 seconds"),
                    Setting::AutolockSeconds => f.write_str(": expected 10 to 3600 seconds"),
                    Setting::Vault | Setting::File => Ok(()),
                }
            }
            Self::FilePermissions => f.write_str(
                "configuration file must be a private regular file owned by the current user",
            ),
            Self::FileIo { operation, kind } => write!(
                f,
                "could not {operation} configuration file: {}",
                io::Error::from(*kind)
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

/// The supported command-line overrides and fields that can be written to a config file.
#[derive(Default)]
pub struct Options {
    pub vault: Option<PathBuf>,
    pub clipboard_seconds: Option<u64>,
    pub autolock_seconds: Option<u64>,
}

/// Only the non-secret environment variables recognized by the resolver.
#[derive(Default)]
pub struct Environment {
    pub home: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_config_home: Option<PathBuf>,
    pub vault: Option<PathBuf>,
    pub clipboard_seconds: Option<OsString>,
    pub autolock_seconds: Option<OsString>,
}

impl Environment {
    pub fn capture() -> Self {
        Self {
            home: env::var_os("HOME").map(PathBuf::from),
            xdg_data_home: env::var_os("XDG_DATA_HOME").map(PathBuf::from),
            xdg_config_home: env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
            vault: env::var_os("BRIARCRYPT_VAULT").map(PathBuf::from),
            clipboard_seconds: env::var_os("BRIARCRYPT_CLIPBOARD_SECONDS"),
            autolock_seconds: env::var_os("BRIARCRYPT_AUTOLOCK_SECONDS"),
        }
    }

    pub fn config_path(&self, platform: Platform) -> Option<PathBuf> {
        self.platform_directory(platform, self.xdg_config_home.as_deref(), ".config")
            .map(|base| base.join("briarcrypt/config.toml"))
    }

    fn default_vault(&self, platform: Platform) -> Option<PathBuf> {
        self.platform_directory(platform, self.xdg_data_home.as_deref(), ".local/share")
            .map(|base| base.join("briarcrypt"))
    }

    fn platform_directory(
        &self,
        platform: Platform,
        xdg: Option<&Path>,
        fallback: &str,
    ) -> Option<PathBuf> {
        let home = self.home.as_deref().filter(|path| path.is_absolute());
        match platform {
            Platform::Linux => xdg
                .filter(|path| path.is_absolute())
                .map(Path::to_path_buf)
                .or_else(|| home.map(|path| path.join(fallback))),
            Platform::MacOs => home.map(|path| path.join("Library/Application Support")),
        }
    }
}

/// A parsed config file. Invalid setting types keep only an error marker, not the raw value.
#[derive(Default)]
pub struct ConfigFile {
    vault: Option<Result<PathBuf, ()>>,
    clipboard_seconds: Option<Result<u64, ()>>,
    autolock_seconds: Option<Result<u64, ()>>,
}

impl ConfigFile {
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        if text.len() > MAX_FILE_BYTES {
            return Err(ConfigError::invalid_file());
        }
        let mut values: toml::Table =
            toml::from_str(text).map_err(|_| ConfigError::invalid_file())?;
        let vault = values
            .remove("vault")
            .map(|value| value.as_str().map(PathBuf::from).ok_or(()));
        let clipboard_seconds = values.remove("clipboard_seconds").map(toml_seconds);
        let autolock_seconds = values.remove("autolock_seconds").map(toml_seconds);
        if !values.is_empty() {
            return Err(ConfigError::invalid_file());
        }
        Ok(Self {
            vault,
            clipboard_seconds,
            autolock_seconds,
        })
    }
}

pub struct Resolved<T> {
    pub value: T,
    pub source: Source,
}

pub struct Config {
    pub vault: Resolved<PathBuf>,
    pub clipboard_seconds: Resolved<u64>,
    pub autolock_seconds: Resolved<u64>,
}

impl Config {
    /// Selects and validates only the winning value for each setting.
    pub fn resolve(
        cli: Options,
        env: &Environment,
        file: ConfigFile,
        platform: Platform,
    ) -> Result<Self, ConfigError> {
        Ok(Self {
            vault: select(
                cli.vault,
                || env.vault.as_deref().map(|path| Ok(path.to_path_buf())),
                file.vault,
                || env.default_vault(platform),
                Setting::Vault,
                |path| valid_vault(path),
            )?,
            clipboard_seconds: select(
                cli.clipboard_seconds,
                || env.clipboard_seconds.as_deref().map(env_seconds),
                file.clipboard_seconds,
                || Some(45),
                Setting::ClipboardSeconds,
                |value| CLIPBOARD.contains(value),
            )?,
            autolock_seconds: select(
                cli.autolock_seconds,
                || env.autolock_seconds.as_deref().map(env_seconds),
                file.autolock_seconds,
                || Some(300),
                Setting::AutolockSeconds,
                |value| AUTOLOCK.contains(value),
            )?,
        })
    }
}

fn select<T>(
    cli: Option<T>,
    env: impl FnOnce() -> Option<Result<T, ()>>,
    file: Option<Result<T, ()>>,
    default: impl FnOnce() -> Option<T>,
    setting: Setting,
    valid: impl FnOnce(&T) -> bool,
) -> Result<Resolved<T>, ConfigError> {
    let (value, source) = if let Some(value) = cli {
        (Ok(value), Source::CommandLine)
    } else if let Some(value) = env() {
        (value, Source::Environment)
    } else if let Some(value) = file {
        (value, Source::File)
    } else {
        (default().ok_or(()), Source::Default)
    };
    match value {
        Ok(value) if valid(&value) => Ok(Resolved { value, source }),
        _ => Err(ConfigError::Invalid { setting, source }),
    }
}

fn valid_vault(path: &Path) -> bool {
    !path.as_os_str().is_empty() && !path.as_os_str().as_encoded_bytes().contains(&0)
}

fn toml_seconds(value: toml::Value) -> Result<u64, ()> {
    value
        .as_integer()
        .and_then(|number| u64::try_from(number).ok())
        .ok_or(())
}

fn env_seconds(value: &OsStr) -> Result<u64, ()> {
    value.to_str().and_then(|text| text.parse().ok()).ok_or(())
}

#[cfg(test)]
mod tests;
