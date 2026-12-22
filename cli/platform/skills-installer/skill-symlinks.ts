import * as fs from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import { getVendorCapabilities } from "../../constants/vendor-capabilities.js";
import type { CliTool } from "../../types/index.js";
import { createLink } from "../fs-link.js";
import { readManagedSkills } from "../managed-skill-ownership.js";
import { resolveEffectiveSkill } from "../skill-overlays.js";
import { canProjectSource } from "./persistent-source.js";
import {
  canLinkSkills,
  getVendorDisplayPath,
  vendorSkillsDir,
} from "./vendor-dirs.js";
import { readDir, VendorLinks } from "./vendor-links.js";

/**
 * Link `skillNames` into each vendor's skill folder and remove oma's links
 * that are no longer wanted: dead ones, or all of them for a vendor that reads
 * `.agents/skills` itself. Everything else in the folder is the user's.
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
    const label = getVendorDisplayPath(cli);
    const dir = vendorSkillsDir(cli, installRoot);
    const native = getVendorCapabilities(cli)?.skills.native === true;
    if (
      !canLinkSkills(installRoot, cli, [
        ssotSkillsDir,
        ...skillNames.map((name) => join(ssotSkillsDir, name)),
      ])
    ) {
      skipped.push(`${label} (transient source; global links preserved)`);
      continue;
    }

    const managed = native ? readManagedSkills(installRoot) : new Set<string>();
    for (const { name } of readDir(dir).filter((e) => e.isSymbolicLink())) {
      const entry = links.entry(join(dir, name));
      const retired = native && (name.startsWith("oma-") || managed.has(name));
      if (!entry || (entry.live && !retired)) continue;
      links.remove(join(dir, name));
      removed.push(`${label}/${name}`);
    }
    if (native) {
      skipped.push(
        ...skillNames.map(
          (name) => `${label}/${name} (native .agents/skills discovery)`,
        ),
      );
      continue;
    }
    if (!fs.existsSync(ssotSkillsDir)) continue;

    fs.mkdirSync(dir, { recursive: true });
    for (const name of skillNames) {
      const managedSource = join(ssotSkillsDir, name);
      // A project-owned overlay must never be projected into a HOME-scoped
      // vendor directory, where it could change another project's runtime.
      const source = isProjectLocalSkillPath(dir, installRoot)
        ? resolveEffectiveSkill(installRoot, name).directory
        : managedSource;
      const reason = !canLinkSkills(installRoot, cli, [source])
        ? "transient source"
        : !fs.existsSync(managedSource)
          ? "source missing"
          : links.place(join(dir, name), source, "dir");
      if (reason) skipped.push(`${label}/${name} (${reason})`);
      else created.push(`${label}/${name}`);
    }
  }
  return { created, skipped, removed };
}

function sameSkillTree(left: string, right: string): boolean {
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

/** Native shared discovery keeps user-owned skills alongside OMA projections. */
export function createGlobalSkillDiscoveryLinks(installRoot: string): string[] {
  const sourceDir = resolve(installRoot, INSTALLED_SKILLS_DIR);
  const discoveryDir = join(homedir(), ".agents", "skills");
  if (resolve(discoveryDir) === sourceDir) return [];
  if (!canProjectSource(installRoot, discoveryDir, sourceDir, true)) return [];
  const legacyOwnership = readManagedSkills(homedir());
  const created: string[] = [];
  for (const name of readManagedSkills(installRoot)) {
    const source = join(sourceDir, name);
    if (!fs.existsSync(source)) continue;
    if (!canProjectSource(installRoot, discoveryDir, source, true)) continue;
    const link = join(discoveryDir, name);
    try {
      const stat = fs.lstatSync(link);
      if (stat.isSymbolicLink()) {
        const existing = resolve(dirname(link), fs.readlinkSync(link));
        if (existing === source) continue;
        const priorRoot = dirname(dirname(dirname(existing)));
        if (
          existing !== resolve(priorRoot, INSTALLED_SKILLS_DIR, name) ||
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
      relative(discoveryDir, source),
      link,
      "dir",
      join(installRoot, ".agents"),
    );
    created.push(link);
  }
  return created;
}

export function getInstalledSkillNames(installRoot: string): string[] {
  const skillsDir = join(installRoot, INSTALLED_SKILLS_DIR);
  if (!fs.existsSync(skillsDir)) return [];

  return fs
    .readdirSync(skillsDir, { withFileTypes: true })
    .filter((d) => d.isDirectory() && !d.name.startsWith("_"))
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

/** Refresh already-authorized vendor links after an overlay apply or rollback. */
export function refreshSkillOverlayVendorLinks(
  installRoot: string,
  skillName: string,
): { created: string[]; skipped: string[]; removed: string[] } {
  const tools = detectExistingCliSymlinkDirs(installRoot).filter((tool) =>
    isProjectLocalSkillPath(vendorSkillsDir(tool, installRoot), installRoot),
  );
  if (tools.length === 0) return { created: [], skipped: [], removed: [] };
  return createVendorSymlinks(installRoot, tools, [skillName]);
}

/** Refuse an overlay apply that would leave a project vendor consuming a stale copy. */
export function assertSkillOverlayVendorLinks(
  installRoot: string,
  skillName: string,
): void {
  // Qwen consumes the managed source directly, so an overlay outside that
  // discovery tree cannot be promoted as if Qwen would load it.
  if (
    fs.existsSync(join(installRoot, ".qwen", "settings.json")) ||
    fs.existsSync(join(installRoot, ".qwen", "skills"))
  )
    throw new Error(
      "[oma skill opt] cannot apply overlay: Qwen reads .agents/skills directly and does not consume skill overlays",
    );
  for (const tool of detectExistingCliSymlinkDirs(installRoot)) {
    const root = vendorSkillsDir(tool, installRoot);
    if (!isProjectLocalSkillPath(root, installRoot)) continue;
    const link = join(root, skillName);
    if (fs.existsSync(link) && !fs.lstatSync(link).isSymbolicLink())
      throw new Error(
        `[oma skill opt] cannot apply overlay: ${link} is a real vendor skill directory and would not consume the effective overlay`,
      );
  }
}

export function isProjectLocalSkillPath(
  path: string,
  installRoot: string,
): boolean {
  const rel = relative(resolve(installRoot), resolve(path));
  return rel === "" || (rel !== ".." && !rel.startsWith(`..${sep}`));
}
