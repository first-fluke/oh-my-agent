import type { OmaConfig } from "../../platform/agent-config.js";
import {
  ConfigLayerError,
  loadConfigLayers,
} from "../../utils/config-layers.js";
import { ConfigError } from "./config-error.js";

export function loadUserConfig(
  cwd: string,
  env: NodeJS.ProcessEnv = process.env,
): Partial<OmaConfig> {
  try {
    return loadConfigLayers(cwd, env).config;
  } catch (error) {
    if (error instanceof ConfigLayerError && error.local) throw error;
    throw new ConfigError(
      error instanceof Error ? error.message : String(error),
    );
  }
}
