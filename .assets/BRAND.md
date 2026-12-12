# Briarcrypt brand guide

Briarcrypt is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif, and all of them share one palette, one type system, and one voice.

## Identity

| | |
| --- | --- |
| **Name** | Briarcrypt |
| **Room** | *the crypt* |
| **Glyph** | 🗝️ |
| **Hook** | A thorn-ringed vault for the terminal. |

**Motif.** A stone crypt topped with a cross, with briar vines climbing its walls and a glowing crimson keyhole in the sealed door.

**Why.** Secrets go into the crypt and stay there. The keyhole is the one way in, which matches a single encrypted vault file.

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
- The theme never hides technical facts. Commands, APIs, errors, and machine-readable output stay plain.
- Use briars, thorns, and wards sparingly in artwork, headlines, and introductory prose.
- Name security operations literally: **vault**, **record**, **master password**, **unlock**, **rekey**, and **recovery**. A failed unlock is a failed unlock, not a broken ward.
- State what happened and what the user can safely do next.
- Do not imply that a planned feature is already available.

## Terminal palette

These are the intended defaults for the TUI, not a requirement for the user's terminal theme.
They predate the estate and stay as they are until a separate decision moves the TUI to Estate.
Use the terminal's monospace font and let users keep their own color settings.
Never use color as the only indication of focus, state, or severity.

| Role | Color | Use |
| --- | --- | --- |
| Background | `#211427` | Main canvas |
| Surface | `#302038` | Panels and dialogs |
| Text | `#F3D9EB` | Body and labels |
| Focus | `#D5A2DC` | Selection and keyboard focus, with a visible marker |
| Accent | `#F1AFC7` | Highlights and destructive actions, with explicit labels |
| Success | `#A7E3CA` | Confirmed success |
| Warning | `#F4CF96` | Warnings and decisions that need attention |

Keep machine-readable output free of decoration.
The theme does not change CLI command names, errors, exit codes, or JSON.

## Palette

| Role | Name | Hex |
| --- | --- | --- |
| Sky, top | Nightshade | `#14060B` |
| Sky, bottom | Wine | `#3D0716` |
| Silhouettes and ground | Ink | `#0B0306` |
| Accent: lit windows, rules, glows | Crimson | `#C2185B` |
| Petals and subtitles | Blossom | `#F4B6C2` |
| Titles, moon, candles | Bone | `#F6ECE4` |
| Body and tagline text | Mist | `#D9C3C8` |

The background is always a vertical gradient from Nightshade to Wine.
Crimson is the only saturated color, so keep it to small accents.
Blossom petals drift across every piece in small numbers: five or six, never a flurry.
The full terminal palette, with syntax and status colors, is Estate in [Hallow's `theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json).

## Typography

| Element | Typeface | Style |
| --- | --- | --- |
| Project name | Liberation Serif (fallback: Georgia, serif) | Regular, slight letter-spacing, Bone |
| Room title | Liberation Serif | Italic, wide letter-spacing, Blossom, lowercase |
| Tagline | Liberation Sans (fallback: sans-serif) | Regular, Mist |

A thin Crimson rule separates the room title from the tagline.

## Layout

- Text block on the left, motif on the right, ground band along the bottom in Ink.
- Keep the name and motif clear of the outer 40 px, because social previews get cropped at the edges in some places.
- One motif per project. Don't borrow another room's motif.

## Don't

- Add new colors, gradients, or drop shadows.
- Use emoji inside SVG text, because it can render as an empty box on GitHub. Draw a petal instead.
- Use real logos, characters, or other people's artwork in estate pieces.
- Stretch the masthead to fit a 2:1 slot. Use the social preview instead.
