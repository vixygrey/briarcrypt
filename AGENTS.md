# Briarcrypt project

Briarcrypt is a Rust CLI and TUI for managing passwords, OTP, TOTP, passkeys,
and other secrets. Product specifications and architecture decision records live
under `specs/`.

## Issue-based work

GitHub Issues are the authoritative task backlog. Use one issue per implementation
task, document scope and acceptance criteria in its issue, and reference its issue
number in commits and pull requests. Record architecture decisions in `specs/adr/`
and link relevant decisions from issues.

Push only topic branches. Open a PR for every change, wait for required CI to
pass, and squash merge through GitHub. Never push directly to `main`.

Use trunk-based development: branch briefly from current `main`, commit one
coherent verifiable change at a time, and keep each PR small and single-purpose.
Squash merge yields one atomic trunk commit; avoid long-lived branches.
