import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { parse as parseYaml } from "yaml";
import { loadConfigLayers } from "../../utils/config-layers.js";
import { isRecord } from "../../utils/type-guards.js";

/**
 * The timezone the oh-my-agent maintainers work in. Shipped templates before
 * 2a8826d3 (`fix(install): stop shipping maintainer defaults to every
 * install`) pinned it, so it can sit in a user's shared config without the
 * user ever choosing it.
 */
export const LEGACY_TEMPLATE_TIMEZONE = "Asia/Seoul";

export interface TimezoneAdvisory {
  /** Shared config file that sets the timezone. */
  file: string;
  configured: string;
  system: string;
  message: string;
}

/** `timezone` set directly in one shared or local config file, if any. */
function fileTimezone(file: string): string | undefined {
  if (!existsSync(file)) return undefined;
  let text: string;
  try {
    text = readFileSync(file, "utf-8");
  } catch {
    return undefined;
  }
  try {
    const value: unknown = parseYaml(text);
    return isRecord(value) && typeof value.timezone === "string"
      ? value.timezone
      : undefined;
  } catch {
    return undefined;
  }
}

function systemTimeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

/**
 * Note which timezone is in effect when the project's shared oma-config (not
 * a local or global layer) sets Asia/Seoul and the host runs in another zone.
 * A configured timezone that differs from the host is a valid, often
 * deliberate team setting, so this is information only: it is not counted as
 * an issue and its text must never read as something to fix. (An earlier
 * wording suggested deleting the line, and agents acting on doctor output
 * removed a team's setting.)
 */
export function collectTimezoneAdvisory(
  root: string,
  options: { system?: string; env?: NodeJS.ProcessEnv } = {},
): TimezoneAdvisory | null {
  let layers: ReturnType<typeof loadConfigLayers>;
  try {
    layers = loadConfigLayers(root, options.env ?? process.env);
  } catch {
    return null;
  }
  const configured = layers.config.timezone;
  if (configured !== LEGACY_TEMPLATE_TIMEZONE) return null;

  const { shared, local } = layers.sources;
  if (!shared) return null;
  if (local && fileTimezone(local) !== undefined) return null;
  const file = join(dirname(shared), "oma-config.yaml");
  if (fileTimezone(file) !== LEGACY_TEMPLATE_TIMEZONE) return null;

  const system = options.system ?? systemTimeZone();
  if (system === LEGACY_TEMPLATE_TIMEZONE) return null;

  const name = basename(file);
  return {
    file,
    configured,
    system,
    message:
      `Times use timezone ${configured} from ${name}; this host is in ${system}. ` +
      "A configured timezone that differs from the host is valid. No action needed.",
  };
}
