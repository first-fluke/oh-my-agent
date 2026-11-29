/**
 * Migration 025: converge every OMA-managed Serena client on one context.
 *
 * Existing launchers and tool catalogs are reconciled to the current interface.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { parse as parseToml, stringify as stringifyToml } from "smol-toml";
import type { CliVendor } from "../../types/index.js";
import { isRecord } from "../../utils/type-guards.js";
import {
  OMA_SERENA_CONTEXT,
  OMA_SERENA_TOOLS,
  withSerenaContext,
  withSerenaRepl,
} from "../../vendors/serena.js";
import type { Migration } from "./index.js";
import { allowsVendor, type MigrationContext } from "./vendor-scope.js";

interface SerenaEntry {
  command?: unknown;
  args?: unknown;
  [key: string]: unknown;
}

function migrateSerenaEntry(entry: unknown): SerenaEntry | null {
  if (!isRecord(entry) || !Array.isArray(entry.args)) return null;
  const index = entry.args.indexOf("--context");
  const isManagedLauncher =
    entry.command === "serena" ||
    (entry.command === "oma" && entry.args.includes("bridge"));
  if (!isManagedLauncher) return null;
  const currentContext =
    index !== -1 && typeof entry.args[index + 1] === "string"
      ? entry.args[index + 1]
      : OMA_SERENA_CONTEXT;
  const migrated = withSerenaRepl(
    withSerenaContext(entry as SerenaEntry, currentContext),
  );
  return migrated === entry ? null : migrated;
}

function arraysEqual(left: unknown, right: readonly string[]): boolean {
  return (
    Array.isArray(left) &&
    left.length === right.length &&
    left.every((value, index) => value === right[index])
  );
}

function syncSerenaCatalog(parsed: Record<string, unknown>): boolean {
  if (!isRecord(parsed.mcpServers)) return false;
  const serena = parsed.mcpServers.serena;
  if (!isRecord(serena)) return false;
  if (!Array.isArray(serena.args)) return false;
  const contextIndex = serena.args.indexOf("--context");
  if (serena.args[contextIndex + 1] !== OMA_SERENA_CONTEXT) return false;

  let changed = false;
  if (!arraysEqual(serena.available_tools, OMA_SERENA_TOOLS)) {
    serena.available_tools = [...OMA_SERENA_TOOLS];
    changed = true;
  }

  if (!isRecord(parsed.toolGroups)) return changed;
  for (const obsolete of [
    "code-analysis",
    "code-diagnostics",
    "code-edit",
    "file-ops",
    "serena-support",
    "project",
    "thinking",
    "memory",
  ]) {
    if (obsolete in parsed.toolGroups) {
      delete parsed.toolGroups[obsolete];
      changed = true;
    }
  }
  return changed;
}

function migrateJsonFile(path: string, syncCatalog: boolean): boolean {
  if (!existsSync(path)) return false;
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(path, "utf-8"));
  } catch {
    return false;
  }
  if (!isRecord(parsed) || !isRecord(parsed.mcpServers)) return false;

  let changed = false;
  const migrated = migrateSerenaEntry(parsed.mcpServers.serena);
  if (migrated) {
    parsed.mcpServers.serena = migrated;
    changed = true;
  }
  if (syncCatalog && syncSerenaCatalog(parsed)) changed = true;
  if (!changed) return false;

  writeFileSync(path, `${JSON.stringify(parsed, null, 2)}\n`, "utf-8");
  return true;
}

function migrateTomlFile(path: string): boolean {
  if (!existsSync(path)) return false;
  let parsed: Record<string, unknown>;
  try {
    parsed = parseToml(readFileSync(path, "utf-8")) as Record<string, unknown>;
  } catch {
    return false;
  }
  if (!isRecord(parsed.mcp_servers)) return false;
  const migrated = migrateSerenaEntry(parsed.mcp_servers.serena);
  if (!migrated) return false;

  parsed.mcp_servers.serena = migrated;
  writeFileSync(path, `${stringifyToml(parsed)}\n`, "utf-8");
  return true;
}

function migrateSerenaSkillGuidance(cwd: string): string[] {
  const search =
    "For Serena, use `find_file`, `search_for_pattern`, `get_symbols_overview`, and `find_symbol`.";
  const repl =
    "For Serena, call `serena_repl` with the session ID from `initial_instructions`. Use `s.fs` for path and text queries and `s.lsp` for symbols.";
  const edits = [
    ...["backend", "db", "debug", "frontend", "mobile"].map((skill) => ({
      relative: `oma-${skill}/SKILL.md`,
      search,
      repl,
    })),
    {
      relative: "oma-backend/resources/error-playbook.md",
      search: "check the directory structure with `get_symbols_overview`",
      repl: "inspect its symbols with `s.lsp.get_symbols_overview` in Serena REPL",
    },
  ];
  const actions: string[] = [];
  for (const { relative, search, repl } of edits) {
    const path = join(cwd, ".agents", "skills", relative);
    if (!existsSync(path)) continue;
    const content = readFileSync(path, "utf-8");
    const updated = content.replace(search, repl);
    if (updated === content) continue;
    writeFileSync(path, updated, "utf-8");
    actions.push(`.agents/skills/${relative} (Serena REPL guidance)`);
  }
  return actions;
}

export const migrateUnifiedSerenaContext: Migration = {
  name: "025-unify-serena-context",
  up(cwd: string, ctx?: MigrationContext): string[] {
    const actions = migrateSerenaSkillGuidance(cwd);
    const note = "serena context unified";
    const jsonTargets: Array<{
      path: string;
      label: string;
      vendor?: CliVendor;
      catalog?: boolean;
    }> = [
      {
        path: join(cwd, ".agents", "mcp.json"),
        label: ".agents/mcp.json",
        catalog: true,
      },
      {
        path: join(cwd, ".agents", "mcp_config.json"),
        label: ".agents/mcp_config.json",
      },
      { path: join(cwd, ".mcp.json"), label: ".mcp.json", vendor: "claude" },
      {
        path: join(cwd, ".qwen", "settings.json"),
        label: ".qwen/settings.json",
        vendor: "qwen",
      },
      {
        path: join(cwd, ".cursor", "mcp.json"),
        label: ".cursor/mcp.json",
        vendor: "cursor",
      },
      {
        path: join(cwd, ".kiro", "settings", "cli.json"),
        label: ".kiro/settings/cli.json",
        vendor: "kiro",
      },
      {
        path: join(cwd, ".kimi-code", "mcp.json"),
        label: ".kimi-code/mcp.json",
        vendor: "kimi",
      },
      {
        path: join(homedir(), ".claude.json"),
        label: "~/.claude.json",
        vendor: "claude",
      },
      {
        path: join(homedir(), ".kimi-code", "mcp.json"),
        label: "~/.kimi-code/mcp.json",
        vendor: "kimi",
      },
    ];

    for (const target of jsonTargets) {
      if (target.vendor && !allowsVendor(ctx, target.vendor)) continue;
      if (migrateJsonFile(target.path, target.catalog === true)) {
        actions.push(`${target.label} (${note})`);
      }
    }

    const tomlTargets: Array<{
      path: string;
      label: string;
      vendor: CliVendor;
    }> = [
      {
        path: join(cwd, ".codex", "config.toml"),
        label: ".codex/config.toml",
        vendor: "codex",
      },
      {
        path: join(cwd, ".grok", "config.toml"),
        label: ".grok/config.toml",
        vendor: "grok",
      },
      {
        path: join(homedir(), ".grok", "config.toml"),
        label: "~/.grok/config.toml",
        vendor: "grok",
      },
    ];

    for (const target of tomlTargets) {
      if (!allowsVendor(ctx, target.vendor)) continue;
      if (migrateTomlFile(target.path)) {
        actions.push(`${target.label} (${note})`);
      }
    }

    return actions;
  },
};
