import { existsSync, readFileSync } from "node:fs";
import { shellQuote } from "../../platform/hooks-composer/hook-command.js";
import {
  ensureGlobalHookWrapper,
  globalHookWrapperPath,
  removeOldVendorWrapper,
} from "../../platform/hooks-composer/oma-hook-wrapper.js";
import {
  safeGetInstallMode,
  safeGetInstallRoot,
} from "../../platform/install-context.js";
import { hostPath } from "../../utils/host-folder.js";
import { linkTextInTheWay } from "../../utils/link-text.js";
import { readJsonMergeBaseOrWarn } from "../../utils/merge-read.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";
export const KIRO_PROJECT_SETTINGS_PATH = ".kiro/settings/cli.json";
export const KIRO_PROJECT_OMA_HOOKS_AGENT_PATH = ".kiro/agents/oma-hooks.json";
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
      // diagnostic-feedback: every edit tool.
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

/** A file of Kiro in the project `cwd`, or in Kiro's own folder below HOME. */
export function kiroPath(cwd: string, path: string): string {
  return hostPath(cwd, path, safeGetInstallMode() === "global");
}

function kiroOmaHooksAgent(
  _cwd: string,
  sourceDir: string = safeGetInstallRoot(),
) {
  if (safeGetInstallMode() !== "global") return OMA_KIRO_HOOKS_AGENT;
  const wrapper = shellQuote(globalHookWrapperPath(sourceDir));
  return {
    ...OMA_KIRO_HOOKS_AGENT,
    hooks: Object.fromEntries(
      Object.entries(OMA_KIRO_HOOKS_AGENT.hooks).map(([event, entries]) => [
        event,
        entries.map((entry) => ({
          ...entry,
          command: entry.command.replace(
            ".kiro/hooks/oma-hook.sh",
            () => wrapper,
          ),
        })),
      ]),
    ),
  };
}

export function needsKiroOmaHooksAgentUpdate(
  cwd: string,
  sourceDir: string = safeGetInstallRoot(),
): boolean {
  const agent = readJson(kiroPath(cwd, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH));
  return (
    JSON.stringify(agent.hooks) !==
    JSON.stringify(kiroOmaHooksAgent(cwd, sourceDir).hooks)
  );
}

/**
 * Kiro CLI reads hooks from agent configuration files, not from
 * `.kiro/settings/cli.json`. Install a local default agent so ordinary
 * `kiro-cli chat` runs the OMA prompt/boundary/injection chain.
 */
export function applyKiroOmaHooksAgent(
  cwd: string,
  sourceDir: string = safeGetInstallRoot(),
): void {
  const global = safeGetInstallMode() === "global";
  if (global) {
    ensureGlobalHookWrapper(sourceDir);
  } else if (
    [".kiro/hooks/oma-hook.sh", KIRO_PROJECT_OMA_HOOKS_AGENT_PATH].some(
      (path) => linkTextInTheWay(kiroPath(cwd, path)),
    )
  ) {
    // The hooks need the wrapper, and the settings name the agent.
    return;
  }
  if (needsKiroOmaHooksAgentUpdate(cwd, sourceDir)) {
    writeJson(
      kiroPath(cwd, KIRO_PROJECT_OMA_HOOKS_AGENT_PATH),
      kiroOmaHooksAgent(cwd, sourceDir),
    );
  }
  if (global) {
    removeOldVendorWrapper(kiroPath(cwd, ".kiro/hooks"));
  }

  const settingsPath = kiroPath(cwd, KIRO_PROJECT_SETTINGS_PATH);
  const settings = readJsonMergeBaseOrWarn(settingsPath);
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
