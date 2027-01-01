/**
 * bundle.ts — oma slide bundle --dir --out [--inline-fonts]
 *
 * Produces a SINGLE self-contained .html (default <dir>/out/deck.html):
 *   - Merges all slide sections (same extraction as viewer.ts).
 *   - Inlines viewport-base.css and deck-stage.js.
 *   - Carries per-slide <style>/<head> styles.
 *   - Embeds speaker notes as <script type="application/json" id="speaker-notes">.
 *   - --inline-fonts: best-effort inline @font-face data URIs (CDN <link> by default).
 *   - If any slide references a local video (./assets/*.mp4 etc.), warns that the
 *     bundle is no longer fully self-contained (videos cannot inline) and keeps
 *     the ./assets/<file> ref.
 *
 * DOM contract mirrors viewer.ts (deck-stage.js canonical structure).
 */

import { writeFileSync } from "node:fs";
import color from "picocolors";
import { isAllowedFontUrl } from "./font-hosts.js";
import { buildDeckHtml, mergeDeck } from "./viewer.js";
import { outputPath } from "./workspace.js";

// ─── Video detection ──────────────────────────────────────────────────────────

const VIDEO_EXTENSIONS = [
  ".mp4",
  ".webm",
  ".ogv",
  ".ogg",
  ".mov",
  ".avi",
  ".mkv",
];

/**
 * Returns true when the HTML string contains a local video asset reference
 * (./assets/something.mp4 etc.) — cannot be inlined into a single file.
 */
export function hasLocalVideoRef(html: string): boolean {
  // Strip ?query / #fragment before the extension check so refs like
  // "./assets/clip.mp4?v=2" still trigger the self-containment warning.
  const pathOf = (url: string): string => url.split(/[?#]/, 1)[0] ?? url;
  const srcRe = /(?:src|href)=["']([^"']+)["']/gi;
  for (const m of html.matchAll(srcRe)) {
    const url = pathOf((m[1] ?? "").toLowerCase());
    if (url.startsWith("http://") || url.startsWith("https://")) continue;
    if (VIDEO_EXTENSIONS.some((ext) => url.endsWith(ext))) return true;
  }
  // Also check CSS url() in style attributes or <style> blocks
  const cssUrlRe = /url\(["']?([^"')]+)["']?\)/gi;
  for (const cm of html.matchAll(cssUrlRe)) {
    const url = pathOf((cm[1] ?? "").toLowerCase());
    if (url.startsWith("http://") || url.startsWith("https://")) continue;
    if (VIDEO_EXTENSIONS.some((ext) => url.endsWith(ext))) return true;
  }
  return false;
}

// ─── Font CDN link extraction ─────────────────────────────────────────────────

/**
 * Font-CDN allowlist for `--inline-fonts` remote fetches — shared with the
 * validate/export request interceptors. See font-hosts.ts for the SSRF
 * rationale. A non-allowlisted link degrades gracefully to a kept `<link>`
 * tag (the same as not passing --inline-fonts).
 */
export { isAllowedFontUrl };

/**
 * Neutralise a `</style>` (or `</style ...>`) sequence inside fetched CSS so it
 * cannot break out of the `<style>` wrapper and inject markup/script into the
 * generated deck.html. Mirrors the inline-script escaping used elsewhere.
 */
export function neutralizeStyleBreakout(css: string): string {
  return css.replace(/<\/(style)/gi, "<\\/$1");
}

/**
 * Extract remote CDN <link rel="stylesheet"> tags (fonts, preconnect etc.)
 * that should be preserved by default (or inlined when --inline-fonts).
 */
export function extractRemoteLinkStylesheets(html: string): string[] {
  const results: string[] = [];
  const linkRe = /<link([^>]*?)>/gi;
  for (const m of html.matchAll(linkRe)) {
    const tag = m[0];
    const hrefMatch = /href=["']([^"']+)["']/i.exec(tag);
    if (!hrefMatch) continue;
    const href = hrefMatch[1];
    if (href === undefined) continue;
    // Only remote links
    if (!href.startsWith("http://") && !href.startsWith("https://")) continue;
    if (!results.includes(tag)) {
      results.push(tag);
    }
  }
  return results;
}

// ─── Main entry ───────────────────────────────────────────────────────────────

export async function runSlideBundle(opts: {
  dir: string;
  out?: string;
  inlineFonts?: boolean;
}): Promise<number> {
  const deck = mergeDeck(opts.dir);
  const outPath = outputPath(deck.dir, opts.out, "deck.html");

  const videoSlides = deck.sources
    .filter(({ html }) => hasLocalVideoRef(html))
    .map(({ file }) => file);
  if (videoSlides.length > 0) {
    console.warn(
      color.yellow(
        `  Warning: ${videoSlides.length} slide(s) reference local video file(s) (${videoSlides.join(", ")}).\n` +
          "  The bundle is no longer fully self-contained — video assets cannot be inlined.\n" +
          "  Keep the ./assets/ directory alongside out/deck.html to preserve video playback.",
      ),
    );
  }

  let fontLinks = extractRemoteLinkStylesheets(
    deck.sources.map(({ html }) => html).join("\n"),
  );
  if (opts.inlineFonts) {
    const { succeeded, failed } = await tryInlineFonts(fontLinks);
    deck.styles.unshift(...succeeded.map((css) => `<style>\n${css}\n</style>`));
    fontLinks = failed;
    if (failed.length > 0) {
      console.warn(
        color.yellow(
          `  Warning: ${failed.length} CDN font link(s) could not be inlined — kept as <link> tags.`,
        ),
      );
    }
  }

  const html = buildDeckHtml({ ...deck, links: [...fontLinks, ...deck.links] });
  writeFileSync(outPath, html, "utf8");

  const sizeKb = Math.round(Buffer.byteLength(html, "utf8") / 1024);
  console.log(color.green(`Bundle written: ${outPath}`));
  console.log(
    color.dim(
      `  Slides: ${deck.slides.length} | Size: ${sizeKb} KB${opts.inlineFonts ? " | --inline-fonts: on" : ""}`,
    ),
  );
  return 0;
}

// ─── Font inlining (best-effort) ──────────────────────────────────────────────

async function tryInlineFonts(
  remoteLinks: string[],
): Promise<{ succeeded: string[]; failed: string[] }> {
  const succeeded: string[] = [];
  const failed: string[] = [];

  for (const linkTag of remoteLinks) {
    const href = /href=["']([^"']+)["']/i.exec(linkTag)?.[1];
    // SSRF guard: only fetch https URLs on an allowlisted public font CDN, and
    // fail closed on any redirect (which could re-target an internal host).
    if (!href || !isAllowedFontUrl(href)) {
      failed.push(linkTag);
      continue;
    }
    try {
      const res = await fetch(href, {
        signal: AbortSignal.timeout(5000),
        redirect: "error",
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      // Reject anything that is not CSS so a non-stylesheet response can't be
      // smuggled into a <style> block.
      const contentType = res.headers.get("content-type") ?? "";
      if (contentType && !contentType.toLowerCase().includes("text/css")) {
        throw new Error(`unexpected content-type "${contentType}"`);
      }
      const css = await res.text();
      // XSS guard: neutralise any </style> breakout before the caller wraps
      // this text in a <style> block.
      succeeded.push(neutralizeStyleBreakout(css));
    } catch {
      failed.push(linkTag);
    }
  }

  return { succeeded, failed };
}
