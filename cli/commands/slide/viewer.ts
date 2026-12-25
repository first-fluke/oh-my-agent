/**
 * viewer.ts — oma slide preview --dir
 *
 * Builds <dir>/viewer.html: a single page that:
 *   1. Extracts the <section class="slide"> elements from each slide-NN.html
 *      (in meta.json.order[]) and merges them into ONE:
 *        <deck-stage>
 *          <div class="deck-viewport">
 *            <div class="deck-stage">[all slides]</div>
 *          </div>
 *        </deck-stage>
 *   2. Inlines viewport-base.css and deck-stage.js from the working dir.
 *   3. Embeds per-slide <style>/<head> styles from each source file.
 *   4. Embeds speaker notes: reads meta.json.speakerNotes and embeds as
 *        <script type="application/json" id="speaker-notes">
 *      which deck-stage.js reads on connectedCallback and shows in an
 *      on-screen notes panel toggled with the `n` key (no separate
 *      presenter window).
 *   5. Keeps ./assets/ refs intact (viewer lives in the same dir).
 *   6. Injects accessible nav controls + slide counter.
 *
 * DOM contract (must match deck-stage.js exactly):
 *   <deck-stage>
 *     <div class="deck-viewport">
 *       <div class="deck-stage">
 *         <section class="slide" id="slide-01">…</section>
 *         <section class="slide" id="slide-02">…</section>
 *       </div>
 *     </div>
 *   </deck-stage>
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import color from "picocolors";
import {
  buildPrintPaginationReset,
  firstSlideId,
  scopeStyleBlocks,
} from "./scope-css.js";
import {
  configuredLanguage,
  declaredLanguage,
  InvalidInputError,
  resolveWorkspace,
} from "./workspace.js";

// ─── HTML extraction helpers ──────────────────────────────────────────────────

/**
 * Extract all <section class="slide"...>…</section> blocks from a slide HTML file.
 * Returns the raw outer HTML of each matching section element.
 *
 * Uses a depth-counting scan for the closing tag: a lazy `[\s\S]*?<\/section>`
 * regex stops at the FIRST `</section>`, truncating any slide that nests
 * sections (e.g. `<section class="slide"><section class="col">…`).
 */
export function extractSlides(html: string): string[] {
  // Match <section> open tags that have class containing "slide"
  // Handles: class="slide", class="slide foo", class="foo slide bar"
  const openRe = /<section\b[^>]*class="[^"]*\bslide\b[^"]*"[^>]*>/gi;
  const out: string[] = [];
  let open = openRe.exec(html);
  while (open !== null) {
    const tokenRe = /<section\b[^>]*>|<\/section\s*>/gi;
    tokenRe.lastIndex = open.index;
    let depth = 0;
    let end = -1;
    let token = tokenRe.exec(html);
    while (token !== null) {
      depth += token[0].startsWith("</") ? -1 : 1;
      if (depth === 0) {
        end = token.index + token[0].length;
        break;
      }
      token = tokenRe.exec(html);
    }
    if (end !== -1) {
      out.push(html.slice(open.index, end));
      openRe.lastIndex = end; // don't re-match nested slide sections
    }
    // end === -1: unbalanced markup — skip this section
    open = openRe.exec(html);
  }
  return out;
}

/**
 * Extract all <style>…</style> blocks from a slide HTML file.
 * Used to carry per-slide styles into the merged viewer.
 */
export function extractStyles(html: string): string[] {
  const styleRe = /<style([^>]*)>([\s\S]*?)<\/style>/gi;
  return [...html.matchAll(styleRe)].map((m) => m[0]);
}

/**
 * Escape content destined for an inline <script>…</script> block.
 *
 * The HTML parser ends a <script> at the first literal `</script` it sees —
 * even inside a JS comment or string. deck-stage.js documents the speaker-notes
 * usage with a literal `</script>` in a JSDoc comment, which silently truncated
 * the inlined controller in viewer.html / the bundle (leaving the deck blank).
 * Replacing `</` with `<\/` is inert in JS (in a string `<\/` === `</`; in a
 * comment it is just text) but stops the parser from closing the tag early.
 */
export function escapeInlineScript(js: string): string {
  return js.replace(/<\/(script)/gi, "<\\/$1");
}

/**
 * Extract <link rel="stylesheet" href="..."> elements from a slide's <head>.
 * Keeps only relative (local) hrefs so we don't re-fetch remote CDN fonts.
 */
