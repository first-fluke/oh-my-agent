// VisualProvider:generate — oma-image stills (design 013 §5).
//
// Key-optional, two-branch contract (oma-backend core rule 11):
//   real     : spawn `oma image generate "<prompt>" --size <16-multiple>
//              --output json --output-dir <runDir>/visuals`, parse the JSON
//              manifest, localize the produced file.
//   fallback : deterministic placeholder asset.
//
// Boundary-safe: invokes the image slice via its CLI surface, never imports it
// (apps/cli/ARCHITECTURE.md). Availability is gated on oma-image having a healthy
// vendor; in mock mode we always take the deterministic placeholder branch.
//
// A picture costs money or a part of a plan, so one that an earlier run of the
// same output folder made for the same request is copied instead (--force
// makes it again). `visuals/pictures.json` of each run lists its requests.
import { existsSync } from "node:fs";
import { mkdir, readdir, readFile, stat, writeFile } from "node:fs/promises";
import path from "node:path";
import {
  readRootOmaConfig,
  skillSectionFrom,
} from "../../../platform/agent-config/skill-sections.js";
import { sha256Hex } from "../../../utils/hash.js";
import { isPathWithin } from "../../../utils/run-dir.js";
import { isRecord } from "../../../utils/type-guards.js";
import { resolveOmaInvocation, runCapture } from "../internal/exec.js";
import { isMockMode } from "../internal/mock.js";
import { checkOmaImage } from "../internal/readiness.js";
import {
  omaImageGenerateArgs,
  omaImagePlanArgs,
} from "../internal/sibling-cli.js";
import type {
  Availability,
  CostEstimate,
  VisualOpts,
  VisualProvider,
  VisualRequest,
} from "../providers.js";
import {
  type Scene,
  snapAspectToImageSize,
  type VisualAsset,
} from "../types.js";
import { ingestVisual, writePlaceholder } from "./visual-shared.js";

const PICTURES_FILE = "pictures.json";

interface Picture {
  sceneId: string;
  /** Hash of what was asked for, see pictureKey(). */
  key: string;
  /** Path relative to the run directory. */
  file: string;
}

/** The pictures of one run that were made (or in a dry run, would be). */
interface Tally {
  made: number;
  kept: number;
  /** Price of the made ones; undefined while no price was read. */
  usd?: number;
}

export class OmaImageVisualProvider implements VisualProvider {
  readonly id = "oma-image";
  readonly kind = "still" as const;
  private readonly prices = new Map<string, Promise<number | undefined>>();
  private readonly tallies = new Map<string, Tally>();

  async available(): Promise<Availability> {
    // The placeholder fallback is always available, so this provider never
    // hard-fails the visual chain; produce() decides real-vs-fallback.
    return { ok: true };
  }

  async estimateCost(input?: unknown): Promise<CostEstimate> {
    const { scene, opts } = (input ?? {}) as Partial<VisualRequest>;
    if (!scene || !opts || isMockMode()) {
      return { usd: 0, basis: "no picture is made" };
    }
    if (await findKeptPicture(scene, opts)) {
      if (opts.dryRun) this.tally(opts.runDir).kept += 1;
      return { usd: 0, basis: "kept from an earlier run" };
    }
    const usd = await this.price(scene, opts);
    if (opts.dryRun && usd !== undefined) this.count(opts.runDir, usd);
    return usd
      ? { usd, basis: "price of a picture by image.cost_guardrail" }
      : {
          usd: 0,
          basis: usd === 0 ? "uses your plan" : "no image vendor is ready",
        };
  }

  /** What to tell the user about the pictures of a run. */
  notes(runDir: string, dryRun?: boolean): string[] {
    const { made, kept, usd } = this.tally(runDir);
    const notes: string[] = [];
    if (kept > 0) {
      notes.push(
        `pictures: ${kept} ${dryRun ? "to keep" : "kept"} from an earlier run (same prompt, size, vendor and model); --force makes them again`,
      );
    }
    if (made > 0 && usd !== undefined) {
      notes.push(
        `pictures: ${made} ${dryRun ? "to make" : "made"}, ${usd > 0 ? `about ${usd.toFixed(2)} USD by image.cost_guardrail` : "on your plan"}`,
      );
    }
    return notes;
  }

