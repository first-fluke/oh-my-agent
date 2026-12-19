import type { OmaConfig } from "../platform/agent-config.js";
import { ConfigLayerError, loadConfigLayers } from "./config-layers.js";
import { isRecord } from "./type-guards.js";

export type { OmaConfig } from "../platform/agent-config.js";

/** Global defaults plus project/local overrides. Invalid local intent is fatal. */
export function loadOmaConfig(cwd?: string): OmaConfig | null {
  try {
    const { config, sources } = loadConfigLayers(cwd);
    return sources.global ||
      sources.globalLocal ||
      sources.shared ||
      sources.local ||
      sources.environment
      ? (config as OmaConfig)
      : null;
  } catch (error) {
    if (error instanceof ConfigLayerError && error.local) throw error;
    console.warn(
      `[config] ${error instanceof Error ? error.message : String(error)}`,
    );
    return null;
  }
}

/**
 * Read auto_update_cli from oma-config.yaml. Defaults to true (opt-out).
 */
export function isAutoUpdateCliEnabled(cwd?: string): boolean {
  const config = loadOmaConfig(cwd);
  return config?.auto_update_cli !== false;
}

/**
 * Read telemetry from oma-config.yaml. Defaults to false (opt-in).
 * When true, oh-my-agent omits `DISABLE_TELEMETRY` from `.claude/settings.json`
 * so features that gate on telemetry (e.g. Remote Control) keep working.
 */
export function isTelemetryEnabled(cwd?: string): boolean {
  const config = loadOmaConfig(cwd);
  return config?.telemetry === true;
}

/**
 * Read vendor_auto_update from oma-config.yaml. Three states: `false` turns
 * every selected vendor CLI's self-updater off, `true` removes the opt-outs
 * oma wrote, and `undefined` (key absent) means oma leaves the vendors'
 * update settings alone — a user's own opt-out is never stripped by default.
 */
export function vendorAutoUpdatePreference(cwd?: string): boolean | undefined {
  const value = loadOmaConfig(cwd)?.vendor_auto_update;
  return typeof value === "boolean" ? value : undefined;
}

/**
 * Read timezone from oma-config.yaml.
 * Falls back to system timezone.
 */
export function loadTimezone(cwd?: string): string {
  const config = loadOmaConfig(cwd);
  if (config?.timezone && typeof config.timezone === "string") {
    return config.timezone;
  }
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

/**
 * Browsers whose DevTools MCP server should be wired into the MCP configs.
 *
 * Reads `mcp.devtools_browsers` from oma-config.yaml. Returns `undefined` when
 * the key is absent, which callers must treat as "leave the current config
 * alone" — an unset key means the user never expressed a preference, and
 * silently deleting a server they may be using is not oma's call. An explicit
 * empty list (`devtools_browsers: []`) does mean "none".
 *
 * The distinction matters because a browser DevTools server is not free:
 * chrome-devtools-mcp costs three processes per agent session (`npm exec` →
 * server → telemetry watchdog), and every concurrent session pays it whether or
 * not a browser is ever driven.
 */
export function loadDevToolsBrowsers(
  cwd?: string,
): ("aside" | "chrome" | "ego" | "firefox")[] | undefined {
  const config = loadOmaConfig(cwd) as unknown as {
    mcp?: { devtools_browsers?: unknown };
  } | null;
  const raw = isRecord(config?.mcp) ? config.mcp.devtools_browsers : undefined;
  if (!Array.isArray(raw)) return undefined;
  return raw.filter(
    (entry): entry is "aside" | "chrome" | "ego" | "firefox" =>
      entry === "aside" ||
      entry === "chrome" ||
      entry === "ego" ||
      entry === "firefox",
  );
}

/**
 * Serena transport configuration.
 *
 * Default `bridge` — each vendor's MCP entry runs `oma bridge`, a stdio proxy
 * onto one shared serena HTTP server per project, started on first use. Several
 * agent sessions on a repo then share a single language-server stack instead of
 * each spawning its own. The bridge is the only path: there is no stdio
 * fallback, and it recovers by itself when the shared server dies mid-session
 * (it starts a replacement and re-initialises the MCP session).
 *
 * `stdio` opts out, restoring one full serena process per session.
 *
 * `autoUpdate` is opt-out (default true). Unless set to false, `oma update`
 * runs `uv tool upgrade serena-agent` so the locally-installed serena
 * binary tracks the latest release.
 *
 * `trustAllProjects` is opt-out (default true). Fresh Serena 2.x configs trust
 * no project, which makes Serena ignore OMA-written `ls_specific_settings`
 * (including the Dart SDK/lazy-analysis settings). When enabled, OMA sets
 * `trusted_project_path_patterns: ["**"]` only if the key is missing or empty,
 * and never overwrites user-defined patterns. Opt out with
 * `serena.trust_all_projects: false`.
 */
export interface SerenaConfig {
  mode: "stdio" | "bridge";
  autoUpdate: boolean;
  trustAllProjects: boolean;
}

export function loadSerenaConfig(cwd?: string): SerenaConfig {
  const config = loadOmaConfig(cwd) as unknown as {
    serena?: {
      mode?: unknown;
      auto_update?: unknown;
      trust_all_projects?: unknown;
    };
  } | null;
  const raw = isRecord(config?.serena) ? config.serena : undefined;
  const mode = raw?.mode === "stdio" ? "stdio" : "bridge";
  const autoUpdate = raw?.auto_update !== false;
  const trustAllProjects = raw?.trust_all_projects !== false;
  return { mode, autoUpdate, trustAllProjects };
}

/** Convenience accessor for the vendor MCP-entry builders. */
export function serenaTransportMode(cwd?: string): "stdio" | "bridge" {
  return loadSerenaConfig(cwd).mode;
}
