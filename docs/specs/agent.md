---
spec: agent
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [crates/briarcrypt/src/agent/*.rs]
anchored: false
---

# Optional unlock agent

Requirements for the optional unlock agent that holds the data-encryption key between commands, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A frequent CLI user can unlock once for a limited time, so they do not retype the master password for every command.
This area is post-MLP and not built yet, and its decision, [unlock-agent](../decisions/unlock-agent.md), is proposed.
Nothing in the MLP starts or connects to an unlock agent.

## Requirements

- **AGENT-1:** While the agent is not enabled in the config, the CLI MUST NOT start an unlock agent and MUST NOT connect to one.
  Test: `agent_disabled_cli_never_starts_or_connects`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-2:** When a user runs the unlock command with the agent enabled, the unlock agent MUST authenticate the master password and retain only the DEK and the vault path.
  Test: `agent_unlock_retains_only_dek_and_vault_path`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-3:** The unlock agent MUST NOT retain the decrypted snapshot between requests.
  Test: `agent_does_not_retain_snapshot_between_requests`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-4:** The unlock agent MUST refuse a connection unless the peer's user ID equals the agent's user ID.
  Test: `agent_refuses_peer_with_other_user_id`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-5:** If the socket directory is not owned by the current user with owner-only access, the unlock agent MUST refuse to start.
  Test: `agent_refuses_to_start_with_unsafe_socket_directory`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-6:** When the idle time exceeds the idle timeout, the unlock agent MUST zeroize the DEK and exit.
  Test: `agent_exits_after_idle_timeout`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-7:** When the absolute lifetime elapses, the unlock agent MUST zeroize the DEK and exit regardless of activity.
  Test: `agent_exits_after_absolute_lifetime_despite_activity`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-8:** When a user runs the lock command, the unlock agent MUST zeroize the DEK and exit.
  Test: `agent_lock_command_zeroizes_and_exits`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-9:** The unlock agent MUST disable core dumps, disable debugger attachment, and lock key memory against swapping, each on every platform that supports that measure. If memory locking fails, the CLI MUST show a warning.
  Test: `agent_hardening_warns_when_memory_lock_fails`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-10:** When a request changes the vault, the unlock agent MUST use the lock and atomic publication path of the [persistence](persistence.md) area.
  Test: `agent_and_cli_concurrent_writes_use_vault_lock`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-11:** When the agent is enabled and cannot be reached, the CLI MUST tell the user and prompt for the master password.
  Test: `agent_unreachable_falls_back_to_password_prompt`
  Type: functional
  Source: the maintainer
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-12:** When a user changes the master password, enrolls or removes a hardware credential, or restores the backup file, the CLI MUST require the master password even while the unlock agent is unlocked.
  Test: `agent_sensitive_operations_require_master_password`
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-13:** If the CLI and the unlock agent use different protocol versions, the CLI MUST report the mismatch and name the lock command as the remedy.
  Test: `agent_protocol_version_mismatch_names_lock`
  Type: functional
  Source: the maintainer
  Why: [unlock-agent](../decisions/unlock-agent.md)
- **AGENT-14:** The unlock agent MUST NOT write secret values, request bodies, or response bodies to any log.
  Test: `agent_logs_contain_no_secrets_or_bodies`
  Why: [unlock-agent](../decisions/unlock-agent.md)

## Non-goals

- The TUI keeps its own in-process session; connecting it to the agent is a later decision.
- Windows, remote or forwarded agents, multiple users, and storing the key anywhere outside the agent process.

## Related decisions

- [Optional unlock agent](../decisions/unlock-agent.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)
- [CLI input, sessions, and configuration](../decisions/cli-input-sessions-and-config.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: AGENT-9 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/agent.md).
