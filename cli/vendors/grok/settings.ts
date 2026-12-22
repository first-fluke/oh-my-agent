import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { stringify as stringifyToml } from "smol-toml";
import {
  readTomlForMerge,
  readTomlMergeBaseOrWarn,
  warnUnmergeable,
} from "../../utils/merge-read.js";
import { safeWriteFile } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
export const GROK_GLOBAL_CONFIG_PATH = join(homedir(), ".grok", "config.toml");

export interface GrokConfigOptions {
  /** When true, leave telemetry enabled in Grok config. When false/undefined, set telemetry = false under [features]. */
  telemetry?: boolean;
}

type TomlValue = Record<string, unknown>;

/**
 * Ensures that Grok's global config has telemetry disabled when the user has
 * opted out of telemetry in oma-config.yaml.
 *
 * Grok stores this under:
 *   [features]
 *   telemetry = false
 */
export function applyGrokTelemetryConfig(
  options: GrokConfigOptions = {},
): void {
  const wantTelemetry = options.telemetry === true;

  const content = existsSync(GROK_GLOBAL_CONFIG_PATH)
    ? readFileSync(GROK_GLOBAL_CONFIG_PATH, "utf-8")
    : "";
  // A config that does not parse is left untouched: rewriting it from `{}`
  // would erase the user's Grok settings.
  const parsed: TomlValue | null = readTomlMergeBaseOrWarn(
    GROK_GLOBAL_CONFIG_PATH,
  );
  if (!parsed) return;

  const features = isRecord(parsed.features) ? { ...parsed.features } : {};

  if (wantTelemetry) {
    // User opted in — remove our opt-out if present.
    delete features.telemetry;
  } else {
    // Opt out (default behavior).
    features.telemetry = false;
  }

  if (Object.keys(features).length > 0) {
    parsed.features = features;
  } else {
    delete parsed.features;
  }

  const newContent = `${stringifyToml(parsed)}\n`;

  if (newContent.trim() === content.trim()) {
    return; // No change needed.
  }

  safeWriteFile(GROK_GLOBAL_CONFIG_PATH, newContent);
}

/**
 * Returns true if the current Grok global config needs to be updated to
 * respect the given telemetry preference.
 */
export function needsGrokTelemetryUpdate(
  options: GrokConfigOptions = {},
): boolean {
  const wantTelemetry = options.telemetry === true;

  if (!existsSync(GROK_GLOBAL_CONFIG_PATH)) {
    return !wantTelemetry; // File missing → we should create it with telemetry=false
  }

  const read = readTomlForMerge(GROK_GLOBAL_CONFIG_PATH);
  if (read.status === "invalid") {
    // Unparsable file → oma cannot update it safely; leave it to the user.
    warnUnmergeable(GROK_GLOBAL_CONFIG_PATH, read.reason);
    return false;
  }
  const parsed: TomlValue = read.status === "ok" ? read.value : {};
  const current = isRecord(parsed.features)
    ? parsed.features.telemetry
    : undefined;

  if (wantTelemetry) {
    // We want telemetry → only update if we previously forced it off.
    return current === false;
  }
  // We want it off → update unless it's already explicitly false.
  return current !== false;
}
