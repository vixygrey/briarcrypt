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

A requirement that must hold for every input, not only for chosen examples, is shown by a property test, named on the requirement's `Test:` line like any other test.
Property tests use the cheap `test-kdf` policy for speed.
A small set of tests uses the production policy.
Each property test carries a comment naming the requirements whose `Test:` lines name it, such as `// Property test for GEN-7 and GEN-9.`
