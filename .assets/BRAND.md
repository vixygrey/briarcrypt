# Briarcrypt brand guide

Briarcrypt is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Briarcrypt |
| **Room** | *the strongroom* |
| **Glyph** | 🗝️ |
| **Hook** | A thorn-ringed vault for the terminal. |

**Motif.**
A briar-wrapped iron door, with a glowing leaf-green keyhole.

**Why.**
Secrets go into the strongroom and stay there.
The keyhole is the one way in, which matches a single encrypted vault file.

## Assets

The artwork lives in `.assets/`.

| File | Size | Use |
| --- | --- | --- |
| `briarcrypt-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `briarcrypt-social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `briarcrypt-masthead.svg`, `briarcrypt-social-preview.svg` | Sources | What `frame` draws |

[Gildframe](https://github.com/vixygrey/gildframe) draws them with `gildframe frame --motif briarcrypt`.
Redraw them, from the repository's root, with:

```sh
gildframe frame --motif briarcrypt --name Briarcrypt --room "the strongroom" --tagline "A thorn-ringed vault for the terminal." > .assets/briarcrypt-masthead.svg
gildframe frame --motif briarcrypt --name Briarcrypt --room "the strongroom" --tagline "A thorn-ringed vault for the terminal." --png > .assets/briarcrypt-masthead.png
gildframe frame --size social --motif briarcrypt --name Briarcrypt --room "the strongroom" --tagline "A thorn-ringed vault for the terminal." > .assets/briarcrypt-social-preview.svg
gildframe frame --size social --motif briarcrypt --name Briarcrypt --room "the strongroom" --tagline "A thorn-ringed vault for the terminal." --png > .assets/briarcrypt-social-preview.png
```

Use the PNGs, not the SVGs, in READMEs, because SVG text depends on the viewer's installed fonts.

## Voice

- The GitHub description starts with the glyph, then the hook, then a plain sentence saying what the project is.
- Keep it dry and witty rather than edgy: "unholy by night," not horror.
- The theme never hides technical facts.
  Commands, APIs, errors, and machine-readable output stay plain, as the master guide's [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules) require.
- Use briars, thorns, and wards sparingly in artwork, headlines, and introductory prose.
- Name security operations literally: **vault**, **record**, **master password**, **unlock**, **rekey**, and **recovery**.
  A failed unlock is a failed unlock, not a broken ward.
- State what happened and what the user can safely do next.
- Do not imply that a planned feature is already available.

## Palette, type, and layout

The palette, typography, layout, and what not to do live only in the [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).
Don't copy them here, so they can't drift.
The TUI's default colors are the Estate palette's, by role, as [tui-estate-palette](../docs/decisions/tui-estate-palette.md) sets them.
