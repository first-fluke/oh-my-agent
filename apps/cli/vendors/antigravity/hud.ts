/**
 * Antigravity CLI (agy) wiring. Two surfaces, two locations (per the official
 * contract at antigravity.google/docs/hooks, cross-checked against the binary):
 *
 *   1. HOOKS → a `hooks.json` in any of agy's customization directories. agy
 *      auto-loads it from the workspace root `.agents/`, `~/.gemini/config/`,
 *      AND its app-data dir `~/.gemini/antigravity-cli/` (all three verified
 *      via agy load logs, 2026-06-11; the /hooks UI registers into the last
 *      one). We write the project's `<workspace>/.agents/hooks.json`. The
 *      schema is a top-level map of hook NAME → event config:
 *        - lifecycle events (PreInvocation / PostInvocation / Stop): an array of
 *          handler objects directly (matcher ignored)
 *        - tool events (PreToolUse / PostToolUse): an array of
 *          `{ matcher, hooks: [handler] }` (matcher is a tool-name regex,
 *          e.g. `run_command`)
 *        - handler = `{ type:"command", command, timeout }` (timeout in SECONDS)
 *      Hooks inject context via PreInvocation `injectSteps` and gate Stop via
 *      `decision:"continue"` — see hook-output.ts.
 *
 *   2. STATUS LINE → a native `statusLine` field in agy's HOME settings.json
 *      (`~/.gemini/antigravity-cli/settings.json`). agy persists only its own
 *      settings allowlist there and STRIPS unknown keys on launch — verified
 *      that `hooks` and `defaultHooksPath` are both dropped, so we never write
 *      them. The HUD command runs from a HOME copy of the core hooks. We also
 *      manage the allowlisted `enableTelemetry` and `showFeedbackSurvey`
 *      booleans here (telemetry + feedback-survey opt-out by default; see
 *      installAntigravityHud).
 *
 * NOTE: agy hooks fire on the interactive execution loop and in `agy acp`
 * sessions, which is how oma runs agy subagents (verified on agy 1.5.10:
 * PreInvocation per model call, PostToolUse per tool call). Headless
 * `agy --print` does not run them.
 *
 * WINDOWS: agy runs every `command` string without a POSIX shell. A quoted
 * script path reaches bun with its quotes intact and fails with
 * `File not found ""C:\...\hud.ts""` (agy 1.5.3, 2026-11-08; reproduced with
 * Go-style `cmd /C` argument escaping and with a plain whitespace split).
 * Both runners accept a bare path, so `agyScriptCommand` writes the path
 * unquoted there, falling back to the 8.3 short name when it contains
 * whitespace. An inline `OMA_HOME=... bun ...` prefix cannot work without a
 * shell either, so a global install gets a generated launcher instead.
 */

import { execSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmdirSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join, sep } from "node:path";
import { isStandaloneHookScript } from "../../../../packages/hook-core/standalone-hooks.js";
import { shellQuote } from "../../platform/hooks-composer/hook-command.js";
import { globalHookDir } from "../../platform/hooks-composer/oma-hook-wrapper.js";
import { standaloneHookSources } from "../../platform/hooks-composer/standalone-wrapper.js";
import type { HookVariant } from "../../platform/hooks-composer/variant-types.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import { safeGetInstallMode } from "../../platform/install-context.js";
import { isDefinition } from "../../utils/definition-link.js";
import { clearNonDirectory } from "../../utils/fs-utils.js";
import { readJsonMergeBaseOrWarn } from "../../utils/merge-read.js";
import { safeReadJson } from "../../utils/safe-json.js";
import { safeWriteJson } from "../../utils/safe-write.js";
import { isRecord } from "../../utils/type-guards.js";

