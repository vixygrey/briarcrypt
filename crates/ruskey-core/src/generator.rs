//! Random passwords and passphrases, with no frontend output or persistence.

use std::{fmt, mem, sync::LazyLock};

use zeroize::Zeroizing;

use crate::{
    model::secret::SecretText,
    vault::crypto::{CryptoRng, OsRng},
};

const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = br##"!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"##;
const AMBIGUOUS: &[u8] = b"0Oo1lI|";
const ALPHABET_LEN: usize = LOWER.len() + UPPER.len() + DIGITS.len() + SYMBOLS.len();
const MAX_PASSWORD_LEN: usize = 256;
const MAX_WORDS: usize = 32;
const WORD_COUNT: usize = 7_776;
const WORD_LIST: &str = include_str!("../data/eff_large_wordlist.txt");

static WORDS: LazyLock<[&str; WORD_COUNT]> = LazyLock::new(|| {
    let mut lines = WORD_LIST.lines();
    std::array::from_fn(|_| {
        lines
            .next()
            .and_then(|line| line.split_once('\t'))
            .expect("embedded EFF list has one dice code per word")
            .1
    })
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterClasses {
    pub lowercase: bool,
    pub uppercase: bool,
    pub digits: bool,
    pub symbols: bool,
}

impl Default for CharacterClasses {
    fn default() -> Self {
        Self {
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PasswordRequest<'a> {
    pub length: usize,
    pub classes: CharacterClasses,
    pub exclude: &'a str,
    pub no_ambiguous: bool,
}

impl Default for PasswordRequest<'_> {
    fn default() -> Self {
        Self {
            length: 24,
            classes: CharacterClasses::default(),
            exclude: "",
            no_ambiguous: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PassphraseRequest<'a> {
    pub words: usize,
    pub separator: &'a str,
}

impl Default for PassphraseRequest<'_> {
    fn default() -> Self {
        Self {
            words: 6,
            separator: "-",
        }
    }
}

#[derive(Clone, Copy)]
pub enum GeneratorRequest<'a> {
    Password(PasswordRequest<'a>),
    Passphrase(PassphraseRequest<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationInfo {
    Password { length: usize, alphabet_size: usize },
    Passphrase { words: usize },
}

impl GenerationInfo {
    /// Password mode returns an alphabet-space upper bound, not a min-entropy guarantee.
    pub fn entropy_bits(self) -> f64 {
        let (draws, choices) = match self {
            Self::Password {
                length,
                alphabet_size,
            } => (length, alphabet_size),
            Self::Passphrase { words } => (words, WORD_COUNT),
        };
        draws as f64 * (choices as f64).log2()
    }

    pub const fn entropy_note(self) -> &'static str {
        match self {
            Self::Password { .. } => {
                "Alphabet-space upper bound. Required class coverage can lower actual entropy. Assumes the password is used as generated."
            }
            Self::Passphrase { .. } => {
                "Based on independent uniform word choices. Assumes the passphrase is used as generated."
            }
        }
    }

    pub const fn warning(self) -> Option<&'static str> {
        match self {
            Self::Passphrase { words } if words < 6 => {
                Some("EFF recommends at least six words from its long word list.")
            }
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Generated {
    pub secret: SecretText,
    pub info: GenerationInfo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorError {
    PasswordLength,
    NoClasses,
    EmptyClass(&'static str),
    WordCount,
    OutputTooLarge,
    RandomnessUnavailable,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PasswordLength => f.write_str("password length must be 8 to 256 characters"),
            Self::NoClasses => f.write_str("select at least one password character class"),
            Self::EmptyClass(class) => write!(f, "exclusions leave no {class} characters"),
            Self::WordCount => f.write_str("passphrases must contain 4 to 32 words"),
            Self::OutputTooLarge => f.write_str("passphrase output is too large"),
            Self::RandomnessUnavailable => f.write_str("secure randomness unavailable"),
        }
    }
}

impl std::error::Error for GeneratorError {}

/// Generates with operating-system randomness.
pub fn generate_os(request: &GeneratorRequest<'_>) -> Result<Generated, GeneratorError> {
    generate(request, &mut OsRng)
}

/// Generates using an injected source. Production callers must provide cryptographic randomness.
pub fn generate(
    request: &GeneratorRequest<'_>,
    rng: &mut impl CryptoRng,
) -> Result<Generated, GeneratorError> {
    match request {
        GeneratorRequest::Password(request) => password(request, rng),
        GeneratorRequest::Passphrase(request) => passphrase(request, rng),
    }
}

fn password(
    request: &PasswordRequest<'_>,
    rng: &mut impl CryptoRng,
) -> Result<Generated, GeneratorError> {
    if !(8..=MAX_PASSWORD_LEN).contains(&request.length) {
        return Err(GeneratorError::PasswordLength);
    }
    let mut excluded = [false; 128];
    for byte in request.exclude.bytes().filter(u8::is_ascii) {
        excluded[usize::from(byte)] = true;
    }
    if request.no_ambiguous {
        for &byte in AMBIGUOUS {
            excluded[usize::from(byte)] = true;
        }
    }

    let mut alphabet = [0; ALPHABET_LEN];
    let mut end = 0;
    let mut class_ends = [0; 4];
    let mut class_count = 0;
    for (enabled, label, members) in [
        (request.classes.lowercase, "lowercase", LOWER),
        (request.classes.uppercase, "uppercase", UPPER),
        (request.classes.digits, "digit", DIGITS),
        (request.classes.symbols, "symbol", SYMBOLS),
    ] {
        if !enabled {
            continue;
        }
        let start = end;
        for byte in members
            .iter()
            .copied()
            .filter(|&byte| !excluded[usize::from(byte)])
        {
            alphabet[end] = byte;
            end += 1;
        }
        if start == end {
            return Err(GeneratorError::EmptyClass(label));
        }
        class_ends[class_count] = end;
        class_count += 1;
    }
    if class_count == 0 {
        return Err(GeneratorError::NoClasses);
    }

    let mut bytes = Zeroizing::new(Vec::with_capacity(request.length));
    let mut start = 0;
    for &stop in &class_ends[..class_count] {
        bytes.push(alphabet[start + index(rng, stop - start)?]);
        start = stop;
    }
    for _ in class_count..request.length {
        bytes.push(alphabet[index(rng, end)?]);
    }
    for last in (1..bytes.len()).rev() {
        bytes.swap(last, index(rng, last + 1)?);
    }
    let secret = String::from_utf8(mem::take(&mut *bytes))
        .unwrap_or_else(|_| unreachable!("generator alphabet is ASCII"));
    Ok(Generated {
        secret: SecretText::new(secret),
        info: GenerationInfo::Password {
            length: request.length,
            alphabet_size: end,
        },
    })
}

fn passphrase(
    request: &PassphraseRequest<'_>,
    rng: &mut impl CryptoRng,
) -> Result<Generated, GeneratorError> {
    if !(4..=MAX_WORDS).contains(&request.words) {
        return Err(GeneratorError::WordCount);
    }
    let separator_bytes = request
        .separator
        .len()
        .checked_mul(request.words - 1)
        .ok_or(GeneratorError::OutputTooLarge)?;
    let mut selection = Zeroizing::new([0usize; MAX_WORDS]);
    let mut word_bytes = 0;
    for slot in &mut selection[..request.words] {
        *slot = index(rng, WORD_COUNT)?;
        word_bytes += WORDS[*slot].len();
    }
    let size = separator_bytes
        .checked_add(word_bytes)
        .ok_or(GeneratorError::OutputTooLarge)?;
    let mut text = Zeroizing::new(String::new());
    text.try_reserve_exact(size)
        .map_err(|_| GeneratorError::OutputTooLarge)?;
    for (position, &choice) in selection[..request.words].iter().enumerate() {
        if position != 0 {
            text.push_str(request.separator);
        }
        text.push_str(WORDS[choice]);
    }
    Ok(Generated {
        secret: SecretText::new(mem::take(&mut *text)),
        info: GenerationInfo::Passphrase {
            words: request.words,
        },
    })
}

fn index(rng: &mut impl CryptoRng, count: usize) -> Result<usize, GeneratorError> {
    const RANGE: usize = u16::MAX as usize + 1;
    let limit = RANGE - RANGE % count;
    let mut bytes = Zeroizing::new([0; 2]);
    loop {
        rng.fill(&mut *bytes)
            .map_err(|_| GeneratorError::RandomnessUnavailable)?;
        let value = usize::from(u16::from_le_bytes(*bytes));
        if value < limit {
            return Ok(value % count);
        }
    }
}

#[cfg(test)]
mod tests;
