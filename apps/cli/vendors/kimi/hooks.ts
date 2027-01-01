import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { stringify as stringifyToml } from "smol-toml";
import kimiVariant from "../../../../.agents/hooks/variants/kimi.json" with {
  type: "json",
};
import { withDiagnosticFeedbackHookEvents } from "../../platform/hooks-composer/diagnostic-feedback.js";
import {
  buildOmaHookArgs,
  mergeMatchers,
  shellQuote,
} from "../../platform/hooks-composer/hook-command.js";
import {
  ensureGlobalHookWrapper,
  generateOmaHookWrapper,
  removeOldVendorWrapper,
} from "../../platform/hooks-composer/oma-hook-wrapper.js";
import { removeHookCopies } from "../../platform/hooks-composer/script-copy.js";
import type { HookVariant } from "../../platform/hooks-composer/variant-types.js";
import { chainTimeoutSeconds } from "../../platform/hooks-composer.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { tildePath } from "../../utils/display-path.js";
import { hostFolder } from "../../utils/host-folder.js";
import { readTomlMergeBaseOrWarn } from "../../utils/merge-read.js";
import { atomicWriteFileSync, safeWriteFile } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";

const VARIANT = withDiagnosticFeedbackHookEvents(kimiVariant as HookVariant);

/** Filename of the generated oma-hook wrapper inside ~/.kimi-code/hooks. */
const OMA_HOOK_WRAPPER = "oma-hook.sh";

export interface KimiHookInstallResult {
  installed: boolean;
  reason?: string;
}

/** One `[[hooks]]` entry in ~/.kimi-code/config.toml. */
interface KimiTomlHook {
  event: string;
  matcher?: string;
  command: string;
  timeout?: number;
  [key: string]: unknown;
}

/**
 * Build the Kimi `[[hooks]]` entries for the oma handler chain.
 *
 * Kimi runs a single shell `command` per (event, matcher); we route the whole
 * handler chain through the oma-hook wrapper (`oma hook run --vendor kimi ...`),
 * mirroring `installHooksFromVariant`. The wrapper path is absolute (HOME-local)
 * because Kimi exposes no project-dir env var and runs the command with cwd set
 * to the user's project, not the config dir.
 */
function buildKimiHooks(wrapperPath: string): KimiTomlHook[] {
  const hooks: KimiTomlHook[] = [];
  for (const [eventName, rawConfig] of Object.entries(VARIANT.events)) {
    const configs = Array.isArray(rawConfig) ? rawConfig : [rawConfig];
    if (configs.length === 0) continue;
    // Kimi has no statusLine surface; every event is a handler chain.
    const matcher = mergeMatchers(configs.map((c) => c.matcher));
    const timeout = chainTimeoutSeconds(configs);

    const hook: KimiTomlHook = {
      event: eventName,
      command: `${shellQuote(wrapperPath)} ${buildOmaHookArgs("kimi", eventName, matcher)}`,
      timeout,
    };
    if (matcher) hook.matcher = matcher;
    hooks.push(hook);
  }
  return hooks;
}

/** True for a config hook entry oma owns (its command runs the oma wrapper). */
function isOmaManagedKimiHook(hook: unknown): boolean {
  return (
    isRecord(hook) &&
    typeof hook.command === "string" &&
    hook.command.includes(OMA_HOOK_WRAPPER)
  );
}

/**
 * Install the oma hook chain into Kimi Code CLI's global config.
 *
 * Kimi is global-only — it reads hooks from `~/.kimi-code/config.toml`
 * (`KIMI_CODE_HOME`) and exposes no project-scoped config, so this writes to
 * HOME regardless of install mode. Callers MUST gate on recorded user consent
 * (kimi present in oma-config's vendors), exactly like the Antigravity HOME
 * wiring in `oma link`.
 *
 * Idempotent: re-running replaces oma-managed `[[hooks]]` entries and preserves
 * the user's own hooks and other config. Skips silently (returns a reason) when
 * the folder does not exist yet: Kimi creates it on first `kimi login`, and oma
 * must not do that for it.
 */
export function installKimiHooks(sourceDir: string): KimiHookInstallResult {
  const base = hostFolder("kimi").install;
  if (!existsSync(base)) {
    return {
      installed: false,
      reason: `${tildePath(base)} not found — run \`kimi login\` first, then re-link`,
    };
  }

  const hooksDir = join(base, "hooks");
  const global = safeGetInstallMode() === "global";

  // 1. Write the oma-hook wrapper: global installs share the single wrapper in
  //    OMA_HOME; project installs keep a self-contained copy in ~/.kimi-code/hooks.
  const wrapperPath = global
    ? ensureGlobalHookWrapper(sourceDir)
    : join(hooksDir, OMA_HOOK_WRAPPER);
  if (!global) {
    mkdirSync(hooksDir, { recursive: true });
    atomicWriteFileSync(wrapperPath, generateOmaHookWrapper(undefined), {
      mode: 0o755,
    });
  }

  // 2. Merge our `[[hooks]]` entries into config.toml, preserving user config.
  //    A config that does not parse is left untouched: rewriting it from `{}`
  //    would erase the user's Kimi settings (model, providers, own hooks).
  const configPath = join(base, "config.toml");
  const parsed = readTomlMergeBaseOrWarn(configPath);
  if (!parsed) {
    return {
      installed: false,
      reason: `could not parse ${configPath}; left it unchanged`,
    };
  }

  const existingHooks = Array.isArray(parsed.hooks)
    ? (parsed.hooks as unknown[])
    : [];
  const userHooks = existingHooks.filter((h) => !isOmaManagedKimiHook(h));
  parsed.hooks = [...userHooks, ...buildKimiHooks(wrapperPath)];

  // User-owned config we merge into (not an oma-generated file), so it takes
  // the backup-keeping writer — same treatment as grok/kiro global settings.
  safeWriteFile(configPath, stringifyToml(parsed));

  removeHookCopies(join(hooksDir, "oma"));
  if (global) {
    removeOldVendorWrapper(hooksDir);
  }

  return { installed: true };
}
