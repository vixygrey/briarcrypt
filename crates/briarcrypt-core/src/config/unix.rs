use std::{
    fs::{DirBuilder, File, Permissions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::Path,
};

use rustix::{fs, io::Errno, process::geteuid};
use zeroize::Zeroizing;

use super::{
    AUTOLOCK, CLIPBOARD, Config, ConfigError, ConfigFile, Environment, MAX_FILE_BYTES, Options,
    Platform, Setting, Source, valid_vault,
};

impl Config {
    /// Resolves this process's configuration without creating or changing any file.
    pub fn load(cli: Options) -> Result<Self, ConfigError> {
        #[cfg(target_os = "linux")]
        let platform = Platform::Linux;
        #[cfg(target_os = "macos")]
        let platform = Platform::MacOs;
        Self::load_with(cli, &Environment::capture(), platform)
    }

    pub fn load_with(
        cli: Options,
        env: &Environment,
        platform: Platform,
    ) -> Result<Self, ConfigError> {
        let file = match env.config_path(platform) {
            Some(path) => ConfigFile::read(&path)?,
            None => ConfigFile::default(),
        };
        Self::resolve(cli, env, file, platform)
    }
}

impl ConfigFile {
    /// A missing file is an empty layer. An existing file must be private and regular.
    pub fn read(path: &Path) -> Result<Self, ConfigError> {
        let fd = match fs::open(
            path,
            fs::OFlags::RDONLY | fs::OFlags::CLOEXEC | fs::OFlags::NONBLOCK | fs::OFlags::NOFOLLOW,
            fs::Mode::empty(),
        ) {
            Ok(fd) => fd,
            Err(Errno::NOENT) => return Ok(Self::default()),
            Err(error) => return Err(file_io("read", error.into())),
        };
        let stat = fs::fstat(&fd).map_err(|error| file_io("read", error.into()))?;
        if fs::FileType::from_raw_mode(stat.st_mode) != fs::FileType::RegularFile
            || stat.st_uid != geteuid().as_raw()
            || fs::Mode::from_raw_mode(stat.st_mode).intersects(fs::Mode::RWXG | fs::Mode::RWXO)
        {
            return Err(ConfigError::FilePermissions);
        }
        let size = usize::try_from(stat.st_size)
            .ok()
            .filter(|&size| size <= MAX_FILE_BYTES)
            .ok_or_else(ConfigError::invalid_file)?;
        let mut file = File::from(fd);
        let mut bytes = Zeroizing::new(vec![0; size]);
        file.read_exact(&mut bytes)
            .map_err(|error| file_io("read", error))?;
        let mut extra = Zeroizing::new([0]);
        match file.read_exact(&mut *extra) {
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {}
            Err(error) => return Err(file_io("read", error)),
            Ok(()) => return Err(ConfigError::invalid_file()),
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| ConfigError::invalid_file())?;
        Self::parse(text)
    }

    /// Creates a mode-0600 file from supported settings without replacing an existing path.
    pub fn create(path: &Path, options: &Options) -> Result<(), ConfigError> {
        let mut table = toml::Table::new();
        if let Some(vault) = &options.vault {
            let text =
                vault
                    .to_str()
                    .filter(|_| valid_vault(vault))
                    .ok_or(ConfigError::Invalid {
                        setting: Setting::Vault,
                        source: Source::File,
                    })?;
            table.insert("vault".into(), toml::Value::String(text.to_owned()));
        }
        for (key, setting, value, bounds) in [
            (
                "clipboard_seconds",
                Setting::ClipboardSeconds,
                options.clipboard_seconds,
                CLIPBOARD,
            ),
            (
                "autolock_seconds",
                Setting::AutolockSeconds,
                options.autolock_seconds,
                AUTOLOCK,
            ),
        ] {
            if let Some(value) = value {
                if !bounds.contains(&value) {
                    return Err(ConfigError::Invalid {
                        setting,
                        source: Source::File,
                    });
                }
                table.insert(key.into(), toml::Value::Integer(value as i64));
            }
        }
        let text = toml::to_string(&table).map_err(|_| ConfigError::invalid_file())?;
        if text.len() > MAX_FILE_BYTES {
            return Err(ConfigError::invalid_file());
        }

        let parent = path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|error| file_io("create", error))?;
        let mut temp =
            tempfile::NamedTempFile::new_in(parent).map_err(|error| file_io("create", error))?;
        temp.as_file()
            .set_permissions(Permissions::from_mode(0o600))
            .map_err(|error| file_io("create", error))?;
        temp.write_all(text.as_bytes())
            .map_err(|error| file_io("write", error))?;
        temp.as_file()
            .sync_all()
            .map_err(|error| file_io("write", error))?;
        temp.persist_noclobber(path)
            .map_err(|error| file_io("create", error.error))?;
        Ok(())
    }
}

fn file_io(operation: &'static str, error: io::Error) -> ConfigError {
    ConfigError::FileIo {
        operation,
        kind: error.kind(),
    }
}
