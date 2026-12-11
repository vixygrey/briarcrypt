use std::{cell::RefCell, collections::BTreeMap, io};

use proptest::prelude::*;

use super::{
    EMPTY_SNAPSHOT, WeakPassword,
    fast::{file, vault},
    note_snapshot,
};
use crate::{
    fsx::Filesystem,
    vault::store::{StoreError, VaultStore},
};

mod records;

type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Copy)]
enum Fault {
    Before,
    After,
    Crash,
}

#[derive(Default)]
struct State {
    live: Files,
    durable: Files,
    synced: Files,
    trace: Vec<&'static str>,
    writes: Vec<Vec<u8>>,
    fault: Option<(usize, Fault)>,
    crashed: bool,
    locked: bool,
    allow_unlocked_reads: bool,
    replaced: bool,
    external: Option<Vec<u8>>,
}

struct FakeFs(RefCell<State>);

impl FakeFs {
    fn new(active: &[u8], fault: Option<(usize, Fault)>) -> Self {
        let live = Files::from([("vault.rsk".into(), active.to_vec())]);
        Self(RefCell::new(State {
            durable: live.clone(),
            synced: live.clone(),
            live,
            fault,
            ..State::default()
        }))
    }

    fn step<T>(
        &self,
        op: &'static str,
        action: impl FnOnce(&mut State) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut state = self.0.borrow_mut();
        if state.crashed {
            return Err(io::Error::other("process crashed"));
        }
        let index = state.trace.len();
        state.trace.push(op);
        let fault = state
            .fault
            .filter(|(point, _)| *point == index)
            .map(|(_, fault)| fault);
        if matches!(fault, Some(Fault::Before)) {
            return Err(io::Error::other("operation failed"));
        }
        let result = action(&mut state)?;
        match fault {
            Some(Fault::Crash) => {
                state.live = state.durable.clone();
                state.crashed = true;
                Err(io::Error::other("crash after syscall"))
            }
            Some(Fault::After) => Err(io::Error::other("uncertain syscall result")),
            _ => Ok(result),
        }
    }

    fn rename(&self, src: &str, dst: &str, no_replace: bool) -> io::Result<()> {
        self.step(
            if dst == "vault.rsk" {
                "replace active"
            } else {
                "rename"
            },
            |state| {
                assert!(state.locked);
                if no_replace && state.live.contains_key(dst) {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                let bytes = state.live.remove(src).ok_or(io::ErrorKind::NotFound)?;
                assert_eq!(state.synced.get(src), Some(&bytes));
                let synced = state.synced.remove(src).unwrap();
                state.synced.insert(dst.into(), synced);
                state.live.insert(dst.into(), bytes);
                state.replaced |= dst == "vault.rsk";
                Ok(())
            },
        )
    }
}

struct Guard<'a>(&'a FakeFs);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.0.borrow_mut().locked = false;
    }
}

impl<'a> Filesystem for &'a FakeFs {
    type File = String;
    type LockGuard = Guard<'a>;

    fn exists(&self, name: &str) -> io::Result<bool> {
        self.step("exists", |state| Ok(state.live.contains_key(name)))
    }

    fn read(&self, name: &str, limit: usize) -> io::Result<Vec<u8>> {
        self.step("read", |state| {
            assert!(state.locked || state.allow_unlocked_reads);
            let value = state.live.get(name).ok_or(io::ErrorKind::NotFound)?;
            assert!(value.len() <= limit);
            Ok(value.clone())
        })
    }

    fn matches(&self, name: &str, expected: Option<&[u8]>) -> io::Result<bool> {
        self.step("compare source", |state| {
            if name == "vault.rsk"
                && let Some(bytes) = state.external.take()
            {
                state.live.insert(name.into(), bytes);
            }
            Ok(state.live.get(name).map(Vec::as_slice) == expected)
        })
    }

