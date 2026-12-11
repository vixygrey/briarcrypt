use std::fmt;

use caseless::Caseless;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use super::{
    data::{Otp, RecordData, RecordKind},
    record::{Record, RecordId, RecordTimestamp},
    snapshot::Snapshot,
};

/// Metadata for explicitly presenting a candidate to the user, without its payload.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RecordMatch<'a> {
    pub id: RecordId,
    pub kind: RecordKind,
    pub name: &'a str,
    pub updated_at: RecordTimestamp,
}

impl<'a> From<&'a Record> for RecordMatch<'a> {
    fn from(record: &'a Record) -> Self {
        Self {
            id: record.id(),
            kind: record.kind(),
            name: record.fields().name.expose(),
            updated_at: record.fields().updated_at,
        }
    }
}

impl fmt::Debug for RecordMatch<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordMatch")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}

/// A selector did not identify exactly one record.
#[derive(Debug, PartialEq, Eq)]
pub enum ResolveError<'a> {
    NotFound,
    Ambiguous(Vec<RecordMatch<'a>>),
}

impl fmt::Display for ResolveError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("record not found"),
            Self::Ambiguous(matches) => {
                write!(
                    f,
                    "record selector is ambiguous ({} matches)",
                    matches.len()
                )
            }
        }
    }
}

impl std::error::Error for ResolveError<'_> {}

/// An exact ID wins; otherwise resolve across the union of ID prefixes and names.
pub fn resolve<'a>(snapshot: &'a Snapshot, selector: &str) -> Result<&'a Record, ResolveError<'a>> {
    let mut prefix = IdPrefix::parse(selector);
    if let Some(full) = prefix
        .as_ref()
        .filter(|prefix| prefix.whole_bytes == prefix.bytes.len())
    {
        let id = RecordId::from_bytes(full.bytes);
        if let Some(record) = snapshot.records().iter().find(|record| record.id() == id) {
            return Ok(record);
        }
        prefix = None;
    }

    let folded_selector;
    let name = if selector.is_ascii() {
        selector
    } else {
        folded_selector = Zeroizing::new(canonical_fold(selector).collect::<String>());
        folded_selector.as_str()
    };
    unique_match(snapshot.records().iter().filter(|record| {
        if prefix
            .as_ref()
            .is_some_and(|prefix| prefix.matches(record.id()))
        {
            return true;
        }
        let value = record.fields().name.expose();
        if value.is_ascii() {
            value.eq_ignore_ascii_case(name)
        } else {
            canonical_fold(value).eq(name.chars().map(|c| c.to_ascii_lowercase()))
        }
    }))
}

fn unique_match<'a>(
    mut matches: impl Iterator<Item = &'a Record>,
) -> Result<&'a Record, ResolveError<'a>> {
    let first = matches.next().ok_or(ResolveError::NotFound)?;
    let Some(second) = matches.next() else {
        return Ok(first);
    };
    Err(ResolveError::Ambiguous(
        [first, second]
            .into_iter()
            .chain(matches)
            .map(RecordMatch::from)
            .collect(),
    ))
}

struct IdPrefix {
    bytes: [u8; 16],
    whole_bytes: usize,
    high_nibble: Option<u8>,
}

impl IdPrefix {
    fn parse(selector: &str) -> Option<Self> {
        fn digit(byte: u8) -> Option<u8> {
            char::from(byte).to_digit(16).map(|digit| digit as u8)
        }

        if !(4..=32).contains(&selector.len()) {
            return None;
        }
        let (pairs, tail) = selector.as_bytes().as_chunks::<2>();
        let mut bytes = [0; 16];
        for (byte, &[high, low]) in bytes.iter_mut().zip(pairs) {
            *byte = digit(high)? << 4 | digit(low)?;
        }
        let high_nibble = match tail {
            [high] => Some(digit(*high)? << 4),
            _ => None,
        };
        Some(Self {
            bytes,
            whole_bytes: pairs.len(),
            high_nibble,
        })
    }

    fn matches(&self, id: RecordId) -> bool {
        let bytes = id.as_bytes();
        bytes.starts_with(&self.bytes[..self.whole_bytes])
            && self
                .high_nibble
                .is_none_or(|high| bytes[self.whole_bytes] & 0xf0 == high)
    }
}

// Decompose before folding so combining marks that fold to letters compare
// canonically, then compose for the NFC substring semantics of search.
fn canonical_fold(value: &str) -> impl Iterator<Item = char> + '_ {
    value.chars().nfd().default_case_fold().nfc()
}

/// Searches only the documented searchable fields, in snapshot order.
pub fn search<'a>(snapshot: &'a Snapshot, query: &str) -> Vec<&'a Record> {
    if query.is_empty() {
        return snapshot.records().iter().collect();
    }
    let pattern = SearchPattern::new(query);
    snapshot
        .records()
        .iter()
        .filter(|record| matches_record(record, &pattern))
        .collect()
}