/**
 * agy `settings.json` allowlist — the ONLY top-level keys agy persists in
 * `~/.gemini/antigravity-cli/settings.json`. agy STRIPS every unknown key on
 * launch, so this is the full surface oma may write. Reverse-engineered from
 * the `agy` Go binary's struct tags (`json:"…"`); recorded here so nobody has
 * to crack open the ~140 MB binary again. Verified against agy build 2026-06.
 *
 *   | key                  | type     | tag         | notes                          |
 *   |----------------------|----------|-------------|--------------------------------|
 *   | colorScheme          | string   | (required)  | e.g. "light" | "dark" | "system" |
 *   | theme                | string   | omitempty   | named theme (e.g. "solarized dark") |
 *   | model                | string   | (required)  | e.g. "Gemini 3.1 Pro (High)"   |
 *   | modelPreferences     | object   | omitempty   | per-model prefs                |
 *   | statusLine           | object   | (required)  | { type:"command", command }    |
 *   | toolPermission       | string   | omitempty   | tool-confirm mode (e.g. "always proceeds" / "asks for review") |
 *   | enableTelemetry      | bool     | (required)  | usage-stats opt-out lever      |
 *   | showFeedbackSurvey   | bool     | omitempty   | the "How's the CLI experience so far?" prompt |
 *   | showTips             | bool     | omitempty   | startup tips banner            |
 *   | vimMode              | bool     | omitempty   | vim keybindings                |
 *   | sandbox              | object   | omitempty   | sandbox/bypass config          |
 *   | trustedWorkspaces    | string[] | omitempty   | workspace trust allowlist      |
 *
 * oma only ever writes/manages: `statusLine` (HUD), `enableTelemetry`, and
 * `showFeedbackSurvey`. All other keys are user/agy-owned and preserved as-is.
 */
const AGY_HOME_DIR = ".gemini/antigravity-cli";
// agy's customization directory in the workspace is `.agents/`; hooks.json
// sits at its root and is auto-loaded.
const PROJECT_HOOKS_JSON = join(".agents", "hooks.json");
const PROJECT_CORE_HOOKS = join(".agents", "hooks", "core");
// Lifecycle events take handler arrays directly; tool events wrap handlers in
// `{ matcher, hooks: [...] }`.
const TOOL_EVENTS = new Set(["PreToolUse", "PostToolUse"]);

