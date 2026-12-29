import * as fs from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import type { CliTool } from "../../types/index.js";
import { isFolder } from "../../utils/fs-utils.js";
import { sameFolder } from "../../utils/host-folder.js";
import { linkTextAtFolder } from "../../utils/link-text.js";
import { createLink } from "../fs-link.js";
import { readManagedSkills } from "../managed-skill-ownership.js";
import { canProjectSource } from "./persistent-source.js";
import {
  canLinkSkills,
  getVendorDisplayPath,
  readsThroughLink,
  vendorSkillsDir,
} from "./vendor-dirs.js";
import { linkTarget, readDir, VendorLinks } from "./vendor-links.js";

/** Project overlays that `oma harness evolution` wrote before 28.0.0. */
export const SKILL_OVERLAYS_DIR = ".agents/evolution/skills";

/**
 * Link `skillNames` into the skill folder of each vendor that does not read
 * `.agents/skills` itself, and remove oma's dead links there. Everything else in
 * the folder is the user's.
 */
export function createVendorSymlinks(
  installRoot: string,
  cliTools: CliTool[],
  skillNames: string[],
): { created: string[]; skipped: string[]; removed: string[] } {
  const created: string[] = [];
  const skipped: string[] = [];
  const removed: string[] = [];
  const links = new VendorLinks(installRoot);
  const ssotSkillsDir = resolve(installRoot, INSTALLED_SKILLS_DIR);

  for (const cli of cliTools) {
    if (CLI_SKILLS_DIR[cli].native) continue;
    const label = getVendorDisplayPath(cli);
    const dir = vendorSkillsDir(cli, installRoot);
    if (linkTextAtFolder(dir) || sameFolder(dir, ssotSkillsDir)) continue;
    const whole = readsThroughLink(cli);
    if (
      !canLinkSkills(installRoot, cli, [
        ssotSkillsDir,
        ...skillNames.map((name) => join(ssotSkillsDir, name)),
      ])
    ) {
      skipped.push(`${label} (transient source; global links preserved)`);
      continue;
    }

    for (const { name } of readDir(dir).filter((e) => e.isSymbolicLink())) {
      const entry = links.entry(join(dir, name));
      if (!entry || entry.live) continue;
      links.remove(join(dir, name));
      removed.push(join(label, name));
    }
    if (!fs.existsSync(ssotSkillsDir)) continue;

    fs.mkdirSync(dir, { recursive: true });
    for (const name of skillNames) {
      const source = join(ssotSkillsDir, name);
      const reason = !canLinkSkills(installRoot, cli, [source])
        ? "transient source"
        : !fs.existsSync(source)
          ? "source missing"
          : links.place(join(dir, name), source, "dir", whole);
      if (reason) skipped.push(`${join(label, name)} (${reason})`);
      else created.push(join(label, name));
    }
  }
  return { created, skipped, removed };
}

/** Whether both folders hold the same files. */
export function sameSkillTree(left: string, right: string): boolean {
  const leftStat = fs.lstatSync(left);
  const rightStat = fs.lstatSync(right);
  if (leftStat.isSymbolicLink() || rightStat.isSymbolicLink()) {
    return (
      leftStat.isSymbolicLink() &&
      rightStat.isSymbolicLink() &&
      fs.readlinkSync(left) === fs.readlinkSync(right)
    );
  }
  if (leftStat.isFile() || rightStat.isFile()) {
    return (
      leftStat.isFile() &&
      rightStat.isFile() &&
      fs.readFileSync(left).equals(fs.readFileSync(right))
    );
  }
  if (!leftStat.isDirectory() || !rightStat.isDirectory()) return false;
  const names = fs.readdirSync(left).sort();
  const otherNames = fs.readdirSync(right).sort();
  return (
    names.length === otherNames.length &&
    names.every(
      (name, index) =>
        name === otherNames[index] &&
        sameSkillTree(join(left, name), join(right, name)),
    )
  );
}

