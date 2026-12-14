# Atomic vault updates and local recovery

Status: Accepted Date: 2026-12-10 Issue: [#9](https://github.com/vixygrey/briarcrypt/issues/9) Requirements: 3, 5.3 Extended by: [ADR 0013](0013-git-sync.md) (adds the local-only encrypted `vault.rsk.base`, mode 0600, never pushed) and [ADR 0015](0015-vault-rekeying.md) (rotates `vault.rsk.bak` to the new epoch after rekey).

## Decision

Keep the active encrypted snapshot in `vault.rsk` inside a user-selected local vault directory.
Create the directory with owner-only access (0700 on Unix), the vault and all temporary and backup files with owner-only access (0600), and refuse symlinks or unexpected file types at these paths.
The directory must be a local filesystem with same-directory atomic rename and working file and directory synchronization; network filesystems and incompatible platforms are not supported by the v1 durability promise.
Do not write plaintext temporary files or leave plaintext in Git.

Serialize local writers using an exclusive advisory lock on a stable, owner-only `vault.lock` in that directory.
Hold it across reading and authenticating the current snapshot, applying changes, and publishing a replacement.
Every operation that modifies the vault, including rotation, migration, and Git integration, must use the same lock.
A lock does not prevent a malicious or noncooperating process from changing files; verify the source snapshot before creating any backup or write, and report unexpected external changes instead of overwriting them.

Under the lock, authenticate and read the latest active generation, apply the requested change to that state, validate size and structure, then serialize and encrypt the new snapshot in memory with a fresh payload nonce.
Do not prepare a replacement from a stale pre-lock view.
For record edits and deletions, compare the record's current state under the lock against the expected `updated_at` and content hash from the view the caller edited; if another local writer modified or deleted that record in the meantime, abort with a conflict error instead of silently overwriting the concurrent change.
Publish in this order:

1. If an active vault exists, authenticate it.
   Copy its **encrypted bytes** into an unpredictable same-directory backup temporary file opened exclusively (no symlink following); synchronize the temporary file, rename it to `vault.rsk.bak`, then synchronize the directory.
   Never overwrite the backup when the active file fails authentication.
2. Write the complete new encrypted bytes to a distinct unpredictable same-directory temporary file opened exclusively; synchronize the file and check every write and close error.
   Rename it over `vault.rsk` and synchronize the directory before reporting success.
3. Remove abandoned temporary files only after identifying them as owned by this operation or after an explicit recovery review.
   Do not remove the backup as part of ordinary success.

For first creation, skip the backup and use an atomic no-replace operation after writing and syncing the temporary file; if the platform cannot provide one, fail rather than risk replacing an existing vault.
A failed update before replacement leaves the old active snapshot.
A failure after replacement can leave either old or new snapshot after a crash, but each must be a complete authenticated generation on supported filesystems.
Treat an uncertain synchronization result as failure and inspect the active file before retrying; never report a write successful before durable publication.

## Recovery and concurrency

On startup validate the active snapshot first.
If absent, truncated, or unauthentic, report an error and offer **explicit** recovery from the locally retained `vault.rsk.bak` only after authenticating it with the user's unlock method.
Show that restoring it can lose the most recent changes and may replay old data; do not silently roll back or overwrite the corrupted file.
Preserve a copy of the failed encrypted snapshot for diagnosis before an explicit restore.
If both generations fail, do not attempt to invent or reset secrets.
A previous valid backup remains encrypted and is never pushed automatically by Git sync.

An advisory lock handles two local cooperating writers, not two Git clones or remote commits.
Git conflict and freshness semantics remain for issue #19; a remote snapshot must be authenticated and conflicts resolved before the local atomic publication path.
Newer valid snapshots can be rolled back by a local adversary with write access, so backup recovery requires deliberate user choice.

## Tradeoffs

A whole-file encrypted backup costs extra space and one encrypted copy per edit, but provides a known previous generation even if a newly published file is later damaged.
We reject in-place writes (torn or truncated snapshots), a plaintext write-ahead log (secret exposure), and a two-rename `primary → backup → primary` sequence (a crash can leave no primary).
Filesystem durability depends on honest storage and successful `fsync`/directory synchronization; this scheme does not defeat malicious rollback, faulty hardware, or copies retained in Git history.
