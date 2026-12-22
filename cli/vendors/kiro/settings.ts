import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { shellQuote } from "../../platform/hooks-composer/hook-command.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { serenaTransportMode } from "../../utils/config.js";
import { readJsonMergeBaseOrWarn } from "../../utils/merge-read.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
import {
  hasPinnedLocalSerenaBridge,
  hasSerenaDashboardOpenDisabled,
  hasStaleSerenaTransport,
  RECOMMENDED_CHROME_DEVTOOLS_MCP,
  type SerenaMcpEntry,
  serenaMcpEntry,
  withSerenaDashboardOpenDisabled,
} from "../serena.js";

export const KIRO_PROJECT_SETTINGS_PATH = ".kiro/settings/cli.json";
export const KIRO_PROJECT_MCP_PATH = ".kiro/settings/mcp.json";
export const KIRO_PROJECT_OMA_HOOKS_AGENT_PATH = ".kiro/agents/oma-hooks.json";
export const KIRO_GLOBAL_SETTINGS_PATH = join(
  homedir(),
  ".kiro",
  "settings",
  "cli.json",
);

export const RECOMMENDED_KIRO_MCP = {
  "chrome-devtools": RECOMMENDED_CHROME_DEVTOOLS_MCP,
  get serena(): SerenaMcpEntry {
    return serenaMcpEntry("ide", serenaTransportMode());
  },
};

export const OMA_KIRO_HOOKS_AGENT_NAME = "oma-hooks";

/**
 * Kiro tools that edit a file: `fs_write` (2.x and V3), plus V3's
 * `str_replace` and `fs_append` (kiro.dev/docs/tools; `delete_file` only
 * shrinks the tree, so it is not tracked). One exact id per hook entry, so a
 * 2.x exact-name matcher and a V3 regex/tag matcher both fire once.
 */
export const KIRO_EDIT_TOOLS = ["fs_write", "str_replace", "fs_append"];

const OMA_KIRO_HOOKS_AGENT = {
  name: OMA_KIRO_HOOKS_AGENT_NAME,
  description: "Default Kiro CLI agent with oh-my-agent hook context enabled.",
  prompt:
    "You are Kiro CLI running in an oh-my-agent workspace. Follow project instructions and use hook-provided context when present.",
  includeMcpJson: true,
  // Hooks route through oma-hook.sh → `oma hook run` (design 019): handler .ts
  // files are no longer materialized in .kiro/hooks/, so per-script `bun`
  // commands would point at missing files. One wrapper call runs the whole
  // in-process chain for the event.
  hooks: {
    userPromptSubmit: [
      {
        command:
          "bash .kiro/hooks/oma-hook.sh --vendor kiro --event userPromptSubmit",
      },
    ],
    preToolUse: [
      {
        matcher: "execute_bash",
        command:
          "bash .kiro/hooks/oma-hook.sh --vendor kiro --event preToolUse --matcher shell",
      },
      // diagnostic-feedback baselines: every edit tool (KIRO_EDIT_TOOLS).
      ...KIRO_EDIT_TOOLS.map((matcher) => ({
        matcher,
        command: `bash .kiro/hooks/oma-hook.sh --vendor kiro --event preToolUse --matcher ${matcher}`,
      })),
    ],
    postToolUse: [
      // refactor-guard / diagnostic-feedback: every edit tool.
      ...KIRO_EDIT_TOOLS.map((matcher) => ({
        matcher,
        command: `bash .kiro/hooks/oma-hook.sh --vendor kiro --event postToolUse --matcher ${matcher}`,
      })),
      // skill-route: skill loads. One exact tool id per entry so a Kiro 2.x
      // build (exact-name/glob matchers) and V3 (regex/tag matchers) both
      // fire once: fs_read (2.x), read_file (V3), execute_bash (both),
      // disclose_context (V3 skill activation).
      ...["fs_read", "read_file", "execute_bash", "disclose_context"].map(
        (matcher) => ({
          matcher,
          command: `bash .kiro/hooks/oma-hook.sh --vendor kiro --event postToolUse --matcher ${matcher}`,
        }),
      ),
    ],
    stop: [
      { command: "bash .kiro/hooks/oma-hook.sh --vendor kiro --event stop" },
    ],
  },
};

type JsonRecord = Record<string, unknown>;

function readJson(path: string): JsonRecord {
  if (!existsSync(path)) return {};
  try {
    const parsed = JSON.parse(readFileSync(path, "utf-8"));
    return isRecord(parsed) ? parsed : {};
  } catch {
    return {};
  }
}

function writeJson(path: string, data: JsonRecord): void {
  safeWriteJson(path, data);
}

/**
 * Kiro's `cli.json` and `mcp.json` are user-owned. Null when the file exists
 * but does not parse: callers skip their write instead of rewriting the file
 * from `{}`.
 */
function readUserSettings(path: string): JsonRecord | null {
  return readJsonMergeBaseOrWarn(path);
}

const kiroServers = (settings: JsonRecord | null): JsonRecord =>
  isRecord(settings?.mcpServers) ? settings.mcpServers : {};

/**
 * OMA's servers that earlier releases wrote to `cli.json`. Kiro reads MCP
 * servers only from `mcp.json` (kiro.dev/docs/mcp/configuration), so they
 * never loaded from there.
 */
