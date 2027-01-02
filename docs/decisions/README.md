# Decision records

Each file records Briarcrypt's current decision on one topic, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out.
The rules every repository on the estate follows are estate-wide and live in [Muniment's decision records](https://github.com/vixygrey/muniment/tree/main/docs/decisions); Briarcrypt keeps no copy.
To add one, copy [_template.md](_template.md) to `<topic>.md`, then run `hedgewitch tend --index` to write its row in the table below, which Hedgewitch generates.

<!-- tend:topics -->

| Topic | Area | Scope | Status |
| :--- | :--- | :--- | :--- |
| [Atomic vault updates](atomic-vault-updates.md) | persistence | repo | Accepted |
| [Audited](audited.md) | process | repo | Accepted |
| [CLI input, sessions, and configuration](cli-input-sessions-and-config.md) | cli | repo | Accepted |
| [Clipboard clearing](clipboard-clearing.md) | clipboard | repo | Accepted |
| [Core dumps](core-dumps.md) | hygiene | repo | Accepted |
| [Crate structure and dependencies](crate-structure-and-dependencies.md) | build | repo | Accepted |
| [Decision gates](decision-gates.md) | process | repo | Accepted |
| [Encrypted vault format](encrypted-vault-format.md) | format | repo | Accepted |
| [Git sync](git-sync.md) | sync | repo | Accepted |
| [Hardware credential unlock](hardware-unlock.md) | hardware | repo | Accepted |
| [Import adapters](import-adapters.md) | import | repo | Accepted |
| [Interface conventions](interface-conventions.md) | interface | repo | Accepted |
| [KDBX export and sync target](kdbx-export-and-sync-target.md) | kdbx | repo | Proposed |
| [Linux is the only MLP platform](linux-first.md) | build | repo | Accepted |
| [No weaker fallback](no-weaker-fallback.md) | build | repo | Accepted |
| [Opt-in offline recovery key](offline-recovery-key.md) | recovery | repo | Proposed |
| [One-time password support](otp-support.md) | otp | repo | Accepted |
| [Passkey scope](passkey-scope.md) | passkeys | repo | Accepted |
| [Password and passphrase generation](password-generation.md) | generator | repo | Accepted |
| [Password key wrapping](password-key-wrapping.md) | unlock | repo | Accepted |
| [Performance measurement](performance-measurement.md) | performance | repo | Accepted |
| [Snapshot and record schema](record-schema.md) | records | repo | Accepted |
| [The TUI uses the Estate palette](tui-estate-palette.md) | tui | repo | Accepted |
| [Optional unlock agent](unlock-agent.md) | agent | repo | Proposed |
| [Vault rekeying](vault-rekeying.md) | unlock | repo | Accepted |

<!-- /tend:topics -->

## Former numbers

Briarcrypt's numbered records, and the topic each now lives in.
Each link in the first column is the record's last text.

| Former record | Topic |
| :--- | :--- |
| [ADR-0001](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0001-encrypted-vault-format.md) | [Encrypted vault format](encrypted-vault-format.md) |
| [ADR-0002](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0002-password-key-wrapping.md) | [Password key wrapping](password-key-wrapping.md) |
| [ADR-0003](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0003-atomic-vault-updates.md) | [Atomic vault updates](atomic-vault-updates.md) |
| [ADR-0004](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0004-crate-structure-and-dependencies.md) | [Crate structure and dependencies](crate-structure-and-dependencies.md) |
| [ADR-0005](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0005-record-schema.md) | [Snapshot and record schema](record-schema.md) |
| [ADR-0006](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0006-cli-input-sessions-and-config.md) | [CLI input, sessions, and configuration](cli-input-sessions-and-config.md) |
| [ADR-0007](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0007-clipboard-clearing.md) | [Clipboard clearing](clipboard-clearing.md) |
| [ADR-0008](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0008-password-generation.md) | [Password and passphrase generation](password-generation.md) |
| [ADR-0009](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0009-otp-support.md) | [One-time password support](otp-support.md) |
| [ADR-0010](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0010-hardware-unlock.md) | [Hardware credential unlock](hardware-unlock.md) |
| [ADR-0011](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0011-passkey-scope.md) | [Passkey scope](passkey-scope.md) |
| [ADR-0012](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0012-import-adapters.md) | [Import adapters](import-adapters.md) |
| [ADR-0013](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0013-git-sync.md) | [Git sync](git-sync.md) |
| [ADR-0014](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0014-unlock-agent.md) | [Optional unlock agent](unlock-agent.md) |
| [ADR-0015](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0015-vault-rekeying.md) | [Vault rekeying](vault-rekeying.md) |
| [ADR-0016](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0016-kdbx-export-and-sync-target.md) | [KDBX export and sync target](kdbx-export-and-sync-target.md) |
| [ADR-0017](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0017-offline-recovery-key.md) | [Opt-in offline recovery key](offline-recovery-key.md) |
| [ADR-0018](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0018-record-decisions.md) | Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) |
| [ADR-0019](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0019-tui-estate-palette.md) | [The TUI uses the Estate palette](tui-estate-palette.md) |
| [ADR-0020](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0020-linux-first.md) | [Linux is the only MLP platform](linux-first.md) |
