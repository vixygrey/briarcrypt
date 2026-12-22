---
status: built
decisions: [password-generation]
areas: [generator]
---

# Password_Generator

`generate_os(&GeneratorRequest)` returns a redacted secret plus entropy and warning information.
`generate` accepts an injected `CryptoRng` for deterministic verification.
Password mode samples each selected class after exclusions, fills the remaining positions uniformly from the combined alphabet, and applies a Fisher-Yates shuffle.
Its alphabet-space figure is an upper bound because required class coverage changes the distribution.
Passphrase mode samples independently from the complete embedded EFF long list and joins the words with the separator verbatim.
The original list contains hyphenated words, so splitting on a separator is not always a reliable way to count words.
[Third-party notices](../../crates/briarcrypt-core/data/THIRD_PARTY_NOTICES.md) holds the word list's attribution.

## Generator rules

- Classes: lowercase `a-z`, uppercase `A-Z`, digits `0-9`, and symbols `!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~`.
- Length: 8 to 256 inclusive.
  Default 24 with all four classes (confirmed).
  A request shorter than the number of selected classes is an error.
- Exclusions: a user-supplied set of characters is removed from every class.
  If a class becomes empty, the request is an error.
- Option `--no-ambiguous` excludes `0 O o 1 l I |`.
- Sampling: rejection sampling from the OS RNG to avoid modulo bias, and Fisher-Yates shuffle for position.
- Output type is `Secret<String>`.
  It is never logged.
- Passphrase mode: choose N words uniformly and independently from the EFF large word list (7,776 words, about 12.9 bits per word) and join them with a separator.
  Default 6 words (about 77.5 bits), separator `-`.
  Allowed range 4 to 32 words; fewer than 6 prints a warning, because EFF recommends at least six words for this list.
  Word choice uses the same rejection sampling over the OS RNG.
- Word list: vendor the list into the repository as a data file embedded in the binary, with its license text and attribution in a third-party notices file.
  EFF states that its lists are available under Creative Commons Attribution 3.0 US; confirm that on the EFF page for the large list when vendoring.
  A test asserts 7,776 unique, non-empty entries and a checksum, so an accidental edit fails CI.
- `--explain` prints the entropy in bits, computed from the alphabet size and length, or the word-list size and word count.
  It does not claim more than that.
  Entropy assumes the generator output is used as generated, and the text says so.
