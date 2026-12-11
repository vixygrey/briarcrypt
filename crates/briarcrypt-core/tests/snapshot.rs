use briarcrypt_core::model::{
    data::{Note, RecordData, RecordKind},
    record::{Record, RecordFields, RecordId, RecordTimestamp},
    secret::SecretText,
    snapshot::{Snapshot, SnapshotError},
};
use serde_json::{Value, json};

const LOGIN: &str = include_str!("fixtures/records/login.json");
const API_KEY: &str = include_str!("fixtures/records/api_key.json");
const NOTE: &str = include_str!("fixtures/records/note.json");
const OTP: &str = include_str!("fixtures/records/otp.json");
const PASSKEY: &str = include_str!("fixtures/records/passkey.json");
const SSH_KEY: &str = include_str!("fixtures/records/ssh_key.json");
const GOLDENS: [(RecordKind, &str); 6] = [
    (RecordKind::Login, LOGIN),
    (RecordKind::ApiKey, API_KEY),
    (RecordKind::Note, NOTE),
    (RecordKind::Otp, OTP),
    (RecordKind::Passkey, PASSKEY),
    (RecordKind::SshKey, SSH_KEY),
];

#[test]
fn golden_snapshots_preserve_all_six_record_kinds_and_secret_bytes() {
    for (kind, golden) in GOLDENS {
        let original: Value = serde_json::from_str(golden).unwrap();
        let snapshot = Snapshot::decode(golden.as_bytes()).unwrap();
        assert_eq!(snapshot.revision(), 7);
        let [record] = snapshot.records() else {
            panic!("expected one golden record")
        };
        assert_eq!(record.kind(), kind);
        assert_eq!(
            record.id().to_string(),
            original["records"][0]["id"].as_str().unwrap()
        );
        assert!(record.fields().custom_fields[0].secret);
        assert!(!record.fields().custom_fields[1].secret);
        let normalized: Value = serde_json::from_slice(&snapshot.encode().unwrap()).unwrap();
        assert_eq!(normalized, original);
        match record.data() {
            RecordData::Login(login) => {
                assert_eq!(login.password.expose(), "synthetic\0e\u{301}\r\n");
                assert_eq!(
                    login.otp.as_ref().unwrap().seed.expose(),
                    &(0..16).collect::<Vec<_>>()
                );
                assert!(!format!("{:?}", login.password).contains("synthetic"));
            }
            RecordData::Passkey(passkey) => {
                assert_eq!(passkey.private_key.expose(), &[0, 255, 127, 128])
            }
            _ => {}
        }
    }
}

fn modify(input: &str, mutation: impl FnOnce(&mut Value)) -> Result<Snapshot, SnapshotError> {
    let mut snapshot: Value = serde_json::from_str(input).unwrap();
    mutation(&mut snapshot["records"][0]);
    Snapshot::decode(&serde_json::to_vec(&snapshot).unwrap())
}

#[test]
fn rejects_invalid_common_fields_and_nested_payloads() {
    for (field, value) in [
        ("name", json!("")),
        ("tags", json!(["group:"])),
        ("tags", json!(["group:A", "group:B"])),
        ("expires_at", json!("2026-02-30T00:00:00Z")),
        ("kind", json!("other")),
        ("unknown", json!("synthetic value")),
        (
            "custom_fields",
            json!([
                {"name":"caf\u{e9}","value":"first","secret":true},
                {"name":"cafe\u{301}","value":"second","secret":false}
            ]),
        ),
    ] {
        assert_eq!(
            modify(LOGIN, |record| record[field] = value).unwrap_err(),
            SnapshotError::InvalidSnapshot
        );
    }
    assert!(modify(NOTE, |record| record["notes"] = json!("wrong field")).is_err());
    assert!(modify(LOGIN, |record| record["data"]["otp"]["counter"] = json!(1)).is_err());
    assert!(modify(LOGIN, |record| record["data"]["otp"]["period"] = json!(301)).is_err());
    assert!(modify(OTP, |record| record["data"]["seed"] = json!("AA==")).is_err());
    assert!(
        modify(PASSKEY, |record| record["data"]["private_key"] =
            json!("not base64"))
        .is_err()
    );
    assert!(
        modify(SSH_KEY, |record| record["data"]["public_key"] =
            json!("x".repeat(16_385)))
        .is_err()
    );
    assert!(
        modify(API_KEY, |record| record["data"]["unexpected"] =
            json!("hidden"))
        .is_err()
    );
    assert!(
        modify(LOGIN, |record| record["data"]["password_history"]
            .as_array_mut()
            .unwrap()
            .reverse())
        .is_err()
    );
}

