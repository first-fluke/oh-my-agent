import { join } from "node:path";
import { hostFolder } from "../../utils/host-folder.js";
import { safeReadJson } from "../../utils/safe-json.js";

/**
 * Provider API-key env vars pi can use without an OAuth login. pi is a
 * multi-provider proxy (BYOK), so any one of these is sufficient for a
 * non-interactive/headless run against that provider.
 */
const PI_PROVIDER_ENV_KEYS = [
  "ANTHROPIC_API_KEY",
  "OPENAI_API_KEY",
  "GEMINI_API_KEY",
  "GOOGLE_API_KEY",
  "DEEPSEEK_API_KEY",
  "XAI_API_KEY",
  "MISTRAL_API_KEY",
  "AZURE_OPENAI_API_KEY",
] as const;

/**
 * Checks whether the user is authenticated for pi (Earendil pi-coding-agent).
 *
 * pi stores OAuth/API credentials in `~/.pi/agent/auth.json` (mode 0600), with
 * the directory overridable via `PI_CODING_AGENT_DIR`. Because pi is a
 * multi-provider proxy, a provider API key in the environment is also a valid
 * non-interactive credential path and takes precedence (common for CI).
 */
export function isPiAuthenticated(
  env: NodeJS.ProcessEnv = process.env,
): boolean {
  // Any provider API key is sufficient for a headless pi run.
  if (PI_PROVIDER_ENV_KEYS.some((key) => env[key]?.trim())) {
    return true;
  }

  const data = safeReadJson(join(hostFolder("pi", { env }).read, "auth.json"));

  // auth.json is an object keyed by provider/issuer; entries carry a literal
  // key, a `$VAR` reference, or a `!command` to execute. Any non-empty entry
  // counts as a configured credential.
  if (typeof data !== "object" || data === null) {
    return false;
  }

  return Object.values(data).some((entry) => {
    if (typeof entry === "string") {
      return entry.length > 0;
    }
    if (entry && typeof entry === "object") {
      return Object.keys(entry).length > 0;
    }
    return false;
  });
}
