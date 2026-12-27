/**
 * Migration 046: move an installation from Serena to OMA's own `oma-code`
 * (docs/decisions/030-oma-code-replaces-serena.md).
 *
 * The link step replaces OMA's entries in the hosts' MCP files. A Serena that
 * the user configured, all `.serena/` folders and the program itself stay.
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { serenaPython } from "../../io/serena-adapter.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { otherHostFolders } from "../../platform/other-host-folders.js";
import { retireSerena } from "../../platform/serena-retirement.js";
import { editConfig, openConfig } from "../../utils/config-edit.js";
import { tildePath } from "../../utils/display-path.js";
import { claudeStateFile, hostFolder } from "../../utils/host-folder.js";
import { mergeBase, readJsonForMerge } from "../../utils/merge-read.js";
import { safeReadJson } from "../../utils/safe-json.js";
import { atomicWriteFileSync, safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import { OMA_CODE_SERVER, omaCodeMcpEntry } from "../../vendors/oma-code.js";
import { isOmaSerenaEntry } from "../../vendors/serena.js";
import type { Migration } from "./index.js";
import {
  allowsNoVendor,
  allowsVendor,
  type MigrationContext,
} from "./vendor-scope.js";

const PROVIDER = ["providers", "code_intelligence"];

/**
 * Version 29 first shipped 046. Migrations run before and after copying assets,
 * and on every subsequent update. Remember the choice transition separately
 * for unversioned projects and interrupted upgrades still stamped as v28.
 */
const choiceMarker = (cwd: string) =>
  join(cwd, ".agents", "state", "046-code-provider");

function hasMigratedChoice(cwd: string): boolean {
  const manifest = safeReadJson<{ version?: string }>(
    join(cwd, ".agents", "skills", "_version.json"),
  );
  const major = Number.parseInt(manifest?.version ?? "", 10);
  return major >= 29 || existsSync(choiceMarker(cwd));
}

function replaceChoice(cwd: string, selected = false): string[] {
  const { path, doc } = openConfig(cwd);
  if (!existsSync(path)) return [];
  const legacy = !selected && (doc.getIn(PROVIDER) ?? "serena") === "serena";
  if (legacy) editConfig(cwd, [[PROVIDER, "oma-code"]]);
  atomicWriteFileSync(choiceMarker(cwd), "29\n");
  if (!legacy) return [];
  const note = [
    "oma-code replaces Serena (code_intelligence in oma-config.yaml)",
    "New sessions use it. Open sessions keep Serena until they end.",
    "It knows symbols, references and compiler errors in TypeScript,",
    "JavaScript, Python and Dart. In other languages agents search the text.",
    "To opt back in, install serena on PATH and run",
    "`oma install --code-intelligence serena`.",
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

/** A part of a page that OMA wrote once for the project's stack. */
const SHORTCUTS = new RegExp(
  [
    "",
    "## Serena MCP Shortcuts",
    '- `find_symbol\\("create_todo"\\)`: Locate existing function',
    '- `get_symbols_overview\\("app/api"\\)`: List all endpoints',
    '- `find_referencing_symbols\\("User"\\)`: Find all usages of a model',
    // Not where the user has added to it.
    "(?=\r?\n|$)",
  ].join("\r?\n"),
);

/** No update replaces the page, because projects change it. */
function removeShortcuts(cwd: string): string[] {
  const page = ".agents/skills/oma-backend/stack/tech-stack.md";
  const path = join(cwd, page);
  if (!existsSync(path)) return [];
  const text = readFileSync(path, "utf8");
  const others = text.replace(SHORTCUTS, "");
  if (others === text) return [];
  atomicWriteFileSync(path, others);
  return [`${page} (removed the part about Serena's tools)`];
}

/**
 * OMA let Claude Code use a server named `serena` without asking. That moves to
 * oma-code unless Serena is now explicitly selected or user-configured.
 */
function movePermissions(project: string): string[] {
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
    const move = (
      name: string,
      form: (server: string) => string,
      list: (settings: Record<string, unknown>) => unknown,
    ) => {
      const path = join(folder, name);
      const settings = read(path);
      const allowed = list(settings);
      if (!Array.isArray(allowed)) return;
      const at = allowed.indexOf(form("serena"));
      if (at < 0) return;
      const next = form(OMA_CODE_SERVER);
      allowed.splice(at, 1, ...(allowed.includes(next) ? [] : [next]));
      safeWriteJson(path, settings);
      const shown = global ? tildePath(path) : `.claude/${name}`;
      actions.push(`${shown} (oma-code in place of Serena)`);
    };
    move(
      "settings.json",
      (server) => `mcp__${server}__*`,
      ({ permissions }) => isRecord(permissions) && permissions.allow,
    );
    // Whether a server of `.mcp.json` may start at all.
    if (!global)
      move(
        "settings.local.json",
        (server) => server,
        ({ enabledMcpjsonServers }) => enabledMcpjsonServers,
      );
    return actions;
  });
}

export const migrateSerenaToOmaCode: Migration = {
  name: "046-oma-code-replaces-serena",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const migrated = hasMigratedChoice(cwd);
    const optedIn =
      (migrated || ctx?.providerSelected) &&
      openConfig(cwd).doc.getIn(PROVIDER) === "serena";
    // A project that no longer selects Claude Code can still have OMA's hooks
    // for it, and `.mcp.json` belongs to other hosts as well.
    const changesClaude =
      safeGetInstallMode() === "global"
        ? allowsVendor(ctx, "claude")
        : !allowsNoVendor(ctx);
    const done = [
      ...(optedIn ? [] : replaceInTemplate(cwd)),
      ...removeShortcuts(cwd),
      ...(changesClaude && !optedIn ? movePermissions(cwd) : []),
      ...retireSerena(),
    ];
    // Last: a step that failed runs again, and what is said once is not lost.
    return migrated
      ? done
      : [...replaceChoice(cwd, ctx?.providerSelected), ...done];
  },
};
