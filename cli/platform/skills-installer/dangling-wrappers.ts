/**
 * Dangling vendor wrappers: entries oma wrote into a vendor folder to expose a
 * workflow or skill, whose target under `.agents/` no longer exists.
 *
 * The per-vendor installers prune their own folder, but only for the vendors a
 * run reconciles. This pass covers every folder oma has ever written, selected
 * or not, so an unselected or retired vendor does not keep commands that read
 * a missing file. An entry is removed when it is oma's (see VendorLinks) and
 * its target is missing while the directory that should hold it still exists:
 * a missing `.agents/workflows/` is a broken install, not a retired workflow.
 *
 * A global installation is scanned in the folders that the hosts have now and in
 * the standard ones below HOME: a target that is gone is gone for both. The
 * HOME-scoped vendor folders of a project install are not scanned: writing there
 * needs the consent the vendor selection records.
 */
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import { type HostFolders, hostPath } from "../../utils/host-folder.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource, inside } from "./persistent-source.js";
import { vendorSkillsDir } from "./vendor-dirs.js";
import { readDir, VendorLinks } from "./vendor-links.js";

/** Command that removes every wrapper {@link findDanglingVendorWrappers} reports. */
export const DANGLING_WRAPPER_FIX_COMMAND = "oma link";

export interface DanglingWrapper {
  /** Absolute path of the entry to remove. */
  path: string;
  /** `path` relative to the native root, with forward slashes, if below it. */
  display: string;
  /** How ownership was proven. */
  kind: "link" | "generated";
  /** The target, relative to the install root, with forward slashes. */
  target: string;
  /** Directory oma created for the entry; removed afterwards when empty. */
  container?: string;
}

/** Folders of flat wrapper files, relative to the native root. */
const FILE_FOLDERS: readonly [dir: string, suffix: string][] = [
  [".github/prompts", ".prompt.md"],
  [".zcode/commands", ".md"],
  [".pi/prompts", ".md"],
  [".pi/agent/prompts", ".md"],
];

const posix = (path: string): string => path.split(sep).join("/");

function skillFolders(
  installRoot: string,
  nativeRoot: string,
  danglingOnly: boolean,
  hostFolders?: HostFolders,
): string[] {
  const clis = Object.keys(CLI_SKILLS_DIR) as CliTool[];
  const folders = [
    ...clis.map((cli) => vendorSkillsDir(cli, installRoot, hostFolders)),
    ...clis.map((cli) => join(nativeRoot, CLI_SKILLS_DIR[cli].homePath)),
    // The project path too: a global install can still hold project-era links.
    ...clis.map((cli) => join(nativeRoot, CLI_SKILLS_DIR[cli].projectPath)),
    // Retired vendor: nothing else prunes what earlier releases wrote.
    join(nativeRoot, ".gemini", "skills"),
    // The shared discovery folder of a global install.
    ...(danglingOnly || resolve(nativeRoot) === resolve(installRoot)
      ? []
      : [join(nativeRoot, ".agents", "skills")]),
  ];
  return [...new Set(folders.map((folder) => resolve(folder)))];
}

/**
 * List oma's dangling wrappers in every vendor folder, selected or not.
 * Read-only; never throws.
 */
export function findDanglingVendorWrappers(
  installRoot: string,
  nativeRoot: string = safeGetInstallMode() === "global"
    ? homedir()
    : installRoot,
): DanglingWrapper[] {
  return scanWrappers(installRoot, nativeRoot, true);
}

/**
 * Every wrapper this install owns, HOME-scoped folders included. `hostFolders`
 * names other user folders of the hosts than the ones they have now.
 */
export function findVendorWrappers(
  installRoot: string,
  nativeRoot: string,
  hostFolders?: HostFolders,
): DanglingWrapper[] {
  return scanWrappers(installRoot, nativeRoot, false, hostFolders);
}

function scanWrappers(
  installRoot: string,
  nativeRoot: string,
  danglingOnly: boolean,
  hostFolders?: HostFolders,
): DanglingWrapper[] {
  const links = new VendorLinks(installRoot);
  const native = resolve(nativeRoot);
  const global = safeGetInstallMode() === "global";
  // A global projection is only pruned from a persistent install source (not
  // a temp directory or linked worktree).
  const persistent =
    danglingOnly &&
    canProjectSource(installRoot, nativeRoot, installRoot, true);
  const scanned = (dir: string): boolean =>
    !danglingOnly ||
    ((global || inside(native, dir)) &&
      (persistent || inside(resolve(installRoot), dir)));

  const found: DanglingWrapper[] = [];
  const check = (path: string, container?: string): void => {
    const entry = links.entry(path);
    if (!entry || (danglingOnly && entry.live)) return;
    const target = relative(resolve(installRoot), entry.source);
    const [agents = "", holder = "", ...rest] = target.split(sep);
    if (rest.length === 0) return;
    if (danglingOnly && !existsSync(join(installRoot, agents, holder))) return;
    found.push({
      path,
      display: inside(native, path) ? posix(relative(native, path)) : path,
      kind: entry.kind,
      target: posix(target),
      ...(container ? { container } : {}),
    });
  };

  try {
    for (const dir of skillFolders(
      installRoot,
      nativeRoot,
      danglingOnly,
      hostFolders,
    ).filter(scanned)) {
      for (const entry of readDir(dir)) {
        const path = join(dir, entry.name);
        if (entry.isSymbolicLink()) check(path);
        else if (entry.isDirectory()) check(join(path, "SKILL.md"), path);
      }
    }
    for (const [folder, suffix] of FILE_FOLDERS) {
      const own = hostPath(nativeRoot, folder, global, hostFolders);
      for (const dir of new Set([resolve(own), resolve(nativeRoot, folder)])) {
        if (!scanned(dir)) continue;
        for (const { name } of readDir(dir))
          if (name.endsWith(suffix)) check(join(dir, name));
      }
    }
  } catch {
    return [];
  }
  return found.sort((a, b) => a.display.localeCompare(b.display));
}

/**
 * Remove every wrapper {@link findDanglingVendorWrappers} reports and return
 * the ones removed. Best-effort per entry: one that cannot be removed is left
 * for the next run (and for `oma doctor` to report).
 */
export function removeDanglingVendorWrappers(
  installRoot: string,
  nativeRoot?: string,
): DanglingWrapper[] {
  const links = new VendorLinks(installRoot);
  const removed = findDanglingVendorWrappers(installRoot, nativeRoot).filter(
    ({ path, container }) => {
      try {
        links.remove(path, container);
        return true;
      } catch {
        return false;
      }
    },
  );
  try {
    links.ledger.save();
  } catch {
    // A stale ledger entry never grants ownership of a new file.
  }
  return removed;
}
