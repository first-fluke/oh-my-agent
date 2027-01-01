import { existsSync, readdirSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { validateEventEnvelope } from "../../../../.agents/hooks/core/event-contract.ts";
import { AGENTS_STATE_DIR, agentsPathFromRoot } from "../../constants/paths.js";
import { isGitRepo, isPathGitIgnored } from "../../io/gitignore.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import {
  listSessionIds,
  readableIndexPath,
  sessionArchiveRoots,
  sessionDir,
} from "../../state/events.js";
import { isDefinition } from "../../utils/definition-link.js";
import { tildePath } from "../../utils/display-path.js";
import { hostPath, readFolders } from "../../utils/host-folder.js";
import { installCommand } from "../../utils/install-mode-text.js";
import { isRecord } from "../../utils/type-guards.js";
import {
  qwenHookApprovalState,
  qwenHookApprovalsPath,
} from "../../vendors/qwen/hook-approvals.js";
import { dispatchedHandlerIds } from "../hook/dispatch.js";
import type {
  HookOrderDoctorCheck,
  StateDoctorCheck,
  StateIndexDoctorCheck,
  StateSessionDoctorCheck,
} from "./types.js";

const EXPECTED_PROMPT_HOOKS = [
  "keyword-detector",
  "state-boundary",
  "skill-injector",
] as const;

const HOOK_SETTINGS: Array<{
  vendor: string;
  path: string;
  promptEvents: string[];
}> = [
  {
    vendor: "claude",
    path: ".claude/settings.json",
    promptEvents: ["UserPromptSubmit"],
  },
  {
    vendor: "codex",
    path: ".codex/hooks.json",
    promptEvents: ["UserPromptSubmit"],
  },
  {
    vendor: "cursor",
    path: ".cursor/hooks.json",
    promptEvents: ["UserPromptSubmit", "beforeSubmitPrompt"],
  },
  // antigravity is checked separately (collectAntigravityHookOrder): it loads
  // a named-map `.agents/hooks.json`, not settings.json event arrays.
  {
    vendor: "grok",
    path: ".grok/hooks/oma-hooks.json",
    promptEvents: ["UserPromptSubmit"],
  },
  {
    vendor: "kiro",
    path: ".kiro/settings/cli.json",
    promptEvents: ["userPromptSubmit"],
  },
  {
    vendor: "qwen",
    path: ".qwen/settings.json",
    promptEvents: ["UserPromptSubmit"],
  },
];

function parseJsonFile(
  path: string,
): { ok: true; value: unknown } | { ok: false; error: string } {
  try {
    return { ok: true, value: JSON.parse(readFileSync(path, "utf-8")) };
  } catch (error) {
    return {
      ok: false,
      error: error instanceof Error ? error.message : String(error),
    };
  }
}

function hookName(entry: unknown): string | null {
  if (!isRecord(entry)) return null;
  const rawName = entry.name;
  if (typeof rawName === "string") return rawName;
  const command = entry.command;
  if (typeof command !== "string") return null;
  const match = command.match(/([a-z-]+)\.(?:ts|js|sh)\b/);
  return match?.[1] ?? null;
}

/**
 * Handler ids one settings entry runs. An oma-hook.sh wrapper entry is a
 * single entry for the whole chain (`oma hook run` dispatches the handlers
 * in-process), so it expands to the chain the dispatcher runs for the event
 * named in its command. Any other entry is one hook, named as before.
 */
