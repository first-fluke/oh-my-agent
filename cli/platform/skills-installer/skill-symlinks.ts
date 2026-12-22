import * as fs from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { CLI_SKILLS_DIR, INSTALLED_SKILLS_DIR } from "../../constants/index.js";
import { getVendorCapabilities } from "../../constants/vendor-capabilities.js";
import type { CliTool } from "../../types/index.js";
import { createLink } from "../fs-link.js";
import { safeGetInstallMode } from "../install-context.js";
import { readManagedSkills } from "../managed-skill-ownership.js";
import {
  resolveEffectiveSkill,
  SKILL_OVERLAYS_DIR,
} from "../skill-overlays.js";
import { canProjectSource, inside } from "./persistent-source.js";
import {
  getVendorDisplayPath,
  resolveCliSkillsDir,
  vendorRequiresHomeConsent,
} from "./vendor-dirs.js";

/**
 * Remove OMA's symlinks in `linkRootDir` whose target no longer exists (e.g.
 * legacy skill names left behind after a rename, or skills removed from SSOT).
 * OMA links point into this install's `.agents/`, or into `~/.agents/` when
 * they predate OMA_HOME; a broken link to anywhere else is the user's (an
 * unmounted disk, a checkout they moved) and stays. Best-effort: fs errors
 * abort silently.
 */
function pruneDanglingSymlinks(
  installRoot: string,
  linkRootDir: string,
): string[] {
  const agentsRoots = [installRoot, homedir()].map((root) =>
    resolve(root, ".agents"),
  );
  const removed: string[] = [];
  try {
    for (const entry of fs.readdirSync(linkRootDir, { withFileTypes: true })) {
      if (!entry.isSymbolicLink()) continue;
      const link = join(linkRootDir, entry.name);
      const target = resolve(linkRootDir, fs.readlinkSync(link));
      if (fs.existsSync(link) || !agentsRoots.some((r) => inside(r, target)))
        continue;
      fs.unlinkSync(link);
      removed.push(entry.name);
    }
  } catch {
    // Missing dir or unreadable entry — nothing to prune
  }
  return removed;
}

/** Vendors with native `.agents/skills` discovery retire only OMA's old projections. */
function pruneNativeVendorSkillSymlinks(
  installRoot: string,
  linkRootDir: string,
): string[] {
  if (!fs.existsSync(linkRootDir)) return [];
  // Do not traverse a user-owned symlink for the entire skills directory.
  try {
    if (!fs.lstatSync(linkRootDir).isDirectory()) return [];
  } catch {
    return [];
  }
  const managedNames = readManagedSkills(installRoot);
  const removed: string[] = [];
  for (const entry of fs.readdirSync(linkRootDir, { withFileTypes: true })) {
    if (!entry.isSymbolicLink()) continue;
    if (!entry.name.startsWith("oma-") && !managedNames.has(entry.name))
      continue;
    const link = join(linkRootDir, entry.name);
    const target = resolve(linkRootDir, fs.readlinkSync(link));
    const base = resolve(installRoot, INSTALLED_SKILLS_DIR, entry.name);
    const versions = resolve(
      installRoot,
      SKILL_OVERLAYS_DIR,
      entry.name,
      "versions",
    );
    const overlayVersion = relative(versions, target);
    let sharedDiscoveryLink = false;
    if (
      safeGetInstallMode() === "global" &&
      target === resolve(homedir(), INSTALLED_SKILLS_DIR, entry.name)
    ) {
      try {
        sharedDiscoveryLink = fs.realpathSync(target) === fs.realpathSync(base);
      } catch {
        // Missing shared discovery does not establish ownership.
      }
    }
    if (
      target !== base &&
      !sharedDiscoveryLink &&
      !/^[a-f0-9]{16}$/.test(overlayVersion)
    )
      continue;
    fs.unlinkSync(link);
    removed.push(entry.name);
  }
  return removed;
}

