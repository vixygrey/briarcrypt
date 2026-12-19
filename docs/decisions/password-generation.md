---
status: accepted
date: 2026-12-10
area: generator
scope: repo
---

# Password and passphrase generation

Generated passwords take one character from each selected class, fill the rest uniformly, and shuffle, all by rejection sampling over the OS RNG; passphrases draw words from the EFF large list. Every selected class always appears, with no modulo bias. The cost is slightly less entropy than a uniform draw over the same alphabet, negligible at normal lengths.

## Decision

- Passwords are 8 to 256 characters, 24 by default with all four classes; impossible requests are errors.
- Passphrases are 4 to 32 words, 6 by default, and fewer than 6 warns.
- The EFF list is vendored with its license and attribution, and a test checks its 7,776 entries and checksum.
- `--explain` reports entropy from the alphabet or list size, and claims no more than that.
- Output is a `Secret<String>`, never logged.
- The classes, exclusions, and sampling are in [design: Password_Generator](../design.md#password_generator).

## Options considered

- **One from each class, fill, then shuffle (chosen):** guarantees coverage with bounded work.
- **A uniform draw from the whole alphabet:** may omit a selected class.
- **Redraw until every class appears:** unbounded in the worst case and harder to test.

## Consequences

- Entropy figures assume the output is used as generated, and say so.

## History

- 2026-12-10: decided as ADR-0008; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0008-password-generation.md).
- 2026-12-19: moved from ADR-0008 to this topic file (#135).