function hookNames(
  entry: unknown,
  vendor: string,
  eventName: string,
): string[] {
  if (!isRecord(entry)) return [];
  const name = typeof entry.name === "string" ? entry.name : "";
  const command = typeof entry.command === "string" ? entry.command : "";
  if (name.startsWith("oma-hook-") || command.includes("oma-hook.sh")) {
    const event = command.match(/--event\s+['"]?([\w-]+)/)?.[1] ?? eventName;
    return dispatchedHandlerIds(vendor, event);
  }
  const single = hookName(entry);
  return single ? [single] : [];
}

function eventOrder(
  settings: unknown,
  vendor: string,
  eventName: string,
): string[] {
  if (!isRecord(settings)) return [];
  const hooksRoot = settings.hooks;
  if (!isRecord(hooksRoot)) return [];
  const eventEntries = hooksRoot[eventName];
  if (!Array.isArray(eventEntries)) return [];

  const ordered: string[] = [];
  for (const eventEntry of eventEntries) {
    if (!isRecord(eventEntry)) continue;
    // Flat-entry vendors (Cursor) hold the hook object directly in the event
    // array; the others nest it in a `{ matcher, hooks: [...] }` group.
    const hooks = Array.isArray(eventEntry.hooks)
      ? eventEntry.hooks
      : [eventEntry];
    for (const hook of hooks) {
      ordered.push(...hookNames(hook, vendor, eventName));
    }
  }
  return ordered;
}

function hasExpectedOrder(order: string[]): boolean {
  let cursor = 0;
  for (const name of order) {
    if (name === EXPECTED_PROMPT_HOOKS[cursor]) cursor += 1;
    if (cursor === EXPECTED_PROMPT_HOOKS.length) return true;
  }
  return false;
}

function agentMemoryOrder(
  order: string[],
): HookOrderDoctorCheck["agentMemory"] {
  const memoryIndex = order.findIndex((name) => name.includes("agentmemory"));
  if (memoryIndex === -1) return "absent";
  const skillIndex = order.indexOf("skill-injector");
  return skillIndex !== -1 && memoryIndex > skillIndex
    ? "after-skill-injector"
    : "before-skill-injector";
}

/**
 * agy's hooks.json is a top-level map of hook NAME → event config
 * (`{ "oma-keyword-detector": { "PreInvocation": [handler, ...] } }`, written
 * by buildAgyHooksDoc) rather than the settings.json event-keyed arrays the
 * other vendors use, so it needs its own order extractor. Tool events wrap
 * handlers in `{ matcher, hooks: [...] }`; lifecycle events hold them directly.
 */
function agyHookOrder(parsed: unknown, eventName: string): string[] {
  if (!isRecord(parsed)) return [];
  const ordered: string[] = [];
  for (const spec of Object.values(parsed)) {
    if (!isRecord(spec)) continue;
    const entry = spec[eventName];
    if (!Array.isArray(entry)) continue;
    for (const item of entry) {
      const handlers =
        isRecord(item) && Array.isArray(item.hooks) ? item.hooks : [item];
      for (const handler of handlers) {
        const name = hookName(handler);
        if (name) ordered.push(name);
      }
    }
  }
  return ordered;
}

/**
 * antigravity (agy) auto-loads hooks.json from the workspace `.agents/` root
 * plus the HOME `~/.gemini/config/` and `~/.gemini/antigravity-cli/` dirs
 * (all three verified via agy load logs; see apps/cli/vendors/antigravity/hud.ts).
 * This check covers the workspace file — the one oma owns and whose chain
 * ordering matters. BEST-EFFORT: it confirms the file is well-formed and
 * ordered, not that agy executes it in the current session.
 */
function collectAntigravityHookOrder(projectDir: string): HookOrderDoctorCheck {
  const vendor = "antigravity";
  const hooksJsonPath = join(projectDir, ".agents", "hooks.json");
  if (!existsSync(hooksJsonPath)) {
    return {
      vendor,
      settingsPath: hooksJsonPath,
      configured: false,
      parseOk: true,
      order: [],
      ok: true,
      agentMemory: "absent",
    };
  }
  const parsed = parseJsonFile(hooksJsonPath);
  if (!parsed.ok) {
    return {
      vendor,
      settingsPath: hooksJsonPath,
      configured: true,
      parseOk: false,
      order: [],
      ok: false,
      agentMemory: "absent",
      error: parsed.error,
    };
  }
  const order = agyHookOrder(parsed.value, "PreInvocation");
  if (order.length === 0) {
    return {
      vendor,
      settingsPath: hooksJsonPath,
      configured: false,
      parseOk: true,
      order: [],
      ok: true,
      agentMemory: "absent",
      error: "prompt hook event not found",
    };
  }
  const memory = agentMemoryOrder(order);
  return {
    vendor,
    settingsPath: hooksJsonPath,
    configured: true,
    parseOk: true,
    promptEvent: "PreInvocation",
    order,
    ok: hasExpectedOrder(order) && memory !== "before-skill-injector",
    agentMemory: memory,
  };
}

/** The hooks of a global install are in the user folders that the hosts read. */
function collectHookOrder(projectDir: string): HookOrderDoctorCheck[] {
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : projectDir;
  const checks: HookOrderDoctorCheck[] = HOOK_SETTINGS.map((spec) => {
    const settingsPath = hostPath(nativeRoot, spec.path, global, readFolders());
    if (!existsSync(settingsPath)) {
      return {
        vendor: spec.vendor,
        settingsPath,
        configured: false,
        parseOk: true,
        order: [],
        ok: true,
        agentMemory: "absent",
      };
    }

    const parsed = parseJsonFile(settingsPath);
    if (!parsed.ok) {
      return {
        vendor: spec.vendor,
        settingsPath,
        configured: true,
        parseOk: false,
        order: [],
        ok: false,
        agentMemory: "absent",
        error: parsed.error,
      };
    }

    for (const promptEvent of spec.promptEvents) {
      const order = eventOrder(parsed.value, spec.vendor, promptEvent);
      if (order.length === 0) continue;
      // In user settings all of them can be the user's own.
      if (global && !EXPECTED_PROMPT_HOOKS.some((name) => order.includes(name)))
        continue;
      const memory = agentMemoryOrder(order);
      return {
        vendor: spec.vendor,
        settingsPath,
        configured: true,
        parseOk: true,
        promptEvent,
        order,
        ok: hasExpectedOrder(order) && memory !== "before-skill-injector",
        agentMemory: memory,
      };
    }

    return {
      vendor: spec.vendor,
      settingsPath,
      configured: false,
      parseOk: true,
      order: [],
      ok: true,
      agentMemory: "absent",
      error: "prompt hook event not found",
    };
  });

  checks.push(collectAntigravityHookOrder(projectDir));
  return checks;
}

function collectIndex(projectDir: string): StateIndexDoctorCheck {
  const path = readableIndexPath(projectDir);
  if (!existsSync(path)) {
    return {
      path,
      exists: false,
      parseOk: true,
      active: {},
      missingActive: [],
    };
  }
  const parsed = parseJsonFile(path);
  if (!parsed.ok) {
    return {
      path,
      exists: true,
      parseOk: false,
      active: {},
      missingActive: [],
      error: parsed.error,
    };
  }
  const rawActive = isRecord(parsed.value) ? parsed.value.active : undefined;
  const active = isRecord(rawActive)
    ? Object.fromEntries(
        Object.entries(rawActive).filter(
          (entry): entry is [string, string] => typeof entry[1] === "string",
        ),
      )
    : {};
  const sessionIds = new Set(listSessionIds(projectDir));
  const missingActive = Object.entries(active)
    .filter(([, sid]) => !sessionIds.has(sid))
    .map(([category, sid]) => ({ category, sid }));
  return { path, exists: true, parseOk: true, active, missingActive };
}

function countInvalidEventLines(path: string): number {
  if (!existsSync(path)) return 0;
  let invalid = 0;
  for (const line of readFileSync(path, "utf-8").split("\n")) {
    if (!line.trim()) continue;
    try {
      const parsed = JSON.parse(line);
      if (validateEventEnvelope(parsed).length > 0) {
        invalid += 1;
      }
    } catch {
      invalid += 1;
    }
  }
  return invalid;
}

function collectSessions(projectDir: string): StateSessionDoctorCheck[] {
  const sessions: StateSessionDoctorCheck[] = [];
  for (const sid of listSessionIds(projectDir)) {
    const sessionPath = sessionDir(projectDir, sid);
    const metaFile = join(sessionPath, "meta.json");
    const metaOk = !existsSync(metaFile) || parseJsonFile(metaFile).ok;
    sessions.push({
      sid,
      metaOk,
      invalidEventLines: countInvalidEventLines(
        join(sessionPath, "events.jsonl"),
      ),
    });
  }
  return sessions;
}

function countArchiveSessions(projectDir: string): number {
  let total = 0;
  for (const root of sessionArchiveRoots(projectDir)) {
    if (!existsSync(root)) continue;
    for (const bucket of readdirSync(root, { withFileTypes: true })) {
      if (!bucket.isDirectory()) continue;
      const bucketPath = join(root, bucket.name);
      total += readdirSync(bucketPath, { withFileTypes: true }).filter(
        (entry) => entry.isDirectory(),
      ).length;
    }
  }
  return total;
}

export function collectStateDoctorCheck(projectDir: string): StateDoctorCheck {
  const rootPath = agentsPathFromRoot(projectDir, AGENTS_STATE_DIR);
  const rootExists = existsSync(rootPath);
  const gitignoreSkipped = !isGitRepo(projectDir);
  const gitignored = gitignoreSkipped
    ? false
    : isPathGitIgnored(rootPath, projectDir);
  const index = collectIndex(projectDir);
  const sessions = collectSessions(projectDir);
  const archiveSessions = countArchiveSessions(projectDir);
  const hookOrder = collectHookOrder(projectDir);

  const issues: string[] = [];
  if (rootExists && !gitignoreSkipped && !gitignored) {
    issues.push(
      isDefinition(projectDir, join(projectDir, ".gitignore"))
        ? `.agents/state/ is not gitignored. Replace the link at .gitignore before running \`${installCommand("oma link")}\`.`
        : `.agents/state/ is not gitignored (re-run \`${installCommand("oma install")}\` or \`${installCommand("oma link")}\` to add it)`,
    );
  }
  if (!index.parseOk) issues.push("state index is corrupt");
  for (const active of index.missingActive) {
    issues.push(
      `active state session missing: ${active.category}=${active.sid}`,
    );
  }
  for (const session of sessions) {
    if (!session.metaOk) issues.push(`state meta is corrupt: ${session.sid}`);
    if (session.invalidEventLines > 0) {
      issues.push(
        `state events contain ${session.invalidEventLines} invalid line(s): ${session.sid}`,
      );
    }
  }
  for (const check of hookOrder) {
    if (!check.configured) continue;
    if (!check.parseOk) {
      issues.push(`hook settings are corrupt: ${check.vendor}`);
    } else if (!check.ok) {
      issues.push(`hook order invalid: ${check.vendor}`);
    }
  }
  // Qwen withholds project hooks until that exact configuration is approved
  // in ~/.qwen/hookApprovals.json (`oma link qwen` records it for oma hooks).
  // The hooks in its user settings need no approval.
  if (
    safeGetInstallMode() === "project" &&
    hookOrder.some((check) => check.vendor === "qwen" && check.configured)
  ) {
    const approval = qwenHookApprovalState(projectDir);
    const approvals = tildePath(qwenHookApprovalsPath());
    if (approval === "pending") {
      issues.push(
        `qwen project hooks are not approved in ${approvals} (run \`oma link qwen\`, or review them with /hooks in Qwen Code)`,
      );
    } else if (approval === "rejected") {
      issues.push(
        `qwen project hooks were rejected in Qwen Code (remove the entry from ${approvals} to reconsider)`,
      );
    }
  }

  return {
    rootPath,
    rootExists,
    gitignored,
    gitignoreSkipped,
    index,
    sessions,
    archiveSessions,
    issues,
    hookOrder,
  };
}
