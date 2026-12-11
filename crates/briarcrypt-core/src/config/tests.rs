use proptest::prelude::*;

use super::*;

fn home() -> Environment {
    Environment {
        home: Some("/home/example".into()),
        ..Environment::default()
    }
}

fn winning<T>(mask: u8, cli: T, env: T, file: T, default: T) -> (T, Source) {
    if mask & 1 != 0 {
        (cli, Source::CommandLine)
    } else if mask & 2 != 0 {
        (env, Source::Environment)
    } else if mask & 4 != 0 {
        (file, Source::File)
    } else {
        (default, Source::Default)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Feature: briarcrypt, Property 17: Configuration precedence
    #[test]
    fn every_setting_uses_its_own_precedence(
        masks in any::<[u8; 3]>(),
        clipboard in 5..=90u64,
        autolock in 10..=900u64,
    ) {
        let [vault_mask, clip_mask, lock_mask] = masks;
        let cli = Options {
            vault: (vault_mask & 1 != 0).then(|| PathBuf::from("cli-vault")),
            clipboard_seconds: (clip_mask & 1 != 0).then_some(clipboard),
            autolock_seconds: (lock_mask & 1 != 0).then_some(autolock),
        };
        let env = Environment {
            vault: (vault_mask & 2 != 0).then(|| PathBuf::from("env-vault")),
            clipboard_seconds: (clip_mask & 2 != 0).then(|| (clipboard + 100).to_string().into()),
            autolock_seconds: (lock_mask & 2 != 0).then(|| (autolock + 1000).to_string().into()),
            ..home()
        };
        let mut text = String::new();
        if vault_mask & 4 != 0 { text.push_str("vault = 'file-vault'\n"); }
        if clip_mask & 4 != 0 { text.push_str(&format!("clipboard_seconds = {}\n", clipboard + 200)); }
        if lock_mask & 4 != 0 { text.push_str(&format!("autolock_seconds = {}\n", autolock + 2000)); }

        let config = Config::resolve(cli, &env, ConfigFile::parse(&text).unwrap(), Platform::Linux).unwrap();
        let (vault, source) = winning(vault_mask, "cli-vault", "env-vault", "file-vault", "/home/example/.local/share/briarcrypt");
        prop_assert_eq!((config.vault.value, config.vault.source), (PathBuf::from(vault), source));
        prop_assert_eq!((config.clipboard_seconds.value, config.clipboard_seconds.source), winning(clip_mask, clipboard, clipboard + 100, clipboard + 200, 45));
        prop_assert_eq!((config.autolock_seconds.value, config.autolock_seconds.source), winning(lock_mask, autolock, autolock + 1000, autolock + 2000, 300));
    }
}

#[test]
fn platform_paths_follow_xdg_and_macos_conventions() {
    let mut env = Environment {
        xdg_config_home: Some("/cfg".into()),
        xdg_data_home: Some("/data".into()),
        ..home()
    };
    assert_eq!(
        env.config_path(Platform::Linux),
        Some("/cfg/briarcrypt/config.toml".into())
    );
    let resolve = |env: &Environment, platform| {
        Config::resolve(Options::default(), env, ConfigFile::default(), platform)
            .unwrap()
            .vault
            .value
    };
    assert_eq!(
        resolve(&env, Platform::Linux),
        Path::new("/data/briarcrypt")
    );
    assert_eq!(
        env.config_path(Platform::MacOs),
        Some("/home/example/Library/Application Support/briarcrypt/config.toml".into())
    );
    assert_eq!(
        resolve(&env, Platform::MacOs),
        Path::new("/home/example/Library/Application Support/briarcrypt")
    );
    env.xdg_data_home = Some("relative-data".into());
    env.xdg_config_home = Some("relative-config".into());
    assert_eq!(
        env.config_path(Platform::Linux),
        Some("/home/example/.config/briarcrypt/config.toml".into())
    );
    assert_eq!(
        resolve(&env, Platform::Linux),
        Path::new("/home/example/.local/share/briarcrypt")
    );
}

#[test]
fn validates_bounds_without_echoing_invalid_values() {
    for (clipboard_seconds, autolock_seconds) in [(5, 10), (600, 3600)] {
        let cli = Options {
            clipboard_seconds: Some(clipboard_seconds),
            autolock_seconds: Some(autolock_seconds),
            ..Options::default()
        };
        let config = Config::resolve(cli, &home(), ConfigFile::default(), Platform::Linux).unwrap();
        assert_eq!(config.clipboard_seconds.value, clipboard_seconds);
        assert_eq!(config.autolock_seconds.value, autolock_seconds);
    }
    let env = Environment {
        clipboard_seconds: Some("do not echo this synthetic value".into()),
        ..home()
    };
    let file = ConfigFile::parse("clipboard_seconds = 45").unwrap();
    let error = Config::resolve(Options::default(), &env, file, Platform::Linux)
        .err()
        .unwrap();
    assert_eq!(
        error,
        ConfigError::Invalid {
            setting: Setting::ClipboardSeconds,
            source: Source::Environment
        }
    );
    assert_eq!(
        error.to_string(),
        "invalid clipboard_seconds from the environment: expected 5 to 600 seconds"
    );
    assert!(!format!("{error:?}").contains("synthetic"));

    let env = Environment {
        clipboard_seconds: Some("45".into()),
        ..home()
    };
    for invalid in [4, 601] {
        let cli = Options {
            clipboard_seconds: Some(invalid),
            ..Options::default()
        };
        assert_eq!(
            Config::resolve(cli, &env, ConfigFile::default(), Platform::Linux).err(),
            Some(ConfigError::Invalid {
                setting: Setting::ClipboardSeconds,
                source: Source::CommandLine
            })
        );
    }
    for invalid in ["9", "3601", "'wrong type'", "-1"] {
        let file = ConfigFile::parse(&format!("autolock_seconds = {invalid}")).unwrap();
        assert_eq!(
            Config::resolve(Options::default(), &home(), file, Platform::Linux).err(),
            Some(ConfigError::Invalid {
                setting: Setting::AutolockSeconds,
                source: Source::File
            })
        );
    }
}

#[test]
fn shadowed_values_do_not_require_validation_but_unknown_keys_are_rejected() {
    let env = Environment {
        clipboard_seconds: Some("not a number".into()),
        autolock_seconds: Some("301".into()),
        ..home()
    };
    let file =
        ConfigFile::parse("clipboard_seconds = 9999\nautolock_seconds = ['wrong type']").unwrap();
    let cli = Options {
        clipboard_seconds: Some(46),
        ..Options::default()
    };
    let config = Config::resolve(cli, &env, file, Platform::Linux).unwrap();
    assert_eq!(
        (
            config.clipboard_seconds.value,
            config.clipboard_seconds.source
        ),
        (46, Source::CommandLine)
    );
    assert_eq!(
        (
            config.autolock_seconds.value,
            config.autolock_seconds.source
        ),
        (301, Source::Environment)
    );

    for text in [
        "master_password = 'synthetic credential'",
        "vault = 'unterminated synthetic credential",
    ] {
        let error = ConfigFile::parse(text).err().unwrap();
        assert_eq!(error, ConfigError::invalid_file());
        assert!(!format!("{error} {error:?}").contains("synthetic"));
    }
}

#[test]
fn missing_home_is_only_an_error_if_the_default_vault_is_needed() {
    let env = Environment::default();
    assert_eq!(
        Config::resolve(
            Options::default(),
            &env,
            ConfigFile::default(),
            Platform::Linux
        )
        .err(),
        Some(ConfigError::Invalid {
            setting: Setting::Vault,
            source: Source::Default
        })
    );
    for vault in [PathBuf::new(), PathBuf::from("contains\0nul")] {
        let cli = Options {
            vault: Some(vault),
            ..Options::default()
        };
        assert_eq!(
            Config::resolve(cli, &home(), ConfigFile::default(), Platform::Linux).err(),
            Some(ConfigError::Invalid {
                setting: Setting::Vault,
                source: Source::CommandLine
            })
        );
    }
    let cli = Options {
        vault: Some("./chosen-vault".into()),
        ..Options::default()
    };
    let config = Config::resolve(cli, &env, ConfigFile::default(), Platform::Linux).unwrap();
    assert_eq!(config.vault.value, Path::new("./chosen-vault"));
    assert_eq!(config.clipboard_seconds.value, 45);
    assert_eq!(config.autolock_seconds.value, 300);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod files {
    use std::{
        fs,
        os::unix::{
            ffi::OsStringExt,
            fs::{PermissionsExt, symlink},
        },
    };

    use super::*;

    #[test]
    fn creates_and_loads_a_private_config_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let env = Environment {
            home: Some(dir.path().to_path_buf()),
            ..Environment::default()
        };
        let platform = if cfg!(target_os = "macos") {
            Platform::MacOs
        } else {
            Platform::Linux
        };
        let path = env.config_path(platform).unwrap();
        let defaults = Config::load_with(Options::default(), &env, platform).unwrap();
        assert_eq!(defaults.vault.source, Source::Default);
        assert!(!path.exists());

        let invalid = Options {
            clipboard_seconds: Some(601),
            ..Options::default()
        };
        assert_eq!(
            ConfigFile::create(&path, &invalid),
            Err(ConfigError::Invalid {
                setting: Setting::ClipboardSeconds,
                source: Source::File,
            })
        );
        assert!(!path.exists());

        let values = Options {
            vault: Some("folder with spaces/briarcrypt".into()),
            clipboard_seconds: Some(91),
            ..Options::default()
        };
        ConfigFile::create(&path, &values).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(matches!(
            ConfigFile::create(&path, &Options::default()),
            Err(ConfigError::FileIo {
                kind: io::ErrorKind::AlreadyExists,
                ..
            })
        ));
        let config = Config::load_with(Options::default(), &env, platform).unwrap();
        assert_eq!(
            config.vault.value,
            Path::new("folder with spaces/briarcrypt")
        );
        assert_eq!(config.vault.source, Source::File);
        assert_eq!(config.clipboard_seconds.value, 91);
        assert_eq!(config.autolock_seconds.source, Source::Default);
    }

    #[test]
    fn refuses_symlinks_insecure_modes_and_oversized_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        ConfigFile::create(&path, &Options::default()).unwrap();
        let alias = dir.path().join("alias.toml");
        symlink(&path, &alias).unwrap();
        assert!(ConfigFile::read(&alias).is_err());
        assert!(ConfigFile::create(&alias, &Options::default()).is_err());
        assert!(
            fs::symlink_metadata(&alias)
                .unwrap()
                .file_type()
                .is_symlink()
        );

        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            ConfigFile::read(&path).err(),
            Some(ConfigError::FilePermissions)
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        fs::write(&path, vec![b' '; MAX_FILE_BYTES + 1]).unwrap();
        assert_eq!(
            ConfigFile::read(&path).err(),
            Some(ConfigError::invalid_file())
        );
        fs::write(&path, [0xff]).unwrap();
        assert_eq!(
            ConfigFile::read(&path).err(),
            Some(ConfigError::invalid_file())
        );
    }

    #[test]
    fn preserves_non_utf8_vault_paths_and_rejects_non_utf8_intervals() {
        let path = PathBuf::from(OsString::from_vec(vec![b'v', 0xff]));
        let env = Environment {
            vault: Some(path.clone()),
            ..home()
        };
        let resolved = Config::resolve(
            Options::default(),
            &env,
            ConfigFile::default(),
            Platform::Linux,
        )
        .unwrap();
        assert_eq!(resolved.vault.value, path);
        let env = Environment {
            clipboard_seconds: Some(OsString::from_vec(vec![0xff])),
            ..env
        };
        assert_eq!(
            Config::resolve(
                Options::default(),
                &env,
                ConfigFile::default(),
                Platform::Linux
            )
            .err(),
            Some(ConfigError::Invalid {
                setting: Setting::ClipboardSeconds,
                source: Source::Environment
            })
        );
    }
}
