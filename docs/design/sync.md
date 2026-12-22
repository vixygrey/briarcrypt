---
status: planned
decisions: [git-sync, vault-rekeying]
areas: [sync]
---

# Sync_Engine

> **Target design, not built:** #20.

Opt-in and explicit (`briarcrypt sync`), with no daemon.
It never reads the Master_Password and works with the DEK of the unlocked vault.

```rust
pub trait GitTransport {
    fn fetch(&self, remote: &Remote) -> Result<RemoteHead, SyncError>;
    fn remote_head(&self, remote: &Remote) -> Result<RemoteHead, SyncError>;
    fn push(&self, remote: &Remote, file: &[u8]) -> Result<(), SyncError>;
    fn read_at(&self, head: &RemoteHead) -> Result<Vec<u8>, SyncError>;
}
```

The MLP has one implementation, `GitCli`, which runs the user's `git` executable with arguments passed directly (never through a shell) and never force-pushes.
A fake implementation serves tests.
A `gix` implementation can be added behind a Cargo feature when the [gitoxide adoption criteria](#gitoxide-adoption-criteria) are met.

Second-machine setup (`briarcrypt sync clone <remote>`) refuses if a local `vault.rsk` already exists, warns that no prior local checkpoint exists, fetches `vault.rsk` into memory, authenticates it with the user's Master_Password or enrolled hardware credential, reports `key_epoch` and `revision`, and writes both `vault.rsk` and `vault.rsk.base` atomically under `vault.lock`.

Pull flow: fetch, check `remote.key_epoch` against `local.key_epoch` (reject if lower; prompt for the new Master_Password and transition epochs under [vault-rekeying](../decisions/vault-rekeying.md) if higher; authenticate with the unlocked DEK if equal and reject on failure), compare the remote `revision` with the one in `vault.rsk.base` (warn and confirm if lower), three-way merge by record `id` against the base (merging HOTP-counter-only differences to `max(local, remote)`), merge the wrapping slot list as one unit (notifying the user when a remote slot-list change is adopted), return remaining conflicts as data for the user to resolve, publish through the standard path with `revision` above both sides, then write the new `vault.rsk.base` and push.
Without a base file there is no ancestor: records on one side only are kept, differing records are conflicts, and deletions are not detected.

## Sync rules

- **Layout:** The synced repository holds `vault.rsk` and a short README.
  It never holds the Backup_File, the lock file, temporary files, `vault.rsk.base`, or Config (SYNC-3).
  Git history keeps old encrypted generations, and the documentation says so (HYGIENE-11).
- **Transport (MLP):** Call the user's `git` executable with arguments passed directly, never through a shell, and with a fixed environment for the variables that change Git's behavior.
  Sync is explicit (`briarcrypt sync`), with no background daemon.
  While sync is disabled, Briarcrypt makes no Git or network call (SYNC-1).
  Remote authentication is the user's Git configuration (SYNC-9).
- **Transport boundary:** the Sync_Engine talks to Git through a small `GitTransport` trait (`fetch`, `push`, `remote_head`, and `read_at` for reading `vault.rsk` at a revision).
  The MLP has one implementation, `GitCli`.
  This keeps a later library backend a contained change, and lets tests use the same trait with a fake.
- **Second-machine setup (`briarcrypt sync clone <remote>`):**
  - Refuses if the target `Vault_Directory` already contains `vault.rsk`.
  - Fetches `vault.rsk` from the remote into memory and warns the user that a first clone has no local `vault.rsk.base` checkpoint and cannot detect whether the remote has rolled back to an older generation.
  - Prompts for the Master_Password (or an enrolled hardware credential), authenticates and decrypts the fetched snapshot in memory, reports its `key_epoch` and `revision`, and only after authentication succeeds writes both `vault.rsk` and `vault.rsk.base` atomically under `vault.lock` with mode 0600.
- **Conflict handling:**
  - Briarcrypt keeps a local, encrypted `vault.rsk.base`, a complete vault file recording the last snapshot synced successfully.
    It is the common ancestor.
    It is written under `vault.lock` through the [publication sequence](architecture.md#publication-sequence-every-change), with mode 0600, and is never pushed.
  - Within the same `key_epoch`, a fetched snapshot is authenticated with the DEK of the unlocked vault before it is read or merged (SYNC-4).
    One that fails is rejected and the local vault stays unchanged (SYNC-7).
    If `remote.key_epoch` differs from `local.key_epoch`, sync follows the [epoch rules](#sync-across-key-epochs) (rejecting a lower `key_epoch`, or prompting for the new Master_Password when `remote.key_epoch > local.key_epoch`).
  - Three-way merge by record `id`, comparing local, remote, and base.
    A record changed on one side takes that side's version.
    A record added on one side is kept.
    A record changed on both sides, or changed on one and deleted on the other, is a conflict the user resolves, with one exception: if an `otp` record (or a `login` record's embedded `otp`) differs between local and remote only in its HOTP `counter` (and `updated_at`), merge automatically by taking `max(local.counter, remote.counter)`.
    Nothing else is resolved silently (SYNC-5).
    Comparison uses record content, never `updated_at`.
  - The wrapping slot list is merged as one unit by the same rule, comparing its serialized bytes.
    If only the remote changed it (for example a password change on another machine), the remote slots are taken and the Frontend explicitly notifies the user that the Master_Password or enrolled hardware credentials changed from the remote.
    If only the local side changed it, the local slots are kept.
    If both changed it, that is a conflict and the user chooses a side.
  - The merged result is published through the standard lock and atomic path (SYNC-8), with `revision` set above both sides.
  - If there is no `vault.rsk.base` on an already-initialized vault (the first sync against an existing remote), there is no common ancestor.
    Records present on one side only are kept, records that differ are conflicts, and deletions cannot be detected.
    The CLI says so.
- **Rollback:** The checkpoint is the `(key_epoch, revision)` stored in `vault.rsk.base`.
  A remote snapshot with a lower `key_epoch` is rejected; one at the same `key_epoch` with a lower `revision` than the base triggers a warning and needs explicit confirmation before it is used (SYNC-6).
  A machine with no base has no checkpoint, which the documentation and `sync clone` state.
- **Privacy of the remote:** Briarcrypt does not check whether the remote repository is private.
  The documentation says the file is encrypted but that its size, timing, and history are visible to the host.
- **Process-level detail:** on a push rejected because the remote moved, Briarcrypt fetches and merges again.
  It never force-pushes.

## Gitoxide adoption criteria

Gitoxide is the preferred long-term transport.
It is tracked as a roadmap item ([#35](https://github.com/vixygrey/briarcrypt/issues/35)) and reviewed at least every six months and before each minor Briarcrypt release.
Briarcrypt adopts it, as a second `GitTransport` implementation behind a Cargo feature and then as the default, when all of these hold:

1. Push works end to end over `ssh://` and `https://`, with a documented stability policy for the APIs Briarcrypt uses.
2. It honors the user's Git setup: credential helpers, SSH agent and `core.sshCommand`, `url.*.insteadOf`, proxies, and `http.*` settings, at least as well as the `git` executable.
3. The crates are actively maintained and security advisories are handled, and a `cargo deny` review under the [dependency rules](vault.md#dependencies) passes.
   The integrity of object hashing (SHA-1 collision handling) is reviewed for the version in use.
4. The sync integration tests (local bare repositories, tamper, rollback, divergence) pass unchanged against the new backend.
5. The new backend does not add `unsafe` to `briarcrypt-core` and keeps the dependency tree justified in the pull request.

Adoption updates [git-sync](../decisions/git-sync.md), recording the evaluation and which criteria were met.
Until then the `git` executable is the transport.

## Sync across key epochs

- **Same epoch (`remote.key_epoch == local.key_epoch`):** both snapshots must authenticate under the current DEK.
  A remote snapshot at the same `key_epoch` that fails authentication under the local DEK is rejected as tampered (SYNC-7).
- **Older remote epoch (`remote.key_epoch < local.key_epoch`):** the remote is stale or rolled back.
  Sync refuses to apply the remote snapshot and never downgrades `key_epoch`.
  If the local vault already incorporates the remote's prior history, sync pushes the rekeyed vault.
- **Newer remote epoch (`remote.key_epoch > local.key_epoch`):** another machine rekeyed the vault.
  The local DEK cannot decrypt the remote file.
  Sync reports that the vault was rekeyed (`key_epoch` advanced from local to remote), prompts the user for the new Master_Password to unlock and authenticate the remote snapshot, checks that the remote's `revision` is greater than the revision in `vault.rsk.base` (warning on rollback if not), merges any local unsynced record changes from `vault.rsk` (decrypted with the old local DEK) against `vault.rsk.base` into the remote snapshot in memory, adopts the remote's `key_epoch`, new DEK, and wrapping slot list, and publishes the merged snapshot and updated `vault.rsk.base` under the new DEK.
