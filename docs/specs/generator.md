---
spec: generator
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0, NIST SP 800-63B-4]
paths: [crates/briarcrypt-core/src/generator.rs, crates/briarcrypt-core/src/generator/tests.rs]
anchored: true
---

# Password generation

Requirements for the password and passphrase generator, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Strong random passwords and passphrases are generated for the user, so they do not reuse or invent weak ones.

## Requirements

- **GEN-1:** When a user requests a generated password, the password generator MUST produce it from the operating system's cryptographic random number generator without modulo bias.
  Test: `generator::tests::defaults_use_os_entropy_and_join_hyphenated_words_verbatim`, `generator::tests::rejection_sampler_skips_the_incomplete_interval`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-2:** When a user selects a length and one or more character classes, the password generator MUST produce a password of exactly that length using only the selected classes.
  Test: `generator::tests::passwords_cover_only_the_selected_nonempty_classes`, `generator::tests::generates_at_password_length_boundaries_and_shuffles_class_positions`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-3:** When a user selects more than one character class, the password generator MUST include at least one character from each selected class.
  Test: `generator::tests::passwords_cover_only_the_selected_nonempty_classes`, `generator::tests::generates_at_password_length_boundaries_and_shuffles_class_positions`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-4:** If the requested length is outside the bounds set by [password-generation](../decisions/password-generation.md), or no character class is selected, or the length is shorter than the number of selected classes, the password generator MUST reject the request with an error.
  Test: `generator::tests::validates_requests_before_drawing_entropy`, `generator::tests::passwords_cover_only_the_selected_nonempty_classes`
- **GEN-5:** If the user selects excluded characters, the password generator MUST NOT include them in the output.
  Test: `generator::tests::passwords_cover_only_the_selected_nonempty_classes`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-6:** The password generator MUST NOT write a generated password or passphrase to any log.
  Test: `generator::tests::generates_at_password_length_boundaries_and_shuffles_class_positions`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-7:** When a user requests a passphrase of N words, the password generator MUST produce exactly the N words it draws, each uniformly and independently from the embedded word list as GEN-1 sets out, joined by the selected separator exactly as given, even where the separator is empty or also occurs within a word.
  Test: `generator::tests::passphrases_join_independent_words_with_the_exact_separator`, `generator::tests::official_eff_word_list_is_unchanged_unique_and_prefix_free`, `generator::tests::defaults_use_os_entropy_and_join_hyphenated_words_verbatim`
  Why: [password-generation](../decisions/password-generation.md)
- **GEN-8:** If the requested word count is outside the bounds set by [password-generation](../decisions/password-generation.md), the password generator MUST reject the request with an error.
  Test: `generator::tests::validates_requests_before_drawing_entropy`
- **GEN-9:** When a user requests an explanation, the password generator MUST report the entropy in bits computed from the alphabet size and length, or from the word-list size and word count.
  Test: `generator::tests::passwords_cover_only_the_selected_nonempty_classes`, `generator::tests::passphrases_join_independent_words_with_the_exact_separator`
  Why: [password-generation](../decisions/password-generation.md)

## Non-goals

- Rating the strength of passwords the user types; the generator only creates new ones.
- Word lists other than the embedded EFF large list.

## Related decisions

- [Password and passphrase generation](../decisions/password-generation.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: GEN-5 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/generator.md).
- 2026-12-22: GEN-7 joins words with the separator exactly as given, from the testing design's correctness properties, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/generator.md).
