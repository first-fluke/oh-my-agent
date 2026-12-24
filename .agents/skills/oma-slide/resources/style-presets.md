# Style Presets — oma-slide

> The 12 vendored presets, always available offline. `oma slide style list` and
> `oma slide style get <slug>` read this file, so keep the headings and the bold keys.
> License: [MIT notice](style-presets.LICENSE).

### `ink-press`

**Mood:** Editorial, authoritative, classic
**Scheme:** Light
**When to use:** Journalism, publishing, thought leadership, policy reports, consulting and advisory decks.
**Avoid:** Playful consumer brands, high-tech product demos.

```html
<link href="https://fonts.googleapis.com/css2?family=Playfair+Display:ital,wght@0,700;0,900;1,700&family=DM+Sans:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #f5f0e8; /* Aged Newsprint */
  --color-text: #1a1a1a; /* Press Black */
  --color-muted: #6b6b6b; /* Stone Gray */
  --color-accent: #d4380d; /* Vermilion Red */
  --font-display: 'Playfair Display', Georgia, serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `night-signal`

**Mood:** Institutional, trustworthy, measured
**Scheme:** Dark
**When to use:** Investor decks, board presentations, legal/policy briefs, consulting deliverables, tech talks.
**Avoid:** Playful or consumer-facing content.

```html
<link href="https://fonts.googleapis.com/css2?family=DM+Serif+Display:ital@0;1&family=DM+Sans:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #0d1b2a; /* Deep Navy */
  --color-text: #f2ede4; /* Bone White */
  --color-muted: #9ba8b5; /* Slate Silver */
  --color-accent: #c9a84c; /* Muted Gold */
  --font-display: 'DM Serif Display', Georgia, serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `studio-electric`

**Mood:** High-contrast, design-led, bold
**Scheme:** Dark
**When to use:** Design studios, agency credentials, creative reviews, brand showcases, tech keynotes.
**Avoid:** Warm, friendly, or institutionally conservative contexts.

```html
<link href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;700&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #0a0a0a; /* Studio Black */
  --color-text: #f5e642; /* Electric Yellow */
  --color-muted: #888888; /* Warm Gray */
  --color-accent: #f5e642; /* Electric Yellow */
  --font-display: 'Space Grotesk', system-ui, sans-serif;
  --font-body: 'Space Grotesk', system-ui, sans-serif;
}
```

### `parchment-serif`

**Mood:** Quiet, scholarly, warm
**Scheme:** Light
**When to use:** Research synthesis, white papers, academic presentations, literary and arts decks, wellness.
**Avoid:** Tech demos, urgent business pitches.

```html
<link href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:ital,wght@0,600;0,700;1,600&family=Jost:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #faf6ef; /* Warm Parchment */
  --color-text: #2d2015; /* Ink Brown */
  --color-muted: #806c59; /* Dusty Umber */
  --color-accent: #5a7a5c; /* Sage Green */
  --font-display: 'Cormorant Garamond', Georgia, serif;
  --font-body: 'Jost', system-ui, sans-serif;
}
```

### `cobalt-clean`

**Mood:** Modern professional, trustworthy, calm
**Scheme:** Light
**When to use:** B2B SaaS, consulting, investor and advisory updates, internal reports, product reviews.
**Avoid:** Highly creative or expressive contexts where "professional" reads as limiting.

```html
<link href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:wght@700;800&family=DM+Sans:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #fafaf7; /* Cream Paper */
  --color-text: #1c1c1e; /* Charcoal */
  --color-muted: #6e6e73; /* Neutral Gray */
  --color-accent: #0047ff; /* Electric Cobalt */
  --font-display: 'Bricolage Grotesque', system-ui, sans-serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `forest-quiet`

**Mood:** Organic, warm, considered
**Scheme:** Dark (mixed)
**When to use:** Sustainability, wellness, environmental, nature, organic brands, advisory work.
**Avoid:** Fast-paced tech or consumer brands needing energy and urgency.

```html
<link href="https://fonts.googleapis.com/css2?family=Fraunces:ital,opsz,wght@0,9..144,700;0,9..144,900;1,9..144,700&family=DM+Sans:wght@400&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #1e3a2f; /* Deep Forest Green */
  --color-text: #f2ede3; /* Cream Linen */
  --color-muted: #8aad99; /* Sage Mist */
  --color-accent: #c4622d; /* Rust Clay */
  --font-display: 'Fraunces', Georgia, serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `neobrutalist-block`

