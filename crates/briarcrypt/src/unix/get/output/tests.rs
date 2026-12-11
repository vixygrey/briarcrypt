use briarcrypt_core::model::snapshot::Snapshot;
use serde_json::Value;

use super::*;

#[test]
fn golden_records_project_only_allowed_fields() {
    for (kind, fixture) in [
        (
            "login",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/login.json")
                .as_slice(),
        ),
        (
            "api_key",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/api_key.json"),
        ),
        (
            "note",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/note.json"),
        ),
        (
            "otp",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/otp.json"),
        ),
        (
            "passkey",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/passkey.json"),
        ),
        (
            "ssh_key",
            include_bytes!("../../../../../briarcrypt-core/tests/fixtures/records/ssh_key.json"),
        ),
    ] {
        let snapshot = Snapshot::decode(fixture).unwrap();
        let record = &snapshot.records()[0];
        for reveal in [false, true] {
            let mut expected =
                serde_json::from_slice::<Value>(fixture).unwrap()["records"][0].take();
            if !reveal {
                let fields = expected.as_object_mut().unwrap();
                fields.remove("notes");
                fields.remove("description");
                for custom in fields
                    .get_mut("custom_fields")
                    .unwrap()
                    .as_array_mut()
                    .unwrap()
                {
                    if custom["secret"] == true {
                        custom.as_object_mut().unwrap().remove("value");
                    }
                }
            }
            let data = expected["data"].as_object_mut().unwrap();
            match kind {
                "otp" => {
                    data.remove("seed");
                }
                "passkey" => {
                    data.remove("private_key");
                }
                "login" => {
                    if let Some(otp) = data.get_mut("otp") {
                        otp.as_object_mut().unwrap().remove("seed");
                    }
                    if !reveal {
                        data.remove("password");
                        data.remove("password_history");
                    }
                }
                "api_key" if !reveal => {
                    data.remove("token");
                    data.remove("password_history");
                }
                "note" if !reveal => {
                    data.remove("body");
                }
                "ssh_key" if !reveal => {
                    data.remove("private_key");
                    data.remove("passphrase");
                }
                _ => {}
            }
            let mut encoded = Vec::new();
            batch(&mut encoded, &[record], reveal).unwrap();
            let actual: Value = serde_json::from_slice(&encoded).unwrap();
            assert_eq!(
                actual,
                serde_json::json!({"schema_version":1,"records":[expected]}),
                "{kind}, reveal={reveal}"
            );
        }
        if matches!(kind, "passkey" | "otp") {
            let mut out = Vec::new();
            let field = if kind == "passkey" {
                "private_key"
            } else {
                "seed"
            };
            assert_eq!(raw(&mut out, record, Some(field)).unwrap_err().0, 11);
            assert!(out.is_empty());
        }
    }
}
