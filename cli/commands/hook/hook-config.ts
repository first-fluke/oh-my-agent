// Project config for one `oma hook run` dispatch, loaded once through the CLI
// loader so handlers receive the effective YAML configuration.

import { dirname, join, resolve } from "node:path";
import {
  ConfigLayerError,
  loadConfigLayers,
} from "../../utils/config-layers.js";
import { readProviders } from "../../utils/provider-choices.js";
import type { SemanticMemoryProviderName } from "../../utils/providers.js";
import type { HookConfig } from "./types.js";

export interface ResolvedHookConfig {
  /**
   * Full effective config only when `<projectRoot>/.agents/` owns a layer.
   * Otherwise only the preferences for providers, diagnostic feedback and the
   * role guard are projected, without granting global workflow settings project
   * hook ownership.
   * Undefined when no such preferences exist or loading failed.
   */
  config?: HookConfig;
  /** Semantic memory provider selected by the same load. */
  memory: () => Promise<SemanticMemoryProviderName>;
}

/**
 * Fail-open: a broken config never disables the hook chain. A broken local
 * layer (the one that may pick a provider) selects no memory provider rather
 * than silently enabling AgentMemory; other errors keep the default, as
 * `loadOmaConfig` does.
 */
export function resolveHookConfig(projectRoot: string): ResolvedHookConfig {
  let layers: ReturnType<typeof loadConfigLayers>;
  try {
    layers = loadConfigLayers(projectRoot, process.env, {
      searchParents: false,
    });
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    process.stderr.write(
      `[oma hook] warn: config unavailable (${message}) — hooks use built-in defaults\n`,
    );
    const local = error instanceof ConfigLayerError && error.local;
    return { memory: async () => (local ? "none" : "agentmemory") };
  }

  const { providers, diagnostic_feedback, role_guard } = layers.config;
  const memory = async () => {
    try {
      return (await readProviders(providers)).semantic_memory;
    } catch {
      process.stderr.write(
        "[oma hook] warn: invalid providers config — semantic memory disabled for this hook run\n",
      );
      return "none";
    }
  };

  const source = layers.sources.shared ?? layers.sources.local;
  const ownsConfig =
    source !== undefined &&
    resolve(dirname(source)) === resolve(join(projectRoot, ".agents"));
  if (ownsConfig) return { config: layers.config as HookConfig, memory };
  const config: HookConfig = {};
  // An invalid choice stays, so that consumers can disable their feature,
  // rather than mistake a rejected selection for an omitted default.
  if (providers !== undefined) config.providers = providers;
  if (diagnostic_feedback !== undefined)
    config.diagnostic_feedback = diagnostic_feedback;
  if (role_guard !== undefined) config.role_guard = role_guard;
  return Object.keys(config).length ? { config, memory } : { memory };
}
