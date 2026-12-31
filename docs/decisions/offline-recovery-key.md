---
status: proposed
area: recovery
scope: repo
---

# Opt-in offline recovery key

After the MLP, a user may enroll one opt-in 256-bit recovery key, kept offline, in the slot type that format version 1 reserves, to reset a forgotten master password. It adds no server, backdoor, or stored key file, and needs no format migration. The cost is that the risk moves to physical theft of the printed key.

## Decision

- Recovery is off by default and never generated automatically.
- The key comes from the OS RNG, is shown once with a checksum, and is never stored by Briarcrypt, logged, or passed in an argument.
- `reset-password` replaces the password slot and removes the consumed recovery slot.
- `rekey` removes any recovery slot.
- The slot is in [formats/vault.md](../formats/vault.md#recovery-slot-type-3-reserved), and the commands in [design: Offline Recovery Key](../design/recovery.md#offline-recovery-key-post-mlp).

## Options considered

- **An opt-in key in reserved slot type 3 (chosen):** an offline path with no mandatory ceremony.
- **No recovery key ever:** users without hardware keys have no backup for a forgotten password.
- **Always generate one at `init`:** a mandatory ceremony that users who ignore or screenshot the key weaken.

## Consequences

- The threat model records the printed key as an asset, and a suspected exposure needs `rekey`.

## History

- 2026-12-14: first recorded, from [ADR-0017](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0017-offline-recovery-key.md), as a proposal (#105).
- 2026-12-19: moved from ADR-0017 to this topic file (#135).
