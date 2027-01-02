#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    io::{self, Write},
    path::Path,
    process::{Command, Output, Stdio},
};

use briarcrypt_core::{
    model::{
        change::{Change, ChangeResult, RecordDraft},
        data::RecordKind,
    },
    vault::{service::WeakPassword, store::VaultStore},
};
use serde_json::Value;

const PASSWORD: &str = "purple chalk humid crane orchard";

fn get(dir: &Path, password: &str, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_briarcrypt"))
        .env_clear()
        .arg("--vault")
        .arg(dir)
        .args(["get", "--password-stdin"])
        .args(args)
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
fn raw_and_batch_contracts_and_failure_atomicity() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap().join("vault");
    let mut store = VaultStore::open(&dir, true).unwrap();
    store.create(PASSWORD, WeakPassword::Allow).unwrap();
    let ids: Vec<_> = ["first synthetic secret", "second synthetic secret"].into_iter().map(|body| {
        let bytes = serde_json::to_vec(&serde_json::json!({"name":"Same", "data":{"body":body}, "custom_fields":[{"name":"kind","value":"custom value","secret":true}]})).unwrap();
        let draft = RecordDraft::from_json(RecordKind::Note, &bytes).unwrap();
        let ChangeResult::Added(id) = store.apply(PASSWORD, Change::Add(draft), "2026-01-01T00:00:00Z".parse().unwrap()).unwrap() else { panic!("expected add") };
        id.to_string()
    }).collect();
    let [a, b] = ids.as_slice() else {
        panic!("expected two IDs")
    };
    for (args, expected) in [
        (vec![a.as_str()], b"first synthetic secret\n".as_slice()),
        (vec![a.as_str(), "--no-newline"], b"first synthetic secret"),
        (
            vec![a.as_str(), "--field", "custom:kind"],
            b"custom value\n",
        ),
    ] {
        let result = get(&dir, PASSWORD, &args);
        assert!(result.status.success(), "{result:?}");
        assert!(result.stderr.is_empty());
        assert_eq!(result.stdout, expected);
    }
    for reveal in [false, true] {
        let mut args = vec!["--json", b.as_str(), a.as_str(), b.as_str()];
        if reveal {
            args.push("--reveal");
        }
        let result = get(&dir, PASSWORD, &args);
        assert!(result.status.success(), "{result:?}");
        assert!(result.stderr.is_empty());
        let doc: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(doc["schema_version"], 1);
        let records = doc["records"].as_array().unwrap();
        assert_eq!(records.len(), 3);
        for (record, (id, body)) in records.iter().zip([
            (b, "second synthetic secret"),
            (a, "first synthetic secret"),
            (b, "second synthetic secret"),
        ]) {
            assert_eq!(record["id"], id.as_str());
            assert_eq!(record["kind"], "note");
            assert_eq!(record["name"], "Same");
            assert_eq!(
                record["data"].get("body").and_then(Value::as_str),
                reveal.then_some(body)
            );
            assert_eq!(
                record["custom_fields"][0]
                    .get("value")
                    .and_then(Value::as_str),
                reveal.then_some("custom value")
            );
        }
    }
    for (args, password, code) in [
        (vec!["--json", a.as_str(), "missing"], PASSWORD, 11),
        (vec!["--json", a.as_str(), "Same"], PASSWORD, 13),
        (vec![a.as_str()], "incorrect", 10),
        (vec![a.as_str(), b.as_str()], PASSWORD, 2),
    ] {
        let result = get(&dir, password, &args);
        assert_eq!(result.status.code(), Some(code), "{result:?}");
        assert!(result.stdout.is_empty());
        let stderr = std::str::from_utf8(&result.stderr).unwrap();
        assert!(!stderr.contains("synthetic secret"));
        if code == 13 {
            assert!(stderr.contains(a) && stderr.contains(b));
        }
    }
}
