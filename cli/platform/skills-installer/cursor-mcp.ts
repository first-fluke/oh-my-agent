import * as fs from "node:fs";
import { join } from "node:path";
import { readJsonForMerge, warnUnmergeable } from "../../utils/merge-read.js";
import { isRecord } from "../../utils/type-guards.js";
import { applyRecommendedCursorSettings } from "../../vendors/cursor/settings.js";

/**
 * Generate Cursor's `.cursor/mcp.json` from the SSOT `.agents/mcp.json`, but
 * with the serena entry overridden to `--context=ide` (Cursor is an IDE
 * extension client per serena upstream docs). Replaces legacy symlinks that
 * previously pointed at `.agents/mcp.json`.
 *
 * oma owns only the servers it ships in the SSOT: any other entry already in
 * `.cursor/mcp.json` (user-added servers, extra top-level keys) is merged
 * through, so an update never drops hand-configured MCP servers.
 *
 * Skips if `.agents/mcp.json` is missing.
 */
export function applyCursorMcpConfig(
  installRoot: string,
  targetRoot = installRoot,
): void {
  const agentsMcp = join(installRoot, ".agents", "mcp.json");
  if (!fs.existsSync(agentsMcp)) return;

  const cursorDir = join(targetRoot, ".cursor");
  const cursorMcp = join(cursorDir, "mcp.json");

  let baseConfig: Record<string, unknown> = {};
  try {
    const raw = fs.readFileSync(agentsMcp, "utf-8");
    const parsed = JSON.parse(raw);
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
      baseConfig = parsed as Record<string, unknown>;
    }
  } catch {
    return;
  }

  // Read what Cursor already has so user-added servers survive the rewrite. A
  // legacy symlink is skipped on purpose: it resolves to `.agents/mcp.json`, so
  // reading it would drag the oma-only keys into Cursor's file.
  let existing: Record<string, unknown> = {};
  let isLegacySymlink = false;
  try {
    isLegacySymlink = fs.lstatSync(cursorMcp).isSymbolicLink();
  } catch {
    // missing — generate it
  }
  if (!isLegacySymlink) {
    const read = readJsonForMerge(cursorMcp);
    if (read.status === "invalid") {
      // User-added servers live here; never regenerate over a broken file.
      warnUnmergeable(cursorMcp, read.reason);
      return;
    }
    if (read.status === "ok") existing = read.value;
  }

  // Cursor reads only `mcpServers`; oma-only keys (memoryConfig, toolGroups)
  // stay out of the generated file. SSOT entries win over the existing ones so
  // oma-managed servers keep getting updated. Context7 entries in the host
  // config are user-owned even when an older SSOT still includes a default.
  const cursorOnly: Record<string, unknown> = { ...existing };
  const existingServers = isRecord(existing.mcpServers)
    ? existing.mcpServers
    : {};
  const mergedServers = {
    ...existingServers,
    ...(isRecord(baseConfig.mcpServers) ? baseConfig.mcpServers : {}),
  };
  if (Object.hasOwn(existingServers, "context7")) {
    mergedServers.context7 = existingServers.context7;
  }
  cursorOnly.mcpServers = mergedServers;

  const next = applyRecommendedCursorSettings(cursorOnly);

  // If a legacy symlink exists, replace it with a real file.
  if (isLegacySymlink) {
    try {
      fs.unlinkSync(cursorMcp);
    } catch {
      // already gone — no-op
    }
  }

  fs.mkdirSync(cursorDir, { recursive: true });
  fs.writeFileSync(cursorMcp, `${JSON.stringify(next, null, 2)}\n`);
}

/**
 * @deprecated Replaced by `applyCursorMcpConfig`. Kept as a thin alias for
 * any external consumers; will be removed in a future major.
 */
export function applyCursorMcpSymlink(installRoot: string): void {
  applyCursorMcpConfig(installRoot);
}
