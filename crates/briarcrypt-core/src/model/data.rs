use std::{fmt, marker::PhantomData};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use serde_json::value::RawValue;

use super::{
    record::RecordTimestamp,
    secret::{SecretBytes, SecretText},
};

const KIB: usize = 1024;
const FIELD_LIMIT: usize = 64 * KIB;
const NOTE_LIMIT: usize = 10 * KIB * KIB;
pub(super) const HISTORY_LIMIT: usize = 20;

/// The kind discriminator of a record in the snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Login,
    ApiKey,
    Note,
    Otp,
    Passkey,
    SshKey,
}

/// The kind-specific fields of a record.
#[derive(Clone, PartialEq, Eq)]
pub enum RecordData {
    Login(Login),
    ApiKey(ApiKey),
    Note(Note),
    Otp(Otp),
    Passkey(Passkey),
    SshKey(SshKey),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub username: String,
    pub password: SecretText,
    pub urls: Vec<String>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub otp: Option<Otp>,
    #[serde(deserialize_with = "deserialize_history")]
    pub password_history: Vec<PasswordHistoryEntry>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiKey {
    pub token: SecretText,
    pub service: String,
    #[serde(deserialize_with = "deserialize_history")]
    pub password_history: Vec<PasswordHistoryEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PasswordHistoryEntry {
    pub value: SecretText,
    pub changed_at: RecordTimestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub body: SecretText,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Otp {
    pub seed: SecretBytes,
    pub algorithm: OtpAlgorithm,
    pub digits: u8,
    pub kind: OtpKind,
    pub issuer: String,
    pub account: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OtpAlgorithm {
    Sha1,
    Sha256,
    Sha512,
}

/// TOTP carries a period in seconds; HOTP carries a counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtpKind {
    Totp { period: u32 },
    Hotp { counter: u64 },
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passkey {
    pub rp_id: String,
    pub user_handle: String,
    pub credential_id: String,
    pub display_name: String,
    pub private_key: SecretBytes,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshKey {
    pub private_key: SecretText,
    pub public_key: String,
    pub key_type: String,
    pub fingerprint: String,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub passphrase: Option<SecretText>,
}

impl RecordData {
    pub fn kind(&self) -> RecordKind {
        match self {
            Self::Login(_) => RecordKind::Login,
            Self::ApiKey(_) => RecordKind::ApiKey,
            Self::Note(_) => RecordKind::Note,
            Self::Otp(_) => RecordKind::Otp,
            Self::Passkey(_) => RecordKind::Passkey,
            Self::SshKey(_) => RecordKind::SshKey,
        }
    }

    pub(super) fn decode(kind: RecordKind, raw: &RawValue) -> Result<Self, serde_json::Error> {
        fn decode_object<'de, T: Deserialize<'de>>(
            raw: &'de RawValue,
        ) -> Result<T, serde_json::Error> {
            serde_json::from_str::<Object<T>>(raw.get())
                .map(|object| object.0)
                .map_err(|_| de::Error::custom("invalid record payload"))
        }

        Ok(match kind {
            RecordKind::Login => Self::Login(decode_object(raw)?),
            RecordKind::ApiKey => Self::ApiKey(decode_object(raw)?),
            RecordKind::Note => Self::Note(decode_object(raw)?),
            RecordKind::Otp => Self::Otp(serde_json::from_str(raw.get())?),
            RecordKind::Passkey => Self::Passkey(decode_object(raw)?),
            RecordKind::SshKey => Self::SshKey(decode_object(raw)?),
        })
    }

    pub(super) fn serialize_payload<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match self {
            Self::Login(data) => data.serialize(serializer),
            Self::ApiKey(data) => data.serialize(serializer),
            Self::Note(data) => data.serialize(serializer),
            Self::Otp(data) => data.serialize(serializer),
            Self::Passkey(data) => data.serialize(serializer),
            Self::SshKey(data) => data.serialize(serializer),
        }
    }

    pub(super) fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Login(login) => {
                max_len("username", login.username.len(), FIELD_LIMIT)?;
                max_len("password", login.password.expose().len(), FIELD_LIMIT)?;
                for url in &login.urls {
                    max_len("urls", url.len(), FIELD_LIMIT)?;
                }
                if let Some(otp) = &login.otp {
                    otp.validate()?;
                }
                validate_history(&login.password_history)
            }
            Self::ApiKey(key) => {
                max_len("token", key.token.expose().len(), FIELD_LIMIT)?;
                max_len("service", key.service.len(), FIELD_LIMIT)?;
                validate_history(&key.password_history)
            }
            Self::Note(note) => max_len("body", note.body.expose().len(), NOTE_LIMIT),
            Self::Otp(otp) => otp.validate(),
            Self::Passkey(passkey) => {
                max_len("rp_id", passkey.rp_id.len(), FIELD_LIMIT)?;
                max_len("user_handle", passkey.user_handle.len(), FIELD_LIMIT)?;
                max_len("credential_id", passkey.credential_id.len(), FIELD_LIMIT)?;
                max_len("display_name", passkey.display_name.len(), FIELD_LIMIT)?;
                max_len(
                    "private_key",
                    passkey.private_key.expose().len(),
                    FIELD_LIMIT,
                )
            }
            Self::SshKey(key) => {
                max_len("private_key", key.private_key.expose().len(), FIELD_LIMIT)?;
                max_len("public_key", key.public_key.len(), 16 * KIB)?;
                if !(1..=128).contains(&key.key_type.len()) {
                    return Err("key_type");
                }
                if !(1..=256).contains(&key.fingerprint.len()) {
                    return Err("fingerprint");
                }
                if let Some(passphrase) = &key.passphrase {
                    max_len("passphrase", passphrase.expose().len(), FIELD_LIMIT)?;
                }
                Ok(())
            }
        }
    }
}

impl Otp {
    fn validate(&self) -> Result<(), &'static str> {
        if !(10..=FIELD_LIMIT).contains(&self.seed.expose().len()) {
            return Err("otp.seed");
        }
        if !(6..=8).contains(&self.digits) {
            return Err("otp.digits");
        }
        if let OtpKind::Totp { period } = self.kind
            && !(1..=300).contains(&period)
        {
            return Err("otp.period");
        }
        max_len("otp.issuer", self.issuer.len(), FIELD_LIMIT)?;
        max_len("otp.account", self.account.len(), FIELD_LIMIT)
    }
}

fn max_len(field: &'static str, len: usize, max: usize) -> Result<(), &'static str> {
    if len > max { Err(field) } else { Ok(()) }
}

fn validate_history(entries: &[PasswordHistoryEntry]) -> Result<(), &'static str> {
    max_len("password_history", entries.len(), HISTORY_LIMIT)?;
    for entry in entries {
        max_len(
            "password_history.value",
            entry.value.expose().len(),
            FIELD_LIMIT,
        )?;
    }
    if entries
        .windows(2)
        .any(|pair| pair[0].changed_at < pair[1].changed_at)
    {
        return Err("password_history.changed_at");
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum OtpMode {
    Totp,
    Hotp,
}

// The on-disk form flattens the mode and its one applicable parameter.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OtpWire<Seed, Text> {
    seed: Seed,
    algorithm: OtpAlgorithm,
    digits: u8,
    kind: OtpMode,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    period: Option<u32>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    counter: Option<u64>,
    issuer: Text,
    account: Text,
}

impl Serialize for Otp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (kind, period, counter) = match self.kind {
            OtpKind::Totp { period } => (OtpMode::Totp, Some(period), None),
            OtpKind::Hotp { counter } => (OtpMode::Hotp, None, Some(counter)),
        };
        OtpWire {
            seed: &self.seed,
            algorithm: self.algorithm,
            digits: self.digits,
            kind,
            period,
            counter,
            issuer: self.issuer.as_str(),
            account: self.account.as_str(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Otp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Object(wire) = Object::<OtpWire<SecretBytes, String>>::deserialize(deserializer)
            .map_err(|_| de::Error::custom("invalid OTP payload"))?;
        let kind = match (wire.kind, wire.period, wire.counter) {
            (OtpMode::Totp, Some(period), None) => OtpKind::Totp { period },
            (OtpMode::Hotp, None, Some(counter)) => OtpKind::Hotp { counter },
            _ => return Err(de::Error::custom("expected a TOTP period or HOTP counter")),
        };
        Ok(Self {
            seed: wire.seed,
            algorithm: wire.algorithm,
            digits: wire.digits,
            kind,
            issuer: wire.issuer,
            account: wire.account,
        })
    }
}

// An absent optional field is distinct from a present field of the wrong type, including null.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

// Serde's derived struct visitor also accepts positional sequences. The snapshot only accepts objects.
pub(super) struct Object<T>(pub(super) T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> de::Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map)).map(Object)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

fn deserialize_history<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<PasswordHistoryEntry>, D::Error> {
    struct HistoryVisitor;

    impl<'de> de::Visitor<'de> for HistoryVisitor {
        type Value = Vec<PasswordHistoryEntry>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(
                formatter,
                "at most {HISTORY_LIMIT} password history entries"
            )
        }

        fn visit_seq<A: de::SeqAccess<'de>>(
            self,
            mut sequence: A,
        ) -> Result<Self::Value, A::Error> {
            let mut entries =
                Vec::with_capacity(sequence.size_hint().unwrap_or(0).min(HISTORY_LIMIT));
            while entries.len() < HISTORY_LIMIT {
                let Some(Object(entry)) = sequence.next_element()? else {
                    return Ok(entries);
                };
                entries.push(entry);
            }
            if sequence.next_element::<de::IgnoredAny>()?.is_some() {
                return Err(de::Error::custom("too many password history entries"));
            }
            Ok(entries)
        }
    }

    deserializer.deserialize_seq(HistoryVisitor)
}