export function createVendorSymlinks(
  installRoot: string,
  cliTools: CliTool[],
  skillNames: string[],
): { created: string[]; skipped: string[]; removed: string[] } {
  const created: string[] = [];
  const skipped: string[] = [];
  const removed: string[] = [];
  const ssotSkillsDir = resolve(installRoot, INSTALLED_SKILLS_DIR);

  let ssotExists = true;
  try {
    fs.realpathSync(ssotSkillsDir);
  } catch {
    ssotExists = false;
  }

  for (const cli of cliTools) {
    const skillsDir = getVendorDisplayPath(cli);
    const linkRootDir = resolveCliSkillsDir(installRoot, cli);

    if (
      !canProjectSource(
        installRoot,
        linkRootDir,
        ssotSkillsDir,
        vendorRequiresHomeConsent(cli) || safeGetInstallMode() === "global",
      ) ||
      skillNames.some(
        (name) =>
          !canProjectSource(
            installRoot,
            linkRootDir,
            join(ssotSkillsDir, name),
            vendorRequiresHomeConsent(cli) || safeGetInstallMode() === "global",
          ),
      )
    ) {
      skipped.push(`${skillsDir} (transient source; global links preserved)`);
      continue;
    }

    if (getVendorCapabilities(cli)?.skills.native) {
      removed.push(
        ...pruneNativeVendorSkillSymlinks(installRoot, linkRootDir).map(
          (name) => `${skillsDir}/${name}`,
        ),
      );
      skipped.push(
        ...skillNames.map(
          (name) => `${skillsDir}/${name} (native .agents/skills discovery)`,
        ),
      );
      continue;
    }

    if (!ssotExists) continue;

    if (!fs.existsSync(linkRootDir)) {
      fs.mkdirSync(linkRootDir, { recursive: true });
    }

    removed.push(
      ...pruneDanglingSymlinks(installRoot, linkRootDir).map(
        (name) => `${skillsDir}/${name}`,
      ),
    );

    for (const skillName of skillNames) {
      const managedSource = join(ssotSkillsDir, skillName);
      // A project-owned overlay must never be projected into a HOME-scoped
      // vendor directory, where it could change another project's runtime.
      const source = isProjectLocalSkillPath(linkRootDir, installRoot)
        ? resolveEffectiveSkill(installRoot, skillName).directory
        : managedSource;
      const link = join(linkRootDir, skillName);
      if (
        !canProjectSource(
          installRoot,
          linkRootDir,
          source,
          vendorRequiresHomeConsent(cli) || safeGetInstallMode() === "global",
        )
      ) {
        skipped.push(`${skillsDir}/${skillName} (transient source)`);
        continue;
      }

      if (!fs.existsSync(managedSource)) {
        skipped.push(`${skillsDir}/${skillName} (source missing)`);
        continue;
      }

      try {
        const stat = fs.lstatSync(link);
        if (stat.isSymbolicLink()) {
          const existing = resolve(dirname(link), fs.readlinkSync(link));
          if (existing === resolve(source)) {
            skipped.push(`${skillsDir}/${skillName} (already linked)`);
            continue;
          }
          fs.unlinkSync(link);
        } else {
          skipped.push(`${skillsDir}/${skillName} (real dir exists)`);
          continue;
        }
      } catch {
        // link missing
      }

      const relativePath = relative(linkRootDir, source);
      try {
        // Effective overlays are project-owned siblings of the immutable
        // managed source. Keep the containment guard while accepting both.
        createLink(relativePath, link, "dir", join(installRoot, ".agents"));
      } catch (err) {
        if (
          err instanceof Error &&
          err.message.startsWith("createLink: target")
        ) {
          skipped.push(`${skillsDir}/${skillName} (source escapes SSOT base)`);
          continue;
        }
        throw err;
      }
      created.push(`${skillsDir}/${skillName}`);
    }
  }

  return { created, skipped, removed };
}

/**
 * @deprecated Use createVendorSymlinks. Removed in a future release.
 */
export const createCliSymlinks = createVendorSymlinks;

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
    if (fs.existsSync(resolveCliSkillsDir(installRoot, cli))) {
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
    isProjectLocalSkillPath(
      resolveCliSkillsDir(installRoot, tool),
      installRoot,
    ),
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
    const root = resolveCliSkillsDir(installRoot, tool);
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
