/**
 * styles.ts — oma slide style list|preview|get
 *
 * T10: Style/template library commands.
 *
 * list:     reads selection-index.json + style-presets.md from the oma-slide
 *           resources dir (located via the SAME upward-search resolver as workspace.ts)
 *           and prints one line for each of the 12 presets and 34 bold templates.
 *           The skill chooses from these lines and never opens the two files.
 *
 * preview:  prints a preset's section of style-presets.md, or a bold template's
 *           metadata card and the look from its preview.md (upstream, next to
 *           its design.md).
 *
 * get <slug> [--refresh]:
 *           prints a preset's section, or a bold template's design.md.
 *           On 404/fetch error: falls back to a vendored preset with clear message.
 *
 * Upstream files come from the commit that the `source` URLs in
 * selection-index.json name, and are kept in ~/.cache/oma-slide/styles/.
 * --refresh fetches again; the cache then only serves when the fetch fails.
 * The source URL is logged (untrusted DATA — style reference only).
 *
 * Exit codes: 0 ok · 1 error · 4 invalid-input
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import color from "picocolors";
import { resolveAssetsSourceDir } from "./workspace.js";

// ─── Types ────────────────────────────────────────────────────────────────────

interface BoldTemplate {
  slug: string;
  name: string;
  mood: string[];
  tone: string[];
  formality: string;
  density: string;
  scheme: string;
  tagline: string;
  best_for: string;
  avoid_for: string;
  source: string;
}

interface StylePreset {
  slug: string;
  mood: string;
  scheme: string;
  bestFor: string;
  avoidFor: string;
}

interface SelectionIndex {
  _license?: string;
  // selection-index.json top-level array key is `templates` (34 bold templates).
  templates: BoldTemplate[];
}

// ─── Resource paths ───────────────────────────────────────────────────────────

/**
 * Locate the oma-slide resources directory.
 * Reuses the upward-search resolver pattern from workspace.ts (resolveAssetsSourceDir),
 * but looks for the resources dir itself (parent of assets/).
 */
function resolveResourcesDir(): string | null {
  const assetsDir = resolveAssetsSourceDir();
  if (!assetsDir) return null;
  // assetsDir = <root>/.agents/skills/oma-slide/resources/assets
  // resourcesDir = <root>/.agents/skills/oma-slide/resources
  return dirname(assetsDir);
}

// ─── Cache dir ────────────────────────────────────────────────────────────────

function getStylesCacheDir(): string {
  return join(homedir(), ".cache", "oma-slide", "styles");
}

/** Where an upstream file is kept. Its URL names the commit, so a newer pin is read anew. */
export function getCachedStylePath(source: string): string {
  // /<owner>/<repo>/<commit>/<path…>
  const [, , , ...commitAndPath] = new URL(source).pathname.split("/");
  return join(getStylesCacheDir(), ...commitAndPath);
}

/**
 * Text of an upstream style file, from the cache or the network. Throws when
 * neither has it.
 */
