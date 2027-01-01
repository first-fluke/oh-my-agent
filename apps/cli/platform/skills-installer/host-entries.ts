/**
 * What oma wrote into the folders of the hosts, and into the one that they
 * share, to show a skill or a workflow. Every folder that oma has ever written
 * is looked at, for each host, selected or not. `VendorLinks` says which entry
 * is oma's; the rest is the user's.
 */
import { homedir } from "node:os";
import { join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import {
  type HostFolders,
  hostPath,
  realFolder,
  sameFolder,
} from "../../utils/host-folder.js";
import { safeGetInstallMode } from "../install-context.js";
import { readManagedSkills } from "../managed-skill-ownership.js";
import { inside } from "./persistent-source.js";
import { sameSkillTree } from "./skill-symlinks.js";
import { sharedSkillsDir, vendorSkillsDir } from "./vendor-dirs.js";
import { type OwnedEntry, readDir, VendorLinks } from "./vendor-links.js";

interface EntryFolder {
  dir: string;
  /** oma puts nothing here any more: the host reads the shared folder. */
  retired: boolean;
  /** The entries are files with this end; else each one is a skill folder. */
  suffix?: string;
}

export interface HostEntry {
  path: string;
  name: string;
  folder: EntryFolder;
  /** A `copy` is a whole skill folder that is equal to oma's own. */
  kind: OwnedEntry["kind"] | "copy";
  /** What it shows, relative to the install root, with forward slashes. */
  target: string;
  /** False when that is gone, so the host lists something that fails. */
  live: boolean;
  /** The folder oma made for the entry; it goes too when nothing else is in it. */
  container?: string;
}

/** Folders in which older releases showed the workflows as files. */
const FILE_FOLDERS: readonly [dir: string, suffix: string][] = [
  [".github/prompts", ".prompt.md"],
  [".zcode/commands", ".md"],
  [".pi/prompts", ".md"],
  [".pi/agent/prompts", ".md"],
];

/** The folders to look at; the ones in use come first. */
function entryFolders(
  installRoot: string,
  hostFolders?: HostFolders,
): EntryFolder[] {
  const global = safeGetInstallMode() === "global";
  const nativeRoot = global ? homedir() : installRoot;
  const folders = new Map<string, EntryFolder>();
  const add = (dir: string, retired: boolean, suffix?: string): void => {
    const real = realFolder(dir);
    if (!folders.has(real))
      folders.set(real, { dir: resolve(dir), retired, suffix });
  };
  add(sharedSkillsDir(installRoot), false);
  const clis = (Object.keys(CLI_SKILLS_DIR) as CliTool[]).sort(
    (a, b) =>
      Number(CLI_SKILLS_DIR[a].native ?? false) -
      Number(CLI_SKILLS_DIR[b].native ?? false),
  );
  for (const cli of clis) {
    const { homePath, projectPath, native = false } = CLI_SKILLS_DIR[cli];
    add(vendorSkillsDir(cli, installRoot, hostFolders), native);
    add(join(nativeRoot, homePath), native);
    // A global install can still hold links from a project in HOME.
    add(join(nativeRoot, projectPath), native);
  }
  // Gemini CLI, which oma does not serve any more.
  add(join(nativeRoot, ".gemini", "skills"), true);
  for (const [folder, suffix] of FILE_FOLDERS) {
    add(hostPath(nativeRoot, folder, global, hostFolders), true, suffix);
    add(join(nativeRoot, folder), true, suffix);
  }
  return [...folders.values()];
}

/**
 * Every entry of this installation. `hostFolders` names other user folders of
 * the hosts than the ones they have now. `foreign` gets every other file in
 * such a place. Read-only.
 */
export function findHostEntries(
  installRoot: string,
  hostFolders?: HostFolders,
  foreign?: (path: string, name: string) => void,
): HostEntry[] {
  const links = new VendorLinks(installRoot);
  const originals = join(links.agentsDir, "skills");
  const managed = readManagedSkills(installRoot);
  const found: HostEntry[] = [];

  for (const folder of entryFolders(installRoot, hostFolders)) {
    const entries = readDir(folder.dir);
    if (entries.length === 0) continue;
    const holdsOriginals = sameFolder(folder.dir, originals);
    const check = (path: string, name: string, container?: string): boolean => {
      const entry = links.entry(path, name);
      if (!entry || !inside(links.agentsDir, entry.source)) {
        foreign?.(path, name);
        return false;
      }
      const target = relative(resolve(installRoot), entry.source);
      if (target.split(sep).length < 3) return false;
      const { kind, live } = entry;
      found.push({
        path,
        name,
        folder,
        kind,
        target: target.replaceAll(sep, "/"),
        live,
        container,
      });
      return true;
    };
    for (const entry of entries) {
      const path = join(folder.dir, entry.name);
      if (folder.suffix) {
        if (entry.name.endsWith(folder.suffix))
          check(path, entry.name.slice(0, -folder.suffix.length));
      } else if (!entry.isDirectory()) {
        // Beside the originals, a link is the user's.
        if (!holdsOriginals) check(path, entry.name);
      } else if (
        !check(join(path, "SKILL.md"), entry.name, path) &&
        folder.retired &&
        managed.has(entry.name) &&
        isCopy(path, join(originals, entry.name))
      ) {
        found.push({
          path,
          name: entry.name,
          folder,
          kind: "copy",
          target: `${INSTALLED_SKILLS_DIR}/${entry.name}`,
          live: true,
        });
      }
    }
  }
  return found.sort((a, b) => a.path.localeCompare(b.path));
}

/** Git holds a folder link of Windows (a junction) as a copy of the folder. */
function isCopy(folder: string, original: string): boolean {
  try {
    return sameSkillTree(folder, original);
  } catch {
    return false;
  }
}