function misplacedKiroServers(cwd: string): JsonRecord {
  const servers = kiroServers(
    readUserSettings(join(cwd, KIRO_PROJECT_SETTINGS_PATH)),
  );
  return Object.fromEntries(
    ["chrome-devtools", "serena"]
      .filter((name) => servers[name] !== undefined)
      .map((name) => [name, servers[name]]),
  );
}

/**
 * Returns true if Kiro's `mcp.json` needs OMA's MCP entries added or repaired,
 * or `cli.json` still holds them.
 */
export function needsKiroMcpUpdate(cwd: string): boolean {
  const settings = readUserSettings(join(cwd, KIRO_PROJECT_MCP_PATH));
  if (!settings) return false;
  if (Object.keys(misplacedKiroServers(cwd)).length > 0) return true;
  const mcp = kiroServers(settings);
  const chromeDevtools = isRecord(mcp["chrome-devtools"])
    ? mcp["chrome-devtools"]
    : {};
  const serena = isRecord(mcp.serena) ? mcp.serena : {};
  if (
    !(
      typeof chromeDevtools.command === "string" ||
      typeof chromeDevtools.url === "string"
    )
  ) {
    return true;
  }
  if (hasStaleSerenaTransport(serena, serenaTransportMode())) return true;
  return !(
    (typeof serena.command === "string" || typeof serena.url === "string") &&
    hasSerenaDashboardOpenDisabled(serena)
  );
}

/**
 * Writes OMA's MCP entries into `.kiro/settings/mcp.json`, moving the ones an
 * earlier release left in `cli.json`. Other servers in either file stay.
 */
export function applyKiroProjectMcp(cwd: string): void {
  if (!needsKiroMcpUpdate(cwd)) return;

  const path = join(cwd, KIRO_PROJECT_MCP_PATH);
  const settings = readUserSettings(path);
  if (!settings) return;
  const misplaced = misplacedKiroServers(cwd);
  const currentMcp = { ...misplaced, ...kiroServers(settings) };
  const currentSerena = isRecord(currentMcp.serena) ? currentMcp.serena : {};

  writeJson(path, {
    ...settings,
    mcpServers: {
      ...currentMcp,
      "chrome-devtools":
        currentMcp["chrome-devtools"] ??
        RECOMMENDED_KIRO_MCP["chrome-devtools"],
      serena: withSerenaDashboardOpenDisabled({
        ...currentSerena,
        ...RECOMMENDED_KIRO_MCP.serena,
        ...(hasPinnedLocalSerenaBridge(currentSerena) &&
        currentSerena.env !== undefined
          ? { env: currentSerena.env }
          : {}),
      }),
    },
  });

  if (Object.keys(misplaced).length === 0) return;
  const cliPath = join(cwd, KIRO_PROJECT_SETTINGS_PATH);
  const cliSettings = readUserSettings(cliPath);
  if (!cliSettings) return;
  const kept = kiroServers(cliSettings);
  for (const name of Object.keys(misplaced)) delete kept[name];
  if (Object.keys(kept).length === 0) delete cliSettings.mcpServers;
  writeJson(cliPath, cliSettings);
}

function kiroOmaHooksAgent(cwd: string) {
  if (safeGetInstallMode() !== "global") return OMA_KIRO_HOOKS_AGENT;
  const wrapper = shellQuote(join(cwd, ".kiro", "hooks", "oma-hook.sh"));
  return {
    ...OMA_KIRO_HOOKS_AGENT,
    hooks: Object.fromEntries(
      Object.entries(OMA_KIRO_HOOKS_AGENT.hooks).map(([event, entries]) => [
        event,
        entries.map((entry) => ({
          ...entry,
          command: entry.command.replace(".kiro/hooks/oma-hook.sh", wrapper),
        })),
      ]),
    ),
  };
}

export function needsKiroOmaHooksAgentUpdate(cwd: string): boolean {
  const agentPath = join(cwd, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH);
  const agent = readJson(agentPath);
  return (
    JSON.stringify(agent.hooks) !== JSON.stringify(kiroOmaHooksAgent(cwd).hooks)
  );
}

/**
 * Kiro CLI reads hooks from agent configuration files, not from
 * `.kiro/settings/cli.json`. Install a local default agent so ordinary
 * `kiro-cli chat` runs the OMA prompt/boundary/injection chain.
 */
export function applyKiroOmaHooksAgent(cwd: string): void {
  const agentPath = join(cwd, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH);
  if (needsKiroOmaHooksAgentUpdate(cwd)) {
    writeJson(agentPath, kiroOmaHooksAgent(cwd));
  }

  const settingsPath = join(cwd, KIRO_PROJECT_SETTINGS_PATH);
  const settings = readUserSettings(settingsPath);
  if (!settings) return;
  let changed = false;

  if (
    typeof settings["chat.defaultAgent"] !== "string" ||
    settings["chat.defaultAgent"].length === 0
  ) {
    settings["chat.defaultAgent"] = OMA_KIRO_HOOKS_AGENT_NAME;
    changed = true;
  }

  const chat = isRecord(settings.chat) ? settings.chat : null;
  if (chat?.defaultAgent === OMA_KIRO_HOOKS_AGENT_NAME) {
    delete chat.defaultAgent;
    if (Object.keys(chat).length === 0) {
      delete settings.chat;
    }
    changed = true;
  }

  if (changed) {
    writeJson(settingsPath, settings);
  }
}
