use super::*;

#[cfg(feature = "test-kdf")]
mod storage;

#[cfg(feature = "test-kdf")]
const EMPTY_SNAPSHOT: &[u8] = br#"{"revision":0,"records":[]}"#;

#[cfg(feature = "test-kdf")]
fn note_snapshot(revision: u64, body: &str) -> String {
    let body = serde_json::to_string(body).unwrap();
    format!(
        concat!(
            r#"{{"revision":{revision},"records":[{{"id":"00112233445566778899aabbccddeeff","kind":"note","#,
            r#""name":"Fixture","tags":[],"description":"","notes":"","custom_fields":[],"#,
            r#""created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z","expires_at":null,"#,
            r#""data":{{"body":{body}}}}}]}}"#,
        ),
        revision = revision,
        body = body
    )
}

/// A vault sealed at production costs, before the crypto dependency upgrade (#160).
const FIXTURE_VAULT: &[u8] = include_bytes!("../../../tests/fixtures/vault.rsk");
const FIXTURE_PASSWORD: &str = "fixture briar passphrase";

/// Deterministic bytes, so sealing the fixture again gives the same file.
struct Counter(u8);

impl CryptoRng for Counter {
    type Error = std::convert::Infallible;

    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        for byte in bytes {
            *byte = self.0;
            self.0 = self.0.wrapping_add(1);
        }
        Ok(())
    }
}

fn fixture_snapshot() -> serde_json::Value {
    let records: Vec<serde_json::Value> = [
        include_str!("../../../tests/fixtures/records/login.json"),
        include_str!("../../../tests/fixtures/records/api_key.json"),
        include_str!("../../../tests/fixtures/records/note.json"),
        include_str!("../../../tests/fixtures/records/otp.json"),
        include_str!("../../../tests/fixtures/records/passkey.json"),
        include_str!("../../../tests/fixtures/records/ssh_key.json"),
    ]
    .into_iter()
    .map(|golden| serde_json::from_str::<serde_json::Value>(golden).unwrap()["records"][0].take())
    .collect();
    serde_json::json!({"revision": 7, "records": records})
}

fn seal_fixture() -> Vec<u8> {
    let mut vault = VaultCrypto::with_rng(Counter(0));
    let vault_id = vault.random().unwrap();
    let dek = vault.data_key().unwrap();
    let context = SlotContext {
        vault_id: &vault_id,
        epoch: 1,
    };
    let slot = vault
        .password_slot(&context, KdfParams::default(), FIXTURE_PASSWORD, &dek)
        .unwrap();
    let snapshot = serde_json::to_vec(&fixture_snapshot()).unwrap();
    vault.seal(&context, &slot, None, &dek, &snapshot).unwrap()
}

#[test]
fn the_fixture_vault_opens_with_every_golden_record() {
    let unlocked = VaultCrypto::default()
        .unlock(FIXTURE_VAULT, FIXTURE_PASSWORD)
        .unwrap();
    let actual: serde_json::Value =
        serde_json::from_slice(&unlocked.snapshot().encode().unwrap()).unwrap();
    assert_eq!(actual, fixture_snapshot());
}

#[test]
fn sealing_the_fixture_again_gives_the_same_bytes() {
    assert!(seal_fixture() == FIXTURE_VAULT, "the sealed vault changed");
}