    fn open_exclusive(&self, name: &str) -> io::Result<String> {
        self.step("exclusive open", |state| {
            assert!(state.locked);
            if state.live.contains_key(name) {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            state.live.insert(name.into(), Vec::new());
            Ok(name.into())
        })
    }

    fn write(&self, file: &mut String, bytes: &[u8]) -> io::Result<()> {
        self.step("write", |state| {
            assert!(state.locked);
            state.writes.push(bytes.to_vec());
            state.live.get_mut(file).unwrap().extend_from_slice(bytes);
            Ok(())
        })
    }

    fn sync_file(&self, file: &String) -> io::Result<()> {
        self.step("sync file", |state| {
            state.synced.insert(file.clone(), state.live[file].clone());
            Ok(())
        })
    }

    fn close(&self, _: String) -> io::Result<()> {
        self.step("close", |_| Ok(()))
    }

    fn rename(&self, source: &str, destination: &str) -> io::Result<()> {
        FakeFs::rename(self, source, destination, false)
    }

    fn rename_noreplace(&self, source: &str, destination: &str) -> io::Result<()> {
        FakeFs::rename(self, source, destination, true)
    }

    fn link_noreplace(&self, source: &str, destination: &str) -> io::Result<()> {
        self.step("preserve diagnostic", |state| {
            assert!(state.locked);
            if state.live.contains_key(destination) {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            let bytes = state
                .live
                .get(source)
                .ok_or(io::ErrorKind::NotFound)?
                .clone();
            state.synced.insert(destination.into(), bytes.clone());
            state.live.insert(destination.into(), bytes);
            Ok(())
        })
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        self.step("remove", |state| {
            state.live.remove(name);
            state.synced.remove(name);
            Ok(())
        })
    }

    fn sync_dir(&self) -> io::Result<()> {
        self.step("sync directory", |state| {
            state.durable = state.synced.clone();
            Ok(())
        })
    }

    fn lock(&self, _: &str) -> io::Result<Guard<'a>> {
        self.step("lock", |state| {
            if state.locked {
                Err(io::ErrorKind::WouldBlock.into())
            } else {
                Ok(())
            }
        })?;
        self.0.borrow_mut().locked = true;
        Ok(Guard(self))
    }
}

fn update(fs: &FakeFs, seed: u64, password: &str, rekey: bool) -> Result<(), StoreError> {
    let mut store = VaultStore::new(fs, vault(seed));
    if rekey {
        store
            .rekey("old", password, None, WeakPassword::Allow)
            .map(|_| ())
    } else {
        store.change_password("old", password, None, WeakPassword::Allow)
    }
}

fn assert_generation(fs: &FakeFs, previous: &[u8], before: &str, after: &str, new_password: &str) {
    let state = fs.0.borrow();
    if !state.replaced {
        assert_eq!(state.live["vault.rsk"], previous);
    }
    let verifier = vault(1);
    for bytes in state
        .live
        .iter()
        .filter(|(name, _)| name.as_str() == "vault.rsk" || name.as_str() == "vault.rsk.bak")
        .map(|(_, bytes)| bytes)
    {
        let (password, expected) = if bytes == previous {
            ("old", before)
        } else {
            (new_password, after)
        };
        let unlocked = verifier.unlock(bytes, password).unwrap();
        assert_eq!(
            unlocked.snapshot().encode().unwrap().as_slice(),
            expected.as_bytes()
        );
    }
    assert!(state.live.contains_key("vault.rsk") || state.live.contains_key("vault.rsk.bak"));
}

#[test]
fn every_publication_step_handles_errors_and_crashes() {
    let before = note_snapshot(0, "some confidential bytes");
    let after = note_snapshot(1, "some confidential bytes");
    let (previous, _) = file(&mut vault(9), 1, before.as_bytes());
    let password = "next password";
    for rekey in [false, true] {
        let complete = FakeFs::new(&previous, None);
        update(&complete, 10, password, rekey).unwrap();
        let state = complete.0.into_inner();
        let backup = &state.live["vault.rsk.bak"];
        assert_eq!(
            backup,
            if rekey {
                &state.live["vault.rsk"]
            } else {
                &previous
            }
        );
        for (index, op) in state.trace.into_iter().enumerate() {
            for fault in [Fault::Before, Fault::After, Fault::Crash] {
                let fs = FakeFs::new(&previous, Some((index, fault)));
                assert!(
                    update(&fs, 10, password, rekey).is_err(),
                    "reported success at {op}"
                );
                assert_generation(&fs, &previous, &before, &after, password);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Feature: briarcrypt, Property 6: Plaintext does not appear in the file
    // Feature: briarcrypt, Property 8: Crash safety of publication
    // Feature: briarcrypt, Property 9: Failures are never reported as success
    #[test]
    fn encrypted_generations_survive_injected_failures(
        seed in 1..=u64::MAX,
        secret in "[a-z0-9]{16,32}",
        next in "[a-z0-9]{16,32}",
        point in 0..16usize,
        crash in any::<bool>(),
    ) {
        let before = note_snapshot(0, &secret);
        let after = note_snapshot(1, &secret);
        let (previous, _) = file(&mut vault(seed), 1, before.as_bytes());
        let fs = FakeFs::new(&previous, Some((point, if crash { Fault::Crash } else { Fault::Before })));
        prop_assert!(update(&fs, seed.wrapping_add(1).max(1), &next, false).is_err());
        assert_generation(&fs, &previous, &before, &after, &next);
        let state = fs.0.borrow();
        for bytes in state.writes.iter().chain(state.live.values()) {
            for value in [secret.as_bytes(), next.as_bytes()] {
                prop_assert!(!bytes.windows(value.len()).any(|window| window == value));
            }
        }
    }

    // Feature: briarcrypt, Property 11: Invalid records change nothing
    #[test]
    fn invalid_records_never_publish_a_generation(seed in 1..=u64::MAX, body in "[a-z0-9]{16,32}", invalid in 0..4u8) {
        let mut wire: serde_json::Value = serde_json::from_str(&note_snapshot(0, &body)).unwrap();
        let record = &mut wire["records"][0];
        match invalid {
            0 => record["name"] = "".into(),
            1 => record["tags"] = serde_json::json!(["group:one", "group:two"]),
            2 => record["expires_at"] = "2026-04-31T00:00:00Z".into(),
            _ => record["notes"] = "not allowed on note records".into(),
        }
        let (original, _) = file(&mut vault(seed), 1, &serde_json::to_vec(&wire).unwrap());
        let fs = FakeFs::new(&original, None);
        prop_assert!(matches!(update(&fs, seed, "new", false), Err(StoreError::Vault(super::VaultError::InvalidSnapshot))));
        let state = fs.0.borrow();
        prop_assert_eq!(&state.live["vault.rsk"], &original);
        prop_assert!(!state.live.contains_key("vault.rsk.bak"));
        prop_assert!(state.writes.is_empty());
    }
}

#[test]
fn refuses_to_back_up_or_overwrite_an_externally_changed_generation() {
    let (previous, _) = file(&mut vault(9), 1, EMPTY_SNAPSHOT);
    let (external, _) = file(&mut vault(10), 1, EMPTY_SNAPSHOT);
    let fs = FakeFs::new(&previous, None);
    fs.0.borrow_mut().external = Some(external.clone());
    assert!(matches!(
        update(&fs, 11, "new", false),
        Err(StoreError::Changed)
    ));
    let state = fs.0.borrow();
    assert_eq!(state.live["vault.rsk"], external);
    assert!(!state.live.contains_key("vault.rsk.bak"));
    assert!(state.writes.is_empty());
}

#[test]
fn recovery_never_stages_foreign_bytes_and_preservation_failure_leaves_active() {
    let foreign = b"foreign plaintext, not a vault";
    let (backup, _) = file(&mut vault(5), 1, EMPTY_SNAPSHOT);
    let fs_with_backup = || {
        let fs = FakeFs::new(foreign, None);
        let mut state = fs.0.borrow_mut();
        state.allow_unlocked_reads = true;
        state.live.insert("vault.rsk.bak".into(), backup.clone());
        state.synced = state.live.clone();
        state.durable = state.live.clone();
        drop(state);
        fs
    };
    let complete = fs_with_backup();
    let store = VaultStore::new(&complete, vault(6));
    let report = store.prepare_recovery("old").unwrap().restore().unwrap();
    let state = complete.0.borrow();
    assert_eq!(state.live[&report.preserved_active.unwrap()], foreign);
    assert_eq!(state.live["vault.rsk"], backup);
    assert_eq!(state.writes, std::slice::from_ref(&backup));
    let link = state
        .trace
        .iter()
        .position(|&op| op == "preserve diagnostic")
        .unwrap();
    let sync = state
        .trace
        .iter()
        .position(|&op| op == "sync directory")
        .unwrap();
    for index in [link, sync] {
        for fault in [Fault::Before, Fault::After, Fault::Crash] {
            let fs = fs_with_backup();
            fs.0.borrow_mut().fault = Some((index, fault));
            let store = VaultStore::new(&fs, vault(6));
            let plan = store.prepare_recovery("old").unwrap();
            assert!(plan.restore().is_err());
            let state = fs.0.borrow();
            assert_eq!(state.live["vault.rsk"], foreign);
            assert_eq!(state.live["vault.rsk.bak"], backup);
            assert!(state.writes.is_empty());
        }
    }
}