  async produce(scene: Scene, opts: VisualOpts): Promise<VisualAsset> {
    // dry-run / mock plan the run without probing or generating real assets.
    if (isMockMode() || opts.dryRun) {
      return writePlaceholder(scene, opts, this.id);
    }
    const kept = await findKeptPicture(scene, opts);
    let source = kept;
    if (!source) {
      const health = await checkOmaImage();
      if (!health.ok) {
        return writePlaceholder(scene, opts, this.id);
      }
      source = await this.runOmaImage(scene, opts);
    }
    if (!source) {
      return writePlaceholder(scene, opts, this.id);
    }
    const asset = await ingestVisual(
      scene,
      opts.runDir,
      source,
      "image",
      this.id,
    );
    await recordPicture(opts.runDir, {
      sceneId: scene.id,
      key: pictureKey(scene, opts),
      file: asset.path,
    });
    if (kept) this.tally(opts.runDir).kept += 1;
    else this.count(opts.runDir, await this.price(scene, opts));
    return asset;
  }

  private tally(runDir: string): Tally {
    const tally = this.tallies.get(runDir) ?? { made: 0, kept: 0 };
    this.tallies.set(runDir, tally);
    return tally;
  }

  private count(runDir: string, usd: number | undefined): void {
    const tally = this.tally(runDir);
    tally.made += 1;
    if (usd !== undefined) tally.usd = (tally.usd ?? 0) + usd;
  }

  /**
   * What `oma image generate` counts for one call, asked once per size. It
   * knows the vendor that would run and the prices of `image.cost_guardrail`.
   */
  private price(scene: Scene, opts: VisualOpts): Promise<number | undefined> {
    const size = snapAspectToImageSize(opts.aspect);
    const id = `${size.width}x${size.height}`;
    let price = this.prices.get(id);
    if (!price) {
      price = readPlanPrice(
        omaImagePlanArgs(promptOf(scene), size, visualsDir(opts.runDir)),
      );
      this.prices.set(id, price);
    }
    return price;
  }

  /** Spawn oma-image and return the produced file path, or null on any miss. */
  private async runOmaImage(
    scene: Scene,
    opts: VisualOpts,
  ): Promise<string | null> {
    const { bin, prefixArgs } = resolveOmaInvocation();
    const res = await runCapture(
      bin,
      [
        ...prefixArgs,
        ...omaImageGenerateArgs(
          promptOf(scene),
          snapAspectToImageSize(opts.aspect),
          visualsDir(opts.runDir),
        ),
      ],
      { timeoutMs: opts.timeoutMs },
    );
    if (!res.stdout.trim()) return null;
    return extractFirstFile(res.stdout);
  }
}

function promptOf(scene: Scene): string {
  return scene.visual.prompt || scene.onScreenText.join(" ") || scene.id;
}

function visualsDir(runDir: string): string {
  return path.join(runDir, "visuals");
}

/**
 * Prompt, size, and the vendor, models and quality of the `image:` section of
 * oma-config, which `oma image generate` reads too.
 */
function pictureKey(scene: Scene, opts: VisualOpts): string {
  const image =
    skillSectionFrom(readRootOmaConfig(process.cwd()), "image") ?? {};
  const models = Object.entries(isRecord(image.vendors) ? image.vendors : {})
    .flatMap(([name, vendor]) =>
      isRecord(vendor) && vendor.model ? [`${name}:${vendor.model}`] : [],
    )
    .sort();
  return sha256Hex(
    JSON.stringify({
      prompt: promptOf(scene),
      size: snapAspectToImageSize(opts.aspect),
      vendor:
        process.env.OMA_IMAGE_DEFAULT_VENDOR ?? image.default_vendor ?? "auto",
      quality: image.default_quality ?? "auto",
      models,
    }),
  );
}

