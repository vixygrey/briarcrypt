# Briarcrypt project

Briarcrypt is a Rust CLI and TUI for managing passwords, OTP, TOTP, passkeys,
and other secrets. Product specifications and architecture decision records live
under `docs/`.

## Issue-based work

GitHub Issues are the authoritative task backlog. Use one issue per implementation
task, document scope and acceptance criteria in its issue, and reference its issue
number in commits and pull requests. Record architecture decisions in `docs/decisions/`
and link relevant decisions from issues.

Push only topic branches. Open a PR for every change, wait for required CI to
pass, and land it with the `Land` workflow, never GitHub's merge button. Never
push directly to `main`.

Use trunk-based development: branch briefly from current `main`, commit one
coherent verifiable change at a time, and keep each PR small and single-purpose.
Each signed, atomic commit reaches `main` unchanged; avoid long-lived branches.

## Landing pull requests

- **Land** with the `Land` workflow, which pushes the pull request's head commit to `main` as a fast-forward, so the commits keep their hashes and their authors' signatures:
  1. Rebase the branch on the current `main`, and wait for every required check to pass on its head commit.
  2. Start `Land` from `main`, in the Actions tab or with `gh workflow run land.yml --ref main -f pull-request=<number>`.
  3. Its `check` job runs `quickening land-check <number>`, which refuses the pull request, saying what to do next, unless every rule on `main` holds for it.
  4. The maintainer approves the `push` job, which pushes the checked commit with the `land` environment's deploy key.
     GitHub marks the pull request merged and closes its issue.
- **Why a workflow.** GitHub's "Rebase and merge" rewrites each commit and can't sign the result, and "Squash and merge" signs with GitHub's key and lands one commit in place of the atomic ones.
  A fast-forward push needs a bypass, and only the deploy key holds one, because a bypass held by an account goes with every credential that acts as it.
- **The cost.** `land-check` stands in for every rule the deploy key bypasses, so it refuses any rule or setting it can't verify, and a new rule on `main` blocks landing until `land-check` verifies it.
  Anyone who can approve the `push` job, or add a deploy key, can still put a commit on `main`; both stay with the maintainer.
  `Land` comes from Quickening's `Landing` workflow, pinned to a release in `.github/workflows/land.yml` (Quickening ADR-0020).

## Voice and theme

Follow [`.assets/BRAND.md`](.assets/BRAND.md) for Briarcrypt's room and voice,
and the estate's [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules)
for where the theme may appear.
