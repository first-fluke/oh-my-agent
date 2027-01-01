// VisualProvider:stock — Pexels stock video (design §4.5).
//
// Key-optional, two-branch contract (oma-backend core rule 11):
//   real     : gated on PEXELS_API_KEY — query the Pexels API, download the
//              clip, localize it into runDir/visuals.
//   fallback : delegate to oma-image stills (the orchestrator's visual chain
//              already lists oma-image after pexels, so when this provider is
//              unavailable the chain advances; when it is available but a query
//              yields nothing we emit a placeholder so the scene is never empty).
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { http } from "@cli/io/http";
import { isMockMode } from "../internal/mock.js";
import { dimensionsForAspect } from "../orchestrator/render-spec.js";
import type {
  Availability,
  CostEstimate,
  VisualOpts,
  VisualProvider,
} from "../providers.js";
import type { Scene, VisualAsset } from "../types.js";
import { sanitizeSceneId, writePlaceholder } from "./visual-shared.js";

const PEXELS_API = "https://api.pexels.com/videos/search";

const ORIENTATION = {
  "9:16": "portrait",
  "16:9": "landscape",
  "1:1": "square",
} as const;

/** One size of a clip. The HLS playlist in the same list has no dimensions. */
interface VideoFile {
  link: string;
  width: number | null;
  height: number | null;
}

export class PexelsVisualProvider implements VisualProvider {
  readonly id = "pexels";
  readonly kind = "clip" as const;

  async available(): Promise<Availability> {
    if (isMockMode() || !process.env.PEXELS_API_KEY) {
      return {
        ok: false,
        reason: "PEXELS_API_KEY missing",
        remediation: "Set PEXELS_API_KEY or use the oma-image fallback.",
      };
    }
    return { ok: true };
  }

  estimateCost(): CostEstimate {
    return { usd: 0, basis: "Pexels free API" };
  }

  async produce(scene: Scene, opts: VisualOpts): Promise<VisualAsset> {
    // dry-run plans without hitting the Pexels API.
    if (opts.dryRun) {
      return writePlaceholder(scene, opts, this.id);
    }
    // available() already gated on the key; reaching here means it is present.
    const clipUrl = await this.search(scene, opts.aspect);
    if (!clipUrl) {
      // Query miss: emit a placeholder rather than throwing, so the run still
      // completes (the manifest records the fallback).
      return writePlaceholder(scene, opts, this.id);
    }
    const downloaded = await this.download(clipUrl, scene, opts.runDir);
    if (!downloaded) {
      return writePlaceholder(scene, opts, this.id);
    }
    return {
      sceneId: scene.id,
      path: downloaded,
      type: "video",
      providerId: this.id,
      pathTaken: "real",
    };
  }

  private async search(
    scene: Scene,
    aspect: VisualOpts["aspect"],
  ): Promise<string | null> {
    const query =
      scene.visual.prompt || scene.onScreenText.join(" ") || scene.id;
    try {
      const res = await http.get(PEXELS_API, {
        params: { query, per_page: 1, orientation: ORIENTATION[aspect] },
        headers: { Authorization: process.env.PEXELS_API_KEY ?? "" },
        timeout: 15000,
        validateStatus: () => true,
      });
      if (res.status !== 200) return null;
      const data = res.data as {
        videos?: Array<{ video_files?: VideoFile[] }>;
      };
      return bestFile(data.videos?.[0]?.video_files ?? [], aspect);
    } catch {
      return null;
    }
  }

  private async download(
    url: string,
    scene: Scene,
    runDir: string,
  ): Promise<string | null> {
    try {
      const res = await http.get(url, {
        responseType: "arraybuffer",
        timeout: 60000,
      });
      await mkdir(path.join(runDir, "visuals"), { recursive: true });
      const rel = path.join(
        "visuals",
        `${sanitizeSceneId(scene.id)}-pexels.mp4`,
      );
      await writeFile(path.join(runDir, rel), Buffer.from(res.data));
      return rel;
    } catch {
      return null;
    }
  }
}

/** The smallest file that fills the frame, else the largest there is. */
function bestFile(
  files: VideoFile[],
  aspect: VisualOpts["aspect"],
): string | null {
  const frame = dimensionsForAspect(aspect);
  const sized = files
    .map(({ link, width, height }) => ({
      link,
      // 1 when the clip is just large enough to cover the frame.
      cover: Math.min((width ?? 0) / frame.width, (height ?? 0) / frame.height),
    }))
    .filter(({ cover }) => cover > 0)
    .sort((a, b) => a.cover - b.cover);
  return (sized.find(({ cover }) => cover >= 1) ?? sized.at(-1))?.link ?? null;
}
