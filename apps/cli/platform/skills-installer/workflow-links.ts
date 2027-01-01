import * as fs from "node:fs";
import { join, relative, sep } from "node:path";
import {
  hasWorkflowKindFrontmatter,
  isLegacyWorkflowLinkFolder,
  linkedPath,
} from "../../../../.agents/hooks/core/fs-utils.js";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import { tildePath } from "../../utils/display-path.js";
import { isFolder } from "../../utils/fs-utils.js";
import { normalizeLineEndings, sha256Hex } from "../../utils/hash.js";
import { sameFolder } from "../../utils/host-folder.js";
import {
  LINK_MODE,
  linkTextAtFolder,
  modesInGit,
} from "../../utils/link-text.js";
import { safeGetInstallMode } from "../install-context.js";
import { canProjectSource } from "./persistent-source.js";
import {
  canLinkSkills,
  getVendorDisplayPath,
  inUserFolder,
  readsThroughLink,
  sharedSkillsDir,
  vendorSkillsDir,
} from "./vendor-dirs.js";
import { lstat, readDir, VendorLinks } from "./vendor-links.js";
import {
  inspectWorkflowAvailability,
  resolveWorkflowSource,
} from "./workflow-dependencies.js";

interface LinkOutcome {
  created: string[];
  skipped: string[];
}

/**
 * Names of native workflows living directly under
 * `<installRoot>/.agents/skills/<name>/SKILL.md` (with `metadata.oma-kind:
 * workflow`, excluding legacy symlinks/copies pointing to `.agents/workflows/`).
 */
export function getNativeWorkflowNames(installRoot: string): string[] {
  const skillsDir = join(installRoot, INSTALLED_SKILLS_DIR);
  if (!isFolder(skillsDir)) return [];
  return (fs.readdirSync(skillsDir, { withFileTypes: true }) ?? [])
    .filter(
      (entry) =>
        entry.isDirectory() &&
        !entry.name.startsWith("_") &&
        !entry.name.startsWith(".") &&
        !isLegacyWorkflowLinkFolder(skillsDir, entry.name) &&
        hasWorkflowKindFrontmatter(join(skillsDir, entry.name, "SKILL.md")),
    )
    .map((entry) => entry.name)
    .sort();
}

/** Names of user-created or legacy workflows in `<installRoot>/.agents/workflows/*.md`. */
export function getLegacyWorkflowNames(installRoot: string): string[] {
  const dir = join(installRoot, ".agents", "workflows");
  if (!isFolder(dir)) return [];
  return (fs.readdirSync(dir, { withFileTypes: true }) ?? [])
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map((entry) => entry.name.slice(0, -".md".length))
    .sort();
}

/**
 * Names of all workflows installed under `<installRoot>`: both native
 * `.agents/skills/<name>/SKILL.md` workflows and custom/legacy
 * `.agents/workflows/<name>.md` workflows.
 */
export function getInstalledWorkflowNames(installRoot: string): string[] {
  return [
    ...new Set([
      ...getNativeWorkflowNames(installRoot),
      ...getLegacyWorkflowNames(installRoot),
    ]),
  ].sort();
}

/**
 * Remove existing OMA-managed workflow links/hardlinks/copies/wrappers in
 * `<installRoot>/.agents/skills/<name>/SKILL.md` BEFORE copying release files,
 * so `cpSync` never writes through a symlink or mutates `.agents/workflows/`
 * through a hardlink.
 *
 * Returns any names in `incomingWorkflows` where the user already keeps a
 * non-workflow skill at `.agents/skills/<name>/SKILL.md`; callers must skip
 * overwriting those folders so user skills are preserved.
 */
