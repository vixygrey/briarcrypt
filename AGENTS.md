# AGENTS.md

Guidance for AI coding agents working in this repository.
People should start with the [README](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), and the decision records in [docs/decisions/](docs/decisions/); this file is the short version for agents.

## What this project is

Briarcrypt is a local-first password and secret manager for the terminal, written in Rust.
It keeps passwords, API keys, secret notes, one-time codes, passkey records, and SSH keys in one encrypted file per vault, with a scriptable CLI, a keyboard-driven TUI, and optional Git sync that moves only the encrypted file.

**Current status: early development.**
The [README](README.md) says what works and what is still to come.

## Read before you change anything

| If you are changing... | Read first |
| :--- | :--- |
| Anything | The index in [docs/decisions/](docs/decisions/), and the estate-wide rules in [Muniment's decision records](https://github.com/vixygrey/muniment/tree/main/docs/decisions) |
| A design choice | The relevant record in [docs/decisions/](docs/decisions/) |
| Behavior or a command | The spec in [docs/specs/](docs/specs/README.md) that governs it, and the [design](docs/design/README.md) |
| Code an anchored spec's `paths` name | That spec: change it in the same pull request, as [docs/specs/](docs/specs/README.md) describes |
| The vault file, its envelope, key derivation, or the snapshot schema | The [vault format](docs/formats/vault.md), [encrypted-vault-format](docs/decisions/encrypted-vault-format.md), and [record-schema](docs/decisions/record-schema.md) |
| Which changes need a decision record first | [decision-gates](docs/decisions/decision-gates.md) |
| What Briarcrypt reads, stores, or sends, or where, for how long, or to whom | The [data inventory](docs/data-inventory.md): update it in the same pull request (Muniment's [data-inventory](https://github.com/vixygrey/muniment/blob/main/docs/decisions/data-inventory.md)) |
| The release workflow, or how a release is cut | [Releasing](#releasing), and Muniment's [releases](https://github.com/vixygrey/muniment/blob/main/docs/decisions/releases.md), [release-evidence](https://github.com/vixygrey/muniment/blob/main/docs/decisions/release-evidence.md), and [defect-traceability](https://github.com/vixygrey/muniment/blob/main/docs/decisions/defect-traceability.md) records |
| Anything that handles secrets, keys, the vault file, or untrusted input | The [threat model](docs/threat-model.md), [crate-structure-and-dependencies](docs/decisions/crate-structure-and-dependencies.md), and the rules for security-sensitive code in [CONTRIBUTING.md](CONTRIBUTING.md#rules-for-security-sensitive-code) |
| The plan, or a task in a group issue | That issue, and its [milestone](https://github.com/vixygrey/briarcrypt/milestones) |
| Any user-facing text, command output, or wording a model reads | The [Theme rules](#theme-rules) below and [.assets/BRAND.md](.assets/BRAND.md) |

Add a row whenever a decision record governs a specific area of the code.

## Document hierarchy

Documents are layered; derived documents must never contradict their sources.

1. `docs/decisions/<topic>.md`, and the estate-wide records in Muniment: design decisions, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out.
   **A changed decision is rewritten in place**, after the maintainer approves its decision paragraph in the issue, with a dated History line that links the last commit holding the old text.
   Format version 1 stays open until the beta tag ([encrypted-vault-format](docs/decisions/encrypted-vault-format.md)), and [decision-gates](docs/decisions/decision-gates.md) sets when a record is needed and when implementation may start.
2. [`docs/specs/<spec>.md`](docs/specs/README.md): testable requirements with IDs such as `STORE-6`, each naming its test, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out, settled by the decisions.
3. [`docs/formats/vault.md`](docs/formats/vault.md), [`docs/design/README.md`](docs/design/README.md), the [threat model](docs/threat-model.md), and the [data inventory](docs/data-inventory.md): the persisted format, how the requirements are met, what is and isn't protected, and what data Briarcrypt holds.
4. Everything else: the other documents, and the code.
   The plan lives in GitHub Issues and [milestones](https://github.com/vixygrey/briarcrypt/milestones), not in a document.

Behavior changes start in the documents.
Code follows.
When you change a source document, update every derived document **in the same change**.

## Writing style

- **One sentence per line** in prose, so diffs stay readable.
- State targets as targets and measurements as measurements.
  Never present an unmeasured figure as a result.
- Put costs and limitations next to the feature they belong to.
  Be candid about weak spots.
- Plain, direct language.
  Avoid "magic", "seamless", "simply", "just", and "AI-powered".
- Every themed word has a plain meaning nearby, and the [Theme rules](#theme-rules) below decide where the theme may appear.
- No em dashes, filler praise, or sales language.
  Name the mechanism, the number, and the source.

## Theme rules

Briarcrypt is a room in the estate, the shared theme across [vixygrey](https://github.com/vixygrey)'s repositories; each repository is a room in it.
Where the theme may and may not appear is set once for every room, in the [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules) of the estate's master guide, which Muniment keeps (Muniment's [brand-guide](https://github.com/vixygrey/muniment/blob/main/docs/decisions/brand-guide.md)).
Follow them, and change them in the master guide, never with a copy here.
If Briarcrypt adopts stricter rules of its own, record them in a decision record and list them here.

## Do it right the first time

Quality is not traded for speed or effort in this repository.
The correct solution is the only acceptable solution, however much work it takes.

- **No hacks, workarounds, or shortcuts.**
  Fix the root cause, not the symptom.
- **No deferred correctness.**
  Do not leave `TODO`, `FIXME`, or "temporary" code that papers over a known problem.
  If something is out of scope, it gets its own issue, and the current change stays correct without it.
- **Never silence a signal.**
  Do not disable, skip, or weaken tests, lints, CI checks, or compiler warnings to get a change through.
  A suppressed lint needs a comment explaining why the lint is wrong in that exact place.
- **Never swallow errors.**
  No ignored results, empty catch-alls, or fallbacks that hide a failure.
- **No special cases to pass a test.**
  Tests verify behavior; code never detects or bends around them.
- **Fix the design when the design is wrong.**
  If the right solution conflicts with a decision record, stop, write a new record first, then implement.
- **If the right fix is bigger than the task, say so.**
  Stop, explain what the correct solution requires, and get agreement to widen the scope.
  Do not ship a smaller workaround in its place.
- Effort, time, and the size of a diff are never reasons to choose a lesser solution.
  When in doubt, ask rather than compromise.

## Version control

Use `git`, and no other version control tool.

### Commands

| Step | Command |
| :--- | :--- |
| Start work from the latest `main` | `git fetch`, then `git switch -c <branch> --no-track origin/main` |
| Commit | Stage the change, then `git commit` |
| Stay current with `main` | `git fetch`, then `git rebase origin/main` |
| Fold a fix into an earlier commit | `git commit --fixup <commit>`, then `git rebase --autosquash origin/main` |
| Push the branch | `git push -u origin <branch>` |
| Push it again after a rebase | `git push --force-with-lease` |
| Find the commit that broke something | `git bisect start <bad> <good>`, then `git bisect run <test command>` |

Every commit must be signed, so set up signing once on each machine (`git config --global --edit`):

```gitconfig
[user]
    name = Your Name
    email = you@example.com  # the email GitHub verifies your signatures against
    signingkey = /path/to/your-signing-key.pub

[gpg]
    format = ssh  # or "openpgp"

[commit]
    gpgsign = true

[tag]
    gpgsign = true
```

Install the hooks once in each clone, before the first commit: `pre-commit install --hook-type pre-commit --hook-type pre-push`.
They scan staged changes before each commit, and the commits being pushed before each push, for secrets with gitleaks.
Cloning doesn't install them, and without them nothing scans on your machine.
Never skip them with `--no-verify`.

### Trunk-based development

- `main` is the trunk.
  It is always releasable: it builds, every test passes, and the docs are consistent.
- All work happens on short-lived branches cut from the latest `main`, merged back within a day or two.
- Name branches `<type>/<issue-number>-<short-slug>`, for example `feat/12-config-loader` or `docs/15-install-guide`.
- Rebase on `main` to stay current; never merge `main` into a branch.
- Every change lands through a pull request, without squashing, so each atomic commit reaches `main` intact.
  It lands as a merge commit of a branch that is up to date with `main`, as [Pull requests](#pull-requests) describes.
- Every commit is signed with a key on its author's GitHub account.
- Unfinished capabilities stay unwired from user-facing surfaces (not registered as commands, tools, or config keys) until they are done.

### Issue before code

Every change, including documentation, starts with a GitHub issue.

1. **Open or find the issue first.**
   File it with the form that fits: Grievance (bug report), Petition (feature request), or Writ (planned work).
   It states the problem, why it matters, the acceptance criteria, the requirement IDs it satisfies (for example `STORE-6`), and the decision records it touches.
   An implementation issue starts only once every decision record it depends on is accepted.
2. **Agree on the approach** in the issue when the change involves a design choice, before writing code.
3. **Branch from `main`** using the issue number in the branch name.
4. **Link everything back:** commits reference the issue in a `Refs: #N` footer, and the pull request closes it with `Closes #N`.

If you cannot create or find an issue, stop and ask a human to create one.
Do not start the work without it.
The one exception is Dependabot's update pull requests, which describe themselves.

### Atomic commits

- One logical change per commit.
  Every commit builds, passes lint, and passes all tests on its own, so bisecting always works.
- Documents and the code that implements them go in the same commit when they change together.
- Separate refactors from behavior changes: the refactor commit first, then the change.
- Fold fixes into the commit they belong to before opening a pull request, so no `wip` or `address review` commits reach `main`.
- Never commit secrets, credentials, or generated build output.

### Conventional Commits

Follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<optional scope>): <imperative summary, lowercase, no period>

<body: what changed and why, wrapped at 72 columns>

Refs: #<issue>
```

- **Types:** `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`, and `sec` for a change made for security, such as a fix for a vulnerability or a hardening.
- **Scopes:** a crate area such as `core`, `cli`, or `vault`, or a document area such as `adr`, `specs`, or `docs`.
- **Breaking changes:** add `!` after the type or scope, and a `BREAKING CHANGE:` footer describing the migration.
- **Merge commits** keep GitHub's default message, "Merge pull request #N from <branch>", and are the one exception: changelog tools skip them, so each change is counted once, from its own commits.

### Pull requests

- **Title:** a Conventional Commit summary.
- **Body:** `Closes #N`; what changed and why; the decision records affected; the requirements affected, including the requirement IDs it satisfies; how it was verified (tests, lint, manual checks); whether an AI tool helped; any follow-up issues opened.
  The pull request template has a heading for each, `## Decision records affected` and `## Requirements affected` among them.
  A pull request's body follows the template, with "None." under a heading rather than deleting it.
- **Size:** small enough to review in one sitting.
- **Land** with GitHub's **Create a merge commit** button, the only merge method the repository allows:
  1. Rebase the branch on the current `main`, so the merge commit holds the same files CI tested.
     Never use the **Update branch** button to merge `main` into the branch.
  2. Wait for every required check to pass on the head commit.
  3. The maintainer merges it, with GitHub's default message.
     The branch's commits land unchanged, with their hashes and their authors' signatures, and GitHub signs the merge commit.
- **Why merge commits.**
  GitHub's "Rebase and merge" rewrites each commit and can't sign the result, and "Squash and merge" signs with GitHub's key and lands one commit in place of the atomic ones.
  A merge commit keeps both, with no bypass of the rules on `main`, so GitHub enforces every one of them.
- **The cost.**
  History on `main` isn't linear.
  Use `git log --first-parent` to see one line for each pull request, and `git bisect --first-parent` to find the pull request that broke something before the commit.
  The rules on `main` can't refuse merge commits, so the `Checks` job refuses a pull request that contains one.

### GitHub CLI

These `gh` commands run without asking first:

- every `gh issue` command except `gh issue delete` and `gh issue transfer`;
- `gh pr create`, `gh pr checkout`, `gh pr status`, `gh pr checks`, `gh pr view`, and `gh pr list`;
- `gh run list`, `gh run watch`, and `gh run view`.

Every other `gh` command needs the user's approval, each time, before it runs: for example `gh pr merge`, `gh pr edit`, `gh pr comment`, `gh issue delete`, `gh repo`, `gh release`, and `gh api`.
Say what the command will do and wait for a yes; approval for one command never covers the next.

## Rust checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --features test-kdf
cargo build --locked
cargo build --locked -p briarcrypt-core
cargo deny check
rumdl check .
cargo test --workspace --locked --features test-kdf -- --list | hedgewitch tend --tests - --base origin/main
```

Run them all before every pull request; the CI workflow in `.github/workflows/ci.yml` runs the same commands on every pull request and every push to `main`, with workflow lint and the document layout check.
The `test-kdf` feature makes key derivation cheap in tests only.
The last command checks the decision records and specs against Muniment's formats, with the Hedgewitch release the CI workflow pins (Muniment's [ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)).
`rumdl check .` lints the Markdown with the estate's shared rules in `.markdownlint.jsonc`, every rule but line length (Muniment's [linting-and-formatting](https://github.com/vixygrey/muniment/blob/main/docs/decisions/linting-and-formatting.md)); install the rumdl release the CI workflow names.

- Rust 2024 edition.
  `rust-toolchain.toml` pins the Rust release the project builds with, and Dependabot moves it to each new stable release.
  `Cargo.toml`'s `rust-version` is the oldest Rust the project supports; raise it only when the code needs a newer release.
- Every error is typed and carries what happened, why, and what to do next.
- No `unwrap()` or `expect()` outside tests, except for invariants documented in a comment.
- An `#[allow(...)]` needs a comment explaining why the lint is wrong in that exact place.
- Where the project works with git, shell out to `git` for anything git decides, so it agrees with the user's git ([git-sync](docs/decisions/git-sync.md)).
- Code that handles secrets follows the rules for security-sensitive code in [CONTRIBUTING.md](CONTRIBUTING.md#rules-for-security-sensitive-code): no `unsafe` in `briarcrypt-core`, secrets only in the redacting type, malformed input rejected before allocating or deriving a key, and an uncertain write reported as a failure.

## Releasing

1. In a pull request, set `version` in `Cargo.toml`'s `[workspace.package]` to the new version, and run `cargo check` so `Cargo.lock` follows.
   A version with a pre-release part, such as `0.1.0-beta.1`, is published as a prerelease.
2. Once it has landed, check out the merge commit on `main` (`git switch --detach <commit>`) and write the release notes to a file, as Muniment's [releases](https://github.com/vixygrey/muniment/blob/main/docs/decisions/releases.md) record sets out:
   at least one line on what changed for users, or that nothing did;
   a blank line, then `Known issues:` with one `#N title` line for each open `bug` issue (`gh issue list --label bug --state open`), or `Known issues: none.` ([defect-traceability](https://github.com/vixygrey/muniment/blob/main/docs/decisions/defect-traceability.md));
   a blank line, then the output of `hedgewitch tend --history >> <file>`, unedited, from the Hedgewitch release the CI workflow pins.
3. Tag that commit with a signed, annotated tag whose message is the file: `git tag --sign --cleanup=verbatim -F <file> v<version> <commit>`.
4. Push the tag alone: `git push origin v<version>`.
   `.github/workflows/release.yml` checks that GitHub verified the tag's signature, that the commit is on `main`, that the tag names `Cargo.toml`'s version, that the notes end with `Known issues:` and `tend --history`'s output, and that no release has the tag.
   It runs the tests and `tend`, builds the Linux x86-64 binary, and publishes the release with the evidence Muniment's [release-evidence](https://github.com/vixygrey/muniment/blob/main/docs/decisions/release-evidence.md) record asks for: the archive, `junit.xml`, `tend.txt`, `matrix.md`, `briarcrypt.cdx.json`, and `SHA256SUMS` over all of them.
   Build provenance and SBOM attestations for every one of those files stay in GitHub's attestation store; check one with `gh attestation verify <file> --repo vixygrey/briarcrypt`.

A tag the workflow refuses publishes nothing: delete it (`git push origin :refs/tags/v<version>`, then `git tag -d v<version>`), fix what it named, and tag again.
A published release and its assets are never deleted or replaced; a mistake in one is fixed by the next version.

## When you're unsure

- If a request conflicts with an accepted decision, stop and say so instead of quietly diverging.
- If a feature might fall outside the project's scope, ask before building it.
- Prefer a smaller, complete change over a larger, partial one, but never a smaller incorrect one.
