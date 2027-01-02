---
spec: hygiene
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [crates/briarcrypt-core/src/model/secret.rs, docs/threat-model.md]
anchored: false
---

# Secret hygiene and security boundaries

Requirements for keeping secrets out of logs, errors, and memory, and for documenting what Briarcrypt does and does not protect, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

Briarcrypt must not create new exposure through its own behavior: secrets stay out of logs, error messages, crash reports, and Git, and leave memory when the vault locks.
Users also need a published account of what Briarcrypt does and does not protect against, so they can judge it accurately.

## Requirements

- **HYGIENE-1:** The project MUST NOT write passwords, secret values, OTP seeds, key material, or decrypted content to logs, error messages, crash reports, or Git.
  Test: `rejects_secret_arguments_and_conflicting_inputs_without_echo`, `config::tests::validates_bounds_without_echoing_invalid_values`, `browses_in_vault_order_and_marks_expiration_without_revealing_secrets`, `add_authenticates_then_publishes_and_prints_only_id`, `record_apply_publishes_only_encrypted_generations`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-2:** The core MUST hold the master password, the KEK, the DEK, and the decrypted snapshot in zeroizing containers where the language and libraries allow.
  Check: inspection of `crates/briarcrypt-core/src/model/secret.rs` and `crates/briarcrypt-core/src/vault/` shows each of these held in a `zeroize` container, and the threat model's "Unlocked process" limit names what zeroizing cannot reach.
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-3:** When the vault is locked or the process exits normally, the core MUST drop the KEK, the DEK, and the decrypted snapshot.
  Test: `vault::service::tests::locking_drops_keys_and_the_decrypted_snapshot`
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-4:** The core MUST redact secret values in every `Debug` and `Display` implementation of secret-bearing types.
  Test: `model::secret::tests::debug_and_display_redact_secret_values`
  Why: [record-schema](../decisions/record-schema.md)
- **HYGIENE-5:** The Briarcrypt processes MUST each disable their own core dumps at startup, on each platform that supports disabling them.
  Test: `disables_core_dumps_at_startup`
  Why: [core-dumps](../decisions/core-dumps.md)
- **HYGIENE-6:** The core MUST compare authentication tags and secret values only with constant-time comparison.
  Check: inspection shows every such comparison uses `subtle::ConstantTimeEq` (`model/secret.rs`, `model/change.rs`, `vault/crypto.rs`) and none uses `==` on the bytes.
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-7:** The project MUST publish a threat model that lists the assets, adversaries, protections, and out-of-scope threats.
  Check: inspection shows `docs/threat-model.md` has the sections Assets, Adversaries, Protections, and Out of scope and known limits.
  Why: [threat-model](https://github.com/vixygrey/muniment/blob/main/docs/decisions/threat-model.md)
- **HYGIENE-8:** The project MUST document that authenticated encryption detects modification but cannot detect rollback to an older valid snapshot.
  Check: inspection shows the threat model's "Rollback and first-clone trust" limit states it.
  Why: [git-sync](../decisions/git-sync.md)
- **HYGIENE-9:** The project MUST document that a compromised host, an unlocked process, a keylogger, or a clipboard history manager is out of scope.
  Check: inspection shows the threat model's "Compromised host or same-user malware", "Unlocked process", and "Clipboard" limits state it.
  Why: [threat-model](https://github.com/vixygrey/muniment/blob/main/docs/decisions/threat-model.md)
- **HYGIENE-10:** The project MUST document that losing the master password, when no enrolled hardware credential is available, loses the vault in the MLP.
  Check: inspection shows the threat model's "No recovery in the MLP" limit states it.
  Type: safety
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-11:** The project MUST document that deleting or changing a secret does not remove it from earlier backups or Git history; that `passwd` and hardware slot removal re-wrap the same DEK, so an attacker with an old password or lost key plus PIN and any old snapshot can decrypt past and future snapshots of that epoch and forge snapshots; and that recovering from a suspected compromise requires `rekey`, rotating affected secrets, and replacing exposed Git history.
  Check: inspection shows the threat model's "Deleted data and password rotation vs. rekeying" and "Hardware keys" limits state each part.
  Why: [vault-rekeying](../decisions/vault-rekeying.md)
- **HYGIENE-12:** The project MUST document that import files are plaintext and must be disposed of securely.
  Check: inspection shows the threat model's "Import files" limit states it.
  Why: [import-adapters](../decisions/import-adapters.md)
- **HYGIENE-13:** The project MUST state that Briarcrypt does not use a FIPS-validated cryptographic module in version 1.
  Check: inspection shows the threat model's "Not FIPS-validated" limit states it.
  Why: [password-key-wrapping](../decisions/password-key-wrapping.md)
- **HYGIENE-14:** The project MUST document that `exec` exposes injected secrets in the spawned child process's environment block for the lifetime of that child process.
  Check: inspection shows the threat model's "Child-process environment variables" limit states it.
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)

## Non-goals

- Defending against a compromised host, same-user malware, or an attacker inside the unlocked process; the threat model records these as out of scope.
- Guaranteeing that no copy of a secret survives in swap, terminal buffers, or memory held by dependencies; zeroizing reduces copies but cannot remove them all.
- Detecting rollback to an older valid snapshot; this area only requires that the limit be documented.

## Related decisions

- [Crate structure and dependencies](../decisions/crate-structure-and-dependencies.md)
- [CLI input, sessions, and configuration](../decisions/cli-input-sessions-and-config.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Clipboard clearing](../decisions/clipboard-clearing.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: HYGIENE-5 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/hygiene.md).
