---
status: accepted
date: 2026-12-14
area: tui
scope: repo
---

# The TUI uses the Estate palette

The TUI's default colors are the Estate palette's, mapped onto its roles, rather than a palette of Briarcrypt's own or the terminal's colors alone. Every room shares one palette, maintained in one place. The cost is a mapping that follows Estate when it changes, measured again for contrast each time.

## Decision

- Colors come from one role-named table in the TUI's code, so a change to Estate is one change.
- Color is never the only sign of focus, selection, state, or severity; each also has a marker, a label, or a symbol.
- Text meets WCAG AA contrast, 4.5:1, on the backgrounds it appears on.
- The theme follows the estate's [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules): command names, errors, exit codes, and machine-readable output never change, and the CLI's output stays undecorated.
- The role table and its measurements are in [design: TUI](../design.md#tui).

## Options considered

- **Estate, mapped onto the TUI's roles (chosen):** one palette for every room.
- **Keep Briarcrypt's own palette:** a second palette to keep in step, which the master guide asks rooms not to have.
- **Only the terminal's colors:** always matches, but gives up the estate's look where the theme is allowed.

## Consequences

- The defaults assume a dark terminal.

## History

- 2026-12-14: decided as ADR-0019; [its last text](https://github.com/vixygrey/briarcrypt/blob/383a9124d410ee2f6280709160b2c52db5c4102c/docs/decisions/0019-tui-estate-palette.md).
- 2026-12-19: moved from ADR-0019 to this topic file (#135).
