---
status: accepted
date: 2026-12-10
area: cli
scope: repo
---

# CLI input, sessions, and configuration

The CLI never takes a secret in a command-line argument or environment variable, and in the MLP each command unlocks the vault itself, with no background agent. Secrets stay out of process listings and shell history, and no resident process holds the key. The cost is that every command pays the key-derivation cost, which the batch `get --json` form amortizes.

## Decision

- Secrets come from a terminal prompt with echo off, `--password-stdin`, or `--password-fd N`; there is no `--password` flag, and only one input per command reads standard input.
- The TUI keeps its own session in process; nothing in the MLP starts or connects to an agent ([unlock-agent](unlock-agent.md) is post-MLP).
- `get` won't print a raw secret to a terminal without `--reveal`.
- `exec` injects secrets into one child's environment, spawned without a shell.
- Settings resolve from the command line, then the environment, then a 0600 TOML file, then defaults.
- The exact flags, field defaults, bounds, and exit codes are in [design: CLI](../design.md#cli) and [design: Config](../design.md#config).

## Options considered

- **Prompt, standard input, or file descriptor, with no MLP agent (chosen):** safe by construction for scripts.
- **Environment variables for secrets:** they leak through process inspection and to children.
- **A background agent holding the DEK:** fewer prompts, but a resident secret widens the attack surface.

## Consequences

- Users who want fewer password prompts wait for the post-MLP agent.
- Windows is out of scope.

## History

- 2026-12-10: decided as ADR-0006; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0006-cli-input-sessions-and-config.md).
- 2026-12-19: moved from ADR-0006 to this topic file (#135).
