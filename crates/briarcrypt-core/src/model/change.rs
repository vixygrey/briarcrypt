use std::{error::Error, fmt, io, mem};

use serde::Deserialize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::vault::crypto::CryptoRng;

use super::{
    data::{HISTORY_LIMIT, Object, PasswordHistoryEntry, RecordData, RecordKind},
    record::{CustomField, Record, RecordError, RecordFields, RecordId, RecordTimestamp},
    secret::SecretText,
    snapshot::{MAX_RECORDS, Snapshot},
};

/// Caller-supplied record content. The vault assigns identity and timestamps.
pub struct RecordDraft {
    pub name: SecretText,
    pub tags: Vec<SecretText>,
    pub description: SecretText,
    pub notes: SecretText,
    pub custom_fields: Vec<CustomField>,
    pub expires_at: Option<RecordTimestamp>,
    pub data: RecordData,
}

impl RecordDraft {
    /// Decodes caller-supplied JSON without accepting an ID or modification timestamps.
    pub fn from_json(kind: RecordKind, bytes: &[u8]) -> Result<Self, RecordError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Draft<'a> {
            name: SecretText,
            tags: Option<Vec<SecretText>>,
            description: Option<SecretText>,
            notes: Option<SecretText>,
            custom_fields: Option<Vec<CustomField>>,
            expires_at: Option<RecordTimestamp>,
            #[serde(borrow)]
            data: &'a RawValue,
        }

        let Object(draft) = serde_json::from_slice::<Object<Draft<'_>>>(bytes)
            .map_err(|_| RecordError::invalid_draft())?;
        let data =
            RecordData::decode(kind, draft.data).map_err(|_| RecordError::invalid_draft())?;
        Ok(Self {
            name: draft.name,
            tags: draft.tags.unwrap_or_default(),
            description: draft
                .description
                .unwrap_or_else(|| SecretText::new(String::new())),
            notes: draft
                .notes
                .unwrap_or_else(|| SecretText::new(String::new())),
            custom_fields: draft.custom_fields.unwrap_or_default(),
            expires_at: draft.expires_at,
            data,
        })
    }

    fn into_record(
        self,
        id: RecordId,
        created_at: RecordTimestamp,
        updated_at: RecordTimestamp,
    ) -> Result<Record, ChangeError> {
        Record::new(
            id,
            RecordFields {
                name: self.name,
                tags: self.tags,
                description: self.description,
                notes: self.notes,
                custom_fields: self.custom_fields,
                created_at,
                updated_at,
                expires_at: self.expires_at,
            },
            self.data,
        )
        .map_err(ChangeError::InvalidRecord)
    }
}

pub enum Change {
    Add(RecordDraft),
    Edit {
        id: RecordId,
        expected: RecordVersion,
        draft: RecordDraft,
    },
    Delete {
        id: RecordId,
        expected: RecordVersion,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeResult {
    Added(RecordId),
    Edited(RecordId),
    Deleted(RecordId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeError {
    Conflict,
    InvalidRecord(RecordError),
    KindChanged,
    TooManyRecords,
    IdCollision,
    RandomnessUnavailable,
}

impl fmt::Display for ChangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict => f.write_str("record changed or was deleted; reload before retrying"),
            Self::InvalidRecord(error) => error.fmt(f),
            Self::KindChanged => f.write_str("cannot change the kind of an existing record"),
            Self::TooManyRecords => f.write_str("vault snapshot exceeds 100,000 records"),
            Self::IdCollision => f.write_str("generated record ID already exists"),
            Self::RandomnessUnavailable => f.write_str("secure randomness unavailable"),
        }
    }
}

impl Error for ChangeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidRecord(error) => Some(error),
            _ => None,
        }
    }
}

/// An opaque base version for optimistic record edits and deletes.
#[derive(Clone, Copy)]
pub struct RecordVersion {
    updated_at: RecordTimestamp,
    digest: [u8; 32],
}

impl fmt::Debug for RecordVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordVersion")
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}

impl PartialEq for RecordVersion {
    fn eq(&self, other: &Self) -> bool {
        bool::from(self.digest.ct_eq(&other.digest)) & (self.updated_at == other.updated_at)
    }
}

impl Eq for RecordVersion {}

struct HashWriter(Sha256);

impl io::Write for HashWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Record {
    /// Computes a version without retaining a plaintext serialization of the record.
    pub fn version(&self) -> RecordVersion {
        let mut writer = HashWriter(Sha256::new());
        assert!(
            serde_json::to_writer(&mut writer, self).is_ok(),
            "validated records must serialize"
        );
        RecordVersion {
            updated_at: self.fields().updated_at,
            digest: writer.0.finalize().into(),
        }
    }
}

impl Snapshot {
    pub(crate) fn apply_change(
        &mut self,
        change: Change,
        now: RecordTimestamp,
        rng: &mut impl CryptoRng,
    ) -> Result<ChangeResult, ChangeError> {
        match change {
            Change::Add(draft) => {
                if self.records().len() == MAX_RECORDS {
                    return Err(ChangeError::TooManyRecords);
                }
                let id = RecordId::generate(rng).map_err(|_| ChangeError::RandomnessUnavailable)?;
                if self.records().iter().any(|record| record.id() == id) {
                    return Err(ChangeError::IdCollision);
                }
                let record = draft.into_record(id, now, now)?;
                self.records_mut().push(record);
                Ok(ChangeResult::Added(id))
            }
            Change::Edit {
                id,
                expected,
                draft,
            } => {
                let index = checked_index(self.records(), id, expected)?;
                let record = &mut self.records_mut()[index];
                if record.kind() != draft.data.kind() {
                    return Err(ChangeError::KindChanged);
                }
                let mut replacement = draft.into_record(id, record.fields().created_at, now)?;
                // The supplied draft is validated before touching the stored record. The
                // stored history, rather than the draft's, survives the replacement.
                mem::swap(record, &mut replacement);
                preserve_history(record.data_mut(), replacement.into_data(), now);
                Ok(ChangeResult::Edited(id))
            }
            Change::Delete { id, expected } => {
                let index = checked_index(self.records(), id, expected)?;
                self.records_mut().remove(index);
                Ok(ChangeResult::Deleted(id))
            }
        }
    }
}