#[test]
fn production_unlock_normalizes_and_supports_rotation() {
    let mut vault = VaultCrypto::default();
    let expanding = "\u{0344}x-cafe\u{0301}-".repeat(256);
    let canonical = "\u{0308}\u{0301}x-caf\u{00e9}-".repeat(256);
    let initial = vault.create(&expanding, WeakPassword::Allow).unwrap();
    assert_eq!(initial.warning, PASSWORD_LOSS_WARNING);
    let decoded = envelope::decode(&initial.bytes).unwrap();
    assert_eq!(
        KdfParams::from(&decoded.envelope.password),
        KdfParams::default()
    );
    let unlocked = vault.unlock(&initial.bytes, &canonical).unwrap();
    assert_eq!(unlocked.snapshot().revision(), 0);
    assert!(unlocked.snapshot().records().is_empty());
    assert_eq!(
        vault.unlock(&initial.bytes, "other").err(),
        Some(VaultError::UnlockFailure)
    );
    let changed = vault
        .change_password(
            &initial.bytes,
            &canonical,
            "second",
            None,
            WeakPassword::Allow,
        )
        .unwrap();
    let unlocked = vault.unlock(&changed, "second").unwrap();
    assert_eq!(unlocked.snapshot().revision(), 1);
    assert!(unlocked.snapshot().records().is_empty());
    let rotated = vault
        .rekey(&changed, "second", "third", None, WeakPassword::Allow)
        .unwrap();
    assert_eq!(envelope::decode(&rotated).unwrap().envelope.key_epoch, 2);
    let unlocked = vault.unlock(&rotated, "third").unwrap();
    assert_eq!(unlocked.snapshot().revision(), 2);
    assert!(unlocked.snapshot().records().is_empty());
}

#[test]
fn weak_password_requires_explicit_approval() {
    let mut vault = VaultCrypto::default();
    assert_eq!(
        vault.create("password", WeakPassword::Reject).err(),
        Some(VaultError::WeakPassword)
    );
    let created = vault
        .create("purple chalk humid crane orchard", WeakPassword::Reject)
        .unwrap();
    assert_eq!(
        vault.change_password(
            &created.bytes,
            "purple chalk humid crane orchard",
            "123456",
            None,
            WeakPassword::Reject
        ),
        Err(VaultError::WeakPassword),
    );
    assert_eq!(
        vault.rekey(
            &created.bytes,
            "purple chalk humid crane orchard",
            "123456",
            None,
            WeakPassword::Reject
        ),
        Err(VaultError::WeakPassword),
    );
}

#[test]
fn rng_failure_never_produces_a_vault() {
    struct Broken;
    impl CryptoRng for Broken {
        type Error = ();
        fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
            bytes[0] = 1;
            Err(())
        }
    }
    let mut vault = VaultCrypto::with_rng(Broken);
    assert_eq!(
        vault.create("password", WeakPassword::Allow).err(),
        Some(VaultError::RandomnessUnavailable)
    );
}

#[cfg(feature = "test-kdf")]
mod fast {
    use super::*;
    use proptest::prelude::*;

    pub(super) struct Seeded(u64);

