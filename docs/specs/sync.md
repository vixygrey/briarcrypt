---
spec: sync
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [crates/briarcrypt-core/src/sync/*.rs]
anchored: false
---

# Encrypted Git sync

Requirements for optional Git synchronization of the encrypted vault, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user with several machines can share their encrypted vault through a Git remote without trusting the remote.
[git-sync](../decisions/git-sync.md) fixes the artifact layout, the three-way merge against a local base file, and the transport.

## Requirements

- **SYNC-1:** While Git sync is not enabled, the sync engine MUST make no Git or network call.
  Test: `sync_disabled_makes_no_git_or_network_call`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-2:** While Git sync is enabled, the sync engine MUST transfer only the encrypted vault file and files [git-sync](../decisions/git-sync.md) designates as encrypted artifacts.
  Test: `sync_pushes_only_encrypted_artifacts`
- **SYNC-3:** The sync engine MUST NOT transfer the backup file, the lock file, temporary files, the local sync base file, the config, or any plaintext.
  Test: `sync_never_pushes_backup_lock_temp_base_config_or_plaintext`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-4:** When the sync engine fetches a remote snapshot, the vault service MUST authenticate it before the sync engine uses it.
  Test: `sync::tests::remote_snapshot_is_authenticated_before_use`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-5:** If the local and remote vaults have both changed a record since their last common revision, the sync engine MUST report a conflict and MUST NOT choose a winner or discard either side. The one exception is two versions of an OTP credential that differ only in their HOTP counter, where the sync engine MUST take the higher counter.
  Test: `sync::tests::concurrent_record_edits_conflict_except_hotp_counter`
  Type: safety
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-6:** The sync engine MUST reject a remote snapshot with a lower `key_epoch` than the local vault. If a remote snapshot at the same `key_epoch` has a lower `revision` than the local sync base file, the sync engine MUST warn of a possible rollback and MUST NOT apply it without explicit confirmation.
  Test: `sync::tests::lower_epoch_is_rejected_and_lower_revision_needs_confirmation`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-7:** If a fetched remote snapshot at the local `key_epoch` fails authentication under the local DEK, the sync engine MUST reject it and leave the local vault unchanged.
  Test: `sync_rejects_a_tampered_remote_and_leaves_the_vault_unchanged`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-8:** When the user resolves a conflict, the vault service MUST publish the result through the lock and atomic publication path of the [persistence](persistence.md) area.
  Test: `sync_conflict_resolution_publishes_atomically_under_the_lock`
  Type: safety
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-9:** The sync engine MUST delegate remote authentication to the user's Git configuration and MUST NOT store remote credentials in the vault.
  Test: `sync_uses_git_configuration_for_remote_credentials`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-10:** When merging local and remote snapshots at the same `key_epoch`, the sync engine MUST compare the wrapping slot list with the common ancestor and take a side's list only when the other side did not change it. It MUST notify the user when the remote's list replaces the local list, and MUST report a conflict when both changed it.
  Test: `sync::tests::wrapping_slot_lists_merge_against_the_ancestor`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-11:** The sync engine MUST NOT force-push.
  Test: `sync_never_force_pushes`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-12:** The sync engine MUST reach Git only through a transport interface, so the transport can be replaced without changing merge or authentication behavior.
  Test: `sync::tests::merge_and_authentication_run_against_a_fake_transport`
  Type: functional
  Source: the maintainer
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-13:** When a user clones a synced vault onto a machine with no existing vault file (`sync clone`), the sync engine MUST warn that no local revision checkpoint exists yet, and MUST require authenticating the fetched snapshot in memory with the master password or an enrolled hardware credential. It MUST write both the vault file and the local sync base file atomically, and only after authentication succeeds.
  Test: `sync_clone_warns_authenticates_then_writes_vault_and_base`
  Why: [git-sync](../decisions/git-sync.md)
- **SYNC-14:** When a fetched remote snapshot has a higher `key_epoch` than the local vault, the sync engine MUST report that the vault was rekeyed and prompt for the new master password to authenticate it. It MUST then merge any unsynced local record changes into the new epoch and publish the merged vault file and local sync base file under the new DEK ([vault-rekeying](../decisions/vault-rekeying.md)).
  Test: `sync_adopts_a_rekeyed_remote_and_keeps_local_changes`

## Non-goals

- A background daemon: sync runs only when the user asks.
- Trusting the remote with plaintext or credentials.
- Transports other than the user's `git` executable in the MLP.

## Related decisions

- [Git sync](../decisions/git-sync.md)
- [Vault rekeying](../decisions/vault-rekeying.md)
- [Atomic vault updates](../decisions/atomic-vault-updates.md)
- [Password key wrapping](../decisions/password-key-wrapping.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: SYNC-2 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/sync.md).
