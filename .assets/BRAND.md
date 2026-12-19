# Briarcrypt brand guide

Briarcrypt is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Briarcrypt |
| **Room** | *the crypt* |
| **Glyph** | 🗝️ |
| **Hook** | A thorn-ringed vault for the terminal. |

**Motif.**
A stone crypt topped with a cross, with briar vines climbing its walls and a glowing crimson keyhole in the sealed door.

**Why.**
Secrets go into the crypt and stay there.
The keyhole is the one way in, which matches a single encrypted vault file.

## Assets

The artwork lives in `.assets/`.

| File | Size | Use |
| --- | --- | --- |
| `briarcrypt-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `briarcrypt-social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `briarcrypt-masthead.svg`, `briarcrypt-social-preview.svg` | Sources | Editable artwork |

Render the sources with `rsvg-convert -w 2400 -h 600 .assets/briarcrypt-masthead.svg -o .assets/briarcrypt-masthead.png` and `rsvg-convert -w 1280 -h 640 .assets/briarcrypt-social-preview.svg -o .assets/briarcrypt-social-preview.png`, with Liberation Serif and Liberation Sans installed.
Use the PNGs, not the SVGs, in READMEs: SVG text depends on the viewer's installed fonts.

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
