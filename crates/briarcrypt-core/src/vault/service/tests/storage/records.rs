use super::*;
use crate::model::{
    change::{Change, ChangeError, ChangeResult, RecordDraft},
    data::{ApiKey, Login, PasswordHistoryEntry, RecordData},
    record::{Record, RecordId, RecordTimestamp},
    secret::SecretText,
};

fn fixture(seed: u64) -> FakeFs {
    let (bytes, _) = file(&mut vault(seed), 1, EMPTY_SNAPSHOT);
    let fs = FakeFs::new(&bytes, None);
    fs.0.borrow_mut().allow_unlocked_reads = true;
    fs
}

fn time(step: usize) -> RecordTimestamp {
    RecordTimestamp::from_unix_seconds(1_800_000_000 + step as i64).unwrap()
}

fn draft(name: &str, value: &str, login: bool) -> RecordDraft {
    let secret = SecretText::new(value.into());
    RecordDraft {
        name: SecretText::new(name.into()),
        tags: Vec::new(),
        description: SecretText::new(String::new()),
        notes: SecretText::new(format!("notes for {name}")),
        custom_fields: Vec::new(),
        expires_at: None,
        data: if login {
            RecordData::Login(Login {
                username: "fixture account".into(),
                password: secret,
                urls: Vec::new(),
                otp: None,
                password_history: Vec::new(),
            })
        } else {
            RecordData::ApiKey(ApiKey {
                token: secret,
                service: "fixture service".into(),
                password_history: Vec::new(),
            })
        },
    }
}

fn credentials(record: &Record) -> (&str, &[PasswordHistoryEntry]) {
    match record.data() {
        RecordData::Login(login) => (login.password.expose(), &login.password_history),
        RecordData::ApiKey(key) => (key.token.expose(), &key.password_history),
        _ => panic!("expected fixture credential"),
    }
}

struct Entry {
    name: String,
    secret: String,
    login: bool,
    created: RecordTimestamp,
    updated: RecordTimestamp,
    history: Vec<(String, RecordTimestamp)>,
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Property test for MANAGE-2, MANAGE-3, MANAGE-5, MANAGE-6, and RECORD-10.
    #[test]
    fn persisted_crud_lookup_and_search_agree_with_a_reference_model(
        seed in 1..=u64::MAX,
        actions in proptest::collection::vec((0..5u8, any::<u8>(), any::<bool>()), 1..=20),
    ) {
        let fs = fixture(seed);
        let mut store = VaultStore::new(&fs, vault(seed));
        let mut model = BTreeMap::<RecordId, Entry>::new();
        let mut revision = 0;
        for (index, (action, target, login)) in actions.into_iter().enumerate() {
            let now = time(index);
            let value = format!("synthetic-value-{index}");
            if action == 0 || model.is_empty() {
                let name = format!("entry-{index}");
                let result = store.apply("old", Change::Add(draft(&name, &value, login)), now).unwrap();
                let ChangeResult::Added(id) = result else { panic!("expected an added record") };
                let replaced = model.insert(id, Entry {name, secret: value, login, created: now, updated: now, history: Vec::new()});
                prop_assert!(replaced.is_none());
                revision += 1;
            } else {
                let (&id, entry) = model.iter().nth(usize::from(target) % model.len()).unwrap();
                let unlocked = store.unlock("old").unwrap();
                let id_text = id.to_string();
                let record = unlocked.resolve(&id_text).unwrap();
                prop_assert_eq!(record.id(), id);
                match action {
                    1 => {
                        let expected = record.version();
                        let result = store.apply("old", Change::Edit {id, expected, draft: draft(&entry.name, &value, entry.login)}, now).unwrap();
                        prop_assert_eq!(result, ChangeResult::Edited(id));
                        let state = fs.0.borrow().live.clone();
                        let stale = Change::Edit {id, expected, draft: draft(&entry.name, "stale fixture", entry.login)};
                        let rejected = store.apply("old", stale, now);
                        prop_assert!(matches!(rejected, Err(StoreError::Vault(super::super::VaultError::Change(ChangeError::Conflict)))));
                        prop_assert_eq!(&fs.0.borrow().live, &state);
                        let entry = model.get_mut(&id).unwrap();
                        let prior = std::mem::replace(&mut entry.secret, value);
                        entry.history.insert(0, (prior, now));
                        entry.history.truncate(20);
                        entry.updated = now;
                        revision += 1;
                    }
                    2 => {
                        let result = store.apply("old", Change::Delete {id, expected: record.version()}, now).unwrap();
                        prop_assert_eq!(result, ChangeResult::Deleted(id));
                        model.remove(&id);
                        revision += 1;
                    }
                    3 => {
                        prop_assert_eq!(unlocked.resolve(&entry.name.to_uppercase()).unwrap().id(), id);
                        let prefix = &id_text[..4];
                        let matches = model.keys().filter(|key| key.to_string().starts_with(prefix)).count();
                        if matches == 1 {
                            prop_assert_eq!(unlocked.resolve(prefix).unwrap().id(), id);
                        } else {
                            prop_assert!(unlocked.resolve(prefix).is_err());
                        }
                    }
                    _ => {
                        let query = format!("NOTES FOR {}", entry.name.to_uppercase());
                        let found = unlocked.search(&query).into_iter().map(Record::id).collect::<Vec<_>>();
                        let expected = model.iter().filter(|(_, entry)| format!("NOTES FOR {}", entry.name.to_uppercase()).contains(&query))
                            .map(|(&id, _)| id).collect::<std::collections::BTreeSet<_>>();
                        prop_assert_eq!(found.into_iter().collect::<std::collections::BTreeSet<_>>(), expected);
                    }
                }
            }
            let unlocked = store.unlock("old").unwrap();
            prop_assert_eq!(unlocked.snapshot().revision(), revision);
            prop_assert_eq!(unlocked.snapshot().records().len(), model.len());
            for record in unlocked.snapshot().records() {
                let entry = &model[&record.id()];
                prop_assert_eq!(record.fields().name.expose(), entry.name.as_str());
                prop_assert_eq!(record.fields().created_at, entry.created);
                prop_assert_eq!(record.fields().updated_at, entry.updated);
                let (secret, history) = credentials(record);
                prop_assert_eq!(secret, entry.secret.as_str());
                let history = history.iter().map(|entry| (entry.value.expose(), entry.changed_at)).collect::<Vec<_>>();
                let expected = entry.history.iter().map(|(value, changed)| (value.as_str(), *changed)).collect::<Vec<_>>();
                prop_assert_eq!(history, expected);
            }
        }
    }
}

