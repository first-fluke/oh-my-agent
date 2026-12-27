import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { stripRemovedConfigKeys } from "../platform/agent-config/removed-keys.js";
import type { OmaConfig } from "../platform/agent-config/types.js";
import { omaPaths } from "./oma-home.js";
import { isRecord } from "./type-guards.js";

export const LOCAL_CONFIG_NAME = "oma-config.local.yaml";

export class ConfigLayerError extends Error {
  constructor(
    message: string,
    readonly local = false,
  ) {
    super(message);
    this.name = "ConfigLayerError";
  }
}

export interface ConfigLayers {
  config: Partial<OmaConfig>;
  sources: {
    global?: string;
    globalLocal?: string;
    shared?: string;
    local?: string;
    environment?: string;
  };
}

function readConfig(file: string, local: boolean): Record<string, unknown> {
  let content: string;
  try {
    content = readFileSync(file, "utf8");
  } catch {
    throw new ConfigLayerError(`Cannot read config at ${file}`, local);
  }
  // Loaded here, because most hooks end before they need the config. Keep
  // `require`, as in io/http.ts.
  const { parseDocument } = require("yaml") as typeof import("yaml");
  const doc = parseDocument(content, { prettyErrors: false });
  const error = doc.errors[0];
  if (error) {
    const prefix = content.slice(0, error.pos[0]);
    const line = prefix.split("\n").length;
    const col = prefix.length - prefix.lastIndexOf("\n");
    // Never include the YAML source excerpt (it may contain credentials).
    throw new ConfigLayerError(
      `Failed to parse YAML at ${file}:${line}:${col}: ${error.code}`,
      local,
    );
  }
  let value: unknown;
  try {
    value = doc.toJS({ maxAliasCount: 100 });
  } catch {
    throw new ConfigLayerError(`Cannot resolve YAML aliases at ${file}`, local);
  }
  if (isRecord(value)) return value;
  if (local)
    throw new ConfigLayerError(
      `Local config at ${file} must be an object`,
      true,
    );
  return {};
}

/** Plain objects merge recursively; arrays/scalars replace. Block prototype keys. */
export function overlayConfig(
  base: Record<string, unknown>,
  local: Record<string, unknown>,
): Record<string, unknown> {
  const result: Record<string, unknown> = {};
  for (const source of [base, local]) {
    for (const [key, value] of Object.entries(source)) {
      if (["__proto__", "constructor", "prototype"].includes(key)) continue;
      result[key] = isRecord(value)
        ? overlayConfig(isRecord(result[key]) ? result[key] : {}, value)
        : value;
    }
  }
  return result;
}

/**
 * CUE support was removed; a leftover oma-config.cue is dead config. It is
 * reported once per file per process so an unmigrated project is not silent —
 * `oma update` migrates its values into oma-config.yaml (migration 039).
 */
const warnedRemovedCue = new Set<string>();

function warnRemovedCueOnce(file: string, yaml: string): void {
  if (warnedRemovedCue.has(file)) return;
  warnedRemovedCue.add(file);
  console.warn(
    `[config] CUE support was removed, so ${file} is ignored. ` +
      `Run 'oma update' to migrate it into ${yaml}.`,
  );
}

function readDirectoryLayers(
  root: string,
  env: NodeJS.ProcessEnv,
): { config: Record<string, unknown>; sources: ConfigLayers["sources"] } {
  const yaml = join(root, "oma-config.yaml");
  const local = join(root, LOCAL_CONFIG_NAME);
  const deadCue = join(root, "oma-config.cue");
  const deadLocalCue = join(root, "oma-config.local.cue");
  if (existsSync(deadCue)) warnRemovedCueOnce(deadCue, "oma-config.yaml");
  if (existsSync(deadLocalCue))
    warnRemovedCueOnce(deadLocalCue, LOCAL_CONFIG_NAME);

  const sources: ConfigLayers["sources"] = {};
  let shared: Record<string, unknown> = {};
  const hasLocal = existsSync(local);
  const strict = hasLocal || env.OMA_MODEL_PRESET === "free";
  if (existsSync(yaml)) {
    shared = readConfig(yaml, strict);
    sources.shared = yaml;
  }
  if (hasLocal) {
    sources.local = local;
    return {
      config: overlayConfig(shared, readConfig(local, true)),
      sources,
    };
  }
  return { config: shared, sources };
}

/** Global defaults plus one nearest project; ancestor project roots never merge. */
export function loadConfigLayers(
  cwd = process.cwd(),
  env: NodeJS.ProcessEnv = process.env,
  options: { searchParents?: boolean } = {},
): ConfigLayers {
  const finalize = (layers: ConfigLayers): ConfigLayers => {
    // Keys oma no longer reads stay in user files (`oma update` keeps them
    // byte for byte); drop them here so no reader can act on one.
    layers.config = stripRemovedConfigKeys(
      layers.config as Record<string, unknown>,
    ) as Partial<OmaConfig>;
    if (env.OMA_MODEL_PRESET !== undefined) {
      if (!env.OMA_MODEL_PRESET.trim())
        throw new ConfigLayerError("OMA_MODEL_PRESET must be non-empty", true);
      layers.config.model_preset = env.OMA_MODEL_PRESET.trim();
      layers.sources.environment = "OMA_MODEL_PRESET";
    }
    return layers;
  };
  const globalRoot = resolve(omaPaths(env).definitions);
  const global = readDirectoryLayers(globalRoot, env);
  const globalSources: ConfigLayers["sources"] = {
    ...(global.sources.shared ? { global: global.sources.shared } : {}),
    ...(global.sources.local ? { globalLocal: global.sources.local } : {}),
  };
  const globalOnly = () =>
    finalize({ config: global.config, sources: globalSources });
  const legacyGlobalRoot = resolve(join(homedir(), ".agents"));
  let dir = resolve(cwd);
  while (true) {
    const root = join(dir, ".agents");
    // The retired HOME/.agents install is migration input, not a project layer.
    if (root === globalRoot || root === legacyGlobalRoot) return globalOnly();
    if (existsSync(root)) {
      const project = readDirectoryLayers(root, env);
      return finalize({
        config: overlayConfig(global.config, project.config),
        sources: { ...globalSources, ...project.sources },
      });
    }
    if (options.searchParents === false) return globalOnly();
    const parent = dirname(dir);
    if (parent === dir) return globalOnly();
    dir = parent;
  }
}