fn matches_record(record: &Record, pattern: &SearchPattern) -> bool {
    let contains = |value: &str| pattern.contains_in(value);
    let matches_otp = |otp: &Otp| contains(&otp.issuer) || contains(&otp.account);
    let fields = record.fields();
    contains(fields.name.expose())
        || fields.tags.iter().any(|tag| contains(tag.expose()))
        || contains(fields.description.expose())
        || contains(fields.notes.expose())
        || fields
            .custom_fields
            .iter()
            .any(|field| contains(field.name.expose()))
        || match record.data() {
            RecordData::Login(login) => {
                contains(&login.username)
                    || login.urls.iter().any(|url| contains(url))
                    || login.otp.as_ref().is_some_and(matches_otp)
            }
            RecordData::ApiKey(key) => contains(&key.service),
            RecordData::Note(_) => false,
            RecordData::Otp(otp) => matches_otp(otp),
            RecordData::Passkey(passkey) => {
                contains(&passkey.rp_id) || contains(&passkey.display_name)
            }
            RecordData::SshKey(key) => contains(&key.fingerprint),
        }
}

// Knuth–Morris–Pratt finds substrings in the folded stream without making a
// normalized copy of each field or rescanning fields with repeated prefixes.
struct SearchPattern {
    chars: Zeroizing<Vec<char>>,
    prefix: Vec<usize>,
    ascii: bool,
}

impl SearchPattern {
    fn new(query: &str) -> Self {
        let chars = Zeroizing::new(if query.is_ascii() {
            query
                .bytes()
                .map(|b| char::from(b.to_ascii_lowercase()))
                .collect::<Vec<_>>()
        } else {
            canonical_fold(query).collect()
        });
        let ascii = chars.iter().all(char::is_ascii);
        let mut prefix = vec![0; chars.len()];
        for i in 1..chars.len() {
            prefix[i] = Self::advance(&chars, &prefix, prefix[i - 1], chars[i]);
        }
        Self {
            chars,
            prefix,
            ascii,
        }
    }

    fn advance(chars: &[char], prefix: &[usize], mut matched: usize, next: char) -> usize {
        while matched != 0 && chars[matched] != next {
            matched = prefix[matched - 1];
        }
        matched + usize::from(chars[matched] == next)
    }

    fn contains_in(&self, value: &str) -> bool {
        if value.is_ascii() {
            self.ascii
                && value.len() >= self.chars.len()
                && self.matches_chars(value.bytes().map(|b| char::from(b.to_ascii_lowercase())))
        } else {
            self.matches_chars(canonical_fold(value))
        }
    }

