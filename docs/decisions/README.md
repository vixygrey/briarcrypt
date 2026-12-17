# Architecture Decision Records

An ADR records one decision that shapes Briarcrypt's architecture, security, or persisted formats, with the options considered and the consequences accepted.
[Design](../design.md) cites ADRs.
[Requirements](../requirements.md) name the ADRs that settle open behavior.

## Process

1. Open or pick the GitHub Issue that needs the decision.
   GitHub Issues own the task; the ADR owns the reasoning.
2. Copy [0000-template.md](0000-template.md) to `NNNN-short-title.md` with the next free number.
3. Set `Status: Proposed`, and link the issue and the requirements affected.
4. Open a pull request that contains only the ADR (and any document changes that follow from it).
   Review it like code.
5. On merge with `Status: Accepted`, set the date.
   Each ADR header records `Status`, `Date`, `Issue`, and `Requirements`, plus optional relationship lines:
   - `Supersedes: NNNN` when a new ADR replaces an entire earlier ADR.
     The old ADR changes its status line to `Superseded by NNNN`.
   - `Amends: NNNN` when a new ADR replaces specific sections or parameters of an earlier Accepted ADR.
     Add an inline callout note at the amended section of the earlier ADR pointing readers to the amending ADR.
   - `Extends: NNNN` when a new ADR builds on an earlier ADR without invalidating any part of it.
6. Accepted ADRs are corrected in place only for typos, broken links, and inline amendment callouts.
   While format version 1 remains open before the beta tag ([ADR 0005](0005-record-schema.md)), format-level adjustments may be folded into the open version 1 ADRs by pull request.

Do not implement behavior that depends on a Proposed ADR.
An implementation issue lists the ADRs it depends on and cannot start until each is Accepted.

## Statuses

| Status | Meaning |
| --- | --- |
| Proposed | Under review. Not binding. |
| Accepted | Binding. Implementation may depend on it. |
| Superseded | Replaced by a later ADR. Kept for history. |
| Rejected | Considered and declined. Kept so the question is not reopened without new facts. |

## Index

| ADR | Title | Status | Issue | Requirements |
| --- | --- | --- | --- | --- |
| [0001](0001-encrypted-vault-format.md) | Encrypted vault format and metadata boundary | Accepted | [#9](https://github.com/vixygrey/briarcrypt/issues/9) | 2, 4 |
| [0002](0002-password-key-wrapping.md) | Password key wrapping and authenticated encryption | Accepted | [#9](https://github.com/vixygrey/briarcrypt/issues/9) | 1, 2 |
| [0003](0003-atomic-vault-updates.md) | Atomic vault updates and local recovery | Accepted | [#9](https://github.com/vixygrey/briarcrypt/issues/9) | 3 |
| [0004](0004-crate-structure-and-dependencies.md) | Crate structure and dependency policy | Accepted | [#10](https://github.com/vixygrey/briarcrypt/issues/10) | 15, 17, 20 |
| [0005](0005-record-schema.md) | Snapshot and record schema for version 1 | Accepted | [#11](https://github.com/vixygrey/briarcrypt/issues/11) | 4, 5 |
| [0006](0006-cli-input-sessions-and-config.md) | CLI input, sessions, and configuration | Accepted | [#12](https://github.com/vixygrey/briarcrypt/issues/12) | 7, 8, 18 |
| [0007](0007-clipboard-clearing.md) | Clipboard copying and clearing | Accepted | [#14](https://github.com/vixygrey/briarcrypt/issues/14) | 9 |
| [0008](0008-password-generation.md) | Password generation | Accepted | [#11](https://github.com/vixygrey/briarcrypt/issues/11) | 6 |
| [0009](0009-otp-support.md) | OTP and TOTP support | Accepted | [#16](https://github.com/vixygrey/briarcrypt/issues/16) | 10 |
| [0010](0010-hardware-unlock.md) | Hardware credential unlock and the multi-slot envelope | Accepted | [#15](https://github.com/vixygrey/briarcrypt/issues/15) | 12, 2 |
| [0011](0011-passkey-scope.md) | Passkey scope | Accepted | [#17](https://github.com/vixygrey/briarcrypt/issues/17) | 11 |
| [0012](0012-import-adapters.md) | Import adapters | Accepted | [#18](https://github.com/vixygrey/briarcrypt/issues/18) | 13 |
| [0013](0013-git-sync.md) | Encrypted Git synchronization | Accepted | [#19](https://github.com/vixygrey/briarcrypt/issues/19) | 14 |
| [0014](0014-unlock-agent.md) | Optional unlock agent (post-MLP) | Proposed | [#33](https://github.com/vixygrey/briarcrypt/issues/33) | 21 |
| [0015](0015-vault-rekeying.md) | Vault rekeying and DEK rotation | Accepted | [#10](https://github.com/vixygrey/briarcrypt/issues/10) | 1, 2, 12, 14, 19 |
| [0016](0016-kdbx-export-and-sync-target.md) | KDBX export and sync target (post-MLP) | Proposed | [#37](https://github.com/vixygrey/briarcrypt/issues/37) | 13, 19, 22 |
| [0017](0017-offline-recovery-key.md) | Opt-in offline recovery key (post-MLP) | Proposed | [#41](https://github.com/vixygrey/briarcrypt/issues/41) | 1, 12, 19, 23 |
| [0018](0018-record-decisions.md) | Briarcrypt records its design decisions as numbered ADRs | Accepted | [#105](https://github.com/vixygrey/briarcrypt/issues/105) | 20.5 |
| [0019](0019-tui-estate-palette.md) | The TUI's default theme uses the Estate palette | Accepted | [#105](https://github.com/vixygrey/briarcrypt/issues/105) | none |
| [0020](0020-linux-first.md) | Linux is the only platform for the MLP | Accepted | [#130](https://github.com/vixygrey/briarcrypt/issues/130) | 17.1, 17.6, 9.4 |

Post-MLP: an ADR that records the gitoxide evaluation and adoption (criteria in ADR 0013), and a FIPS-approved cryptography ADR belongs to [#28](https://github.com/vixygrey/briarcrypt/issues/28) and gets the next free number when that work starts.
