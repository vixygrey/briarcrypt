use std::{borrow::Cow, collections::HashSet, fmt, marker::PhantomData, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser::SerializeStruct};
use serde_json::value::RawValue;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use unicode_normalization::{UnicodeNormalization, is_nfc};

use super::{
    data::{Object, RecordData, RecordKind},
    secret::SecretText,
};
use crate::vault::crypto::CryptoRng;

/// Stable, non-secret identity of a record, serialized as lowercase hexadecimal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecordId([u8; 16]);

impl RecordId {
    /// Draws an ID from the supplied RNG. The vault must check uniqueness before insertion.
    pub fn generate<R: CryptoRng>(rng: &mut R) -> Result<Self, R::Error> {
        let mut bytes = [0; 16];
        rng.fill(&mut bytes)?;
        Ok(Self(bytes))
    }

    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

/// An invalid record identifier or timestamp in the snapshot wire format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordFieldError {
    Id,
    Timestamp,
}

impl fmt::Display for RecordFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Id => "record ID must be 32 lowercase hexadecimal characters",
            Self::Timestamp => "record timestamp must be whole-second RFC 3339 in UTC",
        })
    }
}

impl std::error::Error for RecordFieldError {}

impl FromStr for RecordId {
    type Err = RecordFieldError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        fn digit(byte: u8) -> Result<u8, RecordFieldError> {
            match byte {
                b'0'..=b'9' => Ok(byte - b'0'),
                b'a'..=b'f' => Ok(byte - b'a' + 10),
                _ => Err(RecordFieldError::Id),
            }
        }
        let hex: &[u8; 32] = value
            .as_bytes()
            .try_into()
            .map_err(|_| RecordFieldError::Id)?;
        let mut bytes = [0; 16];
        for (byte, &[high, low]) in bytes.iter_mut().zip(hex.as_chunks::<2>().0) {
            *byte = digit(high)? << 4 | digit(low)?;
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut hex = [0; 32];
        for (&byte, pair) in self.0.iter().zip(hex.as_chunks_mut::<2>().0) {
            pair[0] = DIGITS[usize::from(byte >> 4)];
            pair[1] = DIGITS[usize::from(byte & 0x0f)];
        }
        f.write_str(str::from_utf8(&hex).expect("hex digits are ASCII"))
    }
}

/// UTC record metadata and password history timestamp with whole-second precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordTimestamp(OffsetDateTime);

impl RecordTimestamp {
    pub fn from_unix_seconds(seconds: i64) -> Result<Self, RecordFieldError> {
        let datetime = OffsetDateTime::from_unix_timestamp(seconds)
            .map_err(|_| RecordFieldError::Timestamp)?;
        if !(0..=9999).contains(&datetime.year()) {
            return Err(RecordFieldError::Timestamp);
        }
        Ok(Self(datetime))
    }

    pub const fn unix_seconds(self) -> i64 {
        self.0.unix_timestamp()
    }
}

impl FromStr for RecordTimestamp {
    type Err = RecordFieldError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if !matches!(value.get(19..), Some("Z" | "z" | "+00:00")) {
            return Err(RecordFieldError::Timestamp);
        }
        let datetime =
            OffsetDateTime::parse(value, &Rfc3339).map_err(|_| RecordFieldError::Timestamp)?;
        if datetime.nanosecond() != 0 {
            return Err(RecordFieldError::Timestamp);
        }
        Ok(Self(datetime))
    }
}

impl fmt::Display for RecordTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let datetime = self.0;
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            datetime.year(),
            u8::from(datetime.month()),
            datetime.day(),
            datetime.hour(),
            datetime.minute(),
            datetime.second(),
        )
    }
}

fn deserialize_text<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: FromStr<Err = RecordFieldError>,
    D: Deserializer<'de>,
{
    struct WireText<T>(PhantomData<T>);

    impl<'de, T: FromStr<Err = RecordFieldError>> de::Visitor<'de> for WireText<T> {
        type Value = T;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a record ID or timestamp string")
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<T, E> {
            value.parse().map_err(E::custom)
        }
    }

    deserializer.deserialize_str(WireText(PhantomData))
}

impl Serialize for RecordId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for RecordId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_text(deserializer)
    }
}

impl Serialize for RecordTimestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for RecordTimestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_text(deserializer)
    }
}

#[derive(Serialize)]
pub struct CustomField {
    pub name: SecretText,
    pub value: SecretText,
    pub secret: bool,
}

impl<'de> Deserialize<'de> for CustomField {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            name: SecretText,
            value: SecretText,
            secret: bool,
        }

        let Object(wire) = Object::<Wire>::deserialize(deserializer)
            .map_err(|_| de::Error::custom("invalid custom field"))?;
        Ok(Self {
            name: wire.name,
            value: wire.value,
            secret: wire.secret,
        })
    }
}

