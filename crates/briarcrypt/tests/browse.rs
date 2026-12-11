#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    io::Write,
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

fn browse(dir: &Path, args: &[&str]) -> Output {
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
    child
        .stdin
        .take()
        .unwrap()
        .write_all(PASSWORD.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    output
}

#[test]
fn browses_in_vault_order_and_marks_expiration_without_revealing_secrets() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().canonicalize().unwrap().join("vault");
    let mut store = VaultStore::open(&dir, true).unwrap();
    store.create(PASSWORD, WeakPassword::Allow).unwrap();
    let ids: Vec<_> = [
        (RecordKind::Note, r#"{"name":"Old\nentry","description":"Straße marker","expires_at":"2000-01-01T00:00:00Z","data":{"body":"private needle"},"custom_fields":[{"name":"label","value":"private custom value","secret":true}]}"#.as_bytes()),
        (RecordKind::Passkey, br#"{"name":"Current","data":{"rp_id":"example.test","user_handle":"user-handle","credential_id":"credential-id","display_name":"Example user","private_key":"AP9/gA=="}}"#),
    ].into_iter().map(|(kind, document)| {
        let draft = RecordDraft::from_json(kind, document).unwrap();
        let ChangeResult::Added(id) = store.apply(PASSWORD, Change::Add(draft), "2026-01-01T00:00:00Z".parse().unwrap()).unwrap() else { panic!("expected a new record") };
        id.to_string()
    }).collect();

    let text = browse(&dir, &["list"]);
    assert_eq!(
        String::from_utf8(text.stdout).unwrap(),
        format!(
            "{}\tnote\texpired\t\"Old\\nentry\"\n{}\tpasskey\tactive\t\"Current\"\t\"example.test\"\t\"Example user\"\t2026-01-01T00:00:00Z\n",
            ids[0], ids[1]
        )
    );
    let text = browse(&dir, &["search", "STRASSE"]);
    assert_eq!(
        String::from_utf8(text.stdout).unwrap(),
        format!("{}\tnote\texpired\t\"Old\\nentry\"\n", ids[0])
    );
    let all: Value = serde_json::from_slice(&browse(&dir, &["list", "--json"]).stdout).unwrap();
    assert_eq!(all["schema_version"], 1);
    let records = all["records"].as_array().unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["id"], ids[0]);
    assert_eq!(records[0]["expired"], true);
    assert_eq!(records[1]["id"], ids[1]);
    assert_eq!(records[1]["expired"], false);
    assert!(records[0].get("description").is_none());
    assert!(records[0]["data"].get("body").is_none());
    assert!(records[0]["custom_fields"][0].get("value").is_none());
    assert!(records[1]["data"].get("private_key").is_none());
    assert_eq!(records[1]["data"]["rp_id"], "example.test");
    let found: Value =
        serde_json::from_slice(&browse(&dir, &["search", "EXAMPLE.TEST", "--json"]).stdout)
            .unwrap();
    assert_eq!(found["records"], serde_json::json!([records[1]]));
    let absent: Value =
        serde_json::from_slice(&browse(&dir, &["search", "private needle", "--json"]).stdout)
            .unwrap();
    assert_eq!(
        absent,
        serde_json::json!({"schema_version":1, "records":[]})
    );
    assert!(
        browse(&dir, &["search", "private custom value"])
            .stdout
            .is_empty()
    );
}
