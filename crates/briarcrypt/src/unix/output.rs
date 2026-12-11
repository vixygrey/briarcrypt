use std::{
    borrow::Borrow,
    io::{self, Write},
};

use briarcrypt_core::model::{
    data::{Otp, OtpKind, RecordData, RecordKind},
    record::{CustomField, Record, RecordTimestamp},
};
use serde::{
    Serialize, Serializer,
    ser::{SerializeMap, SerializeSeq},
};

use super::Failure;

pub(super) fn batch<R: Borrow<Record>>(
    out: &mut impl Write,
    records: &[R],
    reveal: bool,
    now: Option<RecordTimestamp>,
) -> Result<(), Failure> {
    #[derive(Serialize)]
    #[serde(bound(serialize = "R: Borrow<Record>"))]
    struct Document<'a, R> {
        schema_version: u32,
        records: Records<'a, R>,
    }
    json(
        out,
        &Document {
            schema_version: 1,
            records: Records {
                records,
                reveal,
                now,
            },
        },
    )
}

struct Records<'a, R> {
    records: &'a [R],
    reveal: bool,
    now: Option<RecordTimestamp>,
}
impl<R: Borrow<Record>> Serialize for Records<'_, R> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.records.len()))?;
        for record in self.records {
            seq.serialize_element(&RecordView {
                record: record.borrow(),
                reveal: self.reveal,
                now: self.now,
            })?;
        }
        seq.end()
    }
}

struct RecordView<'a> {
    record: &'a Record,
    reveal: bool,
    now: Option<RecordTimestamp>,
}
impl Serialize for RecordView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fields = self.record.fields();
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("id", &self.record.id())?;
        map.serialize_entry("kind", &self.record.kind())?;
        map.serialize_entry("name", &fields.name)?;
        map.serialize_entry("tags", &fields.tags)?;
        map.serialize_entry("created_at", &fields.created_at)?;
        map.serialize_entry("updated_at", &fields.updated_at)?;
        map.serialize_entry("expires_at", &fields.expires_at)?;
        if let Some(now) = self.now {
            map.serialize_entry("expired", &expired(self.record, now))?;
        }
        if self.reveal {
            map.serialize_entry("description", &fields.description)?;
            map.serialize_entry("notes", &fields.notes)?;
        }
        map.serialize_entry(
            "custom_fields",
            &CustomFields {
                fields: &fields.custom_fields,
                reveal: self.reveal,
            },
        )?;
        map.serialize_entry(
            "data",
            &Data {
                data: self.record.data(),
                reveal: self.reveal,
            },
        )?;
        map.end()
    }
}

pub(super) fn expired(record: &Record, now: RecordTimestamp) -> bool {
    record
        .fields()
        .expires_at
        .is_some_and(|expires| expires < now)
}

pub(super) const fn kind_name(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Login => "login",
        RecordKind::ApiKey => "api_key",
        RecordKind::Note => "note",
        RecordKind::Otp => "otp",
        RecordKind::Passkey => "passkey",
        RecordKind::SshKey => "ssh_key",
    }
}

struct CustomFields<'a> {
    fields: &'a [CustomField],
    reveal: bool,
}
impl Serialize for CustomFields<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use briarcrypt_core::model::secret::SecretText;
        #[derive(Serialize)]
        struct Field<'a> {
            name: &'a SecretText,
            secret: bool,
            #[serde(skip_serializing_if = "Option::is_none")]
            value: Option<&'a SecretText>,
        }
        let mut seq = serializer.serialize_seq(Some(self.fields.len()))?;
        for field in self.fields {
            seq.serialize_element(&Field {
                name: &field.name,
                secret: field.secret,
                value: (self.reveal || !field.secret).then_some(&field.value),
            })?;
        }
        seq.end()
    }
}

struct Data<'a> {
    data: &'a RecordData,
    reveal: bool,
}
impl Serialize for Data<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let RecordData::Otp(otp) = self.data {
            return OtpView(otp).serialize(serializer);
        }
        let mut map = serializer.serialize_map(None)?;
        macro_rules! fields {
            ($value:ident; $($field:ident),+ $(,)?) => { $(map.serialize_entry(stringify!($field), &$value.$field)?;)+ };
        }
        match self.data {
            RecordData::Login(data) => {
                fields!(data; username, urls);
                if let Some(otp) = &data.otp {
                    map.serialize_entry("otp", &OtpView(otp))?;
                }
                if self.reveal {
                    fields!(data; password, password_history);
                }
            }
            RecordData::ApiKey(data) => {
                fields!(data; service);
                if self.reveal {
                    fields!(data; token, password_history);
                }
            }
            RecordData::Note(data) => {
                if self.reveal {
                    fields!(data; body);
                }
            }
            RecordData::Passkey(data) => {
                fields!(data; rp_id, user_handle, credential_id, display_name);
            }
            RecordData::SshKey(data) => {
                fields!(data; public_key, key_type, fingerprint);
                if self.reveal {
                    fields!(data; private_key);
                    if let Some(passphrase) = &data.passphrase {
                        map.serialize_entry("passphrase", passphrase)?;
                    }
                }
            }
            RecordData::Otp(_) => unreachable!(),
        }
        map.end()
    }
}

struct OtpView<'a>(&'a Otp);
impl Serialize for OtpView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(6))?;
        map.serialize_entry("algorithm", &self.0.algorithm)?;
        map.serialize_entry("digits", &self.0.digits)?;
        map.serialize_entry("issuer", &self.0.issuer)?;
        map.serialize_entry("account", &self.0.account)?;
        match self.0.kind {
            OtpKind::Totp { period } => {
                map.serialize_entry("kind", "totp")?;
                map.serialize_entry("period", &period)?;
            }
            OtpKind::Hotp { counter } => {
                map.serialize_entry("kind", "hotp")?;
                map.serialize_entry("counter", &counter)?;
            }
        }
        map.end()
    }
}