async function readPictures(runDir: string): Promise<Picture[]> {
  try {
    const parsed: unknown = JSON.parse(
      await readFile(path.join(visualsDir(runDir), PICTURES_FILE), "utf8"),
    );
    return Array.isArray(parsed) ? (parsed as Picture[]) : [];
  } catch {
    return [];
  }
}

async function recordPicture(runDir: string, picture: Picture): Promise<void> {
  const pictures = await readPictures(runDir);
  await mkdir(visualsDir(runDir), { recursive: true });
  await writeFile(
    path.join(visualsDir(runDir), PICTURES_FILE),
    `${JSON.stringify([...pictures, picture], null, 2)}\n`,
    "utf8",
  );
}

/**
 * The file that the latest other run beside this one made for the same
 * request, of the same scene when it has several.
 */
async function findKeptPicture(
  scene: Scene,
  opts: VisualOpts,
): Promise<string | null> {
  if (opts.force) return null;
  const base = path.dirname(opts.runDir);
  const entries = await readdir(base, { withFileTypes: true }).catch(() => []);
  const runs = await Promise.all(
    entries
      .filter((e) => e.isDirectory() && e.name !== path.basename(opts.runDir))
      .map(async (e) => {
        const dir = path.join(base, e.name);
        const list = path.join(visualsDir(dir), PICTURES_FILE);
        const at = await stat(list).then(
          (s) => s.mtimeMs,
          () => undefined,
        );
        return at === undefined ? [] : [{ dir, at }];
      }),
  );
  const key = pictureKey(scene, opts);
  for (const { dir } of runs.flat().sort((a, b) => b.at - a.at)) {
    const same = (await readPictures(dir)).filter((p) => p.key === key);
    const picture = same.find((p) => p.sceneId === scene.id) ?? same[0];
    if (!picture) continue;
    const file = path.resolve(dir, picture.file);
    if (isPathWithin(file, visualsDir(dir)) && existsSync(file)) return file;
  }
  return null;
}

/** `costEstimate` of the plan that `oma image generate --dry-run` prints. */
async function readPlanPrice(args: string[]): Promise<number | undefined> {
  const { bin, prefixArgs } = resolveOmaInvocation();
  const res = await runCapture(bin, [...prefixArgs, ...args], {
    timeoutMs: 30_000,
  });
  if (res.code !== 0) return undefined;
  try {
    const plan = JSON.parse(res.stdout.slice(res.stdout.indexOf("{"))) as {
      costEstimate?: unknown;
    };
    return typeof plan.costEstimate === "number"
      ? plan.costEstimate
      : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Parse `oma image generate --output json` output and return the first produced
 * file. The CLI prints `{ exitCode, manifestPath, runs: [{ files: [...] }] }`;
 * we read either an inline `files` array or fall back to the manifest's runs.
 */
export async function extractFirstFile(stdout: string): Promise<string | null> {
  let parsed: {
    runs?: Array<{ files?: string[]; status?: string }>;
    manifestPath?: string;
  };
  try {
    parsed = JSON.parse(lastJsonLine(stdout));
  } catch {
    return null;
  }
  const inline = parsed.runs
    ?.filter((run) => run.status === "ok" || run.status === undefined)
    .flatMap((run) => run.files ?? [])[0];
  if (inline) return inline;
  if (parsed.manifestPath) {
    try {
      const manifest = JSON.parse(
        await readFile(parsed.manifestPath, "utf8"),
      ) as {
        runs?: Array<{ files?: string[]; status?: string }>;
      };
      return (
        manifest.runs
          ?.filter((run) => run.status === "ok")
          .flatMap((run) => run.files ?? [])[0] ?? null
      );
    } catch {
      return null;
    }
  }
  return null;
}

function lastJsonLine(stdout: string): string {
  const lines = stdout
    .trim()
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i -= 1) {
    const line = lines[i];
    if (line && (line.startsWith("{") || line.startsWith("["))) return line;
  }
  return stdout.trim();
}
