# Contributing to Briarcrypt

Thank you for considering a contribution.
Briarcrypt is a password manager, so changes are reviewed with care and every behavior is traced to a written requirement.
This page is the short version for people; [AGENTS.md](AGENTS.md) has the full rules, which apply to people and agents alike.

## Before you start

- Read the [vision](docs/vision.md) to see what Briarcrypt will and will not do.
- Skim the [requirements](docs/requirements.md) and the [design](docs/design.md) for the area you want to change.
- Check the [ADR index](docs/decisions/README.md).
  An accepted ADR is binding.
  A proposed ADR is open for discussion and must be accepted before code depends on it.
- Look for an existing issue.
  If there is none, open one before writing code, with the form that fits: **Grievance** (bug report), **Petition** (feature request), or **Writ** (planned work).
  Describe the problem and the requirement criteria it affects.

Report security problems privately, as described in [SECURITY.md](SECURITY.md).
Do not open a public issue for them.

## Setting up

Install the development toolchain pinned in `rust-toolchain.toml` with `rustfmt`, `clippy`, and `cargo-deny`.
The workspace declares Rust 1.88 as its minimum supported version.

Name topic branches `<type>/<issue-number>-<short-slug>`, for example `feat/12-vault-header`, where the type is one of the commit types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`, or `sec`.

Use [Jujutsu](https://jj-vcs.github.io/jj/) (`jj`) by default, with `git` as the fallback; the repository is colocated, so both see the same history.
[AGENTS.md](AGENTS.md#commands) gives each step in both, and how to make jj sign commits.

Run these before you push.
They are the same checks CI runs.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --features test-kdf
cargo build --locked
cargo build --locked -p briarcrypt-core
cargo deny check
rumdl check .
```

## How a change is made

1. **One issue per task.**
   GitHub Issues own the task description and acceptance criteria.
   Each issue cites the requirement criteria it satisfies (for example `3.6`) and names the ADRs it depends on.
2. **Short-lived topic branch.**
   Branch from current `main`.
   Keep the branch small and single-purpose.
   Never push to `main`.
3. **Atomic, signed commits.**
   Each commit is one coherent change that can be verified on its own, signed with a key on your GitHub account.
   Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), with the issue in a `Refs: #N` footer rather than the subject, for example `feat(vault): decode the envelope header` with `Refs: #31`.
4. **Pull request.**
   Fill in the template, link the issue with `Closes #N`, list the requirement criteria, and describe how you tested the change.
5. **CI must pass.**
   The required checks are `Checks` and `zizmor`.
   Review the CodeQL results too.
6. **Land.**
   Once every required check passes, the maintainer lands it with the `Land` workflow, which pushes your branch's commits to `main` unchanged, with your signatures.
   GitHub's merge button isn't used, because it can't keep them signed.
   [AGENTS.md](AGENTS.md#pull-requests) has the steps.

If a feature needs several changes, land slices that are valid on their own.
Do not hold a long-lived branch open.

## What a good change includes

- **Tests that match the design.**
  The [design](docs/design.md) lists correctness properties.
  A change that implements one adds the property test that the plan names, using `proptest` with at least 100 cases.
  Add example tests for the behavior that generated inputs do not cover.
- **Updated documents.**
  A change that alters behavior updates the requirements, the design, and the [plan](docs/tasks.md) in the same pull request.
- **A new ADR for a new decision.**
  Add a dependency that handles key material, change a persisted format, or change a security-relevant default, and you need an ADR first.
  Copy [the template](docs/decisions/0000-template.md) and follow the process in the index.
- **No secrets anywhere.**
  Do not put passwords, keys, tokens, real vault files, or real provider exports in code, tests, fixtures, issues, or logs.
  Fixtures are synthetic.

## Rules for security-sensitive code

- Use the maintained libraries the ADRs name.
  Do not write cryptographic primitives.
- Keep `briarcrypt-core` free of terminal dependencies and of `unsafe` code.
  Platform hardening that needs `unsafe` lives in one module of the binary crate, with a comment that justifies each block ([ADR 0004](docs/decisions/0004-crate-structure-and-dependencies.md)).
- Wrap secrets in the redacting type.
  Never print or log a secret, even in a test failure message.
- Reject malformed input before allocating memory or deriving a key.
- Report a failed or uncertain write as a failure.

## Writing style

Write documents and code comments in plain, direct prose.
Do not use em dashes, filler praise, or sales language.
State uncertainty plainly.
Name the mechanism, the number, and the source.

## Keeping issues in step with the plan

The checklists in the group issues (#10 to #23 and #31 to #35) are generated from [`docs/tasks.md`](docs/tasks.md), so the issues and the plan do not drift.
The hand-written parts of each issue live in [`scripts/issues.json`](scripts/issues.json).
The script needs Python 3 and the GitHub CLI, and it is a maintainer tool, not part of Briarcrypt.

```sh
python3 scripts/sync-issues.py validate   # offline: every task has an issue, every ADR exists
python3 scripts/sync-issues.py check      # read-only: compare with the live issues
python3 scripts/sync-issues.py apply      # update issues that have drifted
```

When you add or renumber a task in `docs/tasks.md`, update `scripts/issues.json` in the same pull request and run `validate`.
After the pull request merges, a maintainer runs `apply`.
The script never creates or closes issues and never changes labels.

## Using AI tools

You may use AI tools.
You remain responsible for every line you submit: you must understand it, test it, and be able to explain it.
Say so in the pull request when an AI tool helped.
[AI-DECLARATION.md](AI-DECLARATION.md) explains how this project uses AI and what it expects from contributors.

## License

By contributing, you agree that your contribution is licensed under the [MIT License](LICENSE) that covers the project.
