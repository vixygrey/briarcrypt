use proptest::prelude::*;
use sha2::{Digest, Sha256};

use super::*;

struct Seeded(u64);

impl CryptoRng for Seeded {
    type Error = std::convert::Infallible;

    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        for byte in bytes {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            *byte = self.0 as u8;
        }
        Ok(())
    }
}

struct Draws<'a>(&'a [u16]);

impl CryptoRng for Draws<'_> {
    type Error = ();

    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        let (&value, rest) = self.0.split_first().ok_or(())?;
        self.0 = rest;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
}

fn class(byte: u8) -> u8 {
    match byte {
        b'a'..=b'z' => 1,
        b'A'..=b'Z' => 2,
        b'0'..=b'9' => 4,
        33..=126 => 8,
        _ => 0,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Feature: briarcrypt, Property 12: Generated passwords satisfy their request
    #[test]
    fn passwords_cover_only_the_selected_nonempty_classes(
        seed in 1..=u64::MAX,
        length in 8..=256usize,
        classes in 1..16u8,
        exclusions in proptest::collection::vec(33..=126u8, 0..96),
        no_ambiguous in any::<bool>(),
    ) {
        let exclude = String::from_utf8(exclusions).unwrap();
        let allowed = |byte: u8| class(byte) & classes != 0
            && !exclude.as_bytes().contains(&byte)
            && !(no_ambiguous && b"0Oo1lI|".contains(&byte));
        let request = GeneratorRequest::Password(PasswordRequest {
            length,
            classes: CharacterClasses {
                lowercase: classes & 1 != 0,
                uppercase: classes & 2 != 0,
                digits: classes & 4 != 0,
                symbols: classes & 8 != 0,
            },
            exclude: &exclude,
            no_ambiguous,
        });
        let result = generate(&request, &mut Seeded(seed));
        let counts = [1, 2, 4, 8].map(|group| (33..=126u8).filter(|&byte| class(byte) == group && allowed(byte)).count());
        if [1, 2, 4, 8].into_iter().zip(counts).any(|(group, count)| classes & group != 0 && count == 0) {
            let empty = matches!(result, Err(GeneratorError::EmptyClass(_)));
            prop_assert!(empty);
        } else {
            let generated = result.unwrap();
            let output = generated.secret.expose();
            prop_assert_eq!(output.len(), length);
            prop_assert!(output.bytes().all(allowed));
            prop_assert_eq!(output.bytes().fold(0, |mask, byte| mask | class(byte)), classes);
            let expected = length as f64 * (counts.into_iter().sum::<usize>() as f64).log2();
            prop_assert_eq!(generated.info.entropy_bits(), expected);
        }
    }

    // Feature: briarcrypt, Property 23: Passphrases satisfy their request
    #[test]
    fn passphrases_join_independent_words_with_the_exact_separator(
        draws in proptest::collection::vec(0..7776u16, 4..=32),
        sep in prop_oneof![Just("".into()), Just("-".into()), Just("abacus".into()), ".{0,8}"],
    ) {
        let expected_words: Vec<_> = WORD_LIST.split_terminator('\n')
            .map(|line| line.trim_end_matches('\r').split_at(6).1)
            .collect();
        let expected = draws.iter().map(|&draw| expected_words[usize::from(draw)]).collect::<Vec<_>>().join(&sep);
        let mut rng = Draws(&draws);
        let request = GeneratorRequest::Passphrase(PassphraseRequest { words: draws.len(), separator: &sep });
        let generated = generate(&request, &mut rng).unwrap();
        prop_assert_eq!(generated.secret.expose(), expected);
        prop_assert!(rng.0.is_empty());
        prop_assert_eq!(generated.info.entropy_bits(), draws.len() as f64 * 7_776f64.log2());
        prop_assert_eq!(generated.info.warning().is_some(), draws.len() < 6);
    }
}

#[test]
fn rejection_sampler_skips_the_incomplete_interval() {
    let mut draws = Draws(&[65_535, 65_530, 65_529, 65_535]);
    assert_eq!(index(&mut draws, 10), Ok(9));
    assert_eq!(index(&mut draws, 256), Ok(255));
    assert!(draws.0.is_empty());
}

#[test]
fn validates_requests_before_drawing_entropy() {
    let mut no_entropy = Draws(&[]);
    for length in [0, 3, 7, 257, usize::MAX] {
        let request = GeneratorRequest::Password(PasswordRequest {
            length,
            ..PasswordRequest::default()
        });
        assert_eq!(
            generate(&request, &mut no_entropy).unwrap_err(),
            GeneratorError::PasswordLength
        );
    }
    for words in [0, 3, 33, usize::MAX] {
        let request = GeneratorRequest::Passphrase(PassphraseRequest {
            words,
            ..PassphraseRequest::default()
        });
        assert_eq!(
            generate(&request, &mut no_entropy).unwrap_err(),
            GeneratorError::WordCount
        );
    }
    let request = GeneratorRequest::Password(PasswordRequest {
        classes: CharacterClasses {
            lowercase: false,
            uppercase: false,
            digits: false,
            symbols: false,
        },
        ..PasswordRequest::default()
    });
    assert_eq!(
        generate(&request, &mut no_entropy).unwrap_err(),
        GeneratorError::NoClasses
    );
    let request = GeneratorRequest::Password(PasswordRequest {
        exclude: "0123456789",
        ..PasswordRequest::default()
    });
    assert_eq!(
        generate(&request, &mut no_entropy).unwrap_err(),
        GeneratorError::EmptyClass("digit")
    );
    let request = GeneratorRequest::Password(PasswordRequest::default());
    assert_eq!(
        generate(&request, &mut no_entropy).unwrap_err(),
        GeneratorError::RandomnessUnavailable
    );
    let request = GeneratorRequest::Passphrase(PassphraseRequest::default());
    assert_eq!(
        generate(&request, &mut no_entropy).unwrap_err(),
        GeneratorError::RandomnessUnavailable
    );
}

#[test]
fn generates_at_password_length_boundaries_and_shuffles_class_positions() {
    for length in [8, 256] {
        let request = GeneratorRequest::Password(PasswordRequest {
            length,
            ..PasswordRequest::default()
        });
        let zeros = vec![0; 2 * length - 1];
        let generated = generate(&request, &mut Draws(&zeros)).unwrap();
        let output = generated.secret.expose();
        assert_eq!(output.len(), length);
        assert!(output.starts_with("A0!a"));
        assert!(output[4..].bytes().all(|byte| byte == b'a'));
        assert!(!format!("{generated:?}").contains(output));
        assert!(generated.info.entropy_note().contains("upper bound"));
    }
}

#[test]
fn defaults_use_os_entropy_and_join_hyphenated_words_verbatim() {
    let request = GeneratorRequest::Password(PasswordRequest::default());
    let password = generate_os(&request).unwrap();
    assert_eq!(password.secret.expose().len(), 24);
    let request = GeneratorRequest::Passphrase(PassphraseRequest::default());
    let generated = generate(&request, &mut Draws(&[2008, 0, 7775, 0, 1, 2])).unwrap();
    assert_eq!(
        generated.secret.expose(),
        "drop-down-abacus-zoom-abacus-abdomen-abdominal"
    );
    assert!(generated.info.warning().is_none());
}

#[test]
fn official_eff_word_list_is_unchanged_unique_and_prefix_free() {
    assert_eq!(
        format!("{:x}", Sha256::digest(WORD_LIST.as_bytes())),
        "addd35536511597a02fa0a9ff1e5284677b8883b83e986e43f15a3db996b903e"
    );
    assert_eq!(WORD_LIST.lines().count(), 7_776);
    let mut sorted = *WORDS;
    assert!(sorted.iter().all(|word| !word.is_empty()));
    sorted.sort_unstable();
    assert!(
        sorted
            .windows(2)
            .all(|words| !words[1].starts_with(words[0]))
    );
}