export function clearLegacyWorkflowLinks(
  installRoot: string,
  incomingWorkflows: Iterable<string>,
  retiredFiles?: Record<string, readonly string[]>,
): string[] {
  const skillsDir = join(installRoot, INSTALLED_SKILLS_DIR);
  if (!fs.existsSync(skillsDir)) return [];
  const links = new VendorLinks(installRoot);
  const collisions: string[] = [];
  try {
    for (const name of incomingWorkflows) {
      const folder = join(skillsDir, name);
      const stat = lstat(folder);
      if (!stat) continue;
      if (stat.isSymbolicLink()) {
        if (links.entry(folder)) links.remove(folder);
        else collisions.push(name);
        continue;
      }
      if (!stat.isDirectory()) {
        collisions.push(name);
        continue;
      }
      const skillFile = join(folder, "SKILL.md");
      const fileStat = lstat(skillFile);
      if (!fileStat) continue;
      if (links.entry(skillFile, name)) {
        links.remove(skillFile);
        continue;
      }
      if (fileStat.isFile() && retiredFiles) {
        const hashes = retiredFiles[`.agents/workflows/${name}.md`];
        if (hashes?.length) {
          try {
            const hash = sha256Hex(
              normalizeLineEndings(fs.readFileSync(skillFile, "utf-8")),
            ).slice(0, 16);
            if (hashes.includes(hash)) {
              links.remove(skillFile);
              continue;
            }
          } catch {
            // unreadable — treat conservatively below
          }
        }
      }
      if (!hasWorkflowKindFrontmatter(skillFile)) collisions.push(name);
    }
  } finally {
    links.ledger.save();
  }
  return collisions;
}

/** The workflows that can run, and why each other one cannot. */
function checkWorkflows(
  installRoot: string,
  names: readonly string[],
): { available: string[]; unavailable: string[] } {
  const available: string[] = [];
  const unavailable: string[] = [];
  for (const name of names) {
    const state = inspectWorkflowAvailability(installRoot, name);
    if (state.available) available.push(name);
    else
      unavailable.push(
        `${name} (disabled: ${state.issue ?? `missing required skills ${state.missingRequired.join(", ")}`})`,
      );
  }
  return { available, unavailable };
}

/** The workflows whose required skills are installed. */
export function getAvailableWorkflowNames(installRoot: string): string[] {
  return checkWorkflows(installRoot, getInstalledWorkflowNames(installRoot))
    .available;
}

/**
 * Make oma's workflow entries in `dir` equal to `names`: remove the ones of
 * other workflows, then link each native workflow as a directory link `<name>`
 * (so hosts like Codex see a real `SKILL.md` file inside it) and each legacy
 * `.agents/workflows/<name>.md` as `<name>/SKILL.md`. `whole` is that of
 * {@link VendorLinks.place}.
 *
 * On Windows, a folder `<name>` that Git has stays one, with the link in it:
 * without the right to make links, one to a folder is a junction, and Git writes
 * through that into the skill. Where Git has `SKILL.md` itself as a link, only a
 * real one or its text may be there, because Git takes any other content for the
 * path of the link. `modeInGit` gives the mode of that file, if Git has it.
 */
function syncWorkflowLinks(
  installRoot: string,
  links: VendorLinks,
  dir: string,
  label: string,
  names: readonly string[],
  whole = false,
  modeInGit: (name: string) => string | undefined = () => undefined,
): LinkOutcome {
  const outcome: LinkOutcome = { created: [], skipped: [] };
  const skills = join(links.agentsDir, "skills");
  const holdsOriginals = sameFolder(dir, skills);

  for (const entry of readDir(dir)) {
    const { name } = entry;
    const folder = join(dir, name);
    const wanted = names.includes(name);
    const mode = modeInGit(name);
    const source = wanted
      ? resolveWorkflowSource(installRoot, name)
      : undefined;
    if (entry.isDirectory()) {
      const file = join(folder, "SKILL.md");
      // Git has this folder, and the file in it can be what Git expects.
      const stays = mode === LINK_MODE ? linkedPath(file) : mode;
      if (
        links.isWorkflowLink(dir, name) &&
        (!wanted || (!holdsOriginals && source?.kind === "skill-dir" && !stays))
      )
        links.remove(file, folder);
      continue;
    }
    if (holdsOriginals) continue;
    const link = links.entry(folder);
    const isOwnedWorkflowDir = link?.live
      ? link.source === join(skills, name) && links.isWorkflow(skills, name)
      : Boolean(link && wanted);
    if (
      isOwnedWorkflowDir &&
      (!wanted || source?.kind === "legacy-file" || !link?.live || mode)
    )
      links.remove(folder);
  }

  for (const name of names) {
    const source = resolveWorkflowSource(installRoot, name);
    if (!source) continue;
    if (holdsOriginals && source.kind === "skill-dir") continue;
    const folder = join(dir, name);
    const stat = lstat(folder);
    const mode = modeInGit(name);
    const placeFile = (): string | undefined => {
      const file = join(folder, "SKILL.md");
      if (mode === LINK_MODE && !lstat(file)) {
        fs.mkdirSync(folder, { recursive: true });
        const text = relative(folder, source.file).replaceAll(sep, "/");
        fs.writeFileSync(file, text);
      }
      return links.place(file, source.file, "file", whole);
    };
    let reason: string | undefined;
    if (source.kind === "skill-dir") {
      // Preserve extra user files if a real folder already sits here.
      reason = (stat ? stat.isDirectory() : mode)
        ? placeFile()
        : links.place(folder, source.dir, "dir", whole);
    } else {
      reason = stat && !stat.isDirectory() ? "unexpected entry" : placeFile();
    }
    if (reason) outcome.skipped.push(`${join(label, name)} (${reason})`);
    else outcome.created.push(join(label, name));
  }
  return outcome;
}

