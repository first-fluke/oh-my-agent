import { existsSync, readFileSync } from "node:fs";
import { basename } from "node:path";
import { parse as parseYaml } from "yaml";
import { findRemovedConfigKeys } from "../../platform/agent-config/removed-keys.js";
import { BUILT_IN_PRESET_ALIASES } from "../../platform/built-in-presets.js";
import { loadConfigLayers } from "../../utils/config-layers.js";
import { isRecord } from "../../utils/type-guards.js";

export interface RemovedConfigKeyNotice {
  /** Config file that still holds the key. */
  file: string;
  /** Dotted key path as written in the file. */
  key: string;
  replacement: string;
  message: string;
}

function readYaml(file: string): unknown {
  if (!existsSync(file)) return undefined;
  try {
    return parseYaml(readFileSync(file, "utf-8"));
  } catch {
    return undefined;
  }
}

/**
 * Name every removed key still present in a config file oma reads for this
 * project (global, global local, shared, local). The loader ignores these
 * keys and `oma update` never deletes them, so this is advisory: nothing is
 * edited and it is not counted in `totalIssues`.
 */
export function collectRemovedConfigKeys(
  root: string,
  options: { env?: NodeJS.ProcessEnv } = {},
): RemovedConfigKeyNotice[] {
  let layers: ReturnType<typeof loadConfigLayers>;
  try {
    layers = loadConfigLayers(root, options.env ?? process.env);
  } catch {
    return [];
  }
  const { global, globalLocal, shared, local } = layers.sources;
  const modelPreset = layers.config.model_preset;
  const notices: RemovedConfigKeyNotice[] = [];
  for (const file of [global, globalLocal, shared, local]) {
    if (!file) continue;
    const raw = readYaml(file);
    for (const { key, replacement } of findRemovedConfigKeys(raw)) {
      const name = basename(file);
      let message = `${key} in ${name} is no longer read. Instead, ${replacement}.`;
      // A model_preset that names one of the removed presets cannot resolve.
      if (
        key === "custom_presets" &&
        isRecord(raw) &&
        isRecord(raw.custom_presets) &&
        typeof modelPreset === "string" &&
        Object.hasOwn(
          raw.custom_presets,
          BUILT_IN_PRESET_ALIASES[modelPreset] ?? modelPreset,
        )
      ) {
        message += ` model_preset: ${modelPreset} still names one of them, so agent dispatch fails until it is changed.`;
      }
      notices.push({ file, key, replacement, message });
    }
  }
  return notices;
}
