# Design Doctrine — oma-slide

> Colors and typefaces for a deck that has no preset, no bold template, and no style of its own.
> A chosen style decides both already. What every slide needs, whatever its style, is in
> `fixed-stage.md`.

## 1. Commit to a Look

Most AI-generated presentations are recognizable at once: Inter or Roboto at arbitrary sizes and
purple-to-blue gradients. Make a **committed aesthetic choice** and follow it through:

- A **distinctive typographic voice**: the display typeface is unmistakably itself at every size.
- A **committed palette**: 2–4 colors, each with a name, a role, and a reason.
- An **atmospheric intention**: the deck feels like something, and the first and the last slide
  come from the same world. Give the background a solid color, a gradient with a direction and a
  purpose, a subtle texture, or a photograph.

The test: could this slide have come from a specific studio, designer, or publication?

## 2. Typography

### Forbidden as display typeface

Inter, Roboto, Arial, Helvetica, Open Sans, and Lato are the defaults of frameworks, offices, and
templates, and have no character at display sizes. They are acceptable as body or fallback font.

### Distinctive Latin display typefaces

Examples, all on Google Fonts; use judgment. Choose a face because it serves the mood of the deck,
not because it is available.

| Typeface | Character | Good for |
|---|---|---|
| Playfair Display | Classical serif elegance | Editorial, advisory, literary |
| Cormorant Garamond | Literary high-contrast serif | Scholarly, quiet luxury |
| Fraunces | Optical-size serif with personality | Warm editorial, brand work |
| Bricolage Grotesque | Variable grotesk with rhythm | Contemporary, design-led |
| Bebas Neue | Condensed caps impact | Bold poster, headlines-only |
| Shrikhand | Bold decorative display | Loud editorial, manifesto |
| Space Grotesk | Technical yet warm | Tech, SaaS with voice |
| Syne | Geometric with irregular flow | Indie, experimental |
| Alfa Slab One | Slab-serif punch | Activist, campaign energy |
| DM Serif Display | Transitional, refined | Professional with warmth |

### Loading

Load the fonts with `<link rel="preconnect">` and `<link rel="stylesheet">` in the `<head>`, and
choose them before you write the slides: the validator measures with the loaded fonts, so a later
change moves every line break.

## 3. Color

### Patterns to avoid

| Pattern | Why it fails |
|---|---|
| Purple-to-blue linear gradient background | The single most common AI-generated visual cliché |
| Gradient orbs/blobs floating on white | Overused in SaaS landing-page design, reads as template |
| Full-rainbow accent colors | Signals no palette decision was made |
| Pure `#ffffff` background with no atmospheric treatment | No sense of material or surface |
| Bright neon on black + one more neon (no restraint) | Every cyberpunk AI deck |

### Roles

```
background   — the canvas; sets material and atmosphere
text-primary — main readable content
text-muted   — supporting text, captions
accent       — one primary accent; the deck's signature color
accent-alt   — optional secondary accent; only if the design concept requires it
```

Name colors for what they are, `"Ink Navy (#1a2332)"`, not `"dark blue"`. Check both text colors on
the background with a contrast checker (`fixed-stage.md` §3) before you settle the palette. If a
direction cannot meet the ratio, change the palette.
