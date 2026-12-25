/**
 * Migration 046: move an installation from Serena to OMA's own `oma-code`
 * (docs/decisions/030-oma-code-replaces-serena.md).
 *
 * The link step replaces OMA's entries in the hosts' MCP files. A Serena that
 * the user configured, all `.serena/` folders and the program itself stay.
 */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { serenaPython } from "../../io/serena-adapter.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { otherHostFolders } from "../../platform/other-host-folders.js";
import { retireSerena } from "../../platform/serena-retirement.js";
import { editConfig, openConfig } from "../../utils/config-edit.js";
import { tildePath } from "../../utils/display-path.js";
import { claudeStateFile, hostFolder } from "../../utils/host-folder.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import { OMA_CODE_SERVER, omaCodeMcpEntry } from "../../vendors/oma-code.js";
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

/** No update replaces `.agents/mcp.json`: there the user names servers, too. */
function replaceInTemplate(cwd: string): string[] {
  const path = join(cwd, ".agents", "mcp.json");
  const template = mergeBase(readJsonForMerge(path));
  if (!isRecord(template?.mcpServers)) return [];
  const { serena, ...others } = template.mcpServers;
  if (!isRecord(serena) || !isOmaSerenaEntry(serena)) return [];
  const mcpServers = { [OMA_CODE_SERVER]: omaCodeMcpEntry(), ...others };
  safeWriteJson(path, { ...template, mcpServers });
  return [".agents/mcp.json (oma-code in place of Serena)"];
}

/**
 * OMA told Claude Code to run a server named `serena` without asking. Whoever
 * adds one from now on gets asked, unless the user has a Serena of their own.
 */
function withdrawPermissions(project: string): string[] {
  const global = safeGetInstallMode() === "global";
  // Older releases knew only ~/.claude, whatever CLAUDE_CONFIG_DIR named.
  const folders = global
    ? [
        hostFolder("claude").install,
        ...otherHostFolders(project)
          .filter(({ host }) => host === "claude")
          .map(({ folder }) => folder),
      ]
    : [join(project, ".claude")];
  // The link step warns about a file that cannot be read.
  const read = (path: string) => mergeBase(readJsonForMerge(path)) ?? {};
  return folders.flatMap((folder) => {
    const { mcpServers } = read(
      global ? claudeStateFile(folder) : join(project, ".mcp.json"),
    );
    const entry = isRecord(mcpServers) ? mcpServers.serena : undefined;
    if (isRecord(entry) && !isOmaSerenaEntry(entry)) return [];

    const actions: string[] = [];
    const withdraw = (
      name: string,
      value: string,
      list: (settings: Record<string, unknown>) => unknown,
    ) => {
      const path = join(folder, name);
      const settings = read(path);
      const allowed = list(settings);
      if (!Array.isArray(allowed) || !allowed.includes(value)) return;
      allowed.splice(allowed.indexOf(value), 1);
      safeWriteJson(path, settings);
      const shown = global ? tildePath(path) : `.claude/${name}`;
      actions.push(`${shown} (removed the permission for Serena)`);
    };
    withdraw(
      "settings.json",
      "mcp__serena__*",
      ({ permissions }) => isRecord(permissions) && permissions.allow,
    );
    // Whether a server of `.mcp.json` may start at all.
    if (!global)
      withdraw(
        "settings.local.json",
        "serena",
        ({ enabledMcpjsonServers }) => enabledMcpjsonServers,
      );
    return actions;
  });
}

export const migrateSerenaToOmaCode: Migration = {
  name: "046-oma-code-replaces-serena",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const removed = [
      ...replaceInTemplate(cwd),
      ...(allowsVendor(ctx, "claude") ? withdrawPermissions(cwd) : []),
      ...retireSerena(),
    ];
    // Last: a step that failed runs again, and what is said once is not lost.
    return [...replaceChoice(cwd), ...removed];
  },
};
