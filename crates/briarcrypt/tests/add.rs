#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Output, Stdio},
};

use briarcrypt_core::{model::data::RecordData, vault::store::VaultStore};

const PASSWORD: &str = "purple chalk humid crane orchard";
const DOCUMENT: &[u8] = br#"{"name":"Entry","data":{"body":"private fixture value"}}"#;

fn command(dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_briarcrypt"));
    cmd.env_clear().arg("--vault").arg(dir);
    cmd
}

fn run(mut cmd: Command, bytes: &[u8]) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(bytes) {
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
}

#[test]
fn conflicts_fail_before_reading_or_opening_a_vault() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("missing");
    for (args, message) in [
        (
            ["--from-json", "-", "--password-stdin", ""],
            "use --password-fd N",
        ),
        (
            ["--record-fd", "3", "--password-fd", "3"],
            "separate file descriptors",
        ),
    ] {
        let mut cmd = command(&dir);
        cmd.args(["add", "--kind", "note"])
            .args(args.into_iter().filter(|arg| !arg.is_empty()));
        let result = run(cmd, b"");
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains(message));
        assert!(!dir.exists());
    }
}

#[test]
fn add_authenticates_then_publishes_and_prints_only_id() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().canonicalize().unwrap().join("vault");
    let mut init = command(&dir);
    init.args(["init", "--password-stdin"]);
    assert!(run(init, PASSWORD.as_bytes()).status.success());
    let active = dir.join("vault.rsk");
    let before = fs::read(&active).unwrap();
    let record_file = dir.with_file_name("draft.json");
    for (document, password, code) in [
        (
            br#"{"name":"Entry","data":{"unsupported":"private fixture value"}}"#.as_slice(),
            PASSWORD,
            2,
        ),
        (DOCUMENT, "incorrect", 10),
    ] {
        fs::write(&record_file, document).unwrap();
        let mut add = command(&dir);
        add.args(["add", "--kind", "note", "--password-stdin", "--from-json"])
            .arg(&record_file);
        let rejected = run(add, password.as_bytes());
        assert_eq!(rejected.status.code(), Some(code), "{rejected:?}");
        assert!(rejected.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&rejected.stderr).contains("private fixture value"));
        assert_eq!(fs::read(&active).unwrap(), before);
    }
    let password_file = dir.with_file_name("password");
    fs::write(&password_file, PASSWORD).unwrap();
    let mut add = Command::new("/bin/sh");
    add.env_clear()
        .args([
            "-c",
            "exec \"$1\" --vault \"$2\" add --kind note --from-json - --password-fd 3 3<\"$3\"",
            "sh",
            env!("CARGO_BIN_EXE_briarcrypt"),
        ])
        .arg(&dir)
        .arg(&password_file);
    let added = run(add, DOCUMENT);
    assert!(added.status.success(), "{added:?}");
    assert!(added.stderr.is_empty());
    let id = std::str::from_utf8(&added.stdout)
        .unwrap()
        .strip_suffix('\n')
        .unwrap();
    assert_eq!(id.len(), 32);
    let vault = VaultStore::open(&dir, false)
        .unwrap()
        .unlock(PASSWORD)
        .unwrap();
    let record = vault.resolve(id).unwrap();
    assert_eq!(record.fields().name.expose(), "Entry");
    let RecordData::Note(note) = record.data() else {
        panic!("expected a note")
    };
    assert_eq!(note.body.expose(), "private fixture value");
}
