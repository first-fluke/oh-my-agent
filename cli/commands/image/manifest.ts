import { sha256Hex } from "../../utils/hash.js";
import { isoWithOffset } from "../../utils/run-naming.js";

export { isoWithOffset } from "../../utils/run-naming.js";

import type { Manifest, ManifestRun } from "./types.js";
import { writeNew } from "./write-new.js";

export interface WriteManifestArgs {
  outDir: string;
  runId: { timestamp: string; shortid: string };
  prompt: string;
  includePrompt: boolean;
  options: { size: string; quality: string; count: number };
  costEstimate: number;
  runs: ManifestRun[];
  startedAt: number;
  referenceImages?: string[];
  sourceImage?: string;
}

/**
 * Returns the path written: `manifest.json`, or `manifest-2.json` and so on in
 * a folder that has one, such as the `public/` of a web app.
 */
export async function writeManifest(args: WriteManifestArgs): Promise<string> {
  const manifest: Manifest = {
    schema_version: 1,
    timestamp: isoWithOffset(new Date(args.startedAt)),
    options: args.options,
    cost_estimate_usd: Number(args.costEstimate.toFixed(4)),
    runs: args.runs,
  };
  if (args.includePrompt) {
    manifest.prompt = args.prompt;
  } else {
    manifest.prompt_sha256 = sha256Hex(args.prompt);
  }
  if (args.referenceImages && args.referenceImages.length > 0) {
    manifest.reference_images = [...args.referenceImages];
  }
  if (args.sourceImage) manifest.source_image = args.sourceImage;

  return writeNew(
    args.outDir,
    "manifest",
    "json",
    `${JSON.stringify(manifest, null, 2)}\n`,
  );
}
