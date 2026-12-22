/**
 * Migration 026: reconcile OMA's legacy global Codex Serena launcher.
 *
 * Codex merges its user config (`~/.codex/config.toml`) with a project's
 * `.codex/config.toml`. A same-named project server wins, but the legacy uvx
 * launcher remains active in directories that do not have a project config.
 * Repair the exact OMA-owned `uvx --from git+…/serena` shape during a project
 * update, while preserving every unrelated user-global setting.
 */
import { existsSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { serenaTransportMode } from "../../utils/config.js";
import { isRecord } from "../../utils/type-guards.js";
import { browserMcpDocument } from "../../vendors/browser-mcp-document.js";
import { refreshSerenaEntry, serenaMcpEntry } from "../../vendors/serena.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

export const migrateGlobalCodexSerenaTransport: Migration = {
  name: "026-global-codex-serena-transport",
  up(cwd: string, ctx?: MigrationContext): string[] {
    if (!allowsVendor(ctx, "codex")) return [];

    const configPath = join(homedir(), ".codex", "config.toml");
    if (!existsSync(configPath)) return [];

    const key = ["mcp_servers", "serena"];
    let doc: ReturnType<typeof browserMcpDocument>;
    let entry: unknown;
    try {
      doc = browserMcpDocument({ path: configPath, keys: [], format: "toml" });
      entry = doc.get(key);
    } catch {
      return [];
    }
    if (!isRecord(entry) || entry.command !== "uvx") return [];
    const launcher = serenaMcpEntry("ide", serenaTransportMode(cwd));
    const updated = refreshSerenaEntry(entry, { ...launcher });
    if (updated === entry) return [];

    doc.set(key, { startup_timeout_sec: 90, ...updated });
    const change = doc.result();
    if (!change) return [];
    writeFileSync(configPath, change.content, "utf-8");
    return ["~/.codex/config.toml (legacy Serena launcher → OMA bridge)"];
  },
};