/** Characters that need quoting on a cmd.exe command line. */
const WINDOWS_UNSAFE = /[\s"&|<>^()]/;

/**
 * Resolve the 8.3 short form of an existing Windows path (no whitespace), or
 * undefined when the volume has short names disabled or the lookup fails.
 */
export function windowsShortPath(path: string): string | undefined {
  try {
    const short = execSync(`for %I in ("${path}") do @echo %~sI`, {
      encoding: "utf8",
      windowsHide: true,
      timeout: 5_000,
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    return short && !WINDOWS_UNSAFE.test(short) ? short : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The `command` string agy runs for a Bun script. POSIX hosts get a quoted
 * path (agy uses a shell there). Windows gets a bare path because agy's
 * runner keeps quotes in the argument (see the module header); a path with
 * whitespace is replaced by its short name, and only when that is
 * unavailable does the quoted form remain as the best effort.
 */
export function agyScriptCommand(
  scriptPath: string,
  platform: NodeJS.Platform = process.platform,
  shortPath: (path: string) => string | undefined = windowsShortPath,
): string {
  if (platform !== "win32") return `bun "${scriptPath}"`;
  if (!WINDOWS_UNSAFE.test(scriptPath)) return `bun ${scriptPath}`;
  const short = shortPath(scriptPath);
  return short ? `bun ${short}` : `bun "${scriptPath}"`;
}

/** Launcher name for a global install on Windows (see `hudLauncherSource`). */
export const HUD_GLOBAL_LAUNCHER = "hud-global.ts";

/**
 * Single hook launcher for a global Antigravity install on Windows.
 * Uses `.mjs` so doctor's hook-order parser (`/([a-z-]+)\.(?:ts|js|sh)\b/`)
 * matches the forwarded `--script <name>.ts` argument rather than the launcher.
 */
export const AGY_GLOBAL_LAUNCHER = "agy-global.mjs";

/**
 * A Bun entry that runs the HUD with `OMA_HOME` bound to the global OMA home.
 * agy's Windows runner has no shell to apply an inline `OMA_HOME=` prefix, so
 * the binding lives in this generated file instead.
 */
export function hudLauncherSource(hudScript: string, omaHome: string): string {
  return `// Generated by OMA: runs the HUD with OMA_HOME bound to the global home.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const result = spawnSync(process.execPath, [${JSON.stringify(hudScript)}], {
  input: readFileSync(0),
  env: { ...process.env, OMA_HOME: ${JSON.stringify(omaHome)} },
  encoding: "utf-8",
  maxBuffer: 4 * 1024 * 1024,
});
if (result.stdout) process.stdout.write(result.stdout);
if (result.stderr) process.stderr.write(result.stderr);
process.exit(result.status ?? 1);
`;
}

/**
 * A single Bun entry that forwards any Antigravity hook script to `oma hook
 * script` with `OMA_HOME` bound (Windows global installs only, where agy has
 * no POSIX shell for an inline `OMA_HOME=...` prefix).
 */
export function agyGlobalLauncherSource(omaHome: string): string {
  return `// Generated by OMA: runs an Antigravity hook with OMA_HOME bound to the global home.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const script = process.argv[2];
if (script) {
  try {
    const result = spawnSync(
      process.env.OMA_BIN || "oma",
      ["hook", "script", "--vendor", "antigravity", "--script", script],
      {
        input: readFileSync(0),
        cwd: process.cwd(),
        env: { ...process.env, OMA_HOME: ${JSON.stringify(omaHome)} },
        encoding: "utf-8",
        timeout: script === "persistent-mode.ts" || script === "scm-guard.ts" ? 35_000 : 7_000,
        maxBuffer: 4 * 1024 * 1024,
      },
    );
    if (result.error) throw result.error;
    if (result.stdout) process.stdout.write(result.stdout);
    if (result.stderr) process.stderr.write(result.stderr);
  } catch (error) {
    process.stderr.write("[oma hook] standalone dispatch unavailable: " + String(error) + "\\n");
  }
}
`;
}

interface AgySettings {
  // biome-ignore lint/suspicious/noExplicitAny: settings.json schema is dynamic
  [key: string]: any;
}

function homePaths() {
  const home = homedir();
  const settingsPath = join(home, AGY_HOME_DIR, "settings.json");
  const hooksDir = join(home, AGY_HOME_DIR, "hooks");
  const staleHooksJson = join(home, AGY_HOME_DIR, "hooks.json");
  return { home, settingsPath, hooksDir, staleHooksJson };
}

/** The hook agy's status line runs. */
function statusLineHook(): string {
  return HOOK_VARIANTS.antigravity.statusLine?.hook ?? "hud.ts";
}

/**
 * Every file that belongs in agy's HOME hooks folder, with its text, by its
 * path in that folder: the core hooks with their subfolders, the standalone
 * sources that replace some of them, and on Windows the launcher of a global
 * installation. Install writes them; `oma uninstall --global` removes the
 * copies that still are these.
 */
export function hostHookFiles(
  sourceDir: string,
  hooksDir: string,
  omaHome?: string,
): Map<string, string> {
  const files = new Map<string, string>();
  const src = join(sourceDir, PROJECT_CORE_HOOKS);
  const walk = (dir: string, folder: string): void => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const name = join(folder, entry.name);
      if (entry.isDirectory()) walk(join(dir, entry.name), name);
      else files.set(name, readFileSync(join(dir, entry.name), "utf-8"));
    }
  };
  if (existsSync(src)) {
    walk(src, "");
    for (const [script, content] of standaloneHookSources(
      "antigravity",
      omaHome,
    )) {
      if (files.has(script)) files.set(script, content);
    }
  }
  if (omaHome && process.platform === "win32")
    files.set(
      HUD_GLOBAL_LAUNCHER,
      hudLauncherSource(join(hooksDir, statusLineHook()), omaHome),
    );
  return files;
}

function copyCoreHooks(
  sourceDir: string,
  hooksDir: string,
  omaHome?: string,
): void {
  const files = hostHookFiles(sourceDir, hooksDir, omaHome);
  if (files.size === 0) return;

  mkdirSync(hooksDir, { recursive: true });
  for (const entry of readdirSync(hooksDir, { withFileTypes: true })) {
    const path = join(hooksDir, entry.name);
    if (!isDefinition(sourceDir, path)) clearNonDirectory(path);
  }
  for (const [name, content] of files) {
    const path = join(hooksDir, name);
    if (isDefinition(sourceDir, path)) continue;
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content, "utf-8");
  }
}

function removeOldAntigravityHookCopies(
  sourceDir: string,
  hooksDir: string,
  omaHome: string,
): void {
  if (!existsSync(hooksDir)) return;
  const globalFiles = hostHookFiles(sourceDir, hooksDir, omaHome);
  const projectFiles = hostHookFiles(sourceDir, hooksDir, undefined);
  const dirs = new Set<string>([hooksDir]);
  for (const [name, expectedGlobal] of globalFiles) {
    const filePath = join(hooksDir, name);
    try {
      if (!lstatSync(filePath).isFile() || isDefinition(sourceDir, filePath))
        continue;
      const actual = readFileSync(filePath, "utf-8");
      if (actual === expectedGlobal || actual === projectFiles.get(name)) {
        unlinkSync(filePath);
        let dir = dirname(filePath);
        while (dir !== hooksDir && dir.startsWith(hooksDir)) {
          dirs.add(dir);
          dir = dirname(dir);
        }
      }
    } catch {
      // Missing or unreadable — leave alone.
    }
  }
  const sortedDirs = [...dirs].sort(
    (a, b) => b.split(sep).length - a.split(sep).length,
  );
  for (const dir of sortedDirs) {
    try {
      rmdirSync(dir);
    } catch {
      // Directory still holds user-modified or custom files.
    }
  }
}

function hookName(hook: string): string {
  return hook.replace(/\.[^.]+$/, "");
}

type AgyHooksDoc = Record<string, Record<string, unknown[]>>;

/** oma-managed entries in an agy hooks.json are namespaced `oma-*`. */
function isOmaHookName(name: string): boolean {
  return name.startsWith("oma-");
}

/**
 * Merge the regenerated oma hook entries into an existing agy hooks.json.
 * User-registered hooks (any name without the `oma-` prefix — e.g. ones added
 * by hand or by agy's own /hooks UI) are preserved verbatim; stale `oma-*`
 * entries are swept and replaced by the fresh doc.
 */
function mergeAgyHooksDoc(
  existing: Record<string, unknown> | null,
  fresh: AgyHooksDoc,
): Record<string, unknown> {
  const merged: Record<string, unknown> = {};
  for (const [name, spec] of Object.entries(existing ?? {})) {
    if (!isOmaHookName(name)) merged[name] = spec;
  }
  return { ...merged, ...fresh };
}

/**
 * Handler command for one hook.
 *
 * Project installs emit `oma hook script --vendor antigravity --script <name>`
 * — no path, no quotes — so the committed `.agents/hooks.json` is
 * byte-identical on macOS, Linux, and Windows and stops churning between
 * teammates' HOME dirs. It carries no quotes, so it also survives agy's
 * shell-less Windows runner (see WINDOWS above), where `oma` resolves to
 * `oma.cmd` via PATHEXT.
 *
 * Global installs bind `OMA_HOME` without duplicating `.agents/hooks/core/`
 * into `~/.gemini/antigravity-cli/hooks/`:
 *   - POSIX: inline `OMA_HOME='...' oma hook script --vendor antigravity --script <name>`
 *   - Windows: single generated launcher in `<OMA_HOME>/hooks/agy-global.mjs`
 */
function agyHookCommand(
  script: string,
  globalHome: string | null,
  platform: NodeJS.Platform = process.platform,
): string {
  if (!globalHome) {
    return `oma hook script --vendor antigravity --script ${script}`;
  }
  if (platform === "win32") {
    const launcher = join(globalHookDir(globalHome), AGY_GLOBAL_LAUNCHER);
    return `${agyScriptCommand(launcher, platform)} ${script}`;
  }
  return `OMA_HOME=${shellQuote(globalHome)} oma hook script --vendor antigravity --script ${script}`;
}

/**
 * Build agy's `hooks.json` document: a top-level map of hook name → event
 * config. Each OMA core hook gets its own named entry (see agyHookCommand for
 * the command form). Each entry dispatches only its named handler, so separate
 * agy registrations cannot repeat a full chain. Hooks outside the standalone
 * allowlist are skipped: `oma hook script` would no-op on them anyway, and the
 * name is embedded unquoted.
 */
function buildAgyHooksDoc(
  globalHome: string | null,
  variant: HookVariant,
): AgyHooksDoc {
  const doc: AgyHooksDoc = {};
  for (const [eventName, rawConfig] of Object.entries(variant.events)) {
    const configs = Array.isArray(rawConfig) ? rawConfig : [rawConfig];
    for (const config of configs) {
      if (!isStandaloneHookScript(config.hook)) continue;
      const handler = {
        type: "command",
        command: agyHookCommand(config.hook, globalHome),
        timeout: config.timeout,
      };
      const entry = TOOL_EVENTS.has(eventName)
        ? [
            {
              ...(config.matcher ? { matcher: config.matcher } : {}),
              hooks: [handler],
            },
          ]
        : [handler];
      const name = `oma-${hookName(config.hook)}`;
      doc[name] = { ...(doc[name] ?? {}), [eventName]: entry };
    }
  }
  return doc;
}

/**
 * Rewrite the `oma-*` entries of an existing project `.agents/hooks.json` to
 * the path-free project form, for projects that do not select antigravity.
 *
 * The file is committed and agy auto-loads it, but `installAntigravityHud`
 * only runs when antigravity is a configured vendor. Without this, entries
 * written by an earlier install (absolute HOME wrapper paths such as
 * `bun C:\Users\me\.gemini\antigravity-cli\hooks\keyword-detector.ts`) were
 * never refreshed and kept churning between teammates' machines. User hooks
 * are preserved, HOME is not touched, and an unchanged file is not rewritten.
 *
 * Returns the path when the file was rewritten.
 */
export function refreshProjectAgyHooks(
  projectRoot: string,
  dryRun = false,
): string | undefined {
  const hooksJsonPath = join(projectRoot, PROJECT_HOOKS_JSON);
  if (!existsSync(hooksJsonPath)) return undefined;
  if (!existsSync(join(projectRoot, PROJECT_CORE_HOOKS))) return undefined;
  const existing = safeReadJson(hooksJsonPath, isRecord);
  if (!existing || !Object.keys(existing).some(isOmaHookName)) return undefined;

  const next = mergeAgyHooksDoc(
    existing,
    buildAgyHooksDoc(null, HOOK_VARIANTS.antigravity),
  );
  if (JSON.stringify(next) === JSON.stringify(existing)) return undefined;
  if (!dryRun) safeWriteJson(hooksJsonPath, next);
  return hooksJsonPath;
}

interface AgyInstallResult {
  installed: boolean;
  reason?: string;
  hooksJsonPath?: string;
}

export interface AntigravityHudOptions {
  /**
   * Vendor telemetry preference (from oma-config.yaml, default `false`). When
   * `false`/unset, oma writes `enableTelemetry: false` AND
   * `showFeedbackSurvey: false` to agy's settings (silencing both usage stats
   * and the "How's the CLI experience so far?" survey). When `true`, oma
   * removes its own opt-outs so agy falls back to its own defaults.
   */
  telemetry?: boolean;
}

/**
 * Wire OMA into agy: write the project `.agents/hooks.json` (hook events) and
 * the HOME `statusLine` (HUD). Idempotent. Preserves unrelated settings keys
 * (colorScheme, toolPermission, trustedWorkspaces, ...).
 *
 * Telemetry + feedback survey: agy honors top-level `enableTelemetry` and
 * `showFeedbackSurvey` booleans in its settings allowlist (both survive agy's
 * key-stripping on launch). `showFeedbackSurvey` gates the recurring
 * "How's the CLI experience so far?" prompt. Mirroring the other vendors, oma
 * disables BOTH by default — survey responses are feedback data, so they ride
 * the same opt-out lever — and only steps aside when the user opts in via
 * `telemetry: true` in oma-config.yaml.
 *
 * Returns `installed: false` with a `reason` when agy's HOME config dir doesn't
 * exist (agy not installed / never run) — we don't bootstrap it ourselves.
 */
export function installAntigravityHud(
  sourceDir: string,
  options: AntigravityHudOptions = {},
): AgyInstallResult {
  const { settingsPath, hooksDir, staleHooksJson } = homePaths();
  const agyConfigDir = join(homedir(), AGY_HOME_DIR);
  const globalHome = safeGetInstallMode() === "global" ? sourceDir : undefined;

  if (!existsSync(agyConfigDir)) {
    return {
      installed: false,
      reason: `agy config dir not found at ~/${AGY_HOME_DIR} — run agy once to initialize`,
    };
  }

  // Project installs copy core hooks into ~/.gemini/antigravity-cli/hooks/
  // because the project checkout may move while HOME settings.json stays.
  // Global installs already keep core hooks persistently in OMA_HOME/.agents/
  // hooks/core/ — no copy into agy's folder is needed (only thin Windows
  // launchers inside OMA_HOME/hooks/ when running on win32).
  if (globalHome) {
    if (process.platform === "win32") {
      const omaHooksDir = globalHookDir(globalHome);
      mkdirSync(omaHooksDir, { recursive: true });
      const writeLauncher = (name: string, text: string) => {
        const path = join(omaHooksDir, name);
        if (!isDefinition(sourceDir, path)) writeFileSync(path, text, "utf-8");
      };
      writeLauncher(
        HUD_GLOBAL_LAUNCHER,
        hudLauncherSource(
          join(globalHome, PROJECT_CORE_HOOKS, statusLineHook()),
          globalHome,
        ),
      );
      writeLauncher(AGY_GLOBAL_LAUNCHER, agyGlobalLauncherSource(globalHome));
    }
  } else {
    copyCoreHooks(sourceDir, hooksDir);
  }

  const variant = HOOK_VARIANTS.antigravity;

  // Project hooks.json — agy auto-loads it from the workspace `.agents/` root.
  // Project installs use path-free `oma hook script` commands so the committed
  // file is identical across machines/OSes; global installs bind OMA_HOME
  // without duplicating hooks into agy's folder. MERGE, don't overwrite: the
  // file is shared with user-registered hooks (added by hand or via agy's
  // /hooks UI) — only `oma-*` entries are ours.
  const hooksJsonPath = join(sourceDir, PROJECT_HOOKS_JSON);
  const coreHooksDir = join(sourceDir, PROJECT_CORE_HOOKS);
  let writtenHooksJson: string | undefined;
  if (existsSync(coreHooksDir)) {
    // A hooks.json that does not parse may hold user hooks: leave it alone.
    const existingHooks = readJsonMergeBaseOrWarn(hooksJsonPath);
    if (existingHooks) {
      mkdirSync(join(sourceDir, ".agents"), { recursive: true });
      safeWriteJson(
        hooksJsonPath,
        mergeAgyHooksDoc(
          existingHooks,
          buildAgyHooksDoc(globalHome ?? null, variant),
        ),
      );
      writtenHooksJson = hooksJsonPath;
    }
  }

  // HOME settings.json: wire the native statusLine; never write hooks/
  // defaultHooksPath (agy strips them). Remove dead keys from earlier installs.
  const parsedSettings = readJsonMergeBaseOrWarn(settingsPath);
  if (!parsedSettings) {
    // Never rewrite agy's settings from `{}`: it holds the user's model,
    // theme, permissions, and trusted workspaces.
    return {
      installed: false,
      reason: `could not parse ${settingsPath}; left it unchanged`,
      hooksJsonPath: writtenHooksJson,
    };
  }
  const settings: AgySettings = parsedSettings;
  const hudScript = globalHome
    ? join(globalHome, PROJECT_CORE_HOOKS, statusLineHook())
    : join(hooksDir, statusLineHook());
  let statusLineCommand: string;
  if (globalHome && process.platform === "win32") {
    // No shell on this runner: bind OMA_HOME inside the generated launcher.
    statusLineCommand = agyScriptCommand(
      join(globalHookDir(globalHome), HUD_GLOBAL_LAUNCHER),
    );
  } else {
    statusLineCommand = `${globalHome ? `OMA_HOME=${shellQuote(globalHome)} ` : ""}${agyScriptCommand(hudScript)}`;
  }
  settings.statusLine = { type: "command", command: statusLineCommand };
  if ("hooks" in settings) delete settings.hooks;
  if ("defaultHooksPath" in settings) delete settings.defaultHooksPath;
  // Telemetry + feedback-survey opt-out (default) / opt-in. agy honors both
  // `enableTelemetry` and `showFeedbackSurvey`; oma disables them unless the
  // user opts in, in which case oma removes only the opt-out it would have
  // written so agy keeps its own default. `showFeedbackSurvey: false` silences
  // the recurring "How's the CLI experience so far?" prompt.
  if (options.telemetry === true) {
    if (settings.enableTelemetry === false) delete settings.enableTelemetry;
    if (settings.showFeedbackSurvey === false)
      delete settings.showFeedbackSurvey;
  } else {
    settings.enableTelemetry = false;
    settings.showFeedbackSurvey = false;
  }
  safeWriteJson(settingsPath, settings);

  // After settings.json points at OMA_HOME, remove unmodified legacy copies
  // that earlier global releases placed in ~/.gemini/antigravity-cli/hooks/.
  if (globalHome) {
    removeOldAntigravityHookCopies(sourceDir, hooksDir, globalHome);
  }

  // The HOME `~/.gemini/antigravity-cli/hooks.json` is NOT oma's to delete:
  // agy's /hooks registration UI writes user hooks there AND the loader reads
  // it (verified empirically 2026-06-11: an agy session in a workspace with no
  // `.agents/hooks.json` logs `loaded 1 named hooks from 1 hooks.json file(s)`
  // and executes the hook from this file). Remove it ONLY when it contains
  // nothing but oma's earlier (incorrect) install artifacts.
  if (existsSync(staleHooksJson)) {
    const parsed = safeReadJson(staleHooksJson, isRecord);
    const onlyOmaEntries =
      parsed !== null && Object.keys(parsed).every(isOmaHookName);
    if (onlyOmaEntries) {
      try {
        unlinkSync(staleHooksJson);
      } catch {
        // best-effort cleanup
      }
    }
  }

  return {
    installed: true,
    hooksJsonPath: writtenHooksJson,
  };
}
