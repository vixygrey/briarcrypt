---
status: accepted
date: 2026-12-19
area: process
scope: repo
---

# Decision gates

Implementation that depends on a decision waits until its record is accepted, and a change that adds a key-handling dependency, changes a persisted format, or changes a security-relevant default needs a record, rather than a decision left in its issue. No security decision is made by code alone. The cost is that implementation waits on the record's review.

## Decision

- An implementation issue names the records it depends on, and starts only once each is accepted.
- A proposed record isn't binding, and no code depends on it.
- These changes always need a record first: adding a dependency that handles key material, authentication, or untrusted input; changing a persisted format; and changing a security-relevant default.
- Review asks for a record whenever a pull request makes a design decision without one.
- Records follow Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md), and Briarcrypt adds no rules of its own to the format.

## Options considered

- **Gate implementation on accepted records (chosen):** every security decision is reviewed before code depends on it.
- **Decide in the issue:** quicker, but the reasoning is lost to the next contributor.
- **Decide in code review:** the decision arrives with the code, too late to change cheaply.

## Consequences

- Writing and reviewing a record takes time before the work it unblocks.
- A contributor or an agent can find why Briarcrypt works the way it does, and what was ruled out, before changing it.

## History

- 2026-12-19: decided, carrying over the gates that ADR-0018 and the old index set ([its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/README.md)) (#135).