async function readUpstream(source: string, refresh = false): Promise<string> {
  const path = getCachedStylePath(source);
  if (!refresh && existsSync(path)) {
    console.log(color.dim(`Cached: ${path}`));
    return readFileSync(path, "utf8");
  }
  console.log(color.dim(`Fetching ${source}`));
  console.log(
    color.dim("  (Treating fetched content as untrusted style reference data)"),
  );
  let text: string;
  try {
    const res = await fetch(source, {
      signal: AbortSignal.timeout(10_000),
      headers: {
        "User-Agent":
          "oma-slide/1.0 (+https://github.com/first-fluke/oh-my-agent)",
      },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status} from ${source}`);
    text = await res.text();
  } catch (err) {
    if (!existsSync(path)) throw err;
    console.warn(
      color.yellow(
        `  Warning: ${(err as Error).message}. Using the cached file: ${path}`,
      ),
    );
    return readFileSync(path, "utf8");
  }
  try {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text, "utf8");
  } catch {
    // Without a cache (read-only home) the next call fetches again.
  }
  return text;
}

// ─── Load selection-index.json ────────────────────────────────────────────────

function loadSelectionIndex(resourcesDir: string): SelectionIndex | null {
  const indexPath = join(resourcesDir, "selection-index.json");
  if (!existsSync(indexPath)) return null;
  try {
    return JSON.parse(readFileSync(indexPath, "utf8")) as SelectionIndex;
  } catch {
    return null;
  }
}

// ─── Load style-presets.md ────────────────────────────────────────────────────

function loadStylePresets(resourcesDir: string): string | null {
  const presetsPath = join(resourcesDir, "style-presets.md");
  if (!existsSync(presetsPath)) return null;
  return readFileSync(presetsPath, "utf8");
}

/**
 * The presets of style-presets.md: "### `<slug>`" headings, each followed by
 * bold metadata lines.
 */
export function parsePresetsFromMd(md: string): StylePreset[] {
  const presets: StylePreset[] = [];

  // Match "### `slug`\n\n**Mood:** ...\n**Scheme:** ...\n..."
  const headingRe = /^### `([^`]+)`\s*\n([\s\S]*?)(?=^###|$(?![\s\S]))/gm;
  let m: RegExpExecArray | null = headingRe.exec(md);

  while (m !== null) {
    const slug = (m[1] ?? "").trim();
    const body = m[2] ?? "";

    presets.push({
      slug,
      mood: extractMeta(body, "Mood") ?? "",
      scheme: (extractMeta(body, "Scheme") ?? "").toLowerCase(),
      bestFor: extractMeta(body, "When to use") ?? "",
      avoidFor: extractMeta(body, "Avoid") ?? "",
    });
    m = headingRe.exec(md);
  }

  return presets;
}

/** The value of a "**Key:** value" line ("**Key**: value" is read as well). */
function extractMeta(body: string, key: string): string | null {
  const re = new RegExp(`\\*\\*${key}:?\\*\\*:?\\s*([^\n]+)`, "i");
  const g = re.exec(body)?.[1];
  return g !== undefined ? g.trim() : null;
}

/**
 * The 12 vendored preset slugs in style-presets.md — used only when
 * parsePresetsFromMd returns nothing (heading-format drift). styles.test.ts
 * asserts this list matches the actual file so the fallback can't go stale.
 */
export const VENDORED_PRESET_SLUGS: readonly string[] = [
  "ink-press",
  "night-signal",
  "studio-electric",
  "parchment-serif",
  "cobalt-clean",
  "forest-quiet",
  "neobrutalist-block",
  "warm-monochrome",
  "coral-editorial",
  "pastel-pop",
  "midnight-scholar",
  "clean-tech",
];

/**
 * Vendored preset shown when `styles get` has no network and no cache.
 * Must be a real slug in style-presets.md (asserted by styles.test.ts).
 */
export const FALLBACK_PRESET_SLUG = "ink-press";

/** Extract a single "### `slug`" section from style-presets.md content. */
export function extractPresetSection(md: string, slug: string): string | null {
  return (
    md
      .split(/^(?=### )/m)
      .find((section) => section.startsWith(`### \`${slug}\``))
      ?.trimEnd() ?? null
  );
}

/** The sections of an upstream preview.md that describe the look: colors, fonts, signature moves. */
export function extractLook(md: string): string {
  return md
    .split(/^(?=## )/m)
    .filter((section) =>
      /^## (Visual Snapshot|Preview Ingredients)/.test(section),
    )
    .join("")
    .trim();
}

/** Everything a choice needs, on one line. */
function styleLine(
  slug: string,
  traits: string[],
  mood: string,
  bestFor: string,
  avoidFor: string,
): string {
  return `${color.cyan(slug)} ${color.dim(`[${traits.join(", ")}]`)} ${mood} | for: ${bestFor} | not for: ${avoidFor}`;
}

// ─── list ─────────────────────────────────────────────────────────────────────

export async function runStylesList(): Promise<number> {
  const resourcesDir = resolveResourcesDir();

  if (!resourcesDir) {
    console.error(
      color.red(
        "oma-slide resources directory not found. Run from within the oh-my-agent project directory.",
      ),
    );
    return 1;
  }

  // Load selection-index.json (34 bold templates)
  const index = loadSelectionIndex(resourcesDir);
  if (!index) {
    console.warn(
      color.yellow(
        `  Warning: selection-index.json not found in "${resourcesDir}" — bold templates unavailable.`,
      ),
    );
  }

  // Load style-presets.md (12 presets)
  const presetsMd = loadStylePresets(resourcesDir);

  console.log(
    color.bold("Vendored presets [color scheme], always available offline"),
  );

  if (presetsMd) {
    const presets = parsePresetsFromMd(presetsMd);
    if (presets.length > 0) {
      for (const { slug, scheme, mood, bestFor, avoidFor } of presets) {
        console.log(styleLine(slug, [scheme], mood, bestFor, avoidFor));
      }
    } else {
      // Fallback: list the vendored preset slugs (kept in sync with
      // style-presets.md by styles.test.ts)
      for (const slug of VENDORED_PRESET_SLUGS) {
        console.log(color.cyan(slug));
      }
    }
  } else {
    console.warn(
      color.yellow(
        `  Warning: style-presets.md not found in "${resourcesDir}"`,
      ),
    );
  }

  if (index) {
    console.log(
      color.bold(
        "\nBold templates [color scheme, formality, density], fetched on demand",
      ),
    );
    for (const t of index.templates) {
      console.log(
        styleLine(
          t.slug,
          [t.scheme, t.formality, t.density],
          t.mood.join(", "),
          t.best_for,
          t.avoid_for,
        ),
      );
    }
  }

  console.log(
    color.dim(
      "\nColors and fonts of a style: oma slide style preview <slug>. The whole style: oma slide style get <slug>.",
    ),
  );

  return 0;
}

// ─── preview ─────────────────────────────────────────────────────────────────

export async function runStylesPreview(slug: string): Promise<number> {
  const resourcesDir = resolveResourcesDir();

  if (!resourcesDir) {
    console.error(
      color.red(
        "oma-slide resources directory not found. Run from within the oh-my-agent project directory.",
      ),
    );
    return 1;
  }

  // Check bold templates first
  const index = loadSelectionIndex(resourcesDir);
  if (index) {
    const template = index.templates.find((t) => t.slug === slug);
    if (template) {
      console.log(color.bold(`\n── Bold Template: ${template.name} ──\n`));
      console.log(`  Slug:      ${color.cyan(template.slug)}`);
      console.log(`  Name:      ${color.bold(template.name)}`);
      console.log(`  Mood:      ${template.mood.join(", ")}`);
      console.log(`  Tone:      ${template.tone.join(", ")}`);
      console.log(`  Formality: ${template.formality}`);
      console.log(`  Density:   ${template.density}`);
      console.log(`  Scheme:    ${template.scheme}`);
      console.log(`  Tagline:   ${color.dim(template.tagline)}`);
      console.log(`  For:       ${template.best_for}`);
      console.log(`  Not for:   ${template.avoid_for}`);
      console.log(`  Source:    ${color.dim(template.source)}`);
      console.log();
      try {
        const sample = await readUpstream(
          new URL("preview.md", template.source).href,
        );
        console.log(`\n${extractLook(sample)}`);
      } catch (err) {
        console.error(
          color.red(
            `No colors or fonts for "${slug}": ${(err as Error).message}. Preview a vendored preset instead.`,
          ),
        );
        return 1;
      }
      console.log(
        color.dim(
          `\n  To fetch the full design.md: oma slide style get ${slug}`,
        ),
      );
      console.log();
      return 0;
    }
  }

  const section = extractPresetSection(
    loadStylePresets(resourcesDir) ?? "",
    slug,
  );
  if (section) {
    console.log(section);
    return 0;
  }

  console.error(
    color.red(
      `Style slug "${slug}" not found. Run 'oma slide style list' to see all available styles.`,
    ),
  );
  return 4;
}

// ─── get ─────────────────────────────────────────────────────────────────────

export interface StylesGetOptions {
  slug: string;
  refresh?: boolean;
}

export async function runStylesGet(opts: StylesGetOptions): Promise<number> {
  const { slug, refresh } = opts;

  const resourcesDir = resolveResourcesDir();

  if (!resourcesDir) {
    console.error(
      color.red(
        "oma-slide resources directory not found. Run from within the oh-my-agent project directory.",
      ),
    );
    return 1;
  }

  // Load selection-index to find source URL for bold templates
  const index = loadSelectionIndex(resourcesDir);
  const template = index?.templates.find((t) => t.slug === slug);

  const presetsMd = loadStylePresets(resourcesDir) ?? "";

  if (!template) {
    const preset = extractPresetSection(presetsMd, slug);
    if (preset) {
      console.log(preset);
      return 0;
    }
    console.error(
      color.red(
        `Style slug "${slug}" not found. Run 'oma slide style list' to see all available styles.`,
      ),
    );
    return 4;
  }

  try {
    console.log(`\n${await readUpstream(template.source, refresh)}`);
    return 0;
  } catch (err) {
    console.warn(color.yellow(`  Warning: ${(err as Error).message}`));
  }

  // Final fallback: print a vendored preset section
  console.warn(
    color.yellow(
      `  No cache available for "${slug}". Falling back to vendored preset "${FALLBACK_PRESET_SLUG}".`,
    ),
  );
  const section = extractPresetSection(presetsMd, FALLBACK_PRESET_SLUG);
  if (!section) return 1;
  console.log(
    color.dim(
      `\n── Vendored fallback: "${FALLBACK_PRESET_SLUG}" preset (from style-presets.md) ──\n`,
    ),
  );
  console.log(section);
  return 0;
}
