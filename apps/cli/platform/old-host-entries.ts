/**
 * oma's entries that no host needs any more. A host that reads the shared
 * folder would list a skill twice when it has one in its own folder too, and an
 * entry whose target is gone opens nothing.
 */
import { existsSync, readFileSync, rmdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative, resolve, sep } from "node:path";
import { linkedPath } from "../../../.agents/hooks/core/fs-utils.js";
import { INSTALLED_SKILLS_DIR } from "../constants/index.js";
import { tildePath } from "../utils/display-path.js";
import { isLink } from "../utils/fs-utils.js";
import { installCommand } from "../utils/install-mode-text.js";
import { safeGetInstallMode } from "./install-context.js";
import { readManagedSkills } from "./managed-skill-ownership.js";
import { hostLayouts } from "./other-host-folders.js";
import {
  findHostEntries,
  type HostEntry,
} from "./skills-installer/host-entries.js";
import {
  canProjectSource,
  inside,
} from "./skills-installer/persistent-source.js";
import {
  createGlobalSkillDiscoveryLinks,
  SKILL_OVERLAYS_DIR,
} from "./skills-installer/skill-symlinks.js";
import { sharedSkillsDir } from "./skills-installer/vendor-dirs.js";
import { VendorLinks } from "./skills-installer/vendor-links.js";
import {
  getNativeWorkflowNames,
  linkSharedWorkflows,
} from "./skills-installer/workflow-links.js";

/** Command that removes every entry that {@link findOldEntries} finds. */
export const OLD_ENTRIES_FIX_COMMAND = "oma link";

/** Whether `shared/<name>/SKILL.md` opens as a usable file (not Git link-text). */
function hasUsableSharedEntry(shared: string, name: string): boolean {
  const file = join(shared, name, "SKILL.md");
  try {
    return statSync(file).isFile() && (isLink(file) || !linkedPath(file));
  } catch {
    return false;
  }
}

/**
 * The entries to remove, in the folders of every host, selected or not.
 * Read-only.
 */
export function findOldEntries(installRoot: string): HostEntry[] {
  const root = resolve(installRoot);
  const global = safeGetInstallMode() === "global";
  // A temporary installation changes nothing outside its own folder.
  const persistent = canProjectSource(root, homedir(), root, true);
  const links = new VendorLinks(root);
  const managed = readManagedSkills(root);
  const originals = join(root, INSTALLED_SKILLS_DIR);
  const shared = sharedSkillsDir(root);
  let nativeWorkflows: boolean | undefined;
  const hasNativeWorkflows = (): boolean =>
    (nativeWorkflows ??= getNativeWorkflowNames(root).length > 0);

  const entries = new Map<string, HostEntry>();
  for (const folders of hostLayouts(root))
    for (const entry of findHostEntries(root, folders)) {
      const { dir, retired } = entry.folder;
      // A project takes nothing out of HOME that a host there still needs.
      if (inside(root, dir) || (persistent && (global || retired)))
        entries.set(entry.path, entry);
    }

  const isOld = ({ name, folder, kind, target, live }: HostEntry): boolean => {
    // Without that folder the installation is broken, and nothing in it is gone.
    // Once workflows moved into `.agents/skills/`, a dead link to the retired
    // `.agents/workflows/` folder is old even after `.agents/workflows/` is gone.
    if (!live) {
      return (
        existsSync(join(root, ...target.split("/").slice(0, 2))) ||
        (target.startsWith(".agents/workflows/") && hasNativeWorkflows())
      );
    }
    if (!folder.retired) return false;
    if (!hasUsableSharedEntry(shared, name)) return false;
    return (
      kind !== "link" ||
      target === `.agents/workflows/${name}.md` ||
      target === `${INSTALLED_SKILLS_DIR}/${name}/SKILL.md` ||
      target.startsWith(`${SKILL_OVERLAYS_DIR}/${name}/`) ||
      (target === `${INSTALLED_SKILLS_DIR}/${name}` &&
        (name.startsWith("oma-") ||
          managed.has(name) ||
          links.isWorkflow(originals, name)))
    );
  };
  const old = new Set([...entries.values()].filter(isOld));
  // Beside its own skills oma linked those of the user.
  const filled = new Set(
    [...old].filter((it) => it.folder.retired).map((it) => it.folder.dir),
  );
  for (const entry of entries.values())
    if (
      filled.has(entry.folder.dir) &&
      entry.target === `${INSTALLED_SKILLS_DIR}/${entry.name}` &&
      existsSync(join(originals, entry.name)) &&
      hasUsableSharedEntry(shared, entry.name)
    )
      old.add(entry);
  return [...old];
}

