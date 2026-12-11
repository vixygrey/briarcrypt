use std::{collections::HashSet, fmt, io};

use serde::{Deserialize, Deserializer, Serialize, de};
use zeroize::Zeroizing;

use super::record::Record;

pub(crate) const MAX_SNAPSHOT_LEN: usize = 64 * 1024 * 1024;
pub(super) const MAX_RECORDS: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    SizeLimit,
    InvalidSnapshot,
    DuplicateId,
    TooManyRecords,
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SizeLimit => "vault snapshot exceeds 64 MiB",
            Self::InvalidSnapshot => "invalid vault snapshot",
            Self::DuplicateId => "vault snapshot contains duplicate record IDs",
            Self::TooManyRecords => "vault snapshot exceeds 100,000 records",
        })
    }
}

impl std::error::Error for SnapshotError {}

/// The authenticated vault contents, including its publication revision.
pub struct Snapshot {
    revision: u64,
    records: Vec<Record>,
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("revision", &self.revision)
            .field("record_count", &self.records.len())
            .finish()
    }
}

impl Snapshot {
    pub fn new(revision: u64, records: Vec<Record>) -> Result<Self, SnapshotError> {
        if records.len() > MAX_RECORDS {
            return Err(SnapshotError::TooManyRecords);
        }
        if records.len() > 1 {
            let mut ids = HashSet::with_capacity(records.len());
            for record in &records {
                if !ids.insert(record.id()) {
                    return Err(SnapshotError::DuplicateId);
                }
            }
        }
        Ok(Self { revision, records })
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, SnapshotError> {
        if bytes.len() > MAX_SNAPSHOT_LEN {
            return Err(SnapshotError::SizeLimit);
        }
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let mut too_many_records = false;
        let (revision, records) = deserializer
            .deserialize_map(SnapshotVisitor(&mut too_many_records))
            .map_err(|_| {
                if too_many_records {
                    SnapshotError::TooManyRecords
                } else {
                    SnapshotError::InvalidSnapshot
                }
            })?;
        deserializer
            .end()
            .map_err(|_| SnapshotError::InvalidSnapshot)?;
        Self::new(revision, records)
    }

    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, SnapshotError> {
        #[derive(Serialize)]
        struct WireSnapshot<'a> {
            revision: u64,
            records: &'a [Record],
        }

        let wire = WireSnapshot {
            revision: self.revision,
            records: &self.records,
        };
        // Size first so an oversized snapshot never allocates an output buffer and
        // a valid snapshot never reallocates a buffer containing plaintext.
        let mut counter = BoundedWriter::new(io::sink(), MAX_SNAPSHOT_LEN);
        serde_json::to_writer(&mut counter, &wire).map_err(|_| {
            if counter.exhausted {
                SnapshotError::SizeLimit
            } else {
                SnapshotError::InvalidSnapshot
            }
        })?;
        let size = MAX_SNAPSHOT_LEN - counter.remaining;
        let mut bytes = Zeroizing::new(Vec::with_capacity(size));
        serde_json::to_writer(BoundedWriter::new(&mut *bytes, size), &wire)
            .map_err(|_| SnapshotError::InvalidSnapshot)?;
        Ok(bytes)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn records(&self) -> &[Record] {
        &self.records
    }

    pub(super) fn records_mut(&mut self) -> &mut Vec<Record> {
        &mut self.records
    }

    pub(crate) fn increment_revision(&mut self) -> Option<()> {
        self.revision = self.revision.checked_add(1)?;
        Some(())
    }
}

#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "snake_case")]
enum SnapshotField {
    Revision,
    Records,
    #[serde(other)]
    Unknown,
}

struct SnapshotVisitor<'a>(&'a mut bool);

impl<'de> de::Visitor<'de> for SnapshotVisitor<'_> {
    type Value = (u64, Vec<Record>);

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a snapshot object")
    }

    fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut revision = None;
        let mut records = None;
        while let Some(field) = map.next_key()? {
            match field {
                SnapshotField::Revision => {
                    if revision.is_some() {
                        return Err(de::Error::duplicate_field("revision"));
                    }
                    revision = Some(map.next_value()?);
                }
                SnapshotField::Records => {
                    if records.is_some() {
                        return Err(de::Error::duplicate_field("records"));
                    }
                    records = Some(map.next_value_seed(RecordsVisitor(self.0))?);
                }
                SnapshotField::Unknown => return Err(de::Error::custom("unknown snapshot field")),
            }
        }
        let revision = revision.ok_or_else(|| de::Error::missing_field("revision"))?;
        let records = records.ok_or_else(|| de::Error::missing_field("records"))?;
        Ok((revision, records))
    }
}

struct RecordsVisitor<'a>(&'a mut bool);

impl<'de> de::DeserializeSeed<'de> for RecordsVisitor<'_> {
    type Value = Vec<Record>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> de::Visitor<'de> for RecordsVisitor<'_> {
    type Value = Vec<Record>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an array of records")
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut records = Vec::new();
        for _ in 0..MAX_RECORDS {
            let Some(record) = seq.next_element()? else {
                return Ok(records);
            };
            records.push(record);
        }
        // Probe for an extra element without parsing it as a record or skipping its contents.
        seq.next_element_seed(RecordLimit(self.0))?;
        Ok(records)
    }
}

struct RecordLimit<'a>(&'a mut bool);

impl<'de> de::DeserializeSeed<'de> for RecordLimit<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, _deserializer: D) -> Result<(), D::Error> {
        *self.0 = true;
        Err(de::Error::custom("too many records"))
    }
}

struct BoundedWriter<W> {
    inner: W,
    remaining: usize,
    exhausted: bool,
}

impl<W> BoundedWriter<W> {
    fn new(inner: W, limit: usize) -> Self {
        Self {
            inner,
            remaining: limit,
            exhausted: false,
        }
    }
}

impl<W: io::Write> io::Write for BoundedWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.remaining {
            self.exhausted = true;
            return Err(io::ErrorKind::WriteZero.into());
        }
        let written = self.inner.write(bytes)?;
        self.remaining -= written;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
