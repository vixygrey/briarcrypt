---
status: partly-built
decisions: []
specs: [unlock, format, persistence, records, manage, generator, otp, clipboard, cli, hygiene, import, sync, hardware, build, tui]
---

# Testing

## Testing Strategy

### Layers

| Layer           | Tool                                                                  | Scope                                                                |
| --------------- | --------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Unit            | `cargo test`                                                          | Envelope codec, record validation, OTP vectors, generator edge cases |
| Property-based  | `proptest`                                                            | Requirements that hold for every input, at least 100 cases each      |
| Fault injection | `Filesystem` test implementation                                      | Every step of the publication sequence                               |
| Golden vectors  | Checked-in `.rsk` files                                               | Format stability, so a future change to version 1 fails a test       |
| Integration     | `assert_cmd` against the built binary                                 | CLI behavior, exit codes, stdout and stderr separation               |
| TUI             | `ratatui` test backend                                                | Rendering, masking, key handling                                     |
| Platform        | CI on Linux                                                           | Clipboard, locking, rename and fsync behavior                        |
| Sync            | Local bare Git repositories                                           | Tamper, rollback, and divergent edits                                |
| Benchmarks      | `criterion`                                                           | BUILD-1 and BUILD-2                                                      |
| Fuzz            | `cargo-fuzz` on `envelope::decode`, import parsers, `otpauth` parsing | Crash and allocation bugs on untrusted input                         |

Property tests use the cheap `test-kdf` policy for speed.
A small set of tests uses the production policy.
Each property test carries a comment naming the requirements whose `Test:` lines name it, such as `// Property test for GEN-7 and GEN-9.`

### Configuration, documentation, and workflow requirements

BUILD-3, BUILD-4, BUILD-6, BUILD-13 to BUILD-17, and HYGIENE-7 to HYGIENE-14 are about documents and process.
They are checked by review and by CI smoke checks (for example, that the README links the threat model, that no MCP dependency appears in `Cargo.toml`, and that `cargo` runs with `--locked`).
They are not property-tested.

## Property tests

A requirement that must hold for every input, not only for chosen examples, is shown by a property test, named on the requirement's `Test:` line like any other test.
The requirements state the rules; this table shows which property test covers each group of them, and which issue adds the ones not built yet.

| What holds for every input | Requirements | Property test |
| :--- | :--- | :--- |
| Records round-trip under any canonically equivalent password | UNLOCK-4, RECORD-6 | `added_records_round_trip_with_canonically_equivalent_passwords` |
| The envelope round-trips byte for byte | FORMAT-1 | `envelope_round_trip` |
| Tampering and wrong passwords give one unlock failure | UNLOCK-4, UNLOCK-5, FORMAT-4 | `authentication_does_not_reveal_failure_stage` |
| Malformed files and passwords are rejected before key derivation | FORMAT-1 to FORMAT-3, FORMAT-8, FORMAT-9, HW-8, UNLOCK-12 | `malformed_framing_and_kdf_are_rejected`, `nul_rejected_even_before_envelope_parsing` |
| Every write uses a fresh nonce | FORMAT-5 | `identical_snapshots_use_fresh_nonces` |
| Password change and rekey keep the records and retire the old keys | UNLOCK-7, UNLOCK-10, UNLOCK-13, UNLOCK-14 | `rotations_preserve_records_and_apply_key_policy` |
| Publication survives any failure, never reports a failed save, and writes no plaintext | STORE-6 to STORE-8, STORE-13, STORE-15, UNLOCK-6, FORMAT-6 | `encrypted_generations_survive_injected_failures` |
| Invalid records change nothing | RECORD-4, STORE-7 | `invalid_records_never_publish_a_generation` |
| The store agrees with a reference model | MANAGE-2, MANAGE-3, MANAGE-5, MANAGE-6, RECORD-10 | `persisted_crud_lookup_and_search_agree_with_a_reference_model` |
| Generated passwords satisfy their request | GEN-2 to GEN-5, GEN-9 | `passwords_cover_only_the_selected_nonempty_classes` |
| Passphrases satisfy their request | GEN-7, GEN-9 | `passphrases_join_independent_words_with_the_exact_separator` |
| Each setting takes the highest-precedence value present | CLI-10, CLI-11 | `every_setting_uses_its_own_precedence` |
| Clipboard clearing and interval bounds | CLIP-2, CLIP-3, CLIP-7 | [#14](https://github.com/vixygrey/briarcrypt/issues/14) |
| Secrets are redacted, and JSON output round-trips | CLI-4, CLI-6, CLI-15, HYGIENE-4, MANAGE-8 | [#12](https://github.com/vixygrey/briarcrypt/issues/12) |
| TOTP time steps, and `otpauth` round trip and safe rejection | OTP-5, OTP-6, OTP-8, OTP-10 | [#16](https://github.com/vixygrey/briarcrypt/issues/16) |
| The remaining seconds shown run from 1 to the period | OTP-7 | [#16](https://github.com/vixygrey/briarcrypt/issues/16) |
| The password slot is never removed | HW-1, HW-4, HW-7 | [#15](https://github.com/vixygrey/briarcrypt/issues/15) |
| Import is all or nothing | IMPORT-2, IMPORT-4, IMPORT-5, IMPORT-9, IMPORT-10 | [#18](https://github.com/vixygrey/briarcrypt/issues/18) |
| Sync authenticates first and never picks a winner | SYNC-4 to SYNC-7, SYNC-10, SYNC-13, SYNC-14 | [#20](https://github.com/vixygrey/briarcrypt/issues/20) |

### Requirements without property tests

Requirements about UI rendering and masking (TUI-1 to TUI-7), CLI structure (CLI-1, CLI-2, CLI-3, CLI-5), documentation (HYGIENE-7 to HYGIENE-14), and process (BUILD-13 to BUILD-17) are covered by example, smoke, and review tests, because their behavior does not vary meaningfully with generated input.