export function extractLinkStylesheets(html: string): string[] {
  const results: string[] = [];
  const linkRe = /<link([^>]*?)>/gi;
  for (const m of html.matchAll(linkRe)) {
    const tag = m[0];
    // Must be rel="stylesheet"
    if (!/rel=["']stylesheet["']/i.test(tag)) continue;
    // Extract href
    const hrefMatch = /href=["']([^"']+)["']/i.exec(tag);
    if (!hrefMatch) continue;
    const href = hrefMatch[1];
    // Skip the shared stage assets — we inline those separately
    if (href === "./viewport-base.css" || href === "viewport-base.css") {
      continue;
    }
    results.push(tag);
  }
  return results;
}

// ─── Merge ────────────────────────────────────────────────────────────────────

export interface MergedDeck {
  dir: string;
  title: string;
  /** Language of the first slide file that declares one. */
  language: string;
  viewportCss: string;
  deckStageJs: string;
  slides: string[];
  styles: string[];
  links: string[];
  slideIds: string[];
  /** Raw HTML of each slide file. */
  sources: { file: string; html: string }[];
  speakerNotes: Record<string, string>;
}

function readStageAsset(dir: string, name: string): string {
  const path = join(dir, name);
  if (!existsSync(path)) {
    throw new InvalidInputError(
      `${name} not found in "${dir}". Add it with: oma slide create --output-dir "${dir}" --force`,
    );
  }
  return readFileSync(path, "utf8");
}

/** Read every slide file and collect what one merged document needs. */
export function mergeDeck(workspaceDir: string): MergedDeck {
  const { dir, meta } = resolveWorkspace(workspaceDir);
  const deck: MergedDeck = {
    dir,
    title: meta.title,
    language: "",
    viewportCss: readStageAsset(dir, "viewport-base.css"),
    deckStageJs: readStageAsset(dir, "deck-stage.js"),
    slides: [],
    styles: [],
    links: [],
    slideIds: [],
    sources: [],
    speakerNotes: meta.speakerNotes ?? {},
  };

  for (const file of meta.order) {
    const html = readFileSync(join(dir, file), "utf8");
    deck.sources.push({ file, html });
    const sections = extractSlides(html);
    if (sections.length === 0) {
      console.warn(
        color.yellow(
          `  Warning: no <section class="slide"> found in "${file}" — skipping.`,
        ),
      );
      continue;
    }
    deck.slides.push(...sections);

    // Scope each file's styles to its slide id, so generic selectors (.slide,
    // h1 …) don't bleed across slides in the merged document. Without an id
    // there is nothing to anchor on and the styles stay as they are.
    const styles = extractStyles(html);
    const slideId = firstSlideId(html);
    if (slideId) deck.slideIds.push(slideId);
    deck.styles.push(...(slideId ? scopeStyleBlocks(styles, slideId) : styles));

    for (const link of extractLinkStylesheets(html)) {
      if (!deck.links.includes(link)) deck.links.push(link);
    }
  }

  deck.language =
    deck.sources.map(({ html }) => declaredLanguage(html)).find(Boolean) ??
    configuredLanguage();

  if (deck.slides.length === 0) {
    throw new Error(
      'No <section class="slide"> elements found in any slide file. Check that slides follow the canonical DOM contract.',
    );
  }
  return deck;
}

export async function runSlideViewer(opts: { dir: string }): Promise<number> {
  const deck = mergeDeck(opts.dir);
  const outPath = join(deck.dir, "viewer.html");
  writeFileSync(
    outPath,
    buildDeckHtml({ ...deck, title: `${deck.title} — oma-slide viewer` }),
    "utf8",
  );

  console.log(color.green(`Viewer built: ${outPath}`));
  console.log(
    color.dim(
      `  Slides merged: ${deck.slides.length} (from ${deck.sources.length} file(s))`,
    ),
  );
  console.log(color.dim(`  Open in browser: file://${outPath}`));

  return 0;
}

// ─── HTML builder ─────────────────────────────────────────────────────────────

/** Render the merged deck as one HTML document. */
export function buildDeckHtml(deck: MergedDeck): string {
  return `<!DOCTYPE html>
<html lang="${deck.language}">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>${escapeHtml(deck.title)}</title>
  ${deck.links.join("\n  ")}
  <style>
${deck.viewportCss}
  </style>
  ${deck.styles.join("\n  ")}
  <style>
    /* ── Deck chrome ── */
    body {
      margin: 0;
      padding: 0;
      background: #000;
      overflow: hidden;
      font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }

    @media print {
      body {
        background: transparent;
        overflow: visible;
      }
    }
  </style>
  ${buildPrintPaginationReset(deck.slideIds)}
</head>
<body>
  <deck-stage>
    <div class="deck-viewport">
      <div class="deck-stage">
    ${deck.slides.join("\n    ")}
      </div>
    </div>
  </deck-stage>

  <!-- Nav controls (deck-stage.js wires these up via .deck-nav / .deck-counter) -->
  <nav class="deck-nav" aria-label="Slide navigation">
    <button id="btn-prev" aria-label="Previous slide" onclick="document.querySelector('deck-stage')?.prev()">&#8592;</button>
    <span class="deck-counter" role="status" aria-live="polite">1 / ${deck.slides.length}</span>
    <button id="btn-next" aria-label="Next slide" onclick="document.querySelector('deck-stage')?.next()">&#8594;</button>
  </nav>

  <!-- Speaker notes (read by deck-stage.js parseSpeakerNotes()) -->
  <script type="application/json" id="speaker-notes">
${escapeInlineScript(JSON.stringify(deck.speakerNotes))}
  </script>

  <script>
${escapeInlineScript(deck.deckStageJs)}
  </script>
</body>
</html>`;
}

// ─── HTML escape utility ──────────────────────────────────────────────────────

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}