#[test]
fn description_notes_and_history_enforce_inclusive_bounds() {
    let history = |count: usize| {
        Value::Array(
            (0..count)
                .map(|_| json!({"value":"fixture","changed_at":"2026-02-26T12:00:00Z"}))
                .collect(),
        )
    };
    assert!(
        modify(LOGIN, |record| {
            record["description"] = json!("é".repeat(2048));
            record["notes"] = json!("x".repeat(65_536));
            record["data"]["password_history"] = history(20);
        })
        .is_ok()
    );
    assert!(
        modify(LOGIN, |record| record["description"] =
            json!("é".repeat(2049)))
        .is_err()
    );
    assert!(modify(LOGIN, |record| record["notes"] = json!("x".repeat(65_537))).is_err());
    assert!(
        modify(LOGIN, |record| record["data"]["password_history"] =
            history(21))
        .is_err()
    );
}

#[test]
fn rejects_duplicate_record_ids_and_non_strict_snapshot_framing() {
    assert!(
        modify(LOGIN, |record| {
            record["custom_fields"] = json!([["name", "value", true]]);
        })
        .is_err()
    );
    assert!(modify(NOTE, |record| record["data"] = json!(["positional body"])).is_err());
    assert!(
        modify(NOTE, |record| {
            *record = json!([
                record["id"],
                record["kind"],
                record["name"],
                record["tags"],
                record["description"],
                record["notes"],
                record["custom_fields"],
                record["created_at"],
                record["updated_at"],
                record["expires_at"],
                record["data"],
            ]);
        })
        .is_err()
    );

    let mut value: Value = serde_json::from_str(LOGIN).unwrap();
    let duplicate = value["records"][0].clone();
    value["records"].as_array_mut().unwrap().push(duplicate);
    assert_eq!(
        Snapshot::decode(&serde_json::to_vec(&value).unwrap()).unwrap_err(),
        SnapshotError::DuplicateId
    );
    for invalid in [
        br#"{"revision":1,"records":[],"unknown":null}"#.as_slice(),
        br#"{"revision":1,"revision":2,"records":[]}"#,
        br#"{"revision":1,"records":{}}"#,
        br#"{"revision":1,"records":[]} true"#,
    ] {
        assert_eq!(
            Snapshot::decode(invalid).unwrap_err(),
            SnapshotError::InvalidSnapshot
        );
    }
}

#[test]
fn plaintext_snapshot_limit_counts_encoded_bytes() {
    const LIMIT: usize = 64 * 1024 * 1024;
    let mut exactly = br#"{"revision":0,"records":[]}"#.to_vec();
    exactly.resize(LIMIT, b' ');
    assert!(Snapshot::decode(&exactly).is_ok());
    exactly.push(b' ');
    assert_eq!(
        Snapshot::decode(&exactly).unwrap_err(),
        SnapshotError::SizeLimit
    );
    drop(exactly);

    let note = |id, size| {
        let timestamp = RecordTimestamp::from_unix_seconds(0).unwrap();
        Record::new(
            RecordId::from_bytes([id; 16]),
            RecordFields {
                name: SecretText::new("size fixture".into()),
                tags: Vec::new(),
                description: SecretText::new(String::new()),
                notes: SecretText::new(String::new()),
                custom_fields: Vec::new(),
                created_at: timestamp,
                updated_at: timestamp,
                expires_at: None,
            },
            RecordData::Note(Note {
                body: SecretText::new("\0".repeat(size)),
            }),
        )
        .unwrap()
    };
    let snapshot = Snapshot::new(0, vec![note(1, 10 * 1024 * 1024), note(2, 1024 * 1024)]).unwrap();
    assert_eq!(snapshot.encode().unwrap_err(), SnapshotError::SizeLimit);
}
