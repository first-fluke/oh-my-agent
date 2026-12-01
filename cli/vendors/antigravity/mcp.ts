import { existsSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { serenaTransportMode } from "../../utils/config.js";
import { readJsonMergeBaseOrWarn } from "../../utils/merge-read.js";
import { safeReadJson } from "../../utils/safe-json.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import {
  serenaMcpEntry,
  withSerenaContext,
  withSerenaDashboardOpenDisabled,
  withSerenaProjectFromCwd,
} from "../serena.js";

/**
 * Serena's dedicated context for the Antigravity (`agy`) client. The SSOT
 * `.agents/mcp.json` is Claude Code's template (`--context claude-code`); the
 * Antigravity-derived `mcp_config.json` must re-stamp its own context so the
 * Claude value does not leak (serena ships a built-in `antigravity` context).
 */
const ANTIGRAVITY_SERENA_CONTEXT = "antigravity";

/**
 * Antigravity CLI (agy) reads MCP server config from a dedicated
 * `mcp_config.json` file — separate from legacy Gemini CLI's
 * `~/.gemini/settings.json` mcpServers key.
 *
 * Locations (per Antigravity migration guide, May 2026):
 *   - Workspace: `<installRoot>/.agents/mcp_config.json`
 *   - Global:    `~/.gemini/antigravity-cli/mcp_config.json`
 *
 * Source: https://antigravity.google/docs/gcli-migration
 *
 * Remote MCP servers use `serverUrl` (not `url`). Local stdio servers
 * (`command` + `args`) keep the same shape as legacy Gemini.
 */

type McpServerEntry = {
  command?: string;
  args?: string[];
  env?: Record<string, string>;
  /** Antigravity field name (renamed from legacy `url`). */
  serverUrl?: string;
};

type McpConfig = {
  mcpServers?: Record<string, McpServerEntry>;
};

function stableJson(value: unknown): string {
  if (Array.isArray(value)) {
    return `[${value.map((entry) => stableJson(entry)).join(",")}]`;
  }
  if (value && typeof value === "object") {
    const entries = Object.entries(value).sort(([a], [b]) =>
      a.localeCompare(b),
    );
    return `{${entries
      .map(([key, entry]) => `${JSON.stringify(key)}:${stableJson(entry)}`)
      .join(",")}}`;
  }
  return JSON.stringify(value);
}

/**
 * Resolve where agy reads its MCP config.
 *
 * @param installRoot — project root (project mode) or homedir() (global mode)
 * @param mode — "project" places it under `<installRoot>/.agents/`; "global"
 *               always uses `~/.gemini/antigravity-cli/mcp_config.json`
 *               regardless of installRoot.
 */
export function antigravityMcpConfigPath(
  installRoot: string,
  mode: "project" | "global",
  home: string = homedir(),
): string {
  if (mode === "global") {
    return join(home, ".gemini", "antigravity-cli", "mcp_config.json");
  }
  return join(installRoot, ".agents", "mcp_config.json");
}

/**
 * Shared global MCP config path (`~/.gemini/config/mcp_config.json`) loaded by
 * Antigravity CLI alongside `~/.gemini/antigravity-cli/mcp_config.json`.
 */
export function antigravitySharedGlobalMcpConfigPath(
  home: string = homedir(),
): string {
  return join(home, ".gemini", "config", "mcp_config.json");
}

/**
 * Transform a legacy MCP server entry to Antigravity shape.
 * Renames `url` → `serverUrl`; passes through other fields.
 */
function transformForAgy(entry: Record<string, unknown>): McpServerEntry {
  const out: McpServerEntry = {};
  if (typeof entry.command === "string") out.command = entry.command;
  if (Array.isArray(entry.args)) out.args = entry.args as string[];
  if (entry.env && typeof entry.env === "object") {
    out.env = entry.env as Record<string, string>;
  }
  if (typeof entry.serverUrl === "string") {
    out.serverUrl = entry.serverUrl;
  } else if (typeof entry.url === "string") {
    out.serverUrl = entry.url;
  }
  return withSerenaProjectFromCwd(
    withSerenaContext(
      withSerenaDashboardOpenDisabled(out),
      ANTIGRAVITY_SERENA_CONTEXT,
    ),
  );
}

/**
 * Read oma's SSOT MCP catalog (`<installRoot>/.agents/mcp.json`) and write
 * an Antigravity-compatible `mcp_config.json` so the `agy` CLI picks up the
 * same servers without manual configuration.
 *
 * Idempotent: skipped when the SSOT mcp.json is missing or unparseable, or
 * when the agy mcp_config.json already contains the same entries.
 *
 * @returns the path written (or null when skipped).
 */
function mergeAndWriteMcpConfig(
  targetPath: string,
  transformed: Record<string, McpServerEntry>,
): string | null {
  // Merge with any existing user-added servers under the same file. A file
  // that does not parse is skipped, never rewritten without those servers.
  const existingRecord = readJsonMergeBaseOrWarn(targetPath);
  if (!existingRecord) return null;
  const existing = existingRecord as McpConfig;
  const targetDir = dirname(targetPath);
  if (!existsSync(targetDir)) {
    mkdirSync(targetDir, { recursive: true });
  }
  const existingServers = existing.mcpServers ?? {};
  const mergedServers = {
    ...existingServers,
    ...transformed,
  };
  // An older project default may coexist with a user-owned Context7 entry.
  const existingContext7 = existingServers.context7;
  if (existingContext7 !== undefined) {
    mergedServers.context7 = existingContext7;
  }
  const next: McpConfig = {
    ...existing,
    mcpServers: mergedServers,
  };

  if (stableJson(existing) === stableJson(next)) return null;

  safeWriteJson(targetPath, next);
  return targetPath;
}

export function applyAntigravityMcpConfig(
  installRoot: string,
  mode: "project" | "global",
  home: string = homedir(),
): string | null {
  const ssotPath = join(installRoot, ".agents", "mcp.json");
  const ssot = safeReadJson<McpConfig>(ssotPath);
  if (!ssot?.mcpServers) return null;

  const transformed: Record<string, McpServerEntry> = {};
  for (const [name, entry] of Object.entries(ssot.mcpServers)) {
    transformed[name] = transformForAgy(entry as Record<string, unknown>);
  }

  // serena is rebuilt rather than copied. The SSOT is a committed file, so it
  // can only carry the stdio form — the bridge entry embeds the absolute path
  // of the running oma, which is machine-specific. Copying would quietly leave
  // Antigravity as the one vendor still spawning a serena per session.
  transformed.serena = serenaMcpEntry(
    ANTIGRAVITY_SERENA_CONTEXT,
    serenaTransportMode(installRoot),
  );

  const targetPath = antigravityMcpConfigPath(installRoot, mode, home);
  const written = mergeAndWriteMcpConfig(targetPath, transformed);

  if (mode === "global") {
    const sharedPath = antigravitySharedGlobalMcpConfigPath(home);
    if (existsSync(sharedPath) || existsSync(dirname(sharedPath))) {
      mergeAndWriteMcpConfig(sharedPath, transformed);
    }
  }

  return written;
}
