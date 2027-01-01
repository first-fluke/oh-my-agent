import { readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { stripVTControlCharacters } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  extractPresetSection,
  FALLBACK_PRESET_SLUG,
  getCachedStylePath,
  parsePresetsFromMd,
  runStylesGet,
  runStylesList,
  runStylesPreview,
  VENDORED_PRESET_SLUGS,
} from "./styles.js";

const RESOURCES = join(
  dirname(fileURLToPath(import.meta.url)),
  "..",
  "..",
  "..",
  "..",
  ".agents",
  "skills",
  "oma-slide",
  "resources",
);
const STYLE_PRESETS_MD = readFileSync(
  join(RESOURCES, "style-presets.md"),
  "utf8",
);
const TEMPLATES: Array<{ slug: string; source: string }> = JSON.parse(
  readFileSync(join(RESOURCES, "selection-index.json"), "utf8"),
).templates;

describe("parsePresetsFromMd", () => {
  const md = [
    "# Style Presets",
    "",
    "### `night-signal`",
    "",
    "**Mood**: bold, confident",
    "**Scheme**: dark",
    "",
    "### `paper-ink`",
    "",
    "**Mood**: calm",
    "**Scheme**: light",
    "",
  ].join("\n");

  it("parses every preset heading (including the last, via end-of-string anchor)", () => {
    const presets = parsePresetsFromMd(md);
    expect(presets.map((p) => p.slug)).toEqual(["night-signal", "paper-ink"]);
  });

  it("extracts mood + scheme metadata", () => {
    const presets = parsePresetsFromMd(md);
    expect(presets[0]).toMatchObject({
      slug: "night-signal",
      mood: "bold, confident",
      scheme: "dark",
    });
    // Regression guard: the LAST preset must parse (the old `\Z` regex bug
    // silently dropped or mis-bounded it).
    expect(presets[1]).toMatchObject({ slug: "paper-ink", scheme: "light" });
  });

  it("reads what a choice needs from every preset in the shipped file", () => {
    const unread = parsePresetsFromMd(STYLE_PRESETS_MD).filter(
      ({ mood, scheme, bestFor, avoidFor }) =>
        !mood || !/^(light|dark)/.test(scheme) || !bestFor || !avoidFor,
    );
    expect(unread).toEqual([]);
  });

  it("returns empty array when no preset headings exist", () => {
    expect(parsePresetsFromMd("# nothing here")).toEqual([]);
  });
});

describe("vendored preset fallbacks stay in sync with style-presets.md", () => {
  it("VENDORED_PRESET_SLUGS matches the real preset headings", () => {
    // Regression: the old hardcoded fallback listed 12 slugs (default,
    // dark-pro, …) that never existed in style-presets.md.
    const actual = parsePresetsFromMd(STYLE_PRESETS_MD).map((p) => p.slug);
    expect(actual).toEqual([...VENDORED_PRESET_SLUGS]);
  });

  it("FALLBACK_PRESET_SLUG resolves to a real section", () => {
    // Regression: `styles get` fell back to a nonexistent "default" preset,
    // turning the documented graceful degradation into a hard exit 1.
    expect(VENDORED_PRESET_SLUGS).toContain(FALLBACK_PRESET_SLUG);
    const section = extractPresetSection(
      STYLE_PRESETS_MD,
      FALLBACK_PRESET_SLUG,
    );
    expect(section).not.toBeNull();
    expect(section).toContain(`### \`${FALLBACK_PRESET_SLUG}\``);
  });
});

describe("bold templates", () => {
  it("come from one upstream commit, not from a branch", () => {
    const commits = TEMPLATES.map(({ source }) => source.split("/")[5]);
    expect(new Set(commits).size).toBe(1);
    expect(commits[0]).toMatch(/^[0-9a-f]{40}$/);
  });

  it("are cached per commit", () => {
    const [pinned, moved] = ["a1", "b2"].map((commit) =>
      getCachedStylePath(
        `https://raw.githubusercontent.com/owner/repo/${commit}/x/design.md`,
      ),
    );
    expect(pinned).toMatch(
      /[/\\]\.cache[/\\]oma-slide[/\\]styles[/\\]a1[/\\]x[/\\]design\.md$/,
    );
    expect(moved).not.toBe(pinned);
  });
});

describe("style commands", () => {
  const template = TEMPLATES[0] as (typeof TEMPLATES)[number];
  const sample = new URL("preview.md", template.source).href;
  let printed: string[];

  beforeEach(() => {
    printed = [];
    for (const method of ["log", "warn", "error"] as const) {
      vi.spyOn(console, method).mockImplementation((line = "") => {
        printed.push(stripVTControlCharacters(String(line)));
      });
    }
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    rmSync(getCachedStylePath(sample), { force: true });
  });

  it("list prints one line for each style, with what it suits and what it does not", async () => {
    expect(await runStylesList()).toBe(0);
    const lines = printed.join("\n").split("\n");
    for (const { slug } of [
      ...parsePresetsFromMd(STYLE_PRESETS_MD),
      ...TEMPLATES,
    ]) {
      expect(lines.filter((line) => line.startsWith(`${slug} [`))).toEqual([
        expect.stringMatching(/ \| for: .+ \| not for: .+/),
      ]);
    }
  });

  it("get prints a preset with its colors and fonts, and no other preset", async () => {
    expect(await runStylesGet({ slug: "night-signal" })).toBe(0);
    const output = printed.join("\n");
    expect(output).toContain("--color-bg: #0d1b2a; /* Deep Navy */");
    expect(output).toContain("family=DM+Serif+Display");
    expect(output).toContain("**Avoid:**");
    expect(output.match(/^### /gm)).toHaveLength(1);
  });

  it("get and preview refuse a slug that is no style", async () => {
    expect(await runStylesGet({ slug: "night-.*" })).toBe(4);
    expect(await runStylesPreview("night-.*")).toBe(4);
  });

  it("preview prints a preset with its colors and fonts", async () => {
    expect(await runStylesPreview("night-signal")).toBe(0);
    const output = printed.join("\n");
    expect(output).toContain("#0d1b2a");
    expect(output).toContain("DM Serif Display");
    expect(output).not.toContain("### `studio-electric`");
  });

  it("preview prints a bold template's look from its upstream sample, once fetched from the cache", async () => {
    const fetch = vi.fn(
      async () =>
        new Response(
          "# Card\n\n## Visual Snapshot\n\nPixel art.\n\n## Preview Ingredients\n\n- Palette: void #0A0E27\n\n## Preview Rules\n\n- Do something else.\n",
        ),
    );
    vi.stubGlobal("fetch", fetch);

    expect(await runStylesPreview(template.slug)).toBe(0);
    expect(await runStylesPreview(template.slug)).toBe(0);

    expect(fetch.mock.calls.map(([url]: unknown[]) => url)).toEqual([sample]);
    const output = printed.join("\n");
    expect(output).toContain("Pixel art.");
    expect(output).toContain("- Palette: void #0A0E27");
    expect(output).not.toContain("Do something else.");
  });

  it("preview fails when a bold template's colors are out of reach", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => new Response("", { status: 404 })),
    );
    expect(await runStylesPreview(template.slug)).toBe(1);
    expect(printed.at(-1)).toContain("No colors or fonts");
  });
});
