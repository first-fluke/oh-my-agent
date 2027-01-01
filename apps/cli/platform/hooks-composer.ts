import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isDefinition } from "../utils/definition-link.js";
import { supportsHookFront } from "../utils/hook-protocol.js";
import { hostPath } from "../utils/host-folder.js";
import { linkTextInTheWay } from "../utils/link-text.js";
import { loadProviders } from "../utils/providers.js";
import { atomicWriteFileSync } from "../utils/safe-write.js";
import { mergeQoderSettings } from "../vendors/qoder/settings.js";
import { withQwenHookEvents } from "../vendors/qwen/hooks.js";
import { SERENA_SEARCH_TOOLS } from "../vendors/serena.js";
import {
  backgroundHost,
  foregroundMatcher,
  shellHookGroups,
} from "./hooks-composer/background-hooks.js";
import { withDiagnosticFeedbackHookEvents } from "./hooks-composer/diagnostic-feedback.js";
import { foregroundGroups } from "./hooks-composer/foreground-hooks.js";
import {
  buildCodexWindowsHookCmd,
  buildHookCmd,
  buildOmaHookCmd,
  mergeMatchers,
  OMA_HOOK_WRAPPER_FILENAME,
  shellQuote,
} from "./hooks-composer/hook-command.js";
import { withLifecycleHookEvents } from "./hooks-composer/lifecycle.js";
import {
  customHookWrapper,
  ensureGlobalHookWrapper,
  generateOmaHookWrapper,
  globalHookDir,
  globalHookWrapperPath,
  removeOldVendorWrapper,
} from "./hooks-composer/oma-hook-wrapper.js";
import { removeHookCopies } from "./hooks-composer/script-copy.js";
import { mergeIntoSettings } from "./hooks-composer/settings-merge.js";
import type { HookVariant } from "./hooks-composer/variant-types.js";
import { windowsFront } from "./hooks-composer/windows-front.js";
import { safeGetInstallMode } from "./install-context.js";

export {
  buildOmaHookCmd,
  mergeMatchers,
} from "./hooks-composer/hook-command.js";
export {
  ensureGlobalHookWrapper,
  generateOmaHookWrapper,
  globalHookDir,
  globalHookWrapperPath,
  removeOldVendorWrapper,
} from "./hooks-composer/oma-hook-wrapper.js";
export {
  isOmaManagedHookGroup,
  mergeHookGroups,
  mergeIntoSettings,
} from "./hooks-composer/settings-merge.js";
export type {
  HookEvent,
  HookVariant,
} from "./hooks-composer/variant-types.js";

/** Seconds on top of the handler budgets for oma startup and the stdin read. */
export const OMA_HOOK_STARTUP_MARGIN_S = 5;

/**
 * Vendor-side timeout (seconds) for one settings entry running a whole handler
 * chain in-process: every handler's own budget plus the startup margin. It
 * must exceed the chain so `oma hook run` — not the vendor — stops a slow
 * handler and records why (the Stop chain carries the persistent-mode gate:
 * gate 25s < handler 30s < vendor 40s, see GATE_TIMEOUT_MS).
 */
export function chainTimeoutSeconds(
  configs: ReadonlyArray<{ timeout: number }>,
): number {
  return (
    configs.reduce((sum, c) => sum + c.timeout, 0) + OMA_HOOK_STARTUP_MARGIN_S
  );
}

/**
 * Install hooks for any vendor using its variant config from .agents/hooks/variants/.
 * Writes the wrapper and the settings entries; no hook script is copied.
 *
 * ### Event hook strategy (design 019 §T6)
 *
 * For each event in `variant.events`:
 *   Emit one settings entry per launch path whose command is `<oma-hook.sh> --vendor <v>
 *   --event <e> [--matcher <m>]`.  oma runs the WHOLE handler chain in-process
 *   — no longer one entry per handler script.
 *
 * ### Wrapper placement
 * - **Project installs** stay self-contained inside the repository: one
 *   machine-independent `oma-hook.sh` per vendor `hookDir` (no install-time
 *   path baked in, safe to commit).
 * - **Global installs** write ONE shared `oma-hook.sh` under `OMA_HOME`
 *   (`<OMA_HOME>/hooks/oma-hook.sh`) with `OMA_HOME` and `OMA_HOOK_GLOBAL=1`
 *   bound, register its path in every host's global config, and clean up old
 *   unmodified OMA-managed duplicates in vendor folders once settings succeed.
 *
 * `targetDir` is the project, or HOME for a global installation, whose files go
 * into the user folder of the host (`hostPath`).
 */
