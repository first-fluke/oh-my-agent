import { homedir } from "node:os";
import { join } from "node:path";
import {
  CLI_SKILLS_DIR,
  EXTENSION_VENDORS,
  VENDORS,
} from "../../constants/index.js";
import type { CliTool, CliVendor, VendorType } from "../../types/index.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource } from "./persistent-source.js";

/**
 * Vendors with a hook bridge (settings, prompt hooks, agent variants) — exactly
 * the canonical VENDORS set. Vendors NOT here (copilot, hermes = install-only;
 * pi, opencode = extension composers) are excluded by construction.
 */
const HOOK_VENDORS: ReadonlySet<VendorType> = new Set(VENDORS);

/**
 * Type guard: narrows a `CliVendor` to `VendorType` if it supports
 * hook-based vendor adaptation. Use as a `.filter()` predicate to safely
 * derive `hookVendors` from a free-form vendor list.
 */
export function isHookVendor(v: CliVendor): v is VendorType {
  return HOOK_VENDORS.has(v as VendorType);
}

/**
 * True for vendors whose hooks install as in-process extensions (e.g. `pi`)
 * rather than settings-file registrations. Such vendors are NOT `VendorType`
 * and must be routed to their dedicated composer (`installPiExtension`), never
 * to `installVendorAdaptations`. Accepts a raw string because these vendors do
 * not appear in the `CliVendor` union.
 */
export function isExtensionVendor(v: string): boolean {
  return (EXTENSION_VENDORS as readonly string[]).includes(v);
}

/**
 * Resolve the absolute directory where vendor skill symlinks should live.
 *
 * Mode-aware: when the active install context is "global", uses `spec.homePath`
 * under the actual `homedir()`. Otherwise uses
 * `spec.projectPath`. Vendors with `requiresHomeConsent` always resolve under
 * the user's HOME regardless of mode (matches hermes legacy semantics).
 */
export function vendorSkillsDir(cli: CliTool, installRoot: string): string {
  const spec = CLI_SKILLS_DIR[cli];

  if (spec.requiresHomeConsent === true) {
    return join(homedir(), spec.homePath);
  }

  if (safeGetInstallMode() === "global") {
    return join(homedir(), spec.homePath);
  }

  return join(installRoot, spec.projectPath);
}

/**
 * Whether installing this vendor's skills writes outside the project
 * directory (i.e., into the user's HOME). Callers MUST obtain explicit
 * user consent before proceeding when this returns true.
 */
export function vendorRequiresHomeConsent(cli: CliTool): boolean {
  return Boolean(CLI_SKILLS_DIR[cli].requiresHomeConsent);
}

/**
 * User-facing display path for a vendor's skill directory.
 * Vendors that require home consent get a `~/...` prefix; project-base
 * vendors return the project-relative path verbatim.
 */
export function getVendorDisplayPath(cli: CliTool): string {
  const spec = CLI_SKILLS_DIR[cli];
  return spec.requiresHomeConsent ? `~/${spec.homePath}` : spec.projectPath;
}

/**
 * Whether links to `sources` may be written into a vendor's skill folder: a
 * folder in HOME must not point at a temp directory or a linked worktree.
 */
export function canLinkSkills(
  installRoot: string,
  cli: CliTool,
  sources: readonly string[],
): boolean {
  const dir = vendorSkillsDir(cli, installRoot);
  const global =
    vendorRequiresHomeConsent(cli) || safeGetInstallMode() === "global";
  return sources.every((source) =>
    canProjectSource(installRoot, dir, source, global),
  );
}
