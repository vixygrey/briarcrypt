# Encrypted Git synchronization

Status: Accepted
Date: 2026-12-10
Issue: [#19](https://github.com/vixygrey/ruskey/issues/19)
Requirements: 14
Extends: [ADR 0001](0001-encrypted-vault-format.md), [ADR 0003](0003-atomic-vault-updates.md) (adds `vault.rsk.base` to the Vault_Directory), [ADR 0005](0005-record-schema.md), [ADR 0010](0010-hardware-unlock.md)

## Context

Git sync is optional and treats the remote as untrusted. ADR 0001 stores one opaque snapshot, so Git cannot merge records, and ADR 0003 says the advisory lock does not cover Git clones. ADR 0001 also notes that authenticated encryption detects modification but not rollback to an older valid snapshot. Requirement 14 asks for authentication before use, conflict reporting with no silent winner, and a rollback warning.

Two facts from the other ADRs shape the design. The DEK never changes when a password changes or a hardware slot is enrolled (ADR 0002, ADR 0010), so an unlocked machine can authenticate and decrypt any snapshot of the same vault with the DEK it already holds. The snapshot carries an authenticated `revision` counter (ADR 0005).

## Options considered

**Artifact layout**

1. Commit `vault.rsk` as one binary blob. Simple. Git history contains every old generation.
2. Commit per-record files. Rejected by ADR 0001 because names and counts leak.

**Conflict handling**

1. Fail on any divergence and make the user pick a side manually. Safe, crude.
2. Authenticate both versions with the DEK, decrypt both in memory, and merge by record `id` against a common ancestor. Conflicting edits are surfaced to the user.

**Rollback detection**

1. None. Accept the ADR 0001 limit.
2. Compare the authenticated `revision` against the highest revision this machine has seen.

**Git transport**

- **A. Run the user's `git` executable.** Credentials, SSH agent, `url.*.insteadOf`, and proxy settings follow the user's setup with no extra code. Requires `git` on the machine.
- **B. A Rust Git library such as `gix` (gitoxide).** No external executable. Its status page lists clone and fetch as supported but push and a self-contained `ssh://` transport as work that still needs plumbing, and Ruskey needs push. Adopting it now would also mean reimplementing parts of the user's Git configuration handling.

## Decision

- **Layout:** option 1. The synced repository holds `vault.rsk` and a short README. It never holds the Backup_File, the lock file, temporary files, `vault.rsk.base`, or Config (Requirement 14.3). Git history keeps old encrypted generations, and the documentation says so (Requirement 19.5).
- **Transport (MLP):** option A. Call the user's `git` executable with arguments passed directly, never through a shell, and with a fixed environment for the variables that change Git's behavior. Sync is explicit (`ruskey sync`), with no background daemon. While sync is disabled, Ruskey makes no Git or network call (Requirement 14.1). Remote authentication is the user's Git configuration (Requirement 14.9).
- **Transport boundary:** the Sync_Engine talks to Git through a small `GitTransport` trait (`fetch`, `push`, `remote_head`, and reading a file at a revision). The MLP has one implementation, `GitCli`. This keeps a later library backend a contained change, and lets tests use the same trait with a fake.
- **Conflict handling:** option 2.
  - Ruskey keeps a local, encrypted `vault.rsk.base`, a complete vault file recording the last snapshot synced successfully. It is the common ancestor. It is written under `vault.lock` through the ADR 0003 atomic path, with mode 0600, and is never pushed. Because it is encrypted under the same DEK, it stays readable after password changes.
  - A fetched snapshot is authenticated with the DEK of the unlocked vault before it is read or merged (Requirement 14.4). One that fails is rejected and the local vault stays unchanged (Requirement 14.7).
  - Three-way merge by record `id`, comparing local, remote, and base. A record changed on one side takes that side's version. A record added on one side is kept. A record changed on both sides, or changed on one and deleted on the other, is a conflict the user resolves. Nothing is resolved silently (Requirement 14.5). Comparison uses record content, never `updated_at` (ADR 0005).
  - The wrapping slot list is merged as one unit by the same rule, comparing its serialized bytes. If only the remote changed it (for example a password change on another machine), the remote slots are taken. If only the local side changed it, the local slots are kept. If both changed it, that is a conflict and the user chooses a side. This is what prevents a pull from silently discarding a password change or a hardware enrollment.
  - The merged result is published through the standard lock and atomic path (Requirement 14.8), with `revision` set above both sides.
  - If there is no `vault.rsk.base` (the first sync on a machine), there is no common ancestor. Records present on one side only are kept, records that differ are conflicts, and deletions cannot be detected. The CLI says so.
- **Rollback:** option 2. The checkpoint is the `revision` stored in `vault.rsk.base`. A remote snapshot with a lower revision than the base triggers a warning and needs explicit confirmation before it is used (Requirement 14.6). A machine with no base has no checkpoint, which the documentation states.
- **Privacy of the remote:** Ruskey does not check whether the remote repository is private. The documentation says the file is encrypted but that its size, timing, and history are visible to the host.
- **Process-level detail:** on a push rejected because the remote moved, Ruskey fetches and merges again. It never force-pushes.

## Gitoxide watch and adoption plan

Gitoxide is the preferred long-term transport. It is tracked as a roadmap item ([#35](https://github.com/vixygrey/ruskey/issues/35)) and reviewed at least every six months and before each minor Ruskey release. Ruskey adopts it, as a second `GitTransport` implementation behind a Cargo feature and then as the default, when all of these hold:

1. Push works end to end over `ssh://` and `https://`, with a documented stability policy for the APIs Ruskey uses.
2. It honors the user's Git setup: credential helpers, SSH agent and `core.sshCommand`, `url.*.insteadOf`, proxies, and `http.*` settings, at least as well as the `git` executable.
3. The crates are actively maintained and security advisories are handled, and a `cargo deny` review under [ADR 0004](0004-crate-structure-and-dependencies.md) passes. The integrity of object hashing (SHA-1 collision handling) is reviewed for the version in use.
4. The sync integration tests (local bare repositories, tamper, rollback, divergence) pass unchanged against the new backend.
5. The new backend does not add `unsafe` to `ruskey-core` and keeps the dependency tree justified in the pull request.

Adoption needs a short ADR that records the evaluation and which criteria were met. Until then the `git` executable is the transport.

## Consequences

Sync needs `git` installed, and the README says so. The base file adds one extra encrypted copy of the vault on each machine. Pulls do real merges, which makes the merge code the most intricate part of the sync feature, so it is tested with generated histories (Property 21). A DEK rotation feature, if ever added, would invalidate base files and needs its own ADR.

## Verification

Property 21. Integration tests with local bare Git repositories for push, pull, divergent edits, tampered remote, remote password change, hardware slot changes on both sides, rollback, and the first-sync case with no base. The same tests run against any later transport backend. A manual test with a real remote.