    impl CryptoRng for Seeded {
        type Error = std::convert::Infallible;
        fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
            for byte in bytes {
                self.0 ^= self.0 << 13;
                self.0 ^= self.0 >> 7;
                self.0 ^= self.0 << 17;
                *byte = self.0 as u8;
            }
            Ok(())
        }
    }

    pub(super) fn vault(seed: u64) -> VaultCrypto<Seeded> {
        VaultCrypto {
            rng: Seeded(seed),
            policy: KdfPolicy::Test,
        }
    }

    #[test]
    fn password_byte_limit_precedes_kdf_and_allows_the_exact_boundary() {
        let mut vault = vault(5);
        let limit = crypto::MAX_PASSWORD_BYTES;
        let boundary = "a".repeat(limit);
        let created = vault.create(&boundary, WeakPassword::Allow).unwrap();
        assert!(vault.unlock(&created.bytes, &boundary).is_ok());
        let calls = crypto::KDF_CALLS.get();
        assert!(calls > 0);
        for over in ["a".repeat(limit + 1), "\u{0344}".repeat(limit / 4 + 1)] {
            assert_eq!(
                vault.create(&over, WeakPassword::Reject).err(),
                Some(VaultError::PasswordTooLong)
            );
            assert_eq!(
                vault.unlock(&created.bytes, &over).err(),
                Some(VaultError::PasswordTooLong)
            );
            assert_eq!(
                vault
                    .change_password(&created.bytes, &boundary, &over, None, WeakPassword::Reject)
                    .err(),
                Some(VaultError::PasswordTooLong)
            );
            assert_eq!(
                vault
                    .rekey(&created.bytes, &over, &boundary, None, WeakPassword::Allow)
                    .err(),
                Some(VaultError::PasswordTooLong)
            );
        }
        assert_eq!(crypto::KDF_CALLS.get(), calls);
    }

    pub(super) fn file(
        vault: &mut VaultCrypto<Seeded>,
        epoch: u32,
        snapshot: &[u8],
    ) -> (Vec<u8>, Zeroizing<[u8; 32]>) {
        let id = vault.random().unwrap();
        let dek = vault.data_key().unwrap();
        let context = SlotContext {
            vault_id: &id,
            epoch,
        };
        let slot = vault
            .password_slot(&context, KdfParams::default(), "old", &dek)
            .unwrap();
        let bytes = vault
            .seal(&context, &slot, Some(&[9; 120]), &dek, snapshot)
            .unwrap();
        (bytes, dek)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        // Property test for FORMAT-4, UNLOCK-4, and UNLOCK-5.
        #[test]
        fn authentication_does_not_reveal_failure_stage(seed in 1..=u64::MAX, offset in any::<usize>(), mask in 1..=255u8) {
            let mut vault = vault(seed);
            let (bytes, _) = file(&mut vault, 1, EMPTY_SNAPSHOT);
            prop_assert_eq!(vault.unlock(&bytes, "other").err(), Some(VaultError::UnlockFailure));
            let mut tampered = bytes.clone();
            let candidates: Vec<_> = [9..25, 33..49, 61..165, 168..288, 288..312, 320..bytes.len()]
                .into_iter().flatten().collect();
            tampered[candidates[offset % candidates.len()]] ^= mask;
            prop_assert_eq!(vault.unlock(&tampered, "old").err(), Some(VaultError::UnlockFailure));
        }

        // Property test for UNLOCK-12.
        #[test]
        fn nul_rejected_even_before_envelope_parsing(prefix in "[a-z]{0,16}", suffix in "[a-z]{0,16}") {
            let bad = format!("{prefix}\0{suffix}");
            let mut vault = vault(1);
            prop_assert_eq!(vault.unlock(&[], &bad).err(), Some(VaultError::InvalidPassword));
            prop_assert_eq!(vault.create(&bad, WeakPassword::Allow).err(), Some(VaultError::InvalidPassword));
            prop_assert_eq!(vault.rekey(&[], "old", &bad, None, WeakPassword::Allow), Err(VaultError::InvalidPassword));
        }

        // Property test for FORMAT-5.
        #[test]
        fn identical_snapshots_use_fresh_nonces(seed in 1..=u64::MAX) {
            let mut vault = vault(seed);
            let (bytes, dek) = file(&mut vault, 1, EMPTY_SNAPSHOT);
            let decoded = envelope::decode(&bytes).unwrap().envelope;
            let context = SlotContext { vault_id: &decoded.vault_id, epoch: decoded.key_epoch };
            let second = vault.seal(&context, &decoded.password, decoded.recovery, &dek, EMPTY_SNAPSHOT).unwrap();
            let second = envelope::decode(&second).unwrap().envelope;
            prop_assert_ne!(decoded.payload_nonce, second.payload_nonce);
            prop_assert_ne!(decoded.ciphertext, second.ciphertext);
        }

        // Property test for UNLOCK-7, UNLOCK-10, UNLOCK-13, and UNLOCK-14.
        #[test]
        fn rotations_preserve_records_and_apply_key_policy(seed in 1..=u64::MAX, record in any::<u64>(), epoch in 1..u32::MAX) {
            let mut vault = vault(seed);
            let body = record.to_string();
            let snapshot = note_snapshot(0, &body);
            let (bytes, dek) = file(&mut vault, epoch, snapshot.as_bytes());
            let original = envelope::decode(&bytes).unwrap().envelope;
            let upgrade = KdfParams { iterations: 4, ..KdfParams::default() };
            let changed = vault.change_password(&bytes, "old", "new", Some(upgrade), WeakPassword::Allow).unwrap();
            let change = envelope::decode(&changed).unwrap();
            let opened = vault.authenticate(&change, "new").unwrap();
            prop_assert_eq!(&*opened.dek, &*dek);
            prop_assert_eq!(change.envelope.key_epoch, epoch);
            prop_assert_eq!(change.envelope.recovery, original.recovery);
            prop_assert_eq!(KdfParams::from(&change.envelope.password), upgrade);
            prop_assert_ne!(change.envelope.password.salt, original.password.salt);
            prop_assert_ne!(change.envelope.password.commitment, original.password.commitment);
            prop_assert_ne!(change.envelope.password.nonce, original.password.nonce);
            prop_assert_ne!(change.envelope.payload_nonce, original.payload_nonce);
            prop_assert_eq!(vault.unlock(&changed, "old").err(), Some(VaultError::UnlockFailure));

            let rekeyed = vault.rekey(&changed, "new", "rekey", None, WeakPassword::Allow).unwrap();
            let rekey = envelope::decode(&rekeyed).unwrap();
            let final_open = vault.authenticate(&rekey, "rekey").unwrap();
            prop_assert_ne!(&*final_open.dek, &*dek);
            prop_assert_eq!(rekey.envelope.key_epoch, epoch + 1);
            prop_assert!(rekey.envelope.recovery.is_none());
            prop_assert_eq!(vault.unlock(&rekeyed, "new").err(), Some(VaultError::UnlockFailure));
            prop_assert!(crypto::decrypt(&rekey, &dek).is_err());

            for (revision, clear) in [(1, opened.snapshot), (2, final_open.snapshot)] {
                let updated = Snapshot::decode(&clear).unwrap();
                prop_assert_eq!(updated.revision(), revision);
                prop_assert_eq!(updated.records()[0].id().to_string(), "00112233445566778899aabbccddeeff");
                let crate::model::data::RecordData::Note(note) = updated.records()[0].data() else {
                    unreachable!("fixture is a note");
                };
                prop_assert_eq!(note.body.expose(), body.as_str());
            }
        }
    }

    #[test]
    fn counters_and_kdf_downgrades_are_rejected() {
        let mut vault = vault(1);
        let (bytes, _) = file(&mut vault, u32::MAX, EMPTY_SNAPSHOT);
        assert_eq!(
            vault.rekey(&bytes, "old", "new", None, WeakPassword::Allow),
            Err(VaultError::EpochExhausted)
        );
        let (bytes, _) = file(
            &mut vault,
            1,
            br#"{"revision":18446744073709551615,"records":[]}"#,
        );
        assert_eq!(
            vault.change_password(&bytes, "old", "new", None, WeakPassword::Allow),
            Err(VaultError::RevisionExhausted)
        );
        let (bytes, _) = file(&mut vault, 1, EMPTY_SNAPSHOT);
        let upgrade = KdfParams {
            iterations: 4,
            ..KdfParams::default()
        };
        let changed = vault
            .change_password(&bytes, "old", "new", Some(upgrade), WeakPassword::Allow)
            .unwrap();
        assert_eq!(
            vault.rekey(
                &changed,
                "new",
                "more",
                Some(KdfParams::default()),
                WeakPassword::Allow
            ),
            Err(VaultError::KdfDowngrade)
        );
    }

    #[test]
    fn malformed_json_is_only_reported_after_authentication() {
        let mut vault = vault(1);
        let (bytes, _) = file(&mut vault, 1, b"not valid JSON");
        assert_eq!(
            vault.unlock(&bytes, "old").err(),
            Some(VaultError::InvalidSnapshot)
        );
        assert_eq!(
            vault.unlock(&bytes, "wrong").err(),
            Some(VaultError::UnlockFailure)
        );
    }

    fn golden_records() -> Vec<serde_json::Value> {
        [
            include_str!("../../../tests/fixtures/records/login.json"),
            include_str!("../../../tests/fixtures/records/api_key.json"),
            include_str!("../../../tests/fixtures/records/note.json"),
            include_str!("../../../tests/fixtures/records/otp.json"),
            include_str!("../../../tests/fixtures/records/passkey.json"),
            include_str!("../../../tests/fixtures/records/ssh_key.json"),
        ]
        .into_iter()
        .map(|golden| {
            serde_json::from_str::<serde_json::Value>(golden).unwrap()["records"][0].take()
        })
        .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        // Property test for RECORD-6 and UNLOCK-4.
        #[test]
        fn added_records_round_trip_with_canonically_equivalent_passwords(
            seed in 1..=u64::MAX,
            base in "[a-z0-9]{1,16}",
            secret in proptest::collection::vec(any::<char>(), 0..24).prop_map(String::from_iter),
            binary in any::<[u8; 16]>(),
            offset in 0..6usize,
        ) {
            use crate::model::{change::RecordDraft, record::CustomField};
            use base64::{Engine, engine::general_purpose::STANDARD};
            use serde_json::{Value, from_slice, from_str, json, to_string};

            let mut records = golden_records();
            records[0]["data"]["password"] = json!(secret);
            records[1]["data"]["token"] = json!(secret);
            records[2]["data"]["body"] = json!(secret);
            records[3]["data"]["seed"] = json!(STANDARD.encode(binary));
            records[4]["data"]["private_key"] = json!(STANDARD.encode(binary));
            records[5]["data"]["private_key"] = json!(secret);
            records.rotate_left(offset);
            let decomposed = format!("{base}e\u{301}\u{0344}");
            let composed = format!("{base}\u{e9}\u{0308}\u{0301}");
            let mut vault = vault(seed);
            let mut bytes = vault.create(&decomposed, WeakPassword::Allow).unwrap().bytes;
            let now = RecordTimestamp::from_unix_seconds(1_800_000_000).unwrap();

            for wire in &mut records {
                let record: Record = from_str(&to_string(wire).unwrap()).unwrap();
                let fields = record.fields();
                let draft = RecordDraft {
                    name: fields.name.clone(),
                    tags: fields.tags.clone(),
                    description: fields.description.clone(),
                    notes: fields.notes.clone(),
                    custom_fields: fields.custom_fields.iter().map(|field| CustomField {
                        name: field.name.clone(), value: field.value.clone(), secret: field.secret,
                    }).collect(),
                    expires_at: fields.expires_at,
                    data: record.data().clone(),
                };
                let (replacement, result) = vault.apply(&bytes, &composed, Change::Add(draft), now).unwrap();
                let ChangeResult::Added(id) = result else { unreachable!("add result") };
                wire["id"] = json!(id);
                wire["created_at"] = json!(now);
                wire["updated_at"] = json!(now);
                bytes = replacement;
            }
            let unlocked = vault.unlock(&bytes, &decomposed).unwrap();
            let actual: Value = from_slice(&unlocked.snapshot().encode().unwrap()).unwrap();
            prop_assert_eq!(actual, json!({"revision": 6, "records": records}));
        }
    }

    #[test]
    fn encrypted_rotation_preserves_all_golden_record_kinds() {
        use serde_json::{Value, from_slice, json, to_vec};

        let records = golden_records();
        let mut expected = json!({"revision": 7, "records": records});
        let mut vault = vault(42);
        let (before, _) = file(&mut vault, 1, &to_vec(&expected).unwrap());
        let original = vault.unlock(&before, "old").unwrap();
        assert_eq!(
            from_slice::<Value>(&original.snapshot().encode().unwrap()).unwrap(),
            expected
        );

        let after = vault
            .change_password(&before, "old", "new", None, WeakPassword::Allow)
            .unwrap();
        let rotated = vault.unlock(&after, "new").unwrap();
        expected["revision"] = 8.into();
        assert_eq!(
            from_slice::<Value>(&rotated.snapshot().encode().unwrap()).unwrap(),
            expected
        );
    }
}
