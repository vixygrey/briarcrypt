# Optional unlock agent

Status: Proposed Issue: [#33](https://github.com/vixygrey/briarcrypt/issues/33) (post-MLP) Requirements: 21 Related: [ADR 0006](0006-cli-input-sessions-and-config.md), [ADR 0003](0003-atomic-vault-updates.md)

## Context

Every CLI command in the MLP unlocks the vault: it asks for the master password and runs Argon2id.
The password prompt is the main friction for repeated commands.
The key derivation (64 MiB, 3 passes, ADR 0002) probably costs a few hundred milliseconds, to be measured in issue #22.
An unlock agent is an optional per-user background process that holds the unlocked data-encryption key (DEK) for a limited time, as `ssh-agent` does for keys.

An agent changes the threat model.
The DEK stays in memory for minutes or hours instead of the length of one command.
Another process running as the same user could connect to the agent unless the design prevents it, and Linux protections such as Yama `ptrace_scope` do not apply to a socket request.
The MLP does not take that risk.
This ADR specifies the agent so it can be built after the beta without redesign.

## Options considered

1. **No agent.**
   Safest.
   Users retype the password or use a file descriptor in scripts.
   This is the MLP behavior.
2. **Opt-in agent that performs operations.**
   The CLI sends requests, the agent holds the DEK and does the work, and returns only requested results.
3. **Opt-in agent that hands the DEK to the CLI.**
   Smaller protocol, but the DEK leaves the hardened process into every CLI invocation.
   Rejected.
4. **Cache the key in the OS keychain.**
   Moves trust to the keychain and varies by platform.
   Rejected.
5. **Agent that holds the decrypted snapshot.**
   Faster queries, but keeps all plaintext resident.
   Rejected in favor of holding only the DEK.

## Decision (proposed)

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
- The agent performs all operations itself, using the same `Vault_Service`, the same `vault.lock`, and the same publication path as the CLI (Requirement 3).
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
- The platform calls live in the single `unsafe` module of the `briarcrypt` binary crate (ADR 0004).
  If locking memory fails (for example a low `RLIMIT_MEMLOCK`), the agent starts, prints a warning, and the CLI shows it.
- The agent never logs secrets, request bodies, or response bodies.

### Re-authentication

- Changing the master password, enrolling or removing a hardware credential, and restoring a backup require typing the password even when the agent is unlocked.

### Out of scope

- The TUI keeps its own in-process session.
  Connecting it to the agent is a later decision.
- Windows, remote or forwarded agents, multiple users, and storing the key anywhere outside the agent process.

## Consequences

Repeated commands no longer need the password.
A resident secret exists for up to the lifetime limit, and any process running as the same user can ask the agent to decrypt secrets during that time.
Threat-model limit 15 and Requirement 21 record this.
The agent needs its own tests for socket permissions, peer checks, timeouts, stale sockets, and protocol fuzzing.

## Verification

Example and integration tests for Requirement 21 on Linux, and on macOS if it is supported by then ([ADR 0020](0020-linux-first.md)): socket directory checks, wrong-user refusal where testable, idle and lifetime expiry with an injected clock, `lock`, version mismatch, concurrent CLI and agent writes, and fallback to prompting.
A fuzz target for the protocol parser.
A manual review against the threat model before release.

## Open questions

- Is a per-vault agent the right unit, or one agent per user with several vaults?
- Should the TUI use the agent when it is running?
- What are the exact macOS socket location and `LOCAL_PEERCRED` behavior on current releases?
- Does a hardware-credential unlock (ADR 0010) start the agent too?
  (Proposed: yes, with the same limits.)
