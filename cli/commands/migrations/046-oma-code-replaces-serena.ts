/**
 * Migration 046: move an installation from Serena to OMA's own `oma-code`.
 *
 * Does nothing until `oma-code` is the default
 * (docs/decisions/030-oma-code-replaces-serena.md). The link step then replaces
 * OMA's entries in the hosts' MCP files. A Serena that the user configured, all
 * `.serena/` folders and the program itself stay.
 */
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { serenaPython } from "../../io/serena-adapter.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { retireSerena } from "../../platform/serena-retirement.js";
import { editConfig, openConfig } from "../../utils/config-edit.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { DEFAULT_CODE_PROVIDER } from "../../utils/providers.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import { isOmaSerenaEntry } from "../../vendors/serena.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

const PROVIDER = ["providers", "code_intelligence"];

/** The saved provider. Said once: afterwards the file names oma-code. */
function replaceChoice(cwd: string): string[] {
  const { path, doc } = openConfig(cwd);
  if (!existsSync(path) || (doc.getIn(PROVIDER) ?? "serena") !== "serena")
    return [];
  editConfig(cwd, [[PROVIDER, "oma-code"]]);
  const note = [
    "oma-code replaces Serena (code_intelligence in oma-config.yaml)",
    "New sessions use it. Open sessions keep Serena until they end.",
    "It knows symbols, references and compiler errors in TypeScript,",
    "JavaScript, Python and Dart. In other languages agents search the text.",
    "To keep Serena, add it to your agent yourself, under another name than",
    "`serena`. OMA leaves such an entry alone. A command that works for it:",
    "serena start-mcp-server --context ide --project-from-cwd",
  ];
  if (serenaPython()?.includes("serena-agent"))
    note.push("Otherwise `uv tool uninstall serena-agent` removes Serena.");
  return [note.join("\n  ")];
}

/**
 * OMA told Claude Code to run a server named `serena` without asking. Whoever
 * adds one from now on gets asked, unless the user has a Serena of their own.
 */
function withdrawPermissions(project: string): string[] {
  const global = safeGetInstallMode() === "global";
  const root = global ? homedir() : project;
  // The link step warns about a file that cannot be read.
  const read = (path: string) =>
    mergeBase(readJsonForMerge(join(root, path))) ?? {};
  const { mcpServers } = read(global ? ".claude.json" : ".mcp.json");
  const entry = isRecord(mcpServers) ? mcpServers.serena : undefined;
  if (isRecord(entry) && !isOmaSerenaEntry(entry)) return [];

  const actions: string[] = [];
  const withdraw = (
    path: string,
    value: string,
    list: (settings: Record<string, unknown>) => unknown,
  ) => {
    const settings = read(path);
    const allowed = list(settings);
    if (!Array.isArray(allowed) || !allowed.includes(value)) return;
    allowed.splice(allowed.indexOf(value), 1);
    safeWriteJson(join(root, path), settings);
    actions.push(`${path} (removed the permission for Serena)`);
  };
  withdraw(
    ".claude/settings.json",
    "mcp__serena__*",
    ({ permissions }) => isRecord(permissions) && permissions.allow,
  );
  // Whether a server of `.mcp.json` may start at all.
  if (!global)
    withdraw(
      ".claude/settings.local.json",
      "serena",
      ({ enabledMcpjsonServers }) => enabledMcpjsonServers,
    );
  return actions;
}

export const migrateSerenaToOmaCode: Migration = {
  name: "046-oma-code-replaces-serena",
  up(cwd: string, ctx?: MigrationContext): string[] {
    if (DEFAULT_CODE_PROVIDER !== "oma-code") return [];
    const removed = [
      ...(allowsVendor(ctx, "claude") ? withdrawPermissions(cwd) : []),
      ...retireSerena(),
    ];
    // Last: a step that failed runs again, and what is said once is not lost.
    return [...replaceChoice(cwd), ...removed];
  },
};
