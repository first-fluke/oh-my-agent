// Cross-vendor hook loading suppression for `oma hook`.
//
// Some hosts also load other vendors' hook files for compatibility:
//
//   Grok    loads `.claude/settings.json` (+ `settings.local.json`, and the
//           `~/.claude` copies) by default. It runs Cursor's own entries in
//           `.cursor/hooks.json` (+ `~/.cursor`) only with
//           `[features] cursor_hook_entries = true` (Grok user guide,
//           "Hook Locations" and "Cursor Hook Compatibility"). Grok Build 2
//           replaces the terminal program of Cursor, so a project for Cursor
//           has a registration in `.grok/hooks/` as well.
//   Cursor  loads `.claude/settings.json`, `.claude/settings.local.json` and
//           `~/.claude/settings.json`, mapping Claude event names onto its
//           own (cursor-agent 2026.10 `claudeProjectHooks` /
//           `claudeUserHooks`).
//   Copilot runs the `.claude/settings.json` hooks next to its own
//           `.github/hooks/*.json` (observed with Copilot CLI 1.0.109: one
//           `copilot -p` fired SessionStart / UserPromptSubmit / Stop once
//           as `--vendor copilot` and once as `--vendor claude`).
//
// When oma registered hooks for both the host and the foreign vendor, one
// prompt or tool call then runs the oma chain twice — once as the host and
// once as `--vendor claude` / `--vendor cursor`, mis-attributing state,
// telemetry and skill routes to the foreign vendor.
//
// So a delivery yields when the process was launched by a different host AND
// that host has its own oma registration, which handles the same event. When
// the host has no oma hooks of its own, the foreign registration is the only
// oma coverage there and still dispatches.
//
// A project and a global install of the same vendor also both register an
// event; there the global one yields (shouldYieldToProject).

import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative } from "node:path";
import { resolveProjectRoot } from "../../../.agents/hooks/core/fs-utils.js";
import { OMA_HOOK_WRAPPER_FILENAME } from "../../platform/hooks-composer/hook-command.js";
import { HOOK_VARIANTS } from "../../platform/hooks-composer/variants.js";
import type { VendorType } from "../../types/vendors.js";
import { hostFolder } from "../../utils/host-folder.js";
import type { Vendor } from "./types.js";

/** Hosts known to load another vendor's hook settings files. */
export type CompatHost = "grok" | "cursor" | "copilot";

/**
 * The host that actually launched this hook run, when it can load foreign
 * hook files. Grok injects `GROK_HOOK_*` and Copilot `COPILOT_HOOK_DEPTH`
 * into every hook they spawn; Cursor's payload always carries
 * `cursor_version`.
 */
export function detectCompatHost(
  payload: Record<string, unknown>,
  env: NodeJS.ProcessEnv = process.env,
): CompatHost | null {
  if (env.GROK_HOOK_EVENT || env.GROK_HOOK_NAME) return "grok";
  if (env.COPILOT_HOOK_DEPTH) return "copilot";
  if (typeof payload.cursor_version === "string") return "cursor";
  return null;
}

/** Hook files where oma registers the host's own hooks (project, then home). */
function hostHookFiles(
  host: CompatHost,
  projectRoot: string,
  home: string,
): string[] {
  if (host === "copilot") {
    // Repository hooks, then the user-level copy a global install writes.
    return [
      join(projectRoot, ".github", "hooks", "oma.json"),
      join(hostFolder("copilot", { home }).read, "hooks", "oma.json"),
    ];
  }
  if (host === "grok")
    return [join(projectRoot, ".grok"), hostFolder("grok", { home }).read].map(
      (dir) => join(dir, "hooks", "oma-hooks.json"),
    );
  return [projectRoot, home].map((dir) => join(dir, ".cursor", "hooks.json"));
}

const VENDOR_ARG = (host: CompatHost) =>
  new RegExp(`--vendor\\s+['"]?${host}['"]?(?:\\s|$)`);

/** True when an oma hook registration for `host` exists in its hook files. */
export function hostHasOmaHooks(
  host: CompatHost,
  projectRoot: string,
  home: string = homedir(),
): boolean {
  const pattern = VENDOR_ARG(host);
  for (const file of hostHookFiles(host, projectRoot, home)) {
    try {
      if (!existsSync(file)) continue;
      if (pattern.test(readFileSync(file, "utf-8"))) return true;
    } catch {
      // Unreadable: treat as no registration (dispatch, fail-open).
    }
  }
  return false;
}

export interface CompatYieldInput {
  vendor: Vendor;
  rawStdin: string;
  cwd: string;
  env?: NodeJS.ProcessEnv;
  home?: string;
}

/**
 * Whether this delivery should be dropped because the launching host loaded
 * a foreign vendor's oma hook and runs its own oma registration for the same
 * event. Fail-open: any doubt dispatches.
 */
export function shouldYieldToHostRegistration(
  input: CompatYieldInput,
): boolean {
  try {
    let payload: Record<string, unknown> = {};
    if (input.rawStdin.trim()) {
      const parsed: unknown = JSON.parse(input.rawStdin);
      if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
        payload = parsed as Record<string, unknown>;
      }
    }
    const host = detectCompatHost(payload, input.env ?? process.env);
    if (!host || host === input.vendor) return false;
    const roots = payload.workspace_roots;
    const payloadCwd =
      (typeof payload.cwd === "string" && payload.cwd) ||
      (Array.isArray(roots) && typeof roots[0] === "string" && roots[0]) ||
      (typeof payload.workspaceRoot === "string" && payload.workspaceRoot) ||
      input.cwd;
    return hostHasOmaHooks(
      host,
      resolveProjectRoot(payloadCwd),
      input.home ?? homedir(),
    );
  } catch {
    return false;
  }
}

/**
 * Whether the vendor's own project registration handles this event. Only a
 * global install's wrapper sets `OMA_HOOK_GLOBAL`. In the home directory both
 * would be the same registration, so that one always dispatches.
 */
export function shouldYieldToProject(
  vendor: Vendor,
  cwd: string,
  env: NodeJS.ProcessEnv = process.env,
  home: string = homedir(),
): boolean {
  if (env.OMA_HOOK_GLOBAL !== "1") return false;
  try {
    const root = resolveProjectRoot(cwd);
    return (
      relative(home, root) !== "" &&
      readFileSync(
        join(root, HOOK_VARIANTS[vendor as VendorType].settingsFile),
        "utf-8",
      ).includes(OMA_HOOK_WRAPPER_FILENAME)
    );
  } catch {
    return false;
  }
}
