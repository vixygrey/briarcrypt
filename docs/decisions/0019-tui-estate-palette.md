# The TUI's default theme uses the Estate palette

Status: Accepted Date: 2026-12-14 Issue: [#105](https://github.com/vixygrey/briarcrypt/issues/105) Requirements: none (no requirement sets TUI colors)

## Context

Briarcrypt's brand guide carried its own terminal palette for the TUI's defaults: background `#211427`, surface `#302038`, text `#F3D9EB`, focus `#D5A2DC`, accent `#F1AFC7`, success `#A7E3CA`, warning `#F4CF96`.
It predates the estate, and the guide said it would stay until a separate decision moved the TUI to Estate.
Every room now shares one palette, set once in the estate's [master guide](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md); its terminal colors are Estate, in Hallow's [`theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json) (Quickening ADR-0003).
Issue #105 asks for the TUI's default theme to use it, which changes the TUI's code, so it needs this record.
The TUI is not built yet (Task group 13), so this sets what it is built with.

Measured on 2026-12-14 with the WCAG 2 contrast formula, on Estate as Hallow's `theme/palette.json` had it at commit `5d5b2d9`:

| Text color | On `bg` `#14060B` | On `panel` `#241018` | On `selection` `#4A1A2C` |
| :--- | ---: | ---: | ---: |
| `fg` `#F6ECE4` | 17.01 | 15.52 | 12.23 |
| `muted` `#D9C3C8` | 11.87 | 10.83 | 8.53 |
| `lilac` `#A99BD8` | 7.89 | 7.20 | 5.67 |
| `rose` `#E85D8F` | 6.03 | 5.50 | 4.33 |
| `red` `#E0445E` | 4.86 | 4.44 | 3.50 |
| `mint` `#8FB573` | 8.51 | 7.76 | 6.12 |
| `peach` `#E3B36A` | 10.30 | 9.40 | 7.40 |

WCAG AA asks for 4.5:1 for normal text.

## Options considered

- **Estate, mapped onto the TUI's roles (chosen):** one palette across every room, maintained in one place.
  Costs this record and a mapping that follows Estate when it changes.
- **Keep Briarcrypt's own terminal palette:** no work now, but a second palette to keep in step, which the master guide asks rooms not to have.
- **No colors at all, only the terminal's:** always matches the user's terminal, but gives up the estate's look where the theme is allowed.

## Decision

The TUI's default colors are Estate's, by role:

| Role | Estate color | Use |
| :--- | :--- | :--- |
| Background | `bg` `#14060B` | Main canvas |
| Surface | `panel` `#241018` | Panels and dialogs |
| Text | `fg` `#F6ECE4` | Body and labels |
| Secondary text | `muted` `#D9C3C8` | Hints and metadata |
| Selection | `selection` `#4A1A2C` behind `fg` | The selected row, always with a visible marker |
| Focus | `lilac` `#A99BD8` | The focused pane's border and cursor, always with a visible marker |
| Accent | `rose` `#E85D8F` | Highlights, and destructive actions with explicit labels |
| Error | `red` `#E0445E` | Errors, on Background only |
| Success | `mint` `#8FB573` | Confirmed success |
| Warning | `peach` `#E3B36A` | Warnings and decisions that need attention |

- The TUI takes the colors from one table in its code, named after these roles, so a change to Estate is one change.
- Color is never the only indication of focus, selection, state, or severity: each also has a marker, a label, or a symbol.
- `red` appears only on Background, where it measures 4.86:1; on Surface or Selection it would fall below 4.5:1.
- The theme follows the estate's [Theme rules](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md#theme-rules): it never changes command names, errors, exit codes, or machine-readable output, and the CLI's output stays undecorated.

## Consequences

The TUI looks like every other room's terminal tools, and Briarcrypt's brand guide no longer keeps a palette of its own.
A change to Estate reaches the TUI only through a change to its color table, made with a new measurement against this record's contrast rules.
The defaults assume a dark terminal; this record doesn't decide how a light terminal or `NO_COLOR` is handled, which the TUI's own task must settle before it ships.

## Verification

When the TUI is built, a test checks its color table against the Decision's table, and review checks that each colored state also has a marker, label, or symbol.
The contrast table above is re-measured whenever the color table changes.
