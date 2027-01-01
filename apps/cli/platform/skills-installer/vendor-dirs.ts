import { homedir } from "node:os";
import { join, sep } from "node:path";
import {
  CLI_SKILLS_DIR,
  EXTENSION_VENDORS,
  INSTALLED_SKILLS_DIR,
  VENDORS,
} from "../../constants/index.js";
import type { CliTool, CliVendor, VendorType } from "../../types/index.js";
import { tildePath } from "../../utils/display-path.js";
import {
  type HostFolders,
  hostPath,
  readFolders,
} from "../../utils/host-folder.js";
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

/** The skills folder that hosts share: of the project, or of the user. */
export function sharedSkillsDir(installRoot: string): string {
  return join(
    safeGetInstallMode() === "global" ? homedir() : installRoot,
    INSTALLED_SKILLS_DIR,
  );
}

/**
 * Resolve the absolute directory where vendor skill symlinks should live.
 *
 * Mode-aware: when the active install context is "global", uses `spec.homePath`
 * in the user folder of the host (`hostFolder`; `folders` names another one).
 * Otherwise uses `spec.projectPath`. Vendors with `requiresHomeConsent` always
 * resolve to the user folder regardless of mode (matches hermes legacy
 * semantics).
 */
export function vendorSkillsDir(
  cli: CliTool,
  installRoot: string,
  folders?: HostFolders,
): string {
  const spec = CLI_SKILLS_DIR[cli];
  return inUserFolder(cli)
    ? hostPath(homedir(), spec.homePath, true, folders)
    : join(installRoot, spec.projectPath);
}

/** Whether the skill folder of the host lies in HOME and not in the project. */
export function inUserFolder(cli: CliTool): boolean {
  return vendorRequiresHomeConsent(cli) || safeGetInstallMode() === "global";
}

/** Where a host finds the skills and workflows of an installation. */
export function hostSkillsDir(vendor: CliVendor, installRoot: string): string {
  const own = (Object.keys(CLI_SKILLS_DIR) as CliTool[]).find(
    (cli) => cli === vendor && !CLI_SKILLS_DIR[cli].native,
  );
  return own ? vendorSkillsDir(own, installRoot) : sharedSkillsDir(installRoot);
}

/**
 * Whether the host reads its skill folder through a link, as a mirror does. Only
 * Windows counts the `..` of a relative link from the path it came by, so only
 * there a link has to hold the whole path. macOS and Linux count from the place
 * where the link really lies, and there a relative link is better, because it
 * survives a home folder that is moved or mounted elsewhere.
 */
export function readsThroughLink(cli: CliTool): boolean {
  if (process.platform !== "win32" || !inUserFolder(cli)) return false;
  const { homePath } = CLI_SKILLS_DIR[cli];
  return (
    hostPath(homedir(), homePath, true) !==
    hostPath(homedir(), homePath, true, readFolders(homedir()))
  );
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
 * User-facing display path for a vendor's skill directory: the real folder,
 * with `~` for HOME, or the project-relative path. It uses the separator of
 * the system, so a line that adds a name to it shows one kind of separator.
 */
export function getVendorDisplayPath(cli: CliTool): string {
  const path = inUserFolder(cli)
    ? tildePath(vendorSkillsDir(cli, ""))
    : CLI_SKILLS_DIR[cli].projectPath;
  return path.replaceAll("/", sep);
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
  return sources.every((source) =>
    canProjectSource(installRoot, dir, source, inUserFolder(cli)),
  );
}