export function installHooksFromVariant(
  sourceDir: string,
  targetDir: string,
  variant: HookVariant,
): void {
  const global = safeGetInstallMode() === "global";
  if (global && variant.vendor === "copilot") {
    variant = {
      ...variant,
      hookDir:
        variant.hookDir === ".github/hooks"
          ? ".copilot/hooks"
          : variant.hookDir,
      settingsFile:
        variant.settingsFile === ".github/hooks/oma.json"
          ? ".copilot/hooks/oma.json"
          : variant.settingsFile,
    };
  }
  variant = withLifecycleHookEvents(
    withDiagnosticFeedbackHookEvents(withQwenHookEvents(variant)),
  );
  const globalHome = global ? sourceDir : undefined;
  const hooksDest = hostPath(targetDir, variant.hookDir, global);
  const settingsFile = hostPath(targetDir, variant.settingsFile, global);
  const commandVariant = globalHome
    ? { ...variant, projectDirEnv: null, hookDir: globalHookDir(globalHome) }
    : variant;
  const bindHome = (command: string) =>
    globalHome ? `OMA_HOME=${shellQuote(globalHome)} ${command}` : command;
  const wrapperPath = globalHome
    ? globalHookWrapperPath(globalHome)
    : join(hooksDest, OMA_HOOK_WRAPPER_FILENAME);
  if (
    ((!globalHome && variant.vendor === "qoder") || supportsHookFront()) &&
    !linkTextInTheWay(wrapperPath) &&
    customHookWrapper(wrapperPath)
  ) {
    console.warn(
      `Preserved custom ${variant.vendor === "qoder" ? "Qoder" : variant.vendor} wrapper: ${wrapperPath}; OMA hooks were not installed.`,
    );
    return;
  }
  if (!globalHome && isDefinition(sourceDir, wrapperPath)) return;
  removeHookCopies(join(hooksDest, "oma"), sourceDir);
  // Without the wrapper, every hook that is registered would fail.
  const blocked = !globalHome && linkTextInTheWay(wrapperPath);
  const events = blocked ? {} : variant.events;
  const background = blocked ? undefined : backgroundHost(variant.vendor);

  // 1. Write the oma-hook wrapper: one shared copy in OMA_HOME for global
  //    installs, or one self-contained copy per vendor hookDir for projects.
  if (globalHome) {
    ensureGlobalHookWrapper(globalHome);
  } else {
    const wrapper = generateOmaHookWrapper();
    if (
      variant.vendor !== "qoder" ||
      !existsSync(wrapperPath) ||
      readFileSync(wrapperPath, "utf8") !== wrapper
    ) {
      atomicWriteFileSync(wrapperPath, wrapper, { mode: 0o755 });
    }
  }

  // 2. Build hook entries from events.
  // biome-ignore lint/suspicious/noExplicitAny: hook config varies by vendor
  const hookEntries: Record<string, any> = {};
  if (variant.vendor === "qwen") {
    // Remove registrations from the retired Qwen-only intelligence handler.
    hookEntries.SubagentStart = [];
    hookEntries.PostToolUseFailure = [];
  }
  // Only the refactor guard's edit recorder used it.
  if (variant.vendor === "cursor") hookEntries.afterFileEdit = [];
  for (const [eventName, rawConfig] of Object.entries(events)) {
    const configs = Array.isArray(rawConfig) ? rawConfig : [rawConfig];
    if (configs.length === 0) continue;

    // One settings entry serves the whole chain, so its matcher must admit
    // every tool any handler in the chain wants to see: union the distinct
    // per-handler matchers (`Bash` + `Grep|Glob` → `Bash|Grep|Glob`). Each
    // handler still filters on toolName itself, so widening is safe.
    const matcher = foregroundMatcher(
      background,
      eventName,
      mergeMatchers(configs.map((c) => c.matcher)),
    );
    if (matcher === "") continue;

    // Handler event — route through oma hook (one entry for the whole chain).
    const handlerTimeout = chainTimeoutSeconds(configs);
    if (variant.flatHookEntries) {
      const omaHookCmd = buildOmaHookCmd(commandVariant, eventName, matcher);
      // Flat-entry vendors (Cursor): the event array holds the hook object
      // directly — nested {matcher, hooks: [...]} groups do not fire there.
      // biome-ignore lint/suspicious/noExplicitAny: hook entry shape varies
      const entry: any = { command: omaHookCmd, timeout: handlerTimeout };
      if (matcher) entry.matcher = matcher;
      // Cursor `stop` caps auto-resubmits via `loop_limit` (null = uncapped).
      // A config with `loopLimit` explicitly set (incl. null) forwards it.
      const loopLimitConfig = configs.find((c) => c.loopLimit !== undefined);
      if (loopLimitConfig) entry.loop_limit = loopLimitConfig.loopLimit;
      hookEntries[eventName] = [entry];
      continue;
    }

    hookEntries[eventName] = foregroundGroups(
      variant.vendor,
      eventName,
      matcher,
    ).map(({ matcher: tools, front }, index) => {
      const windows =
        variant.vendor === "codex"
          ? buildCodexWindowsHookCmd(commandVariant.hookDir, eventName, tools)
          : undefined;
      return {
        hooks: [
          {
            ...(variant.vendor !== "qoder" && {
              name: `oma-hook-${eventName}${index ? "-node" : ""}`,
            }),
            type: "command",
            command: buildOmaHookCmd(commandVariant, eventName, tools),
            ...(windows && {
              commandWindows: front
                ? windowsFront(windows, globalHome)
                : windows,
            }),
            timeout: handlerTimeout,
          },
        ],
        ...(tools && { matcher: tools }),
      };
    });
  }

  if (background) {
    for (const [event, group] of Object.entries(
      shellHookGroups(commandVariant, background),
    )) {
      hookEntries[event] ??= [];
      hookEntries[event].push(group);
    }
  } else if (
    !blocked &&
    (variant.vendor === "codex" || variant.vendor === "claude")
  ) {
    // A downgrade also retires the extra lifecycle entries.
    hookEntries.SessionStart ??= [];
    hookEntries.SessionEnd ??= [];
  }

  // 3. Build extra settings (statusLine, permissions, etc.).
  //    statusLine runs the HUD script directly, not through `oma hook`.
  // biome-ignore lint/suspicious/noExplicitAny: extra settings are dynamic
  const extra: Record<string, any> = {};
  if (variant.statusLine) {
    const statusLineEntry = {
      ...(variant.statusLine.options ?? {}),
      type: "command",
      command: bindHome(
        buildHookCmd(commandVariant, variant.statusLine.hook, globalHome),
      ),
    };
    if (variant.vendor === "qoder")
      statusLineEntry.command = `OMA_HUD_VENDOR=qoder ${statusLineEntry.command}`;
    if (variant.statusLineKey) {
      // Qwen Code reads `ui.statusLine`; a root-level entry is ignored.
      extra[variant.statusLineKey] = { statusLine: statusLineEntry };
    } else {
      extra.statusLine = statusLineEntry;
    }
  }
  if (variant.extra) Object.assign(extra, variant.extra);
  // The template's wildcard is safe for oma-code, whose tools only read.
  // Do not extend it to Serena's editing or shell tools.
  if (variant.vendor === "claude" && Array.isArray(extra.permissions?.allow)) {
    const provider = loadProviders(
      global ? sourceDir : targetDir,
    ).code_intelligence;
    if (provider !== "oma-code") {
      const allow = extra.permissions.allow.filter(
        (rule: unknown) => rule !== "mcp__oma-code__*",
      );
      if (provider === "serena")
        allow.push(
          ...SERENA_SEARCH_TOOLS.map((tool) => `mcp__serena__${tool}`),
        );
      extra.permissions = { ...extra.permissions, allow };
    }
  }

  // 4. Merge into settings file (or write Grok-native hook file).
  let settingsUpdated = false;
  if (variant.vendor === "qoder") {
    settingsUpdated = mergeQoderSettings(
      settingsFile,
      hookEntries,
      extra,
      global,
    );
  } else if (variant.style === "copilot") {
    // Copilot reads one flat JSON file per source. Its entries use `bash` and
    // `timeoutSec` and are not nested under `hooks[]`, unlike Claude settings.
    const copilotEntries: Record<string, unknown[]> = {};
    for (const [event, entries] of Object.entries(hookEntries)) {
      // biome-ignore lint/suspicious/noExplicitAny: hook entry shape varies by vendor
      copilotEntries[event] = (entries as any[]).flatMap((entry) =>
        // biome-ignore lint/suspicious/noExplicitAny: hook entry shape varies by vendor
        (entry.hooks ?? [entry]).map((hook: any) => ({
          type: "command",
          bash: hook.command,
          timeoutSec: hook.timeout ?? 5,
          ...(entry.matcher ? { matcher: entry.matcher } : {}),
        })),
      );
    }
    settingsUpdated = mergeIntoSettings(settingsFile, copilotEntries, {
      ...extra,
      version: 1,
    });
  } else if (variant.vendor === "grok") {
    // Grok discovers hooks from .grok/hooks/*.json files (directory-based).
    // Write a single well-named file with the double-nested shape Grok expects.
    const grokPayload = { hooks: hookEntries };
    atomicWriteFileSync(
      settingsFile,
      `${JSON.stringify(grokPayload, null, 2)}\n`,
    );
    settingsUpdated = true;
  } else if (variant.skipSettingsMerge) {
    // Kiro: the CLI reads hooks from .kiro/agents/oma-hooks.json (written by
    // applyKiroOmaHooksAgent), not from settingsFile — merging hookEntries into
    // .kiro/settings/cli.json would be dead config it never loads. The wrapper
    // (step 1) still backs the agent JSON's commands, and applyKiroOmaHooksAgent
    // cleans up any old vendor wrapper after rewriting the agent JSON. Only
    // `extra` (statusLine/permissions) is still merged, when the variant has any
    // (Kiro has none today).
    if (Object.keys(extra).length > 0) {
      mergeIntoSettings(settingsFile, {}, extra);
    }
  } else {
    settingsUpdated = mergeIntoSettings(
      settingsFile,
      hookEntries,
      Object.keys(extra).length > 0 ? extra : undefined,
    );
  }

  // 5. After global settings point at the single OMA_HOME wrapper, safely
  //    remove any old unmodified OMA-managed duplicate in the vendor folder.
  if (globalHome && settingsUpdated) {
    removeOldVendorWrapper(hooksDest);
  }
}