/**
 * Show each workflow once in the shared folder, to every host that reads it. A
 * skill of the user with the name of a workflow stays, and is shown instead.
 */
export function linkSharedWorkflows(installRoot: string): LinkOutcome {
  const global = safeGetInstallMode() === "global";
  const links = new VendorLinks(installRoot);
  const workflows = join(links.agentsDir, "workflows");
  const skills = join(links.agentsDir, "skills");
  // Without either folder the installation is broken, and no workflow is gone.
  if (!fs.existsSync(workflows) && !fs.existsSync(skills))
    return { created: [], skipped: [] };
  const dir = sharedSkillsDir(installRoot);
  const label = global ? tildePath(dir) : INSTALLED_SKILLS_DIR;
  const sourceBase = fs.existsSync(skills) ? skills : workflows;
  if (!canProjectSource(installRoot, dir, sourceBase, global))
    return { created: [], skipped: [`${label} (transient source)`] };
  const { available, unavailable } = checkWorkflows(
    installRoot,
    getInstalledWorkflowNames(installRoot),
  );
  try {
    const outcome = syncWorkflowLinks(
      installRoot,
      links,
      dir,
      label,
      available,
    );
    outcome.skipped.push(...unavailable.map((reason) => join(label, reason)));
    return outcome;
  } finally {
    links.ledger.save();
  }
}

/**
 * Show each workflow in the folder of every host that does not read the shared
 * one.
 */
export function createVendorWorkflowSymlinks(
  installRoot: string,
  cliTools: CliTool[],
  workflowNames: string[],
): LinkOutcome {
  const created: string[] = [];
  const skipped: string[] = [];
  const links = new VendorLinks(installRoot);
  const { available, unavailable } = checkWorkflows(installRoot, workflowNames);
  const skills = join(links.agentsDir, "skills");
  const workflows = join(links.agentsDir, "workflows");
  const sourceBase = fs.existsSync(skills) ? skills : workflows;
  // A start of Git costs time on Windows: one for all hosts, and none for a
  // folder outside of the project.
  const inProject = cliTools.filter(
    (cli) => !CLI_SKILLS_DIR[cli].native && !inUserFolder(cli),
  );
  const modes = modesInGit(
    installRoot,
    process.platform === "win32"
      ? inProject.map((cli) => CLI_SKILLS_DIR[cli].projectPath)
      : [],
  );

  try {
    for (const cli of cliTools) {
      const { native, projectPath } = CLI_SKILLS_DIR[cli];
      if (native) continue;
      const dir = vendorSkillsDir(cli, installRoot);
      if (linkTextAtFolder(dir)) continue;
      const label = getVendorDisplayPath(cli);
      const sources = workflowNames.map(
        (name) =>
          resolveWorkflowSource(installRoot, name)?.file ??
          links.workflow(name),
      );
      if (!canLinkSkills(installRoot, cli, [sourceBase, ...sources])) {
        skipped.push(`${label} (transient source; global links preserved)`);
        continue;
      }
      skipped.push(...unavailable.map((reason) => join(label, reason)));
      const outcome = syncWorkflowLinks(
        installRoot,
        links,
        dir,
        label,
        available,
        readsThroughLink(cli),
        (name) => modes.get(`${projectPath}/${name}/SKILL.md`),
      );
      created.push(...outcome.created);
      skipped.push(...outcome.skipped);
    }
  } finally {
    links.ledger.save();
  }
  return { created, skipped };
}
