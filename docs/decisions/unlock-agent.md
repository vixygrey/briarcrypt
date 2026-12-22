---
status: proposed
area: agent
scope: repo
---

# Optional unlock agent

After the MLP, an opt-in agent holds only the data-encryption key and performs each request itself, so repeated commands don't need the password. The key never leaves the agent, and no decrypted snapshot stays resident. The cost is a resident secret that any process running as the same user can ask to decrypt, until the agent locks or expires.

## Decision

- The agent is off by default, and nothing in the MLP starts or connects to one.
- It holds the DEK, never the password or a decrypted snapshot; each request reads and authenticates the vault under `vault.lock`.
- It listens on an owner-only local socket, checks its peer, and locks after an idle timeout and a hard lifetime limit.
- `rekey` and other sensitive operations still need the master password.
- The proposed design is in [design: Unlock_Agent](../design/unlock-agent.md#unlock_agent-post-mlp).

## Options considered

- **An opt-in agent that performs operations (chosen):** fewer prompts, with the key kept in one hardened process.
- **An agent that hands the DEK to the CLI:** the key would leave the hardened process on every command.
- **Cache the key in the OS keychain:** moves trust to the keychain, and varies by platform.

## Consequences

- The agent needs its own tests for socket permissions, peer checks, timeouts, stale sockets, and protocol fuzzing.
- Threat-model limit 15 records the resident secret.

## History

- 2026-12-14: first recorded, from [ADR-0014](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0014-unlock-agent.md), as a proposal (#105).
- 2026-12-19: moved from ADR-0014 to this topic file (#135).
