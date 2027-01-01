/**
 * export/png.ts — oma slide export png --dir --out-dir [--resolution 720p|1080p|1440p|2160p|4k]
 *
 * Exports each slide as a PNG via puppeteer-core screenshot.
 * - Resolution is achieved natively via the viewport `deviceScaleFactor`
 *   (the browser re-rasterizes text/vectors at the target DPI — crisper than
 *   a post-hoc bitmap resize, and zero extra dependencies).
 * - For slides containing local video, exports a poster frame
 *   (first frame / current frame) rather than the video element.
 *
 * Resolution presets (viewport CSS px × deviceScaleFactor → output px):
 *   720p  → 1280×720  @1x    → 1280×720
 *   1080p → 1920×1080 @1x    → 1920×1080  (base)
 *   1440p → 1920×1080 @1.333 → 2560×1440
 *   2160p → 1920×1080 @2x    → 3840×2160
 *   4k    → alias for 2160p
 *
 * Exit codes: 0 ok · 1 error (incl. timeouts) · 4 invalid-input
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import color from "picocolors";
import { exportSlides, screenshotSlide } from "../browser.js";
import { resolveWorkspace } from "../workspace.js";

// ─── Resolution presets ───────────────────────────────────────────────────────

export type ResolutionPreset = "720p" | "1080p" | "1440p" | "2160p" | "4k";

export interface Resolution {
  width: number;
  height: number;
  deviceScaleFactor: number;
}

const RESOLUTION_MAP: Record<ResolutionPreset, Resolution> = {
  "720p": { width: 1280, height: 720, deviceScaleFactor: 1 },
  "1080p": { width: 1920, height: 1080, deviceScaleFactor: 1 },
  "1440p": { width: 1920, height: 1080, deviceScaleFactor: 4 / 3 },
  "2160p": { width: 1920, height: 1080, deviceScaleFactor: 2 },
  "4k": { width: 1920, height: 1080, deviceScaleFactor: 2 },
};

export function parseResolution(res: string): Resolution | null {
  const lower = res.toLowerCase() as ResolutionPreset;
  return RESOLUTION_MAP[lower] ?? null;
}

// ─── Main entry ───────────────────────────────────────────────────────────────

export async function runSlidePng(opts: {
  dir: string;
  outDir?: string;
  resolution?: string;
}): Promise<number> {
  const ws = resolveWorkspace(opts.dir);

  const resStr = opts.resolution ?? "1080p";
  const resolution = parseResolution(resStr);
  if (!resolution) {
    console.error(
      color.red(
        `Invalid --resolution "${resStr}". Valid values: 720p, 1080p, 1440p, 2160p, 4k.`,
      ),
    );
    return 4;
  }

  const outDir = opts.outDir
    ? resolve(opts.outDir)
    : join(ws.dir, "out", "png");
  mkdirSync(outDir, { recursive: true });

  const outW = Math.round(resolution.width * resolution.deviceScaleFactor);
  const outH = Math.round(resolution.height * resolution.deviceScaleFactor);
  const total = ws.meta.order.length;
  console.log(
    color.bold(
      `Exporting PNG (${resStr}, ${outW}×${outH}) — ${total} slide(s) → ${outDir}`,
    ),
  );

  const { written, failed } = await exportSlides(
    ws,
    resolution,
    async (page, slideFile) => {
      const pngName = slideFile.replace(/\.html?$/i, ".png");
      const png = await screenshotSlide(page);
      writeFileSync(join(outDir, pngName), png, "base64");
      return pngName;
    },
  );

  if (failed > 0) {
    console.log(color.red(`\n${failed}/${total} slide(s) failed to export.`));
    return 1;
  }
  console.log(color.green(`\n${written} PNG(s) written to: ${outDir}`));
  return 0;
}
