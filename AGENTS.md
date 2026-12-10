# Agent workspace

This project uses the `issue-per-task` methodology profile.

The machine-facing workspace is `.agent/`. The runtime reads, watches, and writes
only under `.agent/`. Human-authored narrative lives under `specs/`.

- Cockpit state: `.agent/tasks/`
- Backlog ownership: `.agent/tasks/backlog.yml`
- Ontology: `.agent/ontology.yml`
- Product scope and vision: `.agent/product/`

## Operating model

TrueNorth-MCP is a local stdio tool for individuals and small teams. One runtime
governs one repository worktree, with one mutating server supported per worktree.
Parallel mutating agents use separate Git worktrees. Git is the durable collaboration
and history boundary. Shared network-filesystem mutation, multi-user hosting, and
centralized policy enforcement are unsupported.

See the canonical operating model:
https://github.com/vixygrey/truenorth-mcp#operating-model

## Ruskey project

Ruskey is a Rust CLI and TUI for managing passwords, OTP, TOTP, passkeys,
and other secrets. Use TrueNorth-MCP via npm as a development dependency and
follow TrueNorth conventions. It is not a Ruskey product interface or runtime
dependency.

## Issue-based work

GitHub Issues are the authoritative task backlog. Use one issue per implementation
task, document scope and acceptance criteria in its issue, and reference its issue
number in commits and pull requests. Keep `.agent/tasks/release-plan.json` as
TrueNorth's execution record, not a competing backlog. Record architecture
decisions in `specs/adr/` and link relevant decisions from issues.

Push only topic branches. Open a PR for every change, wait for required CI to
pass, and squash merge through GitHub. Never push directly to `main`.

Use trunk-based development: branch briefly from current `main`, commit one
coherent verifiable change at a time, and keep each PR small and single-purpose.
Squash merge yields one atomic trunk commit; avoid long-lived branches.
