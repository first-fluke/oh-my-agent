import { isRecord } from "../../utils/type-guards.js";

/**
 * Keys that used to be read from oma-config.yaml and no longer are.
 *
 * `oma update` keeps the user's file byte for byte, so a removed key can stay
 * there forever. It must never break parsing or change behavior: the loader
 * drops it (`stripRemovedConfigKeys`) and `oma doctor` names it with what to
 * use instead (`findRemovedConfigKeys`). No migration deletes these keys.
 */
export interface RemovedConfigKey {
  /** Dotted key path as written in the file. */
  key: string;
  /** What to use instead. */
  replacement: string;
}

export const REMOVED_CONFIG_KEYS: readonly RemovedConfigKey[] = [
  {
    key: "custom_presets",
    replacement:
      "set `model_preset` to `auto` or a built-in preset and put the differences in `agents.<id>`",
  },
  {
    key: "agents.orchestrator",
    replacement:
      "the session you run is the coordinator and uses its own model; pin other roles with `agents.<id>`",
  },
  {
    key: "video.providers.pixelle",
    replacement:
      "delete it; Pixelle only ever produced placeholders, use `--visual generate` or `--visual stock`",
  },
  {
    key: "serena",
    replacement:
      "delete it and use `providers.code_intelligence: serena` for a separately installed Serena",
  },
  {
    key: "serena_reaper",
    replacement: "delete it because OMA no longer manages Serena daemons",
  },
];

function parentOf(
  config: unknown,
  key: string,
): { parent: Record<string, unknown>; leaf: string } | undefined {
  const segments = key.split(".");
  const leaf = segments.pop();
  if (!leaf) return undefined;
  let node: unknown = config;
  for (const segment of segments) {
    if (!isRecord(node)) return undefined;
    node = node[segment];
  }
  return isRecord(node) && Object.hasOwn(node, leaf)
    ? { parent: node, leaf }
    : undefined;
}

/** The removed keys present in one parsed config value, in registry order. */
export function findRemovedConfigKeys(config: unknown): RemovedConfigKey[] {
  return REMOVED_CONFIG_KEYS.filter(({ key }) => parentOf(config, key));
}

/**
 * A copy of `config` without the removed keys. Containers on the path are
 * copied, so the caller's object is left as it was read.
 */
export function stripRemovedConfigKeys<T extends Record<string, unknown>>(
  config: T,
): T {
  if (findRemovedConfigKeys(config).length === 0) return config;
  const copy = structuredClone(config);
  for (const { key } of REMOVED_CONFIG_KEYS) {
    const found = parentOf(copy, key);
    if (found) delete found.parent[found.leaf];
  }
  return copy;
}
