# Briarcrypt identity

**A thorn-ringed vault for the terminal.** Think botanical engraving: plum ink, lilac briars, a rose keyhole, and a single closed bud. Keep the atmosphere quiet. The artwork can be ornate; the interface cannot.

- `briarcrypt-masthead.svg` is the editable artwork. Render it with `rsvg-convert assets/briarcrypt-masthead.svg -o assets/briarcrypt-social.png` with Noto Serif installed. The 1280 × 640 PNG is shared by the README and GitHub social preview.
- `briarcrypt.svg` is the small mark. Use it where the engraving would lose detail. The GitHub description leads with 🗝️.

## Voice

Use briars, thorns, and wards sparingly in artwork, headlines, and introductory prose. Name security operations literally: **vault**, **record**, **master password**, **unlock**, **rekey**, and **recovery**. A failed unlock is a failed unlock, not a broken ward. State what happened and what the user can safely do next. Do not imply that a planned feature is already available.

## Terminal palette

These are the intended defaults for the TUI, not a requirement for the user's terminal theme. Use the terminal's monospace font and let users keep their own color settings. Never use color as the only indication of focus, state, or severity.

| Role | Color | Use |
| --- | --- | --- |
| Background | `#211427` | Main canvas |
| Surface | `#302038` | Panels and dialogs |
| Text | `#F3D9EB` | Body and labels |
| Focus | `#D5A2DC` | Selection and keyboard focus, with a visible marker |
| Accent | `#F1AFC7` | Highlights and destructive actions, with explicit labels |
| Success | `#A7E3CA` | Confirmed success |
| Warning | `#F4CF96` | Warnings and decisions that need attention |

Keep machine-readable output free of decoration. The theme does not change CLI command names, errors, exit codes, or JSON.