pub(super) fn raw(
    out: &mut impl Write,
    record: &Record,
    field: Option<&str>,
) -> Result<(), Failure> {
    let fields = record.fields();
    let field = match field {
        Some(field) => field,
        None => match record.data() {
            RecordData::Login(_) => "password",
            RecordData::ApiKey(_) => "token",
            RecordData::Note(_) => "body",
            RecordData::SshKey(_) => "private_key",
            _ => {
                return Err((
                    2,
                    "this record kind has no default field; use --field or --json".into(),
                ));
            }
        },
    };
    let text = match field {
        "id" => return write!(out, "{}", record.id()).map_err(io_failure),
        "kind" => kind_name(record.kind()),
        "name" => fields.name.expose(),
        "description" => fields.description.expose(),
        "notes" => fields.notes.expose(),
        "created_at" => return write!(out, "{}", fields.created_at).map_err(io_failure),
        "updated_at" => return write!(out, "{}", fields.updated_at).map_err(io_failure),
        "expires_at" => {
            return match fields.expires_at {
                Some(time) => write!(out, "{time}").map_err(io_failure),
                None => Err(missing_field()),
            };
        }
        "tags" => return json(out, &fields.tags),
        "custom_fields" => {
            return json(
                out,
                &CustomFields {
                    fields: &fields.custom_fields,
                    reveal: true,
                },
            );
        }
        _ => match built_in(out, record.data(), field)? {
            BuiltIn::Text(text) => text,
            BuiltIn::Written => return Ok(()),
            BuiltIn::Unknown => fields
                .custom_fields
                .iter()
                .find(|value| value.name.expose() == field.strip_prefix("custom:").unwrap_or(field))
                .map(|value| value.value.expose())
                .ok_or_else(missing_field)?,
        },
    };
    out.write_all(text.as_bytes()).map_err(io_failure)
}

enum BuiltIn<'a> {
    Text(&'a str),
    Written,
    Unknown,
}

fn built_in<'a>(
    out: &mut impl Write,
    data: &'a RecordData,
    field: &str,
) -> Result<BuiltIn<'a>, Failure> {
    let value = match (data, field) {
        (RecordData::Login(data), "password") => data.password.expose(),
        (RecordData::Login(data), "username") => &data.username,
        (RecordData::Login(data), "urls") => {
            return json(out, &data.urls).map(|()| BuiltIn::Written);
        }
        (RecordData::Login(data), "otp") => {
            return json(out, &OtpView(data.otp.as_ref().ok_or_else(missing_field)?))
                .map(|()| BuiltIn::Written);
        }
        (RecordData::Login(data), "password_history") => {
            return json(out, &data.password_history).map(|()| BuiltIn::Written);
        }
        (RecordData::ApiKey(data), "token") => data.token.expose(),
        (RecordData::ApiKey(data), "service") => &data.service,
        (RecordData::ApiKey(data), "password_history") => {
            return json(out, &data.password_history).map(|()| BuiltIn::Written);
        }
        (RecordData::Note(data), "body") => data.body.expose(),
        (RecordData::Passkey(data), "rp_id") => &data.rp_id,
        (RecordData::Passkey(data), "user_handle") => &data.user_handle,
        (RecordData::Passkey(data), "credential_id") => &data.credential_id,
        (RecordData::Passkey(data), "display_name") => &data.display_name,
        (RecordData::Passkey(_), "private_key") | (RecordData::Otp(_), "seed") => {
            return Err(missing_field());
        }
        (RecordData::SshKey(data), "private_key") => data.private_key.expose(),
        (RecordData::SshKey(data), "public_key") => &data.public_key,
        (RecordData::SshKey(data), "key_type") => &data.key_type,
        (RecordData::SshKey(data), "fingerprint") => &data.fingerprint,
        (RecordData::SshKey(data), "passphrase") => {
            data.passphrase.as_ref().ok_or_else(missing_field)?.expose()
        }
        (RecordData::Otp(data), "issuer") => &data.issuer,
        (RecordData::Otp(data), "account") => &data.account,
        (RecordData::Otp(data), "digits") => {
            return write!(out, "{}", data.digits)
                .map(|()| BuiltIn::Written)
                .map_err(io_failure);
        }
        (RecordData::Otp(data), "algorithm") => match data.algorithm {
            briarcrypt_core::model::data::OtpAlgorithm::Sha1 => "SHA1",
            briarcrypt_core::model::data::OtpAlgorithm::Sha256 => "SHA256",
            briarcrypt_core::model::data::OtpAlgorithm::Sha512 => "SHA512",
        },
        (RecordData::Otp(data), "period") => {
            return match data.kind {
                OtpKind::Totp { period } => write!(out, "{period}")
                    .map(|()| BuiltIn::Written)
                    .map_err(io_failure),
                _ => Err(missing_field()),
            };
        }
        (RecordData::Otp(data), "counter") => {
            return match data.kind {
                OtpKind::Hotp { counter } => write!(out, "{counter}")
                    .map(|()| BuiltIn::Written)
                    .map_err(io_failure),
                _ => Err(missing_field()),
            };
        }
        _ => return Ok(BuiltIn::Unknown),
    };
    Ok(BuiltIn::Text(value))
}

fn missing_field() -> Failure {
    (11, "field is unavailable for this record".into())
}
fn json(out: &mut impl Write, value: &impl Serialize) -> Result<(), Failure> {
    serde_json::to_writer(out, value).map_err(|_| (14, "could not write JSON output".into()))
}
pub(super) fn io_failure(error: io::Error) -> Failure {
    (14, format!("could not write output: {error}"))
}

#[cfg(test)]
mod tests;