/**
 * Link the skills of a global installation, those of the user among them, into
 * the shared folder. The user's own folders there stay.
 */
export function createGlobalSkillDiscoveryLinks(installRoot: string): string[] {
  const sourceDir = resolve(installRoot, INSTALLED_SKILLS_DIR);
  const discoveryDir = join(homedir(), INSTALLED_SKILLS_DIR);
  if (sameFolder(discoveryDir, sourceDir)) return [];
  if (!canProjectSource(installRoot, discoveryDir, sourceDir, true)) return [];
  const legacyOwnership = readManagedSkills(homedir());
  const created: string[] = [];
  for (const name of new Set([
    ...readManagedSkills(installRoot),
    ...getInstalledSkillNames(installRoot),
  ])) {
    const source = join(sourceDir, name);
    if (!fs.existsSync(source)) continue;
    if (!canProjectSource(installRoot, discoveryDir, source, true)) continue;
    const link = join(discoveryDir, name);
    try {
      const stat = fs.lstatSync(link);
      if (stat.isSymbolicLink()) {
        const existing = resolve(dirname(link), fs.readlinkSync(link));
        const priorRoot = dirname(dirname(dirname(existing)));
        // A link of an older release can name the source and open nothing.
        if (
          existing === source
            ? fs.existsSync(link)
            : existing !== resolve(priorRoot, INSTALLED_SKILLS_DIR, name) ||
              !readManagedSkills(priorRoot).has(name)
        )
          continue;
        fs.unlinkSync(link);
      } else {
        // A migrated OMA directory can become a discovery link only after an
        // identical copy exists. Preserve its original bytes in the backup.
        if (!stat.isDirectory() || !legacyOwnership.has(name)) continue;
        if (!sameSkillTree(link, source)) {
          throw new Error(
            `Global skill discovery conflict: ${link} differs from ${source}`,
          );
        }
        const backup = join(
          installRoot,
          "backup",
          "legacy-global-skills",
          `${Date.now()}-${process.pid}`,
          name,
        );
        fs.mkdirSync(dirname(backup), { recursive: true });
        try {
          fs.renameSync(link, backup);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code !== "EXDEV") throw error;
          fs.cpSync(link, backup, { recursive: true, dereference: false });
          if (!sameSkillTree(link, backup))
            throw new Error(`Skill backup verification failed: ${backup}`);
          fs.rmSync(link, { recursive: true });
        }
      }
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    fs.mkdirSync(discoveryDir, { recursive: true });
    createLink(
      linkTarget(discoveryDir, source),
      link,
      "dir",
      join(installRoot, ".agents"),
    );
    created.push(link);
  }
  return created;
}

/** The skills in `.agents/skills`, without the folders that show a workflow. */
export function getInstalledSkillNames(installRoot: string): string[] {
  const skillsDir = join(installRoot, INSTALLED_SKILLS_DIR);
  if (!isFolder(skillsDir)) return [];

  const links = new VendorLinks(installRoot);
  return fs
    .readdirSync(skillsDir, { withFileTypes: true })
    .filter(
      (d) =>
        d.isDirectory() &&
        !d.name.startsWith("_") &&
        !links.isWorkflow(skillsDir, d.name),
    )
    .map((d) => d.name);
}

export function detectExistingCliSymlinkDirs(installRoot: string): CliTool[] {
  const tools: CliTool[] = [];
  for (const cli of Object.keys(CLI_SKILLS_DIR) as CliTool[]) {
    if (fs.existsSync(vendorSkillsDir(cli, installRoot))) {
      tools.push(cli);
    }
  }
  return tools;
}

export function isProjectLocalSkillPath(
  path: string,
  installRoot: string,
): boolean {
  const rel = relative(resolve(installRoot), resolve(path));
  return rel === "" || (rel !== ".." && !rel.startsWith(`..${sep}`));
}
