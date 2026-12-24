# Fixed-Stage Rules — oma-slide

> What every slide needs, whatever its style: the 1920×1080 stage, layout and density, the
> validator's contract, and the fonts for Korean, Japanese, and Chinese text.

## 1. The 1920×1080 Invariant

All slides are authored at exactly **1920 × 1080 px**; the validator and every export render at
that size. Use fixed `px` values only inside `.slide`: no percentages, `vw/vh`, or other units
that reflow the layout, and no `pt`. A bold template's `design.md` gives sizes in `vw`; 1vw is
19.2px.

## 2. The Stage Around a Slide

`deck-stage.js` scales the whole `.deck-stage` to fit the window and centers it. The background of
`.deck-viewport` (`#000` by default) fills the bars beside it; a theme may change that color. The
letterbox is a known limit: on a small screen the text shrinks with the stage, and browser zoom
distorts it. Do not work around it in the slides; tell the user when it matters.

- The slide file carries only the structure of `generation-protocol.md` §3b. `oma slide preview`
  and `oma slide bundle` merge the files, inline `viewport-base.css` and `deck-stage.js`, and add
  the navigation, the slide counter, and the speaker notes of `meta.json`.
- `deck-stage.js` shows and hides slides with the classes `.active` and `.visible`. **Never**
  toggle a slide with `display`: a layout class can override it and reveal all slides at once.
- A page that embeds the deck in a frame can follow and control it with `postMessage`; the
  messages are described in `deck-stage.js`.

## 3. px-Authoring Conventions

| Element | Convention |
|---|---|
| Slide root | `position: absolute; inset: 0; width: 1920px; height: 1080px;` |
| Safe zones | Left/right margin ≥ 80px; top/bottom margin ≥ 60px |
| Spacing | Spacing, padding, and positions on multiples of 8px |
| Text size | Body 28–36px, heading 64–120px; §4 adjusts both to the density. 18–27px only for captions and labels; the validator fails below 18px |
| Contrast | All text meets WCAG 2.1 AA: 4.5:1, or 3:1 from 24px (bold from 19px) |
| Icon / decorative image | explicit `width`/`height` in px |
| Background gradients | allowed (CSS); rasterized to PNG at PPTX export |
| Clipping / overflow | `overflow: hidden` on `.slide` prevents bleed-out |
| Animations | `transform` + `opacity` only |

### Z-index layers

```
0     background layer   (solid color, image, gradient)
10    atmosphere layer   (subtle overlay, texture)
100   content layer      (text, charts, icons)
200   highlight layer    (callouts, badges)
1000  overlay layer      (modal-style content, reserved)
```

## 4. Layout and Density

- **One idea** per slide: a viewer can state its point in one sentence.
- The largest element is the most important one. 2–3 text sizes per slide, each with a clear role.
- Leave empty space; content does not fill the slide from edge to edge.
- Color, font, and grid are the same on every slide.
- Not every slide is centered and balanced: some use asymmetry, large negative space, or a single
  dominant element.
- No white cards on a gradient, no rows of icons that look copied from a template.

`meta.json.density` decides how much a slide carries. `balanced`, the default, sits in between:

| | `sparse` — a speaker presents it | `dense` — people read it alone |
|---|---|---|
| Headline | One short statement; ≤ 10 words; 64–120px | Clear, self-explanatory; 48–72px |
| Body text | 0–3 lines; 32–48px; no prose paragraphs | Full sentences allowed; 28–36px; ≤ 8 lines |
| Bullets | Avoid; one concept per slide instead | ≤ 6 items of ≤ 20 words |
| Visuals | Large, ≥ 40% of the canvas | Supporting, with captions |
| Slide count | 1 slide per 1–2 minutes of talk | As many as the content requires |
| Speaker notes | Extensive, in `meta.json.speakerNotes` | Optional; the deck stands alone |

A deck may mix both, for example sparse openers and dense data slides: each slide follows its own
column, and `meta.json.density` records the dominant one.

## 5. Validator Contract

`oma slide validate` (puppeteer-core) renders each slide file and:

1. Takes every `.slide` inside `.deck-stage` as a 1920×1080 frame. Without that structure it
   falls back to `<body>` as one frame, so keep the canonical DOM.
2. Runs every check on every frame: `no_overflowing_text`, `no_overlapping_text`, and
   `slide_sized_text` are critical; `remote_asset_ref` is a warning.
3. Reports findings as `{ code, message, slide, selector?, rect? }`.

A text element is any element with its own non-empty text node. The checks cannot be switched
off per slide or per element: text that extends past the frame is reported even when it is
decorative or clipped by an ancestor's `overflow: hidden`. Keep such text inside the frame, or
use an image instead of live text.

`remote_asset_ref` names every `http(s)` reference except the font links of a preset or of §6,
whose hosts are allowed. Move what it names into `./assets/`.

## 6. Fonts for Korean, Japanese, and Chinese Text

Any deck with Korean (한국어), Japanese (日本語), or Chinese (中文) text **must** use the font of
that language as its primary font; the system fonts differ from one computer to the next.
Pretendard Variable is for Korean only: it lacks almost all Chinese characters, so the browser
would mix fonts inside a line.

| Language | Font family | Stylesheet |
|---|---|---|
| Korean | `Pretendard Variable` | `https://cdn.jsdelivr.net/gh/orioncactus/pretendard@v1.3.9/dist/web/variable/pretendardvariable-dynamic-subset.min.css` |
| Japanese | `Pretendard JP Variable` | `https://cdn.jsdelivr.net/gh/orioncactus/pretendard@v1.3.9/dist/web/variable/pretendardvariable-jp-dynamic-subset.min.css` |
| Japanese (alternative) | `Noto Sans JP` | `https://fonts.googleapis.com/css2?family=Noto+Sans+JP:wght@400;500;700&display=swap` |
| Chinese, simplified | `Noto Sans SC` | `https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@400;500;700&display=swap` |
| Chinese, traditional | `Noto Sans TC` | `https://fonts.googleapis.com/css2?family=Noto+Sans+TC:wght@400;500;700&display=swap` |

```html
<!-- In <head>; `lang` on <html> lets the fallback pick the right system font -->
<link rel="stylesheet" href="<stylesheet>" />
<style>
  :root {
    --font-body: "<font family>", system-ui, sans-serif;
    --font-display: "<font family>", sans-serif;
  }
</style>
```

In a deck with Latin text beside it, the display font of the style stays for the Latin headings
when its proportions go with the CJK font, for example a grotesk.
