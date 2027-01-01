# Specs

What Briarcrypt must do, in testable form, as specs in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.
[Vision](../vision.md) explains why.
[Design](../design/README.md) explains how, and the [glossary](../glossary.md) defines the terms.
GitHub Issues and [milestones](https://github.com/vixygrey/briarcrypt/milestones) sequence the work.
[Decision records](../decisions/README.md) record the decisions the design depends on, and [formats/vault.md](../formats/vault.md) specifies the persisted format.

Each spec governs the code its `paths` name, and each requirement has an ID such as `STORE-6` and names its `Test:` or `Check:`.
Design sections, tests, decision records, and GitHub Issues cite requirements by ID.
An ID is never reused: a requirement that is no longer wanted is removed, and its number isn't given to another.
In an anchored spec, `hedgewitch tend` fails a test name that `cargo test --workspace --locked --features test-kdf -- --list` doesn't print, and a pull request that changes the spec's paths without the spec.
A requirement that isn't built yet names the test its issue will add, so its spec is anchored once it is built and tested.

Scope for the first release (the minimum lovable product, MLP) is defined in the [vision](../vision.md#minimum-lovable-product).
The agent, KDBX, and recovery specs are post-MLP, and their decision records are proposed.

## Specs

| Spec | Prefix | Requirements | Anchored |
| :--- | :--- | ---: | :--- |
| [Optional unlock agent](agent.md) | AGENT | 14 | No |
| [Platforms, build, and development rules](build.md) | BUILD | 13 | No |
| [CLI and configuration](cli.md) | CLI | 15 | No |
| [Clipboard](clipboard.md) | CLIP | 9 | No |
| [Vault format](format.md) | FORMAT | 10 | Yes |
| [Password generation](generator.md) | GEN | 9 | Yes |
| [Hardware credential unlock](hardware.md) | HW | 8 | No |
| [Secret hygiene and security boundaries](hygiene.md) | HYGIENE | 14 | No |
| [Import from other password managers](import.md) | IMPORT | 13 | No |
| [KDBX export and sync target](kdbx.md) | KDBX | 15 | No |
| [Managing and searching secrets](manage.md) | MANAGE | 8 | No |
| [One-time passwords](otp.md) | OTP | 10 | No |
| [Passkeys](passkeys.md) | PASSKEY | 6 | No |
| [Performance measurement](performance.md) | PERF | 4 | No |
| [Atomic persistence and recovery](persistence.md) | STORE | 15 | Yes |
| [Record model](records.md) | RECORD | 10 | Yes |
| [Offline recovery key](recovery.md) | RECOVERY | 9 | No |
| [Encrypted Git sync](sync.md) | SYNC | 14 | No |
| [Interactive TUI](tui.md) | TUI | 7 | No |
| [Unlock](unlock.md) | UNLOCK | 14 | Yes |

## Former numbers

Until #136, the requirements were one document, `requirements.md`, with criteria numbered `N.M`; [its last text](https://github.com/vixygrey/briarcrypt/blob/403d990952f0f0efec6312c0aeea57e13ab53e91/docs/requirements.md) is in history.
Each old requirement's criteria map, in order, onto one run of IDs: `N.M` is the M-th ID in its row, so `3.6` is `STORE-6` and `18.2` is `CLI-11`.

| Old requirement | Criteria | Now |
| :--- | :--- | :--- |
| 1. Vault creation and password unlock | `1.1` to `1.12` | [unlock](unlock.md): UNLOCK-1 to UNLOCK-12 |
| 2. Vault format integrity | `2.1` to `2.10` | [format](format.md): FORMAT-1 to FORMAT-10 |
| 3. Atomic persistence and recovery | `3.1` to `3.14` | [persistence](persistence.md): STORE-1 to STORE-14 |
| 4. Secret record model | `4.1` to `4.10` | [records](records.md): RECORD-1 to RECORD-10 |
| 5. Secret management and search | `5.1` to `5.8` | [manage](manage.md): MANAGE-1 to MANAGE-8 |
| 6. Password generation | `6.1` to `6.9` | [generator](generator.md): GEN-1 to GEN-9 |
| 7. Scriptable CLI | `7.1` to `7.9` | [cli](cli.md): CLI-1 to CLI-9 |
| 8. Interactive TUI | `8.1` to `8.7` | [tui](tui.md): TUI-1 to TUI-7 |
| 9. Clipboard | `9.1` to `9.9` | [clipboard](clipboard.md): CLIP-1 to CLIP-9 |
| 10. OTP and TOTP | `10.1` to `10.9` | [otp](otp.md): OTP-1 to OTP-9 |
| 11. Passkeys | `11.1` to `11.6` | [passkeys](passkeys.md): PASSKEY-1 to PASSKEY-6 |
| 12. Hardware credential unlock | `12.1` to `12.8` | [hardware](hardware.md): HW-1 to HW-8 |
| 13. Import from other password managers | `13.1` to `13.13` | [import](import.md): IMPORT-1 to IMPORT-13 |
| 14. Encrypted Git synchronization | `14.1` to `14.14` | [sync](sync.md): SYNC-1 to SYNC-14 |
| 15. Secret hygiene | `15.1` to `15.6` | [hygiene](hygiene.md): HYGIENE-1 to HYGIENE-6 |
| 16. Performance measurement | `16.1` to `16.4` | [performance](performance.md): PERF-1 to PERF-4 |
| 17. Platform support and build | `17.1` to `17.8` | [build](build.md): BUILD-5 to BUILD-12 |
| 18. Configuration | `18.1` to `18.5` | [cli](cli.md): CLI-10 to CLI-14 |
| 19. Documented security boundaries | `19.1` to `19.8` | [hygiene](hygiene.md): HYGIENE-7 to HYGIENE-14 |
| 20. Development constraints | `20.1` to `20.5` | [build](build.md): BUILD-13 to BUILD-17 |
| 21. Optional unlock agent (post-MLP) | `21.1` to `21.14` | [agent](agent.md): AGENT-1 to AGENT-14 |
| 22. KDBX export and sync target (post-MLP) | `22.1` to `22.15` | [kdbx](kdbx.md): KDBX-1 to KDBX-15 |
| 23. Opt-in offline recovery key (post-MLP) | `23.1` to `23.9` | [recovery](recovery.md): RECOVERY-1 to RECOVERY-9 |
