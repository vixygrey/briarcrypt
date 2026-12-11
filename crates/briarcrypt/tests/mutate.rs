#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Output, Stdio},
};

use briarcrypt_core::{
    model::{
        change::{Change, ChangeResult, RecordDraft},
        data::{RecordData, RecordKind},
    },
    vault::{service::WeakPassword, store::VaultStore},
};

const PASSWORD: &str = "purple chalk humid crane orchard";

fn invoke(dir: &Path, args: &[&str], password: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_briarcrypt"))
        .env_clear()
        .arg("--vault")
        .arg(dir)
        .args(args)
        .arg("--password-stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(password.as_bytes()) {
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
}

#[test]
fn edit_preserves_identity_and_history_and_rm_warns_about_the_backup() {
    let home = tempfile::tempdir().unwrap();
    let root = home.path().canonicalize().unwrap();
    let dir = root.join("vault");
    let active = dir.join("vault.rsk");
    let mut store = VaultStore::open(&dir, true).unwrap();
    store.create(PASSWORD, WeakPassword::Allow).unwrap();
    let initial = RecordDraft::from_json(RecordKind::Login, br#"{"name":"Example","data":{"username":"old user","password":"previous synthetic secret","urls":[],"password_history":[]}}"#).unwrap();
    let created = "2026-01-01T00:00:00Z".parse().unwrap();
    let ChangeResult::Added(id) = store
        .apply(PASSWORD, Change::Add(initial), created)
        .unwrap()
    else {
        panic!("expected a record")
    };
    let file = root.join("replacement.json");
    fs::write(&file, br#"{"name":"Renamed","data":{"username":"updated user","password":"new synthetic secret","urls":[],"password_history":[]}}"#).unwrap();
    let before = fs::read(&active).unwrap();
    for (args, password, status) in [
        (vec!["edit", "Example", "--from-json", "-"], PASSWORD, 2),
        (
            vec!["edit", "missing", "--from-json", file.to_str().unwrap()],
            PASSWORD,
            11,
        ),
        (vec!["rm", "Example"], "incorrect", 10),
    ] {
        let result = invoke(&dir, &args, password);
        assert_eq!(result.status.code(), Some(status), "{result:?}");
        assert!(result.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&result.stderr).contains("synthetic secret"));
        assert_eq!(fs::read(&active).unwrap(), before);
    }
    let result = invoke(
        &dir,
        &["edit", "EXAMPLE", "--from-json", file.to_str().unwrap()],
        PASSWORD,
    );
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, format!("{id}\n").as_bytes());
    assert!(result.stderr.is_empty());
    let unlocked = store.unlock(PASSWORD).unwrap();
    let record = unlocked.resolve("Renamed").unwrap();
    assert_eq!(record.id(), id);
    assert_eq!(record.fields().created_at, created);
    let RecordData::Login(login) = record.data() else {
        panic!("expected a login")
    };
    assert_eq!(login.password.expose(), "new synthetic secret");
    assert_eq!(
        login.password_history[0].value.expose(),
        "previous synthetic secret"
    );
    assert_eq!(login.password_history.len(), 1);
    let edited = fs::read(&active).unwrap();
    let removed = invoke(&dir, &["rm", &id.to_string()], PASSWORD);
    assert!(removed.status.success(), "{removed:?}");
    assert!(removed.stdout.is_empty());
    assert!(String::from_utf8_lossy(&removed.stderr).contains("backups and Git history"));
    assert!(
        store
            .unlock(PASSWORD)
            .unwrap()
            .snapshot()
            .records()
            .is_empty()
    );
    assert_eq!(fs::read(dir.join("vault.rsk.bak")).unwrap(), edited);
    let empty = fs::read(&active).unwrap();
    let absent = invoke(&dir, &["rm", "Renamed"], PASSWORD);
    assert_eq!(absent.status.code(), Some(11));
    assert_eq!(fs::read(active).unwrap(), empty);
}
