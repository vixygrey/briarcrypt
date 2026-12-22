---
status: planned
decisions: [unlock-agent]
areas: [agent]
---

# Unlock_Agent (post-MLP)

> **Target design, not built:** #33.

Specified in [unlock-agent](../decisions/unlock-agent.md) and AGENT-1 to AGENT-14.
It is a third consumer of `Vault_Service`, not a new storage path: the agent holds the DEK, and each request reads, authenticates, decrypts, answers, and zeroizes the snapshot under the same `vault.lock`.
The CLI gains `briarcrypt unlock` and `briarcrypt lock`.
The agent code lives in the `briarcrypt` binary crate so that Core stays free of sockets and `unsafe`.

## Proposed design

Not yet accepted; it changes as the proposal does.

Use option 2, off by default, after the beta.

### Enabling and lifecycle

- Disabled unless `agent.enabled = true` in Config.
  While disabled, the CLI never starts or connects to an agent.
- `briarcrypt unlock` prompts for the password and starts an agent for that vault (one agent per vault ID).
  `briarcrypt lock` zeroizes the key and stops it.
- Defaults: idle timeout 300 seconds, absolute lifetime 1 hour.
  Both configurable (idle 10 to 3,600 seconds; lifetime up to 12 hours).
  The agent exits at whichever limit comes first.
- If the agent is enabled but unreachable or expired, the CLI says so and prompts for the password.
  It never fails silently or retries in a loop.

### Resident state

- The agent holds the DEK and the vault path only.
  It does not keep the decrypted snapshot between requests.
  Each request reads, authenticates, and decrypts the snapshot, answers, and zeroizes the plaintext.
- The agent performs all operations itself, using the same `Vault_Service`, the same `vault.lock`, and the same publication path as the CLI (STORE-1 to STORE-14).
  A CLI without an agent can still run concurrently, because both take the lock.

### Transport and access control

- A Unix domain socket in a per-user directory: `$XDG_RUNTIME_DIR/briarcrypt` on Linux and a per-user private directory on macOS (verify the exact location when implementing).
  The directory must be owned by the current user with mode 0700, or the agent refuses to start.
  Stale sockets are removed only after confirming that no agent answers.
- The agent checks the peer's user ID (`SO_PEERCRED` on Linux, `LOCAL_PEERCRED` on macOS) and refuses any other user.
  It cannot distinguish one program from another running as the same user.
  The threat model says so.
- The protocol is a versioned, length-prefixed message format with a size limit and strict parsing.
  A version mismatch gives an error that names `briarcrypt lock` as the fix.
- Secret values appear in a response only when the request asks for them explicitly.

### Hardening (best effort, reported when unavailable)

- Disable core dumps and ptrace attach (`PR_SET_DUMPABLE` on Linux, `PT_DENY_ATTACH` on macOS), lock key pages in memory, and zeroize on exit and on every signal the agent can handle.
- The platform calls live in the single `unsafe` module of the `briarcrypt` binary crate ([crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)).
  If locking memory fails (for example a low `RLIMIT_MEMLOCK`), the agent starts, prints a warning, and the CLI shows it.
- The agent never logs secrets, request bodies, or response bodies.

### Re-authentication

- Changing the master password, enrolling or removing a hardware credential, and restoring a backup require typing the password even when the agent is unlocked.

### Out of scope

- The TUI keeps its own in-process session.
  Connecting it to the agent is a later decision.
- Windows, remote or forwarded agents, multiple users, and storing the key anywhere outside the agent process.

## Verification

Example and integration tests for AGENT-1 to AGENT-14 on Linux, and on macOS if it is supported by then ([linux-first](../decisions/linux-first.md)): socket directory checks, wrong-user refusal where testable, idle and lifetime expiry with an injected clock, `lock`, version mismatch, concurrent CLI and agent writes, and fallback to prompting.
A fuzz target for the protocol parser.
A manual review against the threat model before release.
