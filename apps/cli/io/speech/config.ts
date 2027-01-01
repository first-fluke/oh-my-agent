import { AGENTS_RESULTS_DIR } from "../../constants/paths.js";
import {
  readRootOmaConfig,
  skillSectionFrom,
} from "../../platform/agent-config/skill-sections.js";
import { type VoiceBackend, VoiceBackendSchema } from "./types.js";

export interface VoiceConfig {
  backend: VoiceBackend;
  /** The voice of a file when the caller names none. */
  assetProfile?: string;
  outputDir: string;
}

/** The `voice:` section of an oma-config, with the shipped defaults. */
export function voiceConfigFrom(
  root: Record<string, unknown> | undefined,
): VoiceConfig {
  const section = skillSectionFrom(root, "voice");
  const backend = VoiceBackendSchema.safeParse(section?.backend);
  const text = (value: unknown) =>
    typeof value === "string" && value.trim() ? value : undefined;
  return {
    backend: backend.success ? backend.data : "auto",
    assetProfile: text(section?.asset_profile),
    outputDir: text(section?.output_dir) ?? `${AGENTS_RESULTS_DIR}/voice`,
  };
}

export function loadVoiceConfig(cwd = process.cwd()): VoiceConfig {
  return voiceConfigFrom(readRootOmaConfig(cwd));
}