/// Common fields supplied before a record is validated.
pub struct RecordFields {
    pub name: SecretText,
    pub tags: Vec<SecretText>,
    pub description: SecretText,
    pub notes: SecretText,
    pub custom_fields: Vec<CustomField>,
    pub created_at: RecordTimestamp,
    pub updated_at: RecordTimestamp,
    pub expires_at: Option<RecordTimestamp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordError(&'static str);

impl RecordError {
    pub(super) const fn invalid_draft() -> Self {
        Self("invalid record document")
    }
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for RecordError {}

/// A validated record with an immutable ID. JSON serialization is for encrypted snapshots.
pub struct Record {
    id: RecordId,
    fields: RecordFields,
    data: RecordData,
}

impl Record {
    pub fn new(id: RecordId, fields: RecordFields, data: RecordData) -> Result<Self, RecordError> {
        validate_fields(&fields, data.kind())?;
        data.validate().map_err(RecordError)?;
        Ok(Self { id, fields, data })
    }

    pub const fn id(&self) -> RecordId {
        self.id
    }

    pub fn kind(&self) -> RecordKind {
        self.data.kind()
    }

    pub const fn fields(&self) -> &RecordFields {
        &self.fields
    }

    pub const fn data(&self) -> &RecordData {
        &self.data
    }

    pub(super) fn data_mut(&mut self) -> &mut RecordData {
        &mut self.data
    }

    pub(super) fn into_data(self) -> RecordData {
        self.data
    }
}

fn validate_fields(fields: &RecordFields, kind: RecordKind) -> Result<(), RecordError> {
    const MAX_FIELD: usize = 64 * 1024;
    if !(1..=256).contains(&fields.name.expose().len()) {
        return Err(RecordError("record name must be 1 to 256 bytes"));
    }
    if fields.tags.len() > 32 {
        return Err(RecordError("record has more than 32 tags"));
    }
    let mut group_seen = false;
    for tag in &fields.tags {
        let tag = tag.expose();
        if !(1..=64).contains(&tag.len()) {
            return Err(RecordError("record tags must be 1 to 64 bytes"));
        }
        if let Some(path) = tag.strip_prefix("group:") {
            if group_seen || path.is_empty() {
                return Err(RecordError(
                    "record must have at most one nonempty group path",
                ));
            }
            group_seen = true;
        }
    }
    if fields.description.expose().len() > 4096 {
        return Err(RecordError("record description exceeds 4096 bytes"));
    }
    let notes_len = fields.notes.expose().len();
    if notes_len > MAX_FIELD || (matches!(kind, RecordKind::Note) && notes_len != 0) {
        return Err(RecordError("invalid record notes"));
    }
    if fields.custom_fields.len() > 64 {
        return Err(RecordError("record has more than 64 custom fields"));
    }
    let mut names = HashSet::with_capacity(fields.custom_fields.len());
    for field in &fields.custom_fields {
        let name = field.name.expose();
        if !(1..=256).contains(&name.len()) || field.value.expose().len() > MAX_FIELD {
            return Err(RecordError("invalid custom field length"));
        }
        let canonical = if is_nfc(name) {
            Cow::Borrowed(name)
        } else {
            Cow::Owned(name.nfc().collect::<String>())
        };
        if !names.insert(canonical) {
            return Err(RecordError("duplicate custom field name"));
        }
    }
    Ok(())
}

impl Serialize for Record {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Payload<'a>(&'a RecordData);
        impl Serialize for Payload<'_> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.0.serialize_payload(serializer)
            }
        }

        let mut wire = serializer.serialize_struct("Record", 11)?;
        wire.serialize_field("id", &self.id)?;
        wire.serialize_field("kind", &self.kind())?;
        wire.serialize_field("name", &self.fields.name)?;
        wire.serialize_field("tags", &self.fields.tags)?;
        wire.serialize_field("description", &self.fields.description)?;
        wire.serialize_field("notes", &self.fields.notes)?;
        wire.serialize_field("custom_fields", &self.fields.custom_fields)?;
        wire.serialize_field("created_at", &self.fields.created_at)?;
        wire.serialize_field("updated_at", &self.fields.updated_at)?;
        wire.serialize_field("expires_at", &self.fields.expires_at)?;
        wire.serialize_field("data", &Payload(&self.data))?;
        wire.end()
    }
}

impl<'de> Deserialize<'de> for Record {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire<'a> {
            id: RecordId,
            kind: RecordKind,
            name: SecretText,
            tags: Vec<SecretText>,
            description: SecretText,
            notes: SecretText,
            custom_fields: Vec<CustomField>,
            created_at: RecordTimestamp,
            updated_at: RecordTimestamp,
            expires_at: Option<RecordTimestamp>,
            #[serde(borrow)]
            data: &'a RawValue,
        }

        let Object(wire) = Object::<Wire<'_>>::deserialize(deserializer)
            .map_err(|_| de::Error::custom("invalid record fields"))?;
        let data = RecordData::decode(wire.kind, wire.data)
            .map_err(|_| de::Error::custom("invalid record data"))?;
        Self::new(
            wire.id,
            RecordFields {
                name: wire.name,
                tags: wire.tags,
                description: wire.description,
                notes: wire.notes,
                custom_fields: wire.custom_fields,
                created_at: wire.created_at,
                updated_at: wire.updated_at,
                expires_at: wire.expires_at,
            },
            data,
        )
        .map_err(de::Error::custom)
    }
}
