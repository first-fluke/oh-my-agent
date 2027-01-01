import { PRESETS } from "../../constants/index.js";
import {
  INSTALL_PRESET_NAMES,
  INSTALL_PRESETS,
  isInstallPresetName,
} from "../../platform/install-presets.js";

/**
 * Resolve an explicit `--preset` value to its skill list.
 *
 * The role bundles (`all | engineer | researcher | marketing`) come from
 * `install-presets.ts`; the legacy skill-only values (`frontend`, `research`,
 * …) keep resolving through `PRESETS` so existing scripts do not break.
 */
export function resolvePresetSkills(preset?: string): string[] | undefined {
  if (preset === undefined) return undefined;
  if (isInstallPresetName(preset)) return [...INSTALL_PRESETS[preset].skills];
  if (Object.hasOwn(PRESETS, preset)) {
    return [...(PRESETS[preset] ?? [])];
  }
  throw new Error(
    `Unknown skill preset ${JSON.stringify(preset)}. Choose one of: ${[
      ...INSTALL_PRESET_NAMES,
      ...Object.keys(PRESETS).filter(
        (name) => !(INSTALL_PRESET_NAMES as readonly string[]).includes(name),
      ),
    ].join(", ")}`,
  );
}
