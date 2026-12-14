# Password generation

Status: Accepted Date: 2026-12-10 Issue: [#11](https://github.com/vixygrey/briarcrypt/issues/11) Requirements: 6

## Context

Requirement 6 asks for random passwords with a chosen length and classes, no modulo bias, at least one character per selected class, and exclusions.
Sites impose odd policies, so the generator needs a few switches.
It must use the operating system RNG and must not log output.

## Options considered

1. **Pick each character uniformly from the full allowed alphabet.**
   Simple, but may omit a selected class.
2. **Pick one from each selected class, fill the rest uniformly, then shuffle.**
   Guarantees class coverage.
   Slightly lowers entropy compared with option 1 for the same alphabet, which is negligible at normal lengths.
3. **Retry option 1 until all classes appear.**
   Unbiased in distribution over valid outputs but unbounded loops in the worst case and harder to test.

## Decision

Use option 2 for random passwords, and add a passphrase mode.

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

## Consequences

Users can satisfy most site policies.
Entropy is documented per request in `briarcrypt gen --explain`, computed from the alphabet size and length.
A password that must start with a letter is not supported in the MLP.
Custom word lists are not supported in the MLP.

## Verification

Properties 12 and 23.
Example tests for the unbiased sampling function with a stub RNG that returns boundary values.
