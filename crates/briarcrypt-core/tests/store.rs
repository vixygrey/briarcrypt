#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs, io,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
};

use briarcrypt_core::{
    fsx::{Filesystem, OsFilesystem},
    model::{
        change::{Change, ChangeResult, RecordDraft},
        data::{Note, RecordData},
        record::RecordTimestamp,
        secret::SecretText,
    },
    vault::{
        service::{PASSWORD_LOSS_WARNING, WeakPassword},
        store::{GenerationError, StoreError, VaultStore},
    },
};

fn directory() -> (tempfile::TempDir, PathBuf) {
    let parent = tempfile::tempdir().unwrap();
    let path = fs::canonicalize(parent.path()).unwrap().join("vault");
    (parent, path)
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

#[test]
fn first_creation_is_private_and_cannot_replace_a_generation() {
    let (_parent, path) = directory();
    let mut store = VaultStore::open(&path, true).unwrap();
    assert_eq!(
        store.create("first", WeakPassword::Allow).unwrap(),
        PASSWORD_LOSS_WARNING
    );
    let primary = path.join("vault.rsk");
    let initial = fs::read(&primary).unwrap();
    assert_eq!(mode(&path), 0o700);
    assert_eq!(mode(&primary), 0o600);
    assert_eq!(mode(&path.join("vault.lock")), 0o600);
    assert!(!path.join("vault.rsk.bak").exists());
    assert!(matches!(
        store.create("second", WeakPassword::Allow),
        Err(StoreError::AlreadyExists)
    ));

    let fs = OsFilesystem::open(&path, false).unwrap();
    let mut staged = fs.open_exclusive("staged").unwrap();
    assert_eq!(mode(&path.join("staged")), 0o600);
    fs.write(&mut staged, b"competing creation").unwrap();
    fs.sync_file(&staged).unwrap();
    fs.close(staged).unwrap();
    assert_eq!(
        fs.rename_noreplace("staged", "vault.rsk")
            .unwrap_err()
            .kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(std::fs::read(&primary).unwrap(), initial);
    assert_eq!(
        fs.link_noreplace("vault.rsk", "staged").unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(
        std::fs::read(path.join("staged")).unwrap(),
        b"competing creation"
    );

    let _guard = fs.lock("vault.lock").unwrap();
    assert!(
        matches!(store.change_password("first", "second", None, WeakPassword::Allow), Err(StoreError::Lock(error)) if error.kind() == io::ErrorKind::WouldBlock)
    );
    assert_eq!(std::fs::read(&primary).unwrap(), initial);
    assert!(!path.join("vault.rsk.bak").exists());
}

#[test]
fn rejects_symlink_components_and_unexpected_directory_entries() {
    let (_parent, path) = directory();
    let mut store = VaultStore::open(&path, true).unwrap();
    let link = path.with_file_name("link");
    symlink(&path, &link).unwrap();
    assert!(VaultStore::open(&link, false).is_err());
    assert!(VaultStore::open(&link.join("child"), true).is_err());
    assert!(!path.join("child").exists());

    let outside = path.with_file_name("outside");
    fs::write(&outside, b"untouched").unwrap();
    let lock = path.join("vault.lock");
    symlink(&outside, &lock).unwrap();
    assert!(matches!(
        store.create("first", WeakPassword::Allow),
        Err(StoreError::Lock(_))
    ));
    fs::remove_file(&lock).unwrap();
    let primary = path.join("vault.rsk");
    symlink(&outside, &primary).unwrap();
    assert!(matches!(
        store.create("first", WeakPassword::Allow),
        Err(StoreError::Io(_))
    ));
    assert!(matches!(
        store.unlock("first"),
        Err(StoreError::Open(GenerationError::Io(_)))
    ));
    let backend = OsFilesystem::open(&path, false).unwrap();
    assert!(backend.link_noreplace("vault.rsk", "diagnostic").is_err());
    assert!(!path.join("diagnostic").exists());
    fs::remove_file(&primary).unwrap();
    fs::create_dir(&primary).unwrap();
    assert!(matches!(
        store.unlock("first"),
        Err(StoreError::Open(GenerationError::Io(_)))
    ));
    assert_eq!(fs::read(&outside).unwrap(), b"untouched");

    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(VaultStore::open(&path, false), Err(StoreError::Io(error)) if error.kind() == io::ErrorKind::PermissionDenied)
    );
}

#[test]
fn recovery_is_explicit_preserves_diagnostics_and_rejects_stale_plans() {
    let (_parent, path) = directory();
    let mut store = VaultStore::open(&path, true).unwrap();
    store.create("first", WeakPassword::Allow).unwrap();
    let primary = path.join("vault.rsk");
    let backup = path.join("vault.rsk.bak");
    let original = fs::read(&primary).unwrap();
    store
        .change_password("first", "second", None, WeakPassword::Allow)
        .unwrap();
    assert_eq!(fs::read(&backup).unwrap(), original);
    assert_eq!(mode(&backup), 0o600);
    let broken = &fs::read(&primary).unwrap()[..20];
    fs::write(&primary, broken).unwrap();
    assert!(matches!(store.unlock("first"), Err(StoreError::Open(_))));
    assert!(
        store
            .change_password("first", "third", None, WeakPassword::Allow)
            .is_err()
    );
    assert_eq!(fs::read(&backup).unwrap(), original);

    let plan = store.prepare_recovery("first").unwrap();
    assert!(plan.warning().contains("lose recent changes"));
    assert_eq!(fs::read(&primary).unwrap(), broken);
    fs::write(&primary, &broken[..10]).unwrap();
    assert!(matches!(plan.restore(), Err(StoreError::Changed)));
    assert_eq!(fs::read(&primary).unwrap(), &broken[..10]);

    let foreign = b"foreign plaintext, not a vault";
    fs::write(&primary, foreign).unwrap();
    let original_file = fs::metadata(&primary).unwrap();

    let restored = store.prepare_recovery("first").unwrap().restore().unwrap();
    let diagnostic = path.join(restored.preserved_active.unwrap());
    assert_eq!(fs::read(&diagnostic).unwrap(), foreign);
    let preserved_file = fs::metadata(&diagnostic).unwrap();
    assert_eq!(
        (preserved_file.dev(), preserved_file.ino()),
        (original_file.dev(), original_file.ino())
    );
    assert_eq!(mode(&diagnostic), 0o600);
    assert_eq!(fs::read(&primary).unwrap(), original);
    assert_eq!(fs::read(&backup).unwrap(), original);

    fs::remove_file(&primary).unwrap();
    assert!(matches!(
        store.create("third", WeakPassword::Allow),
        Err(StoreError::AlreadyExists)
    ));
    assert!(
        store
            .prepare_recovery("first")
            .unwrap()
            .restore()
            .unwrap()
            .preserved_active
            .is_none()
    );
    assert_eq!(fs::read(&primary).unwrap(), original);

    fs::write(&primary, broken).unwrap();
    fs::write(&backup, &broken[..10]).unwrap();
    assert!(matches!(
        store.prepare_recovery("first"),
        Err(StoreError::RecoveryUnavailable { .. })
    ));
    assert_eq!(fs::read(&primary).unwrap(), broken);
    assert_eq!(fs::read(&backup).unwrap(), &broken[..10]);
}

#[test]
fn record_apply_publishes_only_encrypted_generations() {
    let (_parent, path) = directory();
    let mut writer = VaultStore::open(&path, true).unwrap();
    let password = "synthetic store fixture";
    writer.create(password, WeakPassword::Allow).unwrap();
    let active = path.join("vault.rsk");
    let empty = fs::read(&active).unwrap();
    let now = RecordTimestamp::from_unix_seconds(1_800_000_000).unwrap();
    let secret = "secret note body, not a searchable field";
    let result = writer
        .apply(
            password,
            Change::Add(RecordDraft {
                name: SecretText::new("Test note".into()),
                tags: Vec::new(),
                description: SecretText::new(String::new()),
                notes: SecretText::new(String::new()),
                custom_fields: Vec::new(),
                expires_at: None,
                data: RecordData::Note(Note {
                    body: SecretText::new(secret.into()),
                }),
            }),
            now,
        )
        .unwrap();
    let ChangeResult::Added(id) = result else {
        panic!("expected an added record")
    };
    let backup = path.join("vault.rsk.bak");
    assert_eq!(fs::read(&backup).unwrap(), empty);
    let populated = fs::read(&active).unwrap();
    assert!(
        !populated
            .windows(secret.len())
            .any(|bytes| bytes == secret.as_bytes())
    );

    let mut reopened = VaultStore::open(&path, false).unwrap();
    let unlocked = reopened.unlock(password).unwrap();
    let note = unlocked.resolve("TEST NOTE").unwrap();
    assert_eq!(note.id(), id);
    let RecordData::Note(payload) = note.data() else {
        panic!("expected a note")
    };
    assert_eq!(payload.body.expose(), secret);
    assert!(unlocked.search(secret).is_empty());
    assert_eq!(
        reopened
            .apply(
                password,
                Change::Delete {
                    id,
                    expected: note.version()
                },
                now
            )
            .unwrap(),
        ChangeResult::Deleted(id)
    );
    assert_eq!(fs::read(&backup).unwrap(), populated);
    let unlocked = reopened.unlock(password).unwrap();
    assert_eq!(unlocked.snapshot().revision(), 2);
    assert!(unlocked.resolve(&id.to_string()).is_err());
}
