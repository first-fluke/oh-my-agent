import type { z } from "zod";
import { AGENTS_RESULTS_DIR } from "../../constants/paths.js";
import {
  camelizeKeys,
  deepMerge,
  readRootOmaConfig,
  skillSectionFrom,
} from "../../platform/agent-config/skill-sections.js";
import {
  type CaptionStyleSchema,
  type CompositorNameSchema,
  type MusicModeSchema,
  type VideoAspectInputSchema,
  VideoModeSchema,
  type VisualModeSchema,
  type VoiceBackend,
  VoiceBackendSchema,
} from "./types.js";

type VideoMode = z.infer<typeof VideoModeSchema>;
type VideoAspectInput = z.infer<typeof VideoAspectInputSchema>;
type CaptionStyle = z.infer<typeof CaptionStyleSchema>;
type VisualMode = z.infer<typeof VisualModeSchema>;
type MusicMode = z.infer<typeof MusicModeSchema>;
type CompositorName = z.infer<typeof CompositorNameSchema>;

export interface ProviderOrderConfig {
  order: string[];
}

export interface EnvGatedProviderConfig {
  enabled: boolean;
  envVar?: string;
}

export interface VideoConfig {
  defaultOutputDir: string;
  defaultMode: VideoMode;
  defaultAspect: VideoAspectInput;
  defaultLocale: string;
  defaultCaptions: CaptionStyle;
  defaultVisual: VisualMode;
  defaultVoice: string;
  defaultMusic: MusicMode;
  defaultCompositor: CompositorName;
  defaultTimeoutSec: number;
  /** Shared with oma-voice: read from the `voice:` section, not `video:`. */
  voiceBackend: VoiceBackend;
  yes: boolean;
  providers: {
    script: ProviderOrderConfig;
    voice: ProviderOrderConfig;
    visual: ProviderOrderConfig;
    caption: ProviderOrderConfig;
    capture: ProviderOrderConfig;
    music: ProviderOrderConfig;
    compositor: ProviderOrderConfig;
    pexels: EnvGatedProviderConfig;
    pixelle: EnvGatedProviderConfig;
  };
  cost: {
    guardrailUsd: number;
  };
  limits: {
    maxDurationSec: number;
    maxScenes: number;
  };
  naming: {
    singleFolderPattern: string;
  };
  /** Always-latest Hyperframes toolchain + heygen-com/hyperframes refresh policy. */
  hyperframes: {
    /** Minutes between latest-version checks (npm + GitHub); 0 = every compose. */
    checkIntervalMin: number;
  };
}

export const DEFAULT_VIDEO_CONFIG: VideoConfig = {
  defaultOutputDir: `${AGENTS_RESULTS_DIR}/videos`,
  defaultMode: "shorts",
  defaultAspect: "auto",
  defaultLocale: "en",
  defaultCaptions: "tiktok",
  defaultVisual: "auto",
  defaultVoice: "none",
  defaultMusic: "none",
  defaultCompositor: "hyperframes",
  defaultTimeoutSec: 600,
  voiceBackend: "auto",
  yes: false,
  providers: {
    script: { order: ["agent-script"] },
    voice: { order: ["oma-voice"] },
    visual: { order: ["oma-image", "pexels", "pixelle"] },
    caption: { order: ["oma-captions"] },
    capture: { order: ["cap"] },
    music: { order: ["strudel"] },
    compositor: { order: ["hyperframes", "mpt"] },
    pexels: { enabled: false, envVar: "PEXELS_API_KEY" },
    pixelle: { enabled: false, envVar: "RUNNINGHUB_API_KEY" },
  },
  cost: { guardrailUsd: 0.2 },
  limits: { maxDurationSec: 180, maxScenes: 40 },
  naming: { singleFolderPattern: "{timestamp}-{shortid}-{mode}" },
  hyperframes: { checkIntervalMin: 60 },
};

/**
 * Resolve the effective config: shipped defaults < the `video:` section of
 * `.agents/oma-config.yaml` < env vars < CLI flags (design 024).
 *
 * `.agents/skills/oma-video/config/video-config.yaml` is not consulted. It was
 * the pre-024 home for these settings; migration 022 moves a user's diverged
 * keys into oma-config.
 */
export async function loadVideoConfig(
  cwd = process.cwd(),
): Promise<VideoConfig> {
  const root = readRootOmaConfig(cwd);
  // structuredClone, not a reference: applyEnvOverrides mutates the result, and
  // sharing nested objects would write those mutations into the module default.
  let raw = structuredClone(DEFAULT_VIDEO_CONFIG) as unknown as Record<
    string,
    unknown
  >;

  const section = skillSectionFrom(root, "video");
  if (section) raw = deepMerge(raw, camelizeKeys(section));

  const merged = raw as unknown as VideoConfig;
  const interval: unknown = merged.hyperframes.checkIntervalMin;
  if (typeof interval !== "number" || interval < 0) {
    merged.hyperframes = { ...DEFAULT_VIDEO_CONFIG.hyperframes };
  }
  // One speech backend setting serves oma-voice and video narration alike.
  const backend = VoiceBackendSchema.safeParse(
    skillSectionFrom(root, "voice")?.backend,
  );
  if (backend.success) merged.voiceBackend = backend.data;
  applyEnvOverrides(merged);
  return merged;
}

function applyEnvOverrides(cfg: VideoConfig): void {
  if (process.env.OMA_VIDEO_DEFAULT_MODE) {
    const mode = VideoModeSchema.safeParse(process.env.OMA_VIDEO_DEFAULT_MODE);
    if (mode.success) cfg.defaultMode = mode.data;
  }
  if (process.env.OMA_VIDEO_DEFAULT_OUT) {
    cfg.defaultOutputDir = process.env.OMA_VIDEO_DEFAULT_OUT;
  }
  if (process.env.OMA_VIDEO_YES === "1") {
    cfg.yes = true;
  }
  cfg.providers.pexels.enabled = Boolean(process.env.PEXELS_API_KEY);
  cfg.providers.pixelle.enabled = Boolean(process.env.RUNNINGHUB_API_KEY);
}
