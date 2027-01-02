---
spec: cli
type: functional
sources: [the maintainer]
paths: [crates/briarcrypt/src/main.rs, crates/briarcrypt/src/unix.rs, crates/briarcrypt/src/unix/*.rs, crates/briarcrypt/tests/*.rs, crates/briarcrypt-core/src/config.rs, crates/briarcrypt-core/src/config/*.rs]
anchored: false
---

# CLI and configuration

Requirements for the scriptable command-line interface and the configuration both frontends read, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Developers and administrators use the CLI in scripts and automation, so it must handle secrets safely without a person at the terminal.
Settings resolve predictably, so Briarcrypt behaves the same in scripts and interactively.

## Requirements

- **CLI-1:** The CLI MUST provide commands to create a vault; add, get, list, search, edit, and delete records; run a child process with secret environment variables (`exec`); generate a password; change the master password; rekey the vault (`rekey`); and recover from the backup file.
  Test: `stdin_creates_private_default_vault_and_never_overwrites`, `add_authenticates_then_publishes_and_prints_only_id`, `raw_and_batch_contracts_and_failure_atomicity`, `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `generate_prints_only_the_password`, `passwd_changes_the_master_password`, `rekey_replaces_the_vault_key`, `recover_restores_the_backup_explicitly`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-2:** The CLI MUST read the master password and secret values from a non-echoing terminal prompt, from standard input, or from an inherited file descriptor, and MUST NOT accept them as command-line arguments. It MUST reject with a usage error any invocation that assigns more than one input to standard input.
  Test: `rejects_secret_arguments_and_conflicting_inputs_without_echo`, `inherited_fd_requires_explicit_weak_approval`, `conflicts_fail_before_reading_or_opening_a_vault`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-3:** When a user requests a raw secret value with `get`, the CLI MUST refuse if standard output is a terminal unless `--reveal` is passed. When standard output is not a terminal or `--reveal` is passed, the CLI MUST write only that value to standard output and MUST write diagnostics to standard error.
  Test: `raw_and_batch_contracts_and_failure_atomicity`, `get_refuses_a_terminal_without_reveal`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-4:** If the user selects JSON output, the CLI MUST write a documented, versioned JSON document to standard output. When multiple record selectors are supplied to `get --json`, the CLI MUST unlock once and return all requested records in that document.
  Test: `raw_and_batch_contracts_and_failure_atomicity`, `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `unix::output::tests::golden_records_project_only_allowed_fields`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-5:** The CLI MUST exit with zero on success and with a distinct nonzero code for each of: usage error, unlock failure, not found, lock contention, conflict, and input or output error.
  Test: `raw_and_batch_contracts_and_failure_atomicity`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `lock_contention_and_io_errors_have_distinct_exit_codes`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-6:** If a command fails, the CLI MUST write an error message that contains no secret value, master password, or key material.
  Test: `raw_and_batch_contracts_and_failure_atomicity`, `add_authenticates_then_publishes_and_prints_only_id`, `edit_preserves_identity_and_history_and_rm_warns_about_the_backup`, `rejects_secret_arguments_and_conflicting_inputs_without_echo`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **CLI-7:** When a user supplies no vault path, the CLI MUST resolve the vault directory by the precedence in CLI-10.
  Test: `stdin_creates_private_default_vault_and_never_overwrites`, `config::tests::platform_paths_follow_xdg_and_macos_conventions`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-8:** The CLI MUST provide shell completions and a manual page generated statically from the command definitions, and shell completions MUST NOT unlock the vault or complete record names, tags, or IDs.
  Test: `completions_and_manual_page_are_static_and_never_unlock`
  Why: [interface-conventions](../decisions/interface-conventions.md)
- **CLI-9:** When a user runs `exec` with one or more environment-variable mappings and a command, the CLI MUST unlock the vault once, resolve the requested fields, and spawn the child process directly with those environment variables set only for that child. It MUST zeroize its own secret buffers before waiting and exit with the child's status.
  Test: `exec_sets_secrets_only_for_the_child_and_returns_its_status`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-10:** The configuration MUST resolve each setting by this precedence: command-line option, environment variable, config file, built-in default.
  Test: `config::tests::every_setting_uses_its_own_precedence`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-11:** The configuration MUST define the vault directory, the clipboard interval, and the TUI auto-lock timeout.
  Test: `config::tests::every_setting_uses_its_own_precedence`, `config::tests::missing_home_is_only_an_error_if_the_default_vault_is_needed`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-12:** The configuration MUST NOT contain a master password, key, or secret value.
  Test: `config::tests::shadowed_values_do_not_require_validation_but_unknown_keys_are_rejected`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-13:** If a configuration value is invalid, the frontend MUST report the setting name and source and MUST NOT report the value if it could be secret.
  Test: `config::tests::validates_bounds_without_echoing_invalid_values`, `config::tests::preserves_non_utf8_vault_paths_and_rejects_non_utf8_intervals`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-14:** The config file MUST be readable only by its owner when Briarcrypt creates it.
  Test: `config::tests::files::creates_and_loads_a_private_config_without_overwriting`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **CLI-15:** When the CLI writes records as JSON, the CLI MUST write a document that parses back, by the schema CLI-4 documents, into records equal in every field, except the secret values MANAGE-8 omits when the user did not request them.
  Test: `unix::output::tests::json_output_parses_back_into_the_same_records`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)

## Non-goals

- Keeping the vault unlocked between commands: nothing in the MLP starts or connects to an unlock agent.
- The interactive interface and the clipboard, which the tui and clipboard areas cover.

## Related decisions

- [CLI input, sessions, and configuration](../decisions/cli-input-sessions-and-config.md)
- [Optional unlock agent](../decisions/unlock-agent.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Password and passphrase generation](../decisions/password-generation.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: CLI-4 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/cli.md).
- 2026-12-22: CLI-15 added, from the testing design's correctness properties, because the design's correctness properties move into the requirements (#151); [the old text](https://github.com/vixygrey/briarcrypt/blob/926768d60e99a340338a1c7839b3445a36ff6942/docs/requirements/cli.md).
