# Briarcrypt records its design decisions as numbered ADRs

Status: Accepted Date: 2026-12-14 Issue: [#105](https://github.com/vixygrey/briarcrypt/issues/105) Requirements: 20.5

## Context

Briarcrypt has recorded its architecture decisions as numbered ADRs since [ADR 0001](0001-encrypted-vault-format.md), following the process in the [index](README.md), but no record says so.
Every room in the estate starts with that decision as its own ADR (Quickening's ADR-0001), so a contributor or an agent can find why the practice exists and what it costs before changing it.
Issue #105 asks Briarcrypt to record it at the next free number, keeping Briarcrypt's own process: the richer template, the `Amends` and `Extends` relationships, and the open format version 1 records.

## Options considered

- **Record the practice as an ADR (chosen):** one short record that the documents can cite.
  Costs one record, and states a practice already in use.
- **Leave it to the index:** the index describes the process, but a process is not a decision, and nothing records why it was chosen or what it costs.
- **Renumber the existing records to put this one first:** matches other rooms, but breaks every link and every issue that cites an ADR by number.
  Rejected.

## Decision

Every design decision that shapes Briarcrypt's architecture, security, or persisted formats is written down as a numbered record in `docs/decisions/`, using [0000-template.md](0000-template.md), before code depends on it.
The [index](README.md) lists every record with its status, issue, and requirements, and describes the process: how a record moves from Proposed to Accepted, how a later record supersedes, amends, or extends an earlier one, and when an accepted record may be corrected in place.
An accepted record's substance changes only through a new record.

## Consequences

Contributors and agents can find why Briarcrypt works the way it does, and what was ruled out, before changing it; AGENTS.md and CONTRIBUTING.md point to the index first.
Writing a record takes time, and implementation waits until the records it depends on are Accepted.
A decision made without a record is invisible to the next contributor, so review asks for one whenever a change adds a dependency that handles key material, changes a persisted format, or changes a security-relevant default.

## Verification

CI's document layout check fails when a record in `docs/decisions/` is missing from the index.
Review checks that a pull request which makes a design decision adds or cites a record.