fn checked_index(
    records: &[Record],
    id: RecordId,
    expected: RecordVersion,
) -> Result<usize, ChangeError> {
    let (index, record) = records
        .iter()
        .enumerate()
        .find(|(_, record)| record.id() == id)
        .ok_or(ChangeError::Conflict)?;
    if record.fields().updated_at == expected.updated_at && record.version() == expected {
        Ok(index)
    } else {
        Err(ChangeError::Conflict)
    }
}

fn preserve_history(current: &mut RecordData, previous: RecordData, now: RecordTimestamp) {
    let (value, target_history, previous_value, mut history) = match (current, previous) {
        (RecordData::Login(current), RecordData::Login(previous)) => (
            &current.password,
            &mut current.password_history,
            previous.password,
            previous.password_history,
        ),
        (RecordData::ApiKey(current), RecordData::ApiKey(previous)) => (
            &current.token,
            &mut current.password_history,
            previous.token,
            previous.password_history,
        ),
        _ => return,
    };
    if *value != previous_value {
        let changed_at = history
            .first()
            .map_or(now, |entry| now.max(entry.changed_at));
        history.truncate(HISTORY_LIMIT - 1);
        history.insert(
            0,
            PasswordHistoryEntry {
                value: previous_value,
                changed_at,
            },
        );
    }
    *target_history = history;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::data::ApiKey;

    struct FixedRng(Option<u8>);

    impl CryptoRng for FixedRng {
        type Error = ();

        fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
            bytes.fill(self.0.ok_or(())?);
            Ok(())
        }
    }

    fn timestamp(seconds: i64) -> RecordTimestamp {
        RecordTimestamp::from_unix_seconds(seconds).unwrap()
    }

    fn text(value: &str) -> SecretText {
        SecretText::new(value.to_owned())
    }

    fn api_key_draft(token: &str, password_history: Vec<PasswordHistoryEntry>) -> RecordDraft {
        RecordDraft {
            name: text("API key"),
            tags: vec![],
            description: text(""),
            notes: text(""),
            custom_fields: vec![],
            expires_at: None,
            data: RecordData::ApiKey(ApiKey {
                token: text(token),
                service: "example".into(),
                password_history,
            }),
        }
    }

    #[test]
    fn history_is_not_replaceable_and_stays_ordered_when_the_clock_regresses() {
        let initial_history: Vec<_> = (21..=40)
            .rev()
            .map(|value| PasswordHistoryEntry {
                value: SecretText::new(value.to_string()),
                changed_at: timestamp(value),
            })
            .collect();
        let mut snapshot = Snapshot::new(7, vec![]).unwrap();
        let mut rng = FixedRng(Some(1));
        let ChangeResult::Added(id) = snapshot
            .apply_change(
                Change::Add(api_key_draft("old", initial_history.clone())),
                timestamp(50),
                &mut rng,
            )
            .unwrap()
        else {
            panic!("expected record addition");
        };

        let mut renamed = api_key_draft(
            "old",
            vec![PasswordHistoryEntry {
                value: text("not the stored history"),
                changed_at: timestamp(100),
            }],
        );
        renamed.name = text("renamed");
        snapshot
            .apply_change(
                Change::Edit {
                    id,
                    expected: snapshot.records()[0].version(),
                    draft: renamed,
                },
                timestamp(50),
                &mut rng,
            )
            .unwrap();
        let RecordData::ApiKey(key) = snapshot.records()[0].data() else {
            panic!("expected an API key");
        };
        assert_eq!(key.password_history, initial_history);

        snapshot
            .apply_change(
                Change::Edit {
                    id,
                    expected: snapshot.records()[0].version(),
                    draft: api_key_draft("new", vec![]),
                },
                timestamp(30),
                &mut rng,
            )
            .unwrap();
        let record = &snapshot.records()[0];
        assert_eq!(record.id(), id);
        assert_eq!(record.fields().created_at, timestamp(50));
        assert_eq!(record.fields().updated_at, timestamp(30));
        let RecordData::ApiKey(key) = record.data() else {
            panic!("expected an API key");
        };
        assert_eq!(key.password_history[0].value, text("old"));
        assert_eq!(key.password_history[0].changed_at, timestamp(40));
        assert_eq!(key.password_history[1..], initial_history[..19]);
    }

    #[test]
    fn id_collisions_and_entropy_failure_leave_the_existing_record_unchanged() {
        let mut snapshot = Snapshot::new(0, vec![]).unwrap();
        let mut rng = FixedRng(Some(1));
        snapshot
            .apply_change(
                Change::Add(api_key_draft("original", vec![])),
                timestamp(1),
                &mut rng,
            )
            .unwrap();
        let version = snapshot.records()[0].version();
        for (rng, expected) in [
            (&mut rng, ChangeError::IdCollision),
            (&mut FixedRng(None), ChangeError::RandomnessUnavailable),
        ] {
            assert_eq!(
                snapshot.apply_change(
                    Change::Add(api_key_draft("replacement", vec![])),
                    timestamp(2),
                    rng,
                ),
                Err(expected),
            );
            let [record] = snapshot.records() else {
                panic!("expected only the original record");
            };
            assert_eq!(record.version(), version);
        }
    }
}