**Mood:** Bold, graphic, confident, design-led
**Scheme:** Light
**When to use:** Agency credentials, design-led pitches, indie SaaS, brand redesigns, creative reviews.
**Avoid:** Regulated disclosures, traditional institutional contexts.

```html
<link href="https://fonts.googleapis.com/css2?family=Syne:wght@700;800&family=DM+Sans:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #f0ede8; /* Off-White */
  --color-text: #111111; /* Ink Black */
  --color-muted: #555555; /* Mid Gray */
  --color-accent: #e8f542; /* Pastel Neon Yellow: only as a fill behind Ink Black text */
  --color-accent-alt: #f93a75; /* Hot Pink */
  --font-display: 'Syne', system-ui, sans-serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `warm-monochrome`

**Mood:** Restrained, literary, archival, minimal
**Scheme:** Light
**When to use:** User research synthesis, white papers, longform reports, academic/policy briefs, formal board papers, literary and cultural decks.
**Avoid:** Decks requiring visual personality, color-led storytelling, or brand identity.

```html
<link href="https://fonts.googleapis.com/css2?family=Playfair+Display:wght@700;900&family=Jost:wght@400&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #f7f4ee; /* Ivory Ledger */
  --color-text: #191918; /* Near Black */
  --color-muted: #6f6f6a; /* Gray Stone */
  --color-accent: #191918; /* Near Black: no color */
  --font-display: 'Playfair Display', Georgia, serif;
  --font-body: 'Jost', system-ui, sans-serif;
}
```

### `coral-editorial`

**Mood:** Warm, graphic, magazine-cover
**Scheme:** Dark
**When to use:** Fashion, lifestyle, fitness, F&B, agency credentials, creator portfolios, brand manifestos.
**Avoid:** Quiet or institutional contexts where the coral+dark palette reads as too aggressive.

```html
<link href="https://fonts.googleapis.com/css2?family=Bebas+Neue&family=DM+Sans:wght@400;500&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #141414; /* Near Black */
  --color-text: #f0ebe2; /* Bone Cream */
  --color-muted: #9e9991; /* Warm Gray */
  --color-accent: #e8603a; /* Coral Flame */
  --font-display: 'Bebas Neue', Impact, sans-serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `pastel-pop`

**Mood:** Friendly, approachable, indie, warm
**Scheme:** Light
**When to use:** Creator portfolios, indie product launches, lifestyle and wellness brands, small-business pitches, community decks.
**Avoid:** Formal institutional contexts where warmth reads as a liability.

```html
<link href="https://fonts.googleapis.com/css2?family=Syne:wght@700&family=DM+Sans:wght@400&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #fdebd8; /* Sun Peach */
  --color-text: #2b1d0e; /* Deep Brown */
  --color-muted: #7d6557; /* Warm Taupe */
  --color-accent: #d56550; /* Coral Pink */
  --color-accent-alt: #549276; /* Mint Green */
  --font-display: 'Syne', system-ui, sans-serif;
  --font-body: 'DM Sans', system-ui, sans-serif;
}
```

### `midnight-scholar`

**Mood:** Scholarly, literary, quiet, intellectual
**Scheme:** Dark
**When to use:** Research synthesis, white papers, academic presentations, advisory deliverables, founder reflections, longform reports, literary and cultural decks.
**Avoid:** High-energy, playful, or consumer-focused contexts.

```html
<link href="https://fonts.googleapis.com/css2?family=Cormorant+Garamond:ital,wght@0,700;1,700&family=Jost:wght@400&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #10182b; /* Midnight Navy */
  --color-text: #f0e9d8; /* Warm Ivory */
  --color-muted: #8a95b5; /* Dusty Periwinkle */
  --color-accent: #5ba8a0; /* Dusty Teal */
  --font-display: 'Cormorant Garamond', Georgia, serif;
  --font-body: 'Jost', system-ui, sans-serif;
}
```

### `clean-tech`

**Mood:** Precise, modern, technical, neutral
**Scheme:** Light
**When to use:** Developer talks, SaaS product demos, technical and data reports, engineering team presentations.
**Avoid:** Creative, editorial, or emotionally expressive contexts where "clean" reads as cold.

```html
<link href="https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;500;700&display=swap" rel="stylesheet" />
```

```css
:root {
  --color-bg: #f8f9fc; /* Soft White */
  --color-text: #0f1117; /* Dark Ink */
  --color-muted: #5c6370; /* Cool Gray */
  --color-accent: #2563eb; /* Signal Blue */
  --font-display: 'Space Grotesk', system-ui, sans-serif;
  --font-body: 'Space Grotesk', system-ui, sans-serif;
}
```
