#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output, Stdio},
};

fn cli(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_briarcrypt"));
    cmd.env_clear()
        .env("HOME", home.canonicalize().unwrap())
        .stdin(Stdio::null());
    cmd
}

fn scripted(home: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = cli(home)
        .arg("init")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(input) {
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
}

#[test]
fn stdin_creates_private_default_vault_and_never_overwrites() {
    let home = tempfile::tempdir().unwrap();
    let path = if cfg!(target_os = "macos") {
        "Library/Application Support/briarcrypt"
    } else {
        ".local/share/briarcrypt"
    };
    let dir = home.path().canonicalize().unwrap().join(path);
    let password = b"purple chalk humid crane orchard\r\n";
    let created = scripted(home.path(), &["--password-stdin"], password);
    assert!(created.status.success(), "{:?}", created);
    assert!(created.stdout.is_empty());
    assert!(String::from_utf8_lossy(&created.stderr).contains("cannot be recovered"));
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    let file = dir.join("vault.rsk");
    let before = fs::read(&file).unwrap();
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let reopened = briarcrypt_core::vault::store::VaultStore::open(&dir, false).unwrap();
    assert!(
        reopened
            .unlock(std::str::from_utf8(&password[..password.len() - 2]).unwrap())
            .unwrap()
            .snapshot()
            .records()
            .is_empty()
    );
    let second = scripted(home.path(), &["--password-stdin"], password);
    assert_eq!(second.status.code(), Some(13));
    assert_eq!(fs::read(file).unwrap(), before);
}

#[test]
fn rejects_secret_arguments_and_conflicting_inputs_without_echo() {
    let home = tempfile::tempdir().unwrap();
    for args in [
        &["--password", "not-for-diagnostics"][..],
        &["--password-stdin", "--password-fd", "3"],
        &[],
    ] {
        let rejected = cli(home.path()).arg("init").args(args).output().unwrap();
        assert_eq!(rejected.status.code(), Some(2));
        assert!(rejected.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&rejected.stderr).contains("not-for-diagnostics"));
    }
}

#[test]
fn inherited_fd_requires_explicit_weak_approval() {
    let home = tempfile::tempdir().unwrap();
    for (allow, expected) in [("", 2), ("--allow-weak-password", 0)] {
        let mut command = Command::new("/bin/sh");
        let mut child = command
            .env_clear()
            .env("HOME", home.path().canonicalize().unwrap())
            .args([
                "-c",
                "exec \"$1\" init --password-fd 3 ${2:+\"$2\"} 3<&0 </dev/null",
                "sh",
                env!("CARGO_BIN_EXE_briarcrypt"),
                allow,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Err(error) = child.stdin.take().unwrap().write_all(b"weak") {
            assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        }
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(expected), "{:?}", output);
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("the master password is weak"));
    }
}
