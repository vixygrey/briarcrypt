use std::{fmt, str};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

/// An exact UTF-8 secret that is zeroized on drop.
#[derive(Clone)]
pub struct SecretText(Zeroizing<String>);

impl SecretText {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    pub fn expose(&self) -> &str {
        self.0.as_str()
    }
}

impl PartialEq for SecretText {
    fn eq(&self, other: &Self) -> bool {
        self.expose()
            .as_bytes()
            .ct_eq(other.expose().as_bytes())
            .into()
    }
}

impl Eq for SecretText {}

impl fmt::Debug for SecretText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl fmt::Display for SecretText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[REDACTED]")
    }
}

impl Serialize for SecretText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.expose())
    }
}

impl<'de> Deserialize<'de> for SecretText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TextVisitor;

        impl<'de> de::Visitor<'de> for TextVisitor {
            type Value = SecretText;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a UTF-8 secret string")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(SecretText::new(value.to_owned()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(SecretText::new(value))
            }
        }

        deserializer
            .deserialize_str(TextVisitor)
            .map_err(|_| de::Error::custom("expected a UTF-8 secret string"))
    }
}

/// An exact binary secret that is zeroized on drop and stored as padded Base64.
#[derive(Clone)]
pub struct SecretBytes(Zeroizing<Vec<u8>>);

impl SecretBytes {
    pub fn new(value: Vec<u8>) -> Self {
        Self(Zeroizing::new(value))
    }

    pub fn expose(&self) -> &[u8] {
        self.0.as_slice()
    }
}

impl PartialEq for SecretBytes {
    fn eq(&self, other: &Self) -> bool {
        self.expose().ct_eq(other.expose()).into()
    }
}

impl Eq for SecretBytes {}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl fmt::Display for SecretBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[REDACTED]")
    }
}

impl Serialize for SecretBytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let len = base64::encoded_len(self.expose().len(), true)
            .ok_or_else(|| ser::Error::custom("Base64 secret is too large"))?;
        let mut encoded = Zeroizing::new(vec![0; len]);
        let len = STANDARD
            .encode_slice(self.expose(), encoded.as_mut_slice())
            .map_err(|_| ser::Error::custom("could not encode Base64 secret"))?;
        let text = str::from_utf8(&encoded[..len])
            .map_err(|_| ser::Error::custom("could not encode Base64 secret"))?;
        serializer.serialize_str(text)
    }
}

impl<'de> Deserialize<'de> for SecretBytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BytesVisitor;

        impl<'de> de::Visitor<'de> for BytesVisitor {
            type Value = SecretBytes;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a canonical padded Base64 secret string")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                let mut decoded =
                    SecretBytes::new(vec![0; base64::decoded_len_estimate(value.len())]);
                let len = STANDARD
                    .decode_slice(value, decoded.0.as_mut_slice())
                    .map_err(|_| E::custom("invalid Base64 secret"))?;
                decoded.0.truncate(len);
                Ok(decoded)
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                self.visit_str(Zeroizing::new(value).as_str())
            }
        }

        deserializer
            .deserialize_str(BytesVisitor)
            .map_err(|_| de::Error::custom("expected a canonical padded Base64 secret string"))
    }
}

#[cfg(test)]
mod tests {
    use super::SecretBytes;

    #[test]
    fn base64_secrets_match_rfc_4648_and_refuse_noncanonical_text() {
        // RFC 4648, section 10.
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            let json = format!("\"{encoded}\"");
            let secret = SecretBytes::new(plain.as_bytes().to_vec());
            assert_eq!(serde_json::to_string(&secret).unwrap(), json);
            let decoded: SecretBytes = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded.expose(), plain.as_bytes());
        }
        for noncanonical in ["\"Zh==\"", "\"Zg\"", "\"Zg=\"", "\"Zm9v\\n\"", "\"Zm-v\""] {
            assert!(
                serde_json::from_str::<SecretBytes>(noncanonical).is_err(),
                "{noncanonical}"
            );
        }
    }
}