/**
 * Remove them, and a folder that is empty then. One that cannot be removed is
 * left for the next run, and `oma doctor` shows it.
 */
export function removeOldEntries(installRoot: string): HostEntry[] {
  const links = new VendorLinks(installRoot);
  const removed = findOldEntries(installRoot).filter(
    ({ path, kind, container }) => {
      try {
        if (kind === "copy") rmSync(path, { recursive: true });
        else links.remove(path, container);
        return true;
      } catch {
        return false;
      }
    },
  );
  for (const dir of new Set(removed.map(({ folder }) => folder.dir))) {
    try {
      rmdirSync(dir);
    } catch {
      // Something else is in it.
    }
  }
  try {
    links.ledger.save();
  } catch {
    // A stale ledger entry never grants ownership of a new file.
  }
  return removed;
}

/**
 * Show every skill and workflow in the shared folder, then remove the old
 * entries. In this order no host is without one.
 */
export function moveToSharedFolder(installRoot: string): {
  removed: HostEntry[];
  skipped: string[];
} {
  if (safeGetInstallMode() === "global")
    createGlobalSkillDiscoveryLinks(installRoot);
  const { skipped } = linkSharedWorkflows(installRoot);
  return { removed: removeOldEntries(installRoot), skipped };
}

/** A path for the user: below the project with `/`, any other with `~`. */
export function entryLabel(installRoot: string, path: string): string {
  const root = resolve(installRoot);
  return safeGetInstallMode() !== "global" && inside(root, path)
    ? relative(root, path).replaceAll(sep, "/")
    : tildePath(path);
}

export interface OldEntryNote {
  /** An entry whose target is gone, or the folder of all the others. */
  path: string;
  label: string;
  reason: string;
}

/** One note for each entry whose target is gone, and one for each folder. */
export function oldEntryNotes(
  installRoot: string,
  entries: readonly HostEntry[],
): OldEntryNote[] {
  const label = (path: string): string => entryLabel(installRoot, path);
  const counts = new Map<string, number>();
  for (const { live, folder } of entries)
    if (live) counts.set(folder.dir, (counts.get(folder.dir) ?? 0) + 1);
  return [
    ...entries
      .filter(({ live }) => !live)
      .map(({ path, target }) => ({
        path,
        label: label(path),
        reason: `${target} no longer exists`,
      })),
    ...[...counts].map(([path, count]) => ({
      path,
      label: label(join(path, "*")),
      reason: `${count} ${count === 1 ? "entry" : "entries"}, the host reads ${label(sharedSkillsDir(installRoot))}`,
    })),
  ];
}

/**
 * One note, if any, about the commands that a person changed and whose workflow
 * is gone from `.agents/workflows/`. oma leaves these files as they are.
 */
export function changedCommandNotes(installRoot: string): string[] {
  const root = resolve(installRoot);
  const global = safeGetInstallMode() === "global";
  const changed: string[] = [];
  findHostEntries(root, undefined, (path, name) => {
    const workflow = `.agents/workflows/${name}.md`;
    if (!(global || inside(root, path)) || existsSync(join(root, workflow)))
      return;
    try {
      if (readFileSync(path, "utf-8").replaceAll("\\", "/").includes(workflow))
        changed.push(entryLabel(root, path));
    } catch {
      // No file, or one that cannot be read.
    }
  });
  if (changed.length === 0) return [];
  const skills = entryLabel(root, join(root, INSTALLED_SKILLS_DIR));
  return [
    `You changed these files, so OMA left them, but the workflow that each one names is gone: ${changed.sort().join(", ")}. OMA's workflows are now in ${skills}/<name>/SKILL.md. Name that file instead, or delete yours and run \`${installCommand(OLD_ENTRIES_FIX_COMMAND)}\`.`,
  ];
}
