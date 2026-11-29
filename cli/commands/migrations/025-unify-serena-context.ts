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
  const guidance = [
    "For Serena, use `find_file`, `search_for_pattern`, `get_symbols_overview`, and `find_symbol`.",
    "For Serena, call `serena_repl` with the session ID from `initial_instructions`. Use `s.fs` for path and text queries and `s.lsp` for symbols.",
  ] as const;
  const edits: Record<string, readonly (readonly [string, string])[]> = {
    "oma-backend/SKILL.md": [guidance],
    "oma-db/SKILL.md": [guidance],
    "oma-debug/SKILL.md": [guidance],
    "oma-frontend/SKILL.md": [
      guidance,
      [
        "(for example with `find_referencing_symbols`)",
        "using the configured code-intelligence provider",
      ],
    ],
    "oma-mobile/SKILL.md": [guidance],
    "oma-backend/resources/error-playbook.md": [
      [
        "check the directory structure with `get_symbols_overview`",
        "inspect its symbols with `s.lsp.get_symbols_overview` in Serena REPL",
      ],
      [
        'use `search_for_pattern("class ClassName")` to find the new location',
        "search for the class name to find the new location",
      ],
      [
        '`find_symbol("test_function_name")` to read the test code',
        "Locate the failing test by name and read its implementation",
      ],
    ],
    "oma-debug/resources/error-playbook.md": [
      [
        '`find_referencing_symbols("fixedFunction")` to check all callers',
        "Find all callers of the changed function",
      ],
      [
        '`search_for_pattern("suspicious_pattern")` to find related code',
        "Search for the suspicious pattern to find related code",
      ],
    ],
    "oma-debug/resources/execution-protocol.md": [
      [
        'Check for similar patterns elsewhere: `search_for_pattern("same_bug_pattern")`',
        "Search the project for the same bug pattern",
      ],
    ],
    "oma-frontend/resources/error-playbook.md": [
      [
        'use `search_for_pattern("export.*ComponentName")` to find actual path',
        "search for the component export to find the correct path",
      ],
      [
        '`find_symbol("ComponentName")` to check current implementation',
        "Locate the component by name and check its implementation",
      ],
    ],
    "oma-frontend/resources/tech-stack.md": [
      [
        "These examples apply only when Serena is the configured provider and its tools are available.",
        "Run these examples in `serena_repl` when Serena is the configured provider.",
      ],
      [
        '`find_symbol("ComponentName")`',
        '`s.lsp.find_symbol("ComponentName")`',
      ],
      [
        '`get_symbols_overview("src/components")`: list all components',
        '`s.lsp.get_symbols_overview("src/components/Button.tsx")`: inspect the symbols in the component file',
      ],
      [
        '`find_referencing_symbols("Button")`',
        '`s.lsp.find_referencing_symbols("Button", "src/components/Button.tsx")`',
      ],
    ],
    "oma-qa/resources/error-playbook.md": [
      [
        '`search_for_pattern("password|secret|token|api_key")`',
        "`password|secret|token|api_key`",
      ],
      [
        '`search_for_pattern("execute|eval|innerHTML")`',
        "`execute|eval|innerHTML`",
      ],
    ],
    "_shared/runtime/memory-protocol.md": [
      ["(e.g. `ls` / `list_dir`)", "(e.g. `ls`)"],
      [
        "Do NOT use Serena's MCP `write_memory` / `read_memory` for workflow state or result reports.",
        "Store workflow state and result reports in files.",
      ],
    ],
  };
  const actions: string[] = [];
  for (const [relative, replacements] of Object.entries(edits)) {
    const path = join(cwd, ".agents", "skills", relative);
    if (!existsSync(path)) continue;
    const content = readFileSync(path, "utf-8");
    let updated = content;
    for (const [from, to] of replacements) updated = updated.replace(from, to);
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
