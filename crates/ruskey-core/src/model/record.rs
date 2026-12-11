use std::{fmt, marker::PhantomData, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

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
