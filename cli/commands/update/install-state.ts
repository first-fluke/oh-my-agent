import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parseFrontmatter } from "../../utils/frontmatter.js";
import { isFolder } from "../../utils/fs-utils.js";

export function classifyUpdateTarget(
  localVersion: string | null,
  hasExistingInstall: boolean,
): "ready" | "legacy" | "missing" {
  if (localVersion !== null) return "ready";
  return hasExistingInstall ? "legacy" : "missing";
}

/**
 * Collect skill names referenced by agent definitions (`skills:` frontmatter
 * in `.agents/agents/*.md`). Agents are never pruned on update, so the skills
 * they depend on must not be pruned either — otherwise an update can deliver
 * an agent whose skill is missing (a dangling agent).
 *
 * Read AFTER the bulk `.agents` copy so newly shipped agents count.
 */
export function collectAgentRequiredSkills(
  cwd: string,
  overlay?: string,
): string[] {
  const required = new Set<string>();
  // A same-named release definition replaces its installed version.
  const paths = new Map<string, string>();
  for (const root of overlay ? [cwd, overlay] : [cwd]) {
    const dir = join(root, ".agents", "agents");
    if (!isFolder(dir)) continue;
    for (const file of readdirSync(dir)) {
      if (file.endsWith(".md")) paths.set(file, join(dir, file));
    }
  }
  for (const file of paths.values()) {
    try {
      const { frontmatter } = parseFrontmatter(readFileSync(file, "utf-8"));
      const skills = frontmatter.skills;
      if (Array.isArray(skills)) {
        for (const s of skills) {
          if (typeof s === "string" && s.length > 0) required.add(s);
        }
      }
    } catch {
      // unreadable agent file — skip; link/install will surface it elsewhere
    }
  }
  return [...required].sort();
}

/**
 * Return optional release skills to exclude from the copy. Existing selections
 * and dependencies of the effective agent definitions are always included.
 * With --with-new-skills the whole release set can be copied.
 */
export function selectSkillsToPrune(
  installedBefore: string[],
  releaseSkills: string[],
  withNewSkills: boolean,
  requiredSkills: Iterable<string> = [],
): string[] {
  if (withNewSkills) return [];
  const kept = new Set(installedBefore);
  const required = new Set(requiredSkills);
  return releaseSkills
    .filter(
      (name) =>
        name.startsWith("oma-") && !kept.has(name) && !required.has(name),
    )
    .sort();
}