    fn matches_chars(&self, chars: impl Iterator<Item = char>) -> bool {
        let mut matched = 0;
        for next in chars {
            matched = Self::advance(&self.chars, &self.prefix, matched, next);
            if matched == self.chars.len() {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        data::{Login, Note, OtpAlgorithm, OtpKind},
        record::{CustomField, RecordFields},
        secret::{SecretBytes, SecretText},
    };
    use proptest::prelude::*;

    fn text(value: &str) -> SecretText {
        SecretText::new(value.to_owned())
    }

    fn fields(name: &str) -> RecordFields {
        let time = "2026-01-01T00:00:00Z".parse().unwrap();
        RecordFields {
            name: text(name),
            tags: Vec::new(),
            description: text(""),
            notes: text(""),
            custom_fields: Vec::new(),
            created_at: time,
            updated_at: time,
            expires_at: None,
        }
    }

    fn note(id: &str, name: &str) -> Record {
        Record::new(
            id.parse().unwrap(),
            fields(name),
            RecordData::Note(Note {
                body: text("excluded payload"),
            }),
        )
        .unwrap()
    }

    #[test]
    fn exact_ids_win_and_prefix_candidates_include_names() {
        let first = concat!("abcde000", "00000000", "00000000", "00000001");
        let second = concat!("abcdf010", "00000000", "00000000", "00000002");
        let full_name = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        let snapshot = Snapshot::new(
            0,
            vec![
                note(first, "private record name"),
                note(second, "other private name"),
                note("10000000000000000000000000000003", "abcd"),
                note("10000000000000000000000000000004", first),
                note("10000000000000000000000000000005", full_name),
                note("10000000000000000000000000000006", "abc"),
                note("10000000000000000000000000000007", "abcde"),
            ],
        )
        .unwrap();

        let uppercase_id = first.to_ascii_uppercase();
        for selector in [uppercase_id.as_str(), &first[..31]] {
            assert_eq!(
                resolve(&snapshot, selector).unwrap().id().to_string(),
                first
            );
        }
        let Err(err @ ResolveError::Ambiguous(_)) = resolve(&snapshot, "AbCd") else {
            panic!("prefix and name matches should be ambiguous");
        };
        assert!(!format!("{err:?} {err}").contains("private"));
        let ResolveError::Ambiguous(matches) = err else {
            unreachable!()
        };
        assert_eq!(matches.len(), 3);
        assert_eq!(matches[0].id.to_string(), first);
        assert_eq!(matches[1].id.to_string(), second);
        assert_eq!(matches[2].name, "abcd");
        let Err(ResolveError::Ambiguous(matches)) = resolve(&snapshot, "AbCdE") else {
            panic!("one matching prefix and one matching name should be ambiguous");
        };
        assert_eq!(
            matches.iter().map(|m| m.name).collect::<Vec<_>>(),
            ["private record name", "abcde"]
        );
        assert_eq!(matches[0].kind, RecordKind::Note);
        assert_eq!(matches[0].name, "private record name");
        assert_eq!(
            matches[0].updated_at,
            snapshot.records()[0].fields().updated_at
        );
        assert_eq!(
            resolve(&snapshot, "ABC").unwrap().fields().name.expose(),
            "abc"
        );
        assert_eq!(
            resolve(&snapshot, &full_name.to_ascii_uppercase())
                .unwrap()
                .fields()
                .name
                .expose(),
            full_name
        );
        assert!(matches!(
            resolve(&snapshot, "missing"),
            Err(ResolveError::NotFound)
        ));
    }

    proptest! {
        #[test]
        fn a_nonexact_selector_resolves_only_a_unique_union_match(
            width in 4..=30usize,
            rules in proptest::collection::vec(0u8..4, 0..20),
        ) {
            let selector = &"abcdef0123456789abcdef0123456789"[..width];
            let name = selector.to_ascii_uppercase();
            let records = rules.into_iter().enumerate().map(|(index, rule)| {
                let base = if rule & 1 != 0 { selector } else { "f" };
                let id = format!("{base:0<30}{index:02x}");
                note(&id, if rule & 2 != 0 { &name } else { "unrelated" })
            }).collect();
            let snapshot = Snapshot::new(0, records).unwrap();
            let expected: Vec<_> = snapshot.records().iter()
                .filter(|record| record.id().to_string().starts_with(selector)
                    || record.fields().name.expose().eq_ignore_ascii_case(selector))
                .map(Record::id)
                .collect();
            match (expected.as_slice(), resolve(&snapshot, &name)) {
                ([], Err(ResolveError::NotFound)) => {}
                ([id], Ok(record)) => prop_assert_eq!(record.id(), *id),
                (ids, Err(ResolveError::Ambiguous(matches))) if ids.len() > 1 => {
                    prop_assert_eq!(matches.iter().map(|candidate| candidate.id).collect::<Vec<_>>(), ids);
                }
                (ids, result) => prop_assert!(false, "wrong result for {} candidates: {:?}", ids.len(), result.map(Record::id)),
            }
        }
    }

    #[test]
    fn resolves_canonical_and_expanding_name_folds() {
        let snapshot = Snapshot::new(
            0,
            vec![
                note("10000000000000000000000000000001", "Straße Café"),
                note("20000000000000000000000000000002", "STRASSE Cafe\u{301}"),
                note("30000000000000000000000000000003", "A\u{345}\u{300}"),
            ],
        )
        .unwrap();
        let Err(ResolveError::Ambiguous(matches)) = resolve(&snapshot, "strasse CAFÉ") else {
            panic!("equivalent names should be ambiguous");
        };
        assert_eq!(
            matches.iter().map(|m| m.name).collect::<Vec<_>>(),
            ["Straße Café", "STRASSE Cafe\u{301}"]
        );
        assert_eq!(
            resolve(&snapshot, "A\u{300}\u{345}").unwrap().id(),
            snapshot.records()[2].id()
        );
    }

    #[test]
    fn searches_folded_substrings_and_embedded_otp_but_not_payloads() {
        let mut fields = fields("Keyword");
        fields.notes = text("aBaBaBaC");
        fields.custom_fields.push(CustomField {
            name: text("custom label"),
            value: text("excluded payload"),
            secret: false,
        });
        let login = Record::new(
            RecordId::from_bytes([1; 16]),
            fields,
            RecordData::Login(Login {
                username: "user".into(),
                password: text("excluded payload"),
                urls: Vec::new(),
                otp: Some(Otp {
                    seed: SecretBytes::new(vec![1; 20]),
                    algorithm: OtpAlgorithm::Sha1,
                    digits: 6,
                    kind: OtpKind::Totp { period: 30 },
                    issuer: "Die Straße".into(),
                    account: "Oﬃcer Cafe\u{301}".into(),
                }),
                password_history: Vec::new(),
            }),
        )
        .unwrap();
        let id = login.id();
        let snapshot = Snapshot::new(
            0,
            vec![login, note("20000000000000000000000000000002", "note")],
        )
        .unwrap();

        for query in ["STRASSE", "OFFICER CAFÉ", "ABABAC", "KEY", "CUSTOM LABEL"] {
            assert_eq!(
                search(&snapshot, query)
                    .into_iter()
                    .map(Record::id)
                    .collect::<Vec<_>>(),
                [id],
                "{query}"
            );
        }
        assert!(search(&snapshot, "excluded payload").is_empty());
        assert!(search(&snapshot, "officer cafe").is_empty());
    }
}
