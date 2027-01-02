---
status: accepted
area: build
scope: repo
---

# No weaker fallback

When a platform lacks a primitive the vault service requires, Briarcrypt fails with an error naming it, rather than carrying on with something weaker. A fallback quietly drops a promised guarantee on the platforms nobody tests. The cost is that Briarcrypt can't do what needs a missing primitive, such as creating a vault on a filesystem without atomic no-replace create.

## Decision

- The primitives are those the vault's guarantees rest on: the OS random number generator, the exclusive lock, same-directory atomic rename, atomic no-replace create, and file and directory synchronization, used as [design: Publication rules](../design/architecture.md#publication-rules) sets out.
- An operation that needs a missing primitive fails when it finds it missing, with an error naming it; no flag, setting, or environment variable turns that into a warning.
- Clipboard clearing, best effort on every platform, is outside this rule and follows [clipboard-clearing](clipboard-clearing.md).

## Options considered

- **Fail, naming the primitive (chosen):** each guarantee holds wherever Briarcrypt saves a vault.
- **Fall back with a warning:** a warning in a script's standard error is easily missed, and a check-then-rename create can replace a vault another process just made.
- **An opt-in override, as clipboard clearing has:** the format, the threat model, and every save rely on these guarantees, so a weaker vault isn't the user's trade to make.

## Consequences

- Supporting a new platform or filesystem means providing every primitive, or Briarcrypt refuses to save there.

## History

- 2027-01-02: first recorded (#182).
