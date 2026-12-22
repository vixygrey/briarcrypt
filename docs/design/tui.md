---
status: planned
decisions: [tui-estate-palette]
areas: [tui]
---

# TUI

> **Target design, not built:** #13.

An event loop with three screens: unlock, list (with incremental search), and record detail or edit.
Secret values are masked until the user presses a reveal key.
A timer locks the vault after the auto-lock timeout.
A panic hook and a drop guard restore the terminal.
The TUI keeps edits in a draft that survives resize and is committed through `apply` when the user saves.

Its default colors are the Estate palette's, by role, as [tui-estate-palette](../decisions/tui-estate-palette.md) sets them, and color is never the only indication of focus, selection, state, or severity.

## Colors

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

The TUI takes the colors from one table in its code, named after these roles, and a test checks that table against this one.
`red` appears only on Background, where it measures 4.86:1; on Surface or Selection it would fall below 4.5:1.
The defaults assume a dark terminal; how a light terminal or `NO_COLOR` is handled is settled by the TUI's own task before it ships.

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
The table is measured again whenever the color table changes.