#[test]
fn same_second_edit_rejects_a_stale_delete_without_writing() {
    let fs = fixture(9);
    let mut first = VaultStore::new(&fs, vault(10));
    let mut second = VaultStore::new(&fs, vault(11));
    let now = time(0);
    first
        .apply("old", Change::Add(draft("entry", "before", true)), now)
        .unwrap();
    let unlocked = first.unlock("old").unwrap();
    let record = unlocked.resolve("entry").unwrap();
    let id = record.id();
    let expected = record.version();
    second
        .apply(
            "old",
            Change::Edit {
                id,
                expected,
                draft: draft("entry", "after", true),
            },
            now,
        )
        .unwrap();
    let before = fs.0.borrow().live.clone();
    let writes = fs.0.borrow().writes.len();
    assert!(matches!(
        first.apply("old", Change::Delete { id, expected }, now),
        Err(StoreError::Vault(super::super::VaultError::Change(
            ChangeError::Conflict
        )))
    ));
    let state = fs.0.borrow();
    assert_eq!(state.live, before);
    assert_eq!(state.writes.len(), writes);
}

#[test]
fn both_credential_kinds_trim_history_and_unchanged_values_do_not_append() {
    for login in [true, false] {
        let fs = fixture(9);
        let mut store = VaultStore::new(&fs, vault(10));
        store
            .apply(
                "old",
                Change::Add(draft("entry", "value-0", login)),
                time(0),
            )
            .unwrap();
        for step in 1..=22 {
            let unlocked = store.unlock("old").unwrap();
            let record = unlocked.resolve("entry").unwrap();
            store
                .apply(
                    "old",
                    Change::Edit {
                        id: record.id(),
                        expected: record.version(),
                        draft: draft("entry", &format!("value-{step}"), login),
                    },
                    time(step),
                )
                .unwrap();
        }
        let unlocked = store.unlock("old").unwrap();
        let record = unlocked.resolve("entry").unwrap();
        store
            .apply(
                "old",
                Change::Edit {
                    id: record.id(),
                    expected: record.version(),
                    draft: draft("renamed", "value-22", login),
                },
                time(21),
            )
            .unwrap();
        let unlocked = store.unlock("old").unwrap();
        let record = unlocked.resolve("renamed").unwrap();
        let (_, history) = credentials(record);
        let expected = (2..=21)
            .rev()
            .map(|step| format!("value-{step}"))
            .collect::<Vec<_>>();
        assert_eq!(
            history
                .iter()
                .map(|entry| entry.value.expose())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(history[0].changed_at, time(22));
        assert_eq!(record.fields().created_at, time(0));
        assert_eq!(record.fields().updated_at, time(21));
    }
}

#[test]
fn invalid_add_does_not_stage_or_publish() {
    let fs = fixture(9);
    let original = fs.0.borrow().live.clone();
    let mut store = VaultStore::new(&fs, vault(10));
    let change = Change::Add(draft("", "invalid fixture", false));
    assert!(matches!(
        store.apply("old", change, time(0)),
        Err(StoreError::Vault(super::super::VaultError::Change(
            ChangeError::InvalidRecord(_)
        )))
    ));
    let state = fs.0.borrow();
    assert_eq!(state.live, original);
    assert!(state.writes.is_empty());
}
